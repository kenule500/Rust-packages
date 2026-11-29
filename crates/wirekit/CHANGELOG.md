# Changelog

All notable changes to `wirekit` are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.0.0] - 2026-11-29

The release that starts the stability promise in
[`STABILITY.md`](https://github.com/kenule500/Rust-packages/blob/main/STABILITY.md).
The public API is frozen in `api/1.0.0/wirekit.txt`; the 1.0 audit removed no
item and changed no signature.

### Changed

- **Breaking**: twelve provider enums are now `#[non_exhaustive]`, so a `match`
  on one of them needs a wildcard arm: `klarna::KlarnaRegion`, `yelp::SortBy`,
  `lob::PostcardSize`, `lob::MailKind`, `twilio::MfaChannel`,
  `eagleview::SegmentKind`, `eagleview::MeasurementStatus`,
  `deepgram::AudioSource`, `pagerduty::Severity`, `pagerduty::Urgency`,
  `pagerduty::IncidentStatus`, and `meta::AttachmentKind`. Each mirrors a value
  set the provider owns, so a new provider value is a minor release and not a
  major one. See [Upgrading](https://github.com/kenule500/Rust-packages/blob/main/docs/src/upgrading.md).
- The public API is frozen: a breaking change now waits for `2.0.0`.

### Added

- `meta`, a Meta Graph module behind the additive `meta` feature: text, media,
  and template sends for Messenger, Instagram DM, and WhatsApp Cloud, WhatsApp
  media upload, `X-Hub-Signature-256` webhook verification, the
  `hub.challenge` handshake, app subscription calls, and a normalised inbound
  event carrying a dedupe key.
- `quickbooks`, a QuickBooks Online module behind the additive `quickbooks`
  feature: customer create/update, invoice create/void/send with ordered lines,
  payment recording, account and item queries, OAuth2 refresh before expiry with
  the rotated refresh token surfaced, and `intuit-signature` webhook
  verification with a dedupe key.
- `eagleview`, an EagleView satellite-measurement module behind the additive
  `eagleview` feature: client-credentials tokens, an idempotent paid order that
  refuses to run without an explicit cost acknowledgement, the asynchronous order
  lifecycle, report fetch, a size-bounded PDF download, and address-scoped report
  listing.

### Changed

- The minimum supported Rust version is now **1.87** (was 1.85). The bump is what
  allows the patched ECDSA stack (`p256` 0.14, `ecdsa` 0.17, `elliptic-curve`
  0.14, `crypto-bigint` 0.7), which retires RUSTSEC-2026-0387. No API changed for
  callers on a current toolchain.

## [0.1.0] - 2026-10-20

The first release of `wirekit`: the shared HTTP core plus four provider modules.

### Added

- `WirekitClient`, a cloneable, `Arc`-backed client that owns the single pooled
  `reqwest::Client`, the retry policy, the rate limiter, and the response size
  bound. Cloning it into several providers shares one connection pool.
- `WirekitError`, one `#[non_exhaustive]` enum with stable `W2001`–`W2007`
  reason codes and a `Debug` implementation that omits wrapped causes so a URL
  carrying an API key cannot leak.
- `Secret<T>`, whose `Debug` and `Display` render `***` and which does not
  implement `Serialize`.
- `RetryPolicy` with exponential backoff, bounded jitter, a `max_delay`
  ceiling, and `Retry-After` parsing in both delay-seconds and HTTP-date form.
- `RateLimitConfig` and a hand-rolled token bucket with per-provider and
  per-account overrides. A rate-limit wait yields to the runtime instead of
  blocking it.
- Auth schemes: bearer, basic, API key in a header, API key in the query string
  (percent-encoded), HMAC request signing, and OAuth2 client credentials with a
  cached, single-flight token.
- A shared request pipeline: auth, rate limit, retry, body-error hook, decode,
  bounded body reads, and redacted tracing events.
- The `noaa` feature: point forecasts, active alerts, single-alert lookup,
  radar metadata, a required descriptive `User-Agent`, and a TTL response cache.
- The `twilio` feature: SMS, WhatsApp, voice, call status, Verify v2 MFA,
  Lookups v2 phone validation, and constant-time webhook signature
  verification (HMAC-SHA1 base64 over URL plus sorted form parameters).
- The `sendgrid` feature: transactional email with templates, attachments, and
  sandbox mode; the `X-Message-Id` result; `errors[]` mapped to
  `WirekitError::Api` with the full list in `details`; contact-list models;
  Event Webhook parsing with `sg_event_id`; and ECDSA P-256 signature
  verification over `timestamp || payload`.
- The `slack` feature: `chat.postMessage`, conversation and user lookups with a
  channel cache, `files.upload`, `ok: false` handling at HTTP 200, declared
  non-retryable channel errors, and HMAC-SHA256 request signature verification
  with a clock-skew check.
- `native-tls` as an alternative TLS backend. rustls is compiled in and used by
  default.
- Examples for all four providers, a provider matrix and error reference in the
  README, and a `wirekit-v0.1.0` section in the release runbook.

### Notes

- MSRV is Rust 1.87, edition 2021.
- `default = []` means "no provider module", not "no core".
- The crate performs outbound HTTPS requests only. It never listens, never
  reads credentials from the environment, and never persists state.
