# wirekit

[![crates.io](https://img.shields.io/crates/v/wirekit.svg)](https://crates.io/crates/wirekit) [![docs.rs](https://docs.rs/wirekit/badge.svg)](https://docs.rs/wirekit)

**One HTTP client for many providers.** A shared error type, retry policy, rate
limiter, auth layer, tracing story, and request pipeline — so an application
that talks to four APIs contains one HTTP client, not four.

## Install

```sh
cargo add wirekit --features noaa,twilio,sendgrid,slack
```

Or pin it in `Cargo.toml`:

```toml
[dependencies]
wirekit = { version = "1.0.0", features = ["noaa", "twilio", "sendgrid", "slack"] }
```

The core is always compiled. Features add provider modules; enabling one never
enables or disables another.

| Feature | Module | Auth | Base URL |
|---|---|---|---|
| — (core) | `wirekit` | Bearer, Basic, API key (header/query), HMAC, OAuth2 client credentials | — |
| `noaa` | `wirekit::noaa` | None; a descriptive `User-Agent` is required | `https://api.weather.gov` |
| `twilio` | `wirekit::twilio` | Basic (auth token or API key) | `https://api.twilio.com/2010-04-01` |
| `sendgrid` | `wirekit::sendgrid` | Bearer API key | `https://api.sendgrid.com/v3` |
| `slack` | `wirekit::slack` | Bot token | `https://slack.com/api` |
| `google-oauth` | `wirekit::google_oauth` | OAuth2 Authorization Code + PKCE helper | `https://oauth2.googleapis.com` |
| `eagleview` | `wirekit::eagleview` | OAuth2 client credentials; paid orders need a cost acknowledgement | `https://api.eagleview.com` |
| `meta` | `wirekit::meta` | Page or system-user token; `X-Hub-Signature-256` for webhooks | `https://graph.facebook.com` |
| `quickbooks` | `wirekit::quickbooks` | OAuth2 refresh token; `intuit-signature` for webhooks | `https://quickbooks.api.intuit.com` |
| `native-tls` | — | Adds the platform TLS backend; rustls is always compiled in | — |

## Google OAuth

`google-oauth` adds `wirekit::google_oauth`, the Authorization Code + PKCE helper
every Google module shares. `authorization_url` always generates a verifier, so
the implicit flow cannot be expressed. The client exchanges a code, refreshes at
most once, and revokes a token.

The crate stores nothing (CON-108). A token is handed to a `TokenStore` you
implement; `MemoryTokenStore` is non-durable and intended for tests and
single-process callers. A durable store must encrypt refresh tokens at rest and
lock per record so two processes do not refresh the same token concurrently.

## Why one client

Each provider integration normally grows its own error enum, its own retry loop,
and its own rate limiter. That is four ways to learn that a request failed, four
backoff curves, and four connection pools. `wirekit` keeps the shared parts in
one place and lets a provider supply only what is genuinely provider-specific: a
URL, a method, a body, and a response type.

## Example

One client, one pool, two providers:

```rust,no_run
use wirekit::noaa::{ForecastRequest, NoaaClient};
use wirekit::WirekitClient;

# async fn run() -> Result<(), wirekit::WirekitError> {
let client = WirekitClient::builder(wirekit::noaa::BASE_URL)?.build()?;
let noaa = NoaaClient::builder(client)
    .user_agent("storm-service/1.0 (ops@example.com)")
    .build();

let forecast = noaa.forecast(&ForecastRequest::new(40.7128, -74.0060)?).await?;
println!("{} periods", forecast.periods.len());
# Ok(())
# }
```

Providers hold their own auth scheme and attach it to each request, so a single
`WirekitClient` can be cloned into several providers without a global singleton.
Clone it freely: every clone points at the same pool, retry policy, and token
buckets.

## Pipeline order

Every request runs through the same stages, in this order:

1. **Auth** — the provider's scheme prepares the request. Schemes fail closed.
2. **Rate limit** — the per-provider token bucket, if configured.
3. **Retry loop** — send, classify, back off, retry.
4. **Decode** — the body is decoded into the requested type.

A retryable failure is `429`, any `5xx`, a timeout, or a transport error. Every
other `4xx` is final. A `Retry-After` header (seconds or an HTTP date) wins over
computed backoff. Backoff is exponential with jitter and is capped by the
policy's `max_delay`.

Slack and NOAA report some failures inside a `200` body. The pipeline runs a
body-error hook before decoding, so `ok: false` and `problem+json` never become
silent successes.

## Errors

One enum, stable reason codes, and a `Debug` that never prints a credential, a
token, or a raw body:

| Code | Variant | Meaning |
|---|---|---|
| `W2001` | `Api` | A non-success status, or an error reported in a 200 body. Carries the status, the provider code, a short message, and `details` |
| `W2002` | `Auth` | A credential was rejected, or the auth flow failed |
| `W2003` | `RateLimit` | The bucket or the provider refused the request; carries `retry_after` |
| `W2004` | `Timeout` | The request timed out |
| `W2005` | `Network` | The transport failed before a complete response |
| `W2006` | `InvalidConfig` | The configuration cannot produce a valid request |
| `W2007` | `Decode` | The body did not match the expected type |

```rust
use wirekit::WirekitError;

match error {
    WirekitError::Api { status, code, .. } => eprintln!("HTTP {status}: {code}"),
    WirekitError::RateLimit { retry_after } => eprintln!("retry in {retry_after:?}"),
    WirekitError::Auth { .. } => eprintln!("check the credential"),
    other => eprintln!("{}: {other}", other.code()),
}
```

The enum is `#[non_exhaustive]`, so match with a wildcard arm.

## Providers

### NOAA

Point forecasts (latitude/longitude → grid → periods), active alerts by area or
zone, single-alert lookup, and radar-station metadata. A descriptive
`User-Agent` is mandatory; a request without one is `InvalidConfig`. Successful
GETs are cached in memory with a TTL.

### Twilio

SMS, WhatsApp, voice calls, call status, Verify v2 MFA challenges, and Lookups
v2 phone validation. Basic authentication carries either the account auth token
or an API key pair. `verify_webhook` checks the `X-Twilio-Signature` over the
exact received form bytes; the canonical string is the URL plus sorted
parameter names and values, HMAC-SHA1, base64.

### SendGrid

`/mail/send` with typed addresses, HTML and text content, dynamic templates,
attachments, and sandbox mode. The `X-Message-Id` header becomes
`SendEmailResponse::message_id`. An `errors[]` body becomes `WirekitError::Api`
with the first entry's field and message and the full array in `details`.
`verify_event_webhook` checks the ECDSA P-256 signature over
`timestamp || payload` and requires the exact received bytes.

### Slack

`chat.postMessage`, `conversations.list`, `conversations.info`, `users.info`,
and `files.upload`. `ok: false` at HTTP 200 becomes `WirekitError::Api`;
`channel_not_found` and `not_in_channel` are declared non-retryable.
`verify_request` checks `v0:{timestamp}:{body}` with HMAC-SHA256, hex-encoded,
and rejects a timestamp outside the allowed skew.

### Meta

The `meta` feature adds `wirekit::meta` for Facebook Messenger, Instagram DM,
and WhatsApp Cloud. One `MetaClient` holds the app secret, the page or
system-user token, the page id, the WhatsApp phone-number id, and the Graph
version; the three surfaces share one `SendMessageRequest`.

```rust,no_run
# async fn run() -> Result<(), wirekit::WirekitError> {
use wirekit::meta::MetaClient;
use wirekit::WirekitClient;

let http = WirekitClient::builder("https://graph.facebook.com")?.build()?;
let meta = MetaClient::builder(http)
    .access_token("<page-token>")
    .app_secret("<app-secret>")
    .page_id("<page-id>")
    .build()?;

meta.messenger().send_text("<psid>", "Hello").await?;
# Ok(())
# }
```

Webhooks are verified over the exact received bytes and fail closed:

```rust,no_run
use wirekit::meta::WebhookPayload;

let payload = WebhookPayload::new("<app-secret>");
let event = payload.verify_and_parse(raw_body, signature_header)?;
println!("{} {}", event.dedupe_key, event.sender_id);
```

`access_token`, `app_secret`, and any rotated token never render: `Debug`
prints `***` for both secrets. Access is `[to be confirmed]` until Meta
app review and page-token permissions are approved, so the module is verified
against a local mock.

### Payments (Stripe)

`wirekit` does not wrap Stripe. Its API surface is large and a maintained
community crate already covers it, so the decision (BP-014) is to document that
crate instead of duplicating it.

- **Crate:** `async-stripe` `0.41.0` — MIT OR Apache-2.0,
  `rust-version = "1.82.0"`, published 2025-04-08.
- **Scope:** add it to your application, not to `wirekit`. `wirekit` keeps its
  one-model promise for the providers it does ship.
- **Keys:** use restricted keys, keep the secret key in a secret store, and
  never commit it (CON-519).
- **Webhooks:** enable the crate's `webhook-events` feature and verify
  `Stripe-Signature` over the raw body before trusting an event.
- **Not documented here:** the `1.0.0-rc` line declares Rust 1.88, above this
  workspace's MSRV, so it is out of scope until it ships stable.

Revisit when `async-stripe` 1.0 stabilises, the workspace MSRV changes, or the
crate stops being maintained.

### EagleView

`eagleview` adds `wirekit::eagleview`: satellite roof measurement over the
order → status → report lifecycle. Two rules are enforced by the module rather
than trusted to the caller.

- **Cost.** A report is a paid provider call, so `order_measurement` refuses to
  run unless you pass `cost_acknowledged: true`. Nothing is ordered by accident.
- **Idempotency.** Every order carries a caller key. Repeating the key with the
  same address returns the order already created and places no second one;
  reusing it for a different address is an error, so a retry cannot bill twice.

Poll `order_status` until `MeasurementStatus::Complete`, then `fetch_report` for
the area, pitch, and segment breakdown, and `download_pdf` for the document —
validated as `application/pdf` and bounded before it is returned. Access is
`[to be confirmed]` until the EagleView commercial contract and credentials are
approved, so the module is verified against a local mock.

### AccuWeather

`accuweather` adds `wirekit::accuweather`: location search, current conditions,
daily and hourly forecasts, active alerts, and historical daily summaries. The
API key travels as a query parameter, which is why the shared URL redaction and
`Secret` both matter here; a 401 or 403 becomes `WirekitError::Auth`. Forecasts
are naturally idempotent, so cache them by location and time bucket rather than
polling on every request.

### Lob

`lob` adds `wirekit::lob`: address verification, postcards, letters, mail-piece
lookup, tracking events, and cancellation of a scheduled piece. A test key
(`test_` prefix) must be paired with `LobConfig::with_test_mode`, and a mismatch
is `InvalidConfig`, so a test piece can never look like a printed one. Creating
a piece prints it and costs postage, so every create carries a caller-supplied
`Idempotency-Key`; after a timeout, reconcile with `get_mail_piece` instead of
creating again.

### PagerDuty

`pagerduty` adds `wirekit::pagerduty`: trigger, acknowledge, and resolve through
the Events API v2, plus incident listing and on-call lookup through the REST
API. The routing key travels in the event body and the API key as
`Authorization: Token token=…`; both are `Secret`s. `verify_webhook` checks the
`X-PagerDuty-Signature` HMAC-SHA256 over the exact received bytes. A repeat with
the same `dedup_key` does not open a second incident.

### Deepgram

`deepgram` adds `wirekit::deepgram`: batch transcription of an audio URL or
audio bytes, with model and language selection, diarization into speaker-separated
utterances, keyword boosting, punctuation, smart formatting, and project
listing. The bearer token never reaches a URL. Live streaming is deliberately
absent: an HTTP request client cannot hold a WebSocket open, so the caller owns
that session and its reconnect strategy.

### Yelp

`yelp` adds `wirekit::yelp`: business search, business details, and reviews
through the Fusion API. Search accepts a place or a coordinate pair and rejects
a half-specified pair, a page size outside 1 to 50, or an out-of-range
coordinate before a request is made. The lead surface is not implemented: the
catalogue marks it partner-gated and unconfirmed, so a tenant without access
imports leads manually or as CSV rather than relying on a guessed route.

### Klarna

`klarna` adds `wirekit::klarna`: checkout sessions, authorization-to-order
exchange, order lookup, captures, and refunds for the merchant's region (Europe,
North America, or Oceania). Merchant credentials use Basic auth and card data
never enters the crate — the homeowner completes Klarna's hosted flow. A capture
that times out is reconciled with `get_order().captured_amount`, never resent
blindly; a declined application is a business result, not a retried error.

## Security notes

- All requests use HTTPS. `allow_insecure_localhost(true)` exists only for local
  mock servers and never applies to a non-loopback host.
- Credentials are wrapped in `Secret`, whose `Debug` and `Display` render `***`.
  Secrets are never serialized and never reach a log line.
- URLs are redacted before tracing: query values become `***`.
- Webhook verification always runs over the bytes received, never over a
  re-serialization of parsed parameters.
- The crate never reads environment variables, `.env` files, or credential
  files. The caller supplies credentials.

## Gated provider features

These features are additive and off by default; enabling one never enables another.
The six self-serve modules above (AccuWeather, Lob, PagerDuty, Deepgram, Yelp,
and Klarna) follow the same rule. Partner-gated providers — ATTOM, CoreLogic,
BuildZoom, ADP, Gusto, Google Business, Jobber, Wisetack, and LeadPerfection —
remain out of scope, because a route that cannot be verified against a contract
has no place in a published crate.

| Feature | Module | Network | What the caller supplies |
|---|---|---|---|
| `angi` | `wirekit::angi` | none | the email text or CSV bytes to parse |
| `google-lsa` | `wirekit::google_lsa` | Local Services Ads API | an OAuth2 token carrying the `adwords` scope |
| `sage-intacct` | `wirekit::sage_intacct` | Intacct XML gateway | sender ID, sender password, company ID, user ID |

`angi` parses Angi lead emails and CSV exports into a normalized lead and a
deterministic dedupe key. Angi publishes no API, so this module has no client and
does no polling; a partner webhook is verified only when a tenant has one.

`google-lsa` implements the two search methods the published `localservices:v1`
API actually defines - `v1/accountReports:search` and
`v1/detailedLeadReports:search`. That API is reporting-only, so this module
deliberately offers no lead-status update, no booking report, and no notification
ingestion.

`sage-intacct` posts the documented XML envelope to the gateway, derives success
from the gateway's own `status` and `errorno` rather than the HTTP status, bounds
the response before parsing it, and sends the caller's key as `<uniqueid>` so a
retried create is idempotent.

ADP is not implemented. Its documentation could not be obtained, so no token
endpoint or resource path could be verified, and a guessed route has no place in a
published crate.

## Minimum supported Rust version

Rust 1.87, edition 2021.

## Documentation

The full API is documented at [docs.rs/wirekit](https://docs.rs/wirekit).

## Upgrading

From an earlier `0.x` release: the guide is
[`MIGRATING.md`](https://github.com/kenule500/Rust-packages/blob/main/MIGRATING.md);
the per-release record is
[`CHANGELOG.md`](https://github.com/kenule500/Rust-packages/blob/main/crates/wirekit/CHANGELOG.md).

## License

MIT OR Apache-2.0.
