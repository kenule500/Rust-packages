---
title: signedlink 0.1 - technical plan
status: backlog
version: v1
created: 2026-12-10
updated: 2026-12-10
---

# signedlink 0.1 - technical plan

## Approach

Port the working crate from `feature/m4-media-links` and adapt it to the 1.0 workspace conventions. The prior art already has the right shape: a versioned payload, a compact two-segment token, native `impl Future` store methods, and feature-gated `axum`. Adaptation is limited to three things: one identity vocabulary (`platform-core::TenantId` instead of a private `TenantId`), dependencies declared directly in the crate manifest because the workspace has no `[workspace.dependencies]`, and the 1.0 lint, doc, and packaging conventions. Tests are not ported; `/sdrive:test` authors them against the specification.

The load-bearing decisions:

1. **The signature authorises; the code identifies.** Verification never trusts the code, and the store never replaces the signature check.
2. **Stateless means stateless.** `verify` enforces signature, version, expiry, and skew only. Revocation and single use exist only on `verify_with_store`, and the docs say so instead of implying otherwise.
3. **Canonical payload first.** Payload bytes are encoded once, in a fixed field order with sorted UTM pairs, so a signature always covers exactly the same bytes the verifier reconstructs.
4. **Bounded everything.** Key, token, target, code, and window each have a ceiling enforced at the boundary with a typed error.

## Components

| Component | Action | Notes |
|---|---|---|
| `crates/signedlink/Cargo.toml` | create | Package metadata, two optional features (`serde`, `axum`), direct dependency versions. |
| `crates/signedlink/src/lib.rs` | create | Module map, re-exports, crate docs including the stateless/store boundary and the token format. |
| `src/error.rs` | create | `LinkError` with stable codes, `Display`, `Error`, and redacting `Debug` where material is carried. |
| `src/claims.rs` | create | `Claims`, tenant encoding, attribution window bounds, payload version constant. |
| `src/signer.rs` | create | `SigningKey`, `Signer`, `SignedToken`, `SignedUrl`, canonical encode/decode, HMAC sign, constant-time verify, expiry and skew. |
| `src/utm.rs` | create | Closed-key `Utm` set with stable ordering and named rejection. |
| `src/code.rs` | create | `Code` validation and base62 generation with bounded retry. |
| `src/store.rs` | create | `LinkStore` trait with native futures, `MemoryLinkStore`, `verify_with_store` enforcement. |
| `src/redirect.rs` | create | Feature-gated `axum` handler: verify, click hook, `302`, `Referrer-Policy: no-referrer`. |
| `examples/sign_and_verify.rs` | create | Mint, verify, revoke, and redirect-shaped walkthrough. |
| `README.md`, `CHANGELOG.md` | create | crates.io surface; states the store boundary in the first screen. |
| `Cargo.toml` workspace | modify | Confirm the `crates/*` glob picks the new member up and the lockfile records it. |

## Data model

The signed payload, fixed field order, encoded as a versioned form string:

| Field | Type | Rule |
|---|---|---|
| format version | string | `1`; a verifier rejects an unknown version |
| target | URL | absolute, HTTPS unless opted out, bounded bytes |
| campaign | optional string | bounded, normalised |
| tenant | UUID text | `platform-core::TenantId`, canonical form |
| UTM | sorted set | zero or five keys, fixed order |
| attribution window | seconds | explicit, bounded, never defaulted on verify |
| single use | bool | stored in the payload; enforcement needs a store |
| issued at | unix seconds | skew-checked |
| expires at | unix seconds | after issue, bounded TTL |

Store entities:

| Entity | Fields |
|---|---|
| link record | code, claims, revoked flag, consumed flag |
| memory store | `Mutex<HashMap<Code, Record>>` |

## Public API contracts

```rust
impl SigningKey { fn new(secret: impl AsRef<[u8]>) -> Result<Self, LinkError>; }
impl Signer {
    fn new(key: SigningKey, config: SignerConfig) -> Self;
    fn sign(&self, claims: &Claims, now: UnixSeconds) -> Result<SignedUrl, LinkError>;
    fn verify(&self, url: &Url, now: UnixSeconds) -> Result<Claims, LinkError>;
    fn verify_with_store(&self, store: &dyn LinkStore, url: &Url, now: UnixSeconds) -> impl Future<Output = Result<Claims, LinkError>>;
}
trait LinkStore {
    fn put(&self, code: &Code, claims: &Claims) -> impl Future<Output = Result<(), LinkError>> + Send;
    fn get(&self, code: &Code) -> impl Future<Output = Result<Option<Claims>, LinkError>> + Send;
    fn revoke(&self, code: &Code) -> impl Future<Output = Result<bool, LinkError>> + Send;
    fn consume(&self, code: &Code) -> impl Future<Output = Result<bool, LinkError>> + Send;
    fn is_revoked(&self, code: &Code) -> impl Future<Output = Result<bool, LinkError>> + Send;
    fn is_consumed(&self, code: &Code) -> impl Future<Output = Result<bool, LinkError>> + Send;
}
```

The `axum` feature adds `redirect::handle` plus a `RedirectState` carrying the signer, the store, and the click hook.

## Security considerations

| Control | Design decision |
|---|---|
| CON-511 | Keys are caller-supplied, 16 bytes minimum, held in a redacting wrapper, never `Serialize`d. |
| CON-512 | The tenant travels inside the signed payload, so it cannot be swapped without breaking the signature; store lookups are per code. |
| CON-514 | No network I/O. The handler documents that the caller rate-limits `/l/:code`. |
| CON-515 | Every parse has a byte ceiling and returns a typed error; no `unwrap` on attacker input. |
| CON-516 | No SQL. `MemoryLinkStore` is maps and locks; a durable store is the caller's trait implementation. |
| CON-519 | No environment reads, no key files, no key persistence. |
| CON-520 | HTTPS required at mint time, `no-referrer` on redirect, HSTS documented as the edge's job. |

Verification order is intentional: signature, then version, then expiry, then skew. A tampered payload and an expired payload are different failure codes so a caller can page on the first and log the second.

## Performance considerations

- Encoding is a single pass over a bounded payload; verification is one HMAC over those bytes plus a constant-time compare.
- No allocation proportional to unvalidated input: bounds are checked before any buffer is sized.
- `MemoryLinkStore` takes one mutex per operation and holds it for the map access only.

## Dependencies

`platform-core` (path, `1.0.0`), `hmac`, `sha2`, `base64`, `url`, `uuid`; optional `serde` and `axum`. Versions match what the workspace already resolves, declared directly per `hookgate`.

## Risks

- **The store is optional.** Mitigation: AC-013, crate docs, and `verify_with_store` as the documented path for revocable links.
- **The port's private tenant type.** Mitigation: the payload encodes `platform-core::TenantId` as canonical UUID text, and the port drops the branch's duplicate type rather than keeping two.
- **Feature drift.** Mitigation: CI-style local check of the feature matrix (`--no-default-features`, `serde`, `axum`, `--all-features`).

## Rollout

New crate, additive only. Nothing in the workspace changes behaviour: the workspace glob adds a member, and no existing crate depends on `signedlink`. Publication is a separate, human-driven step at `0.1.0`.
