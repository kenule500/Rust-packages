---
title: signedlink 0.1 - execution tasks
status: backlog
version: v1
created: 2026-12-10
updated: 2026-12-10
---

# signedlink 0.1 - execution tasks

Seven phases, ordered so that every later phase builds on bytes it can already verify. No phase writes tests; `/sdrive:test` owns them.

## P1 - Crate scaffold and public surface

- [x] **T1.1** Create `crates/signedlink/Cargo.toml`: name `signedlink`, version `0.1.0`, description, keywords, categories, `include` list, `features = { serde, axum }` with matching optional deps, and direct dependency declarations (`platform-core`, `hmac`, `sha2`, `base64`, `url`, `uuid`). Refs: FR-001, NFR-008.
- [x] **T1.2** Write `src/lib.rs`: `#![forbid(unsafe_code)]`, `#![deny(missing_docs)]`, module map, crate docs covering the token format, the stateless-versus-store boundary, and the non-goals, then re-export the public surface. Refs: FR-001, NFR-008, NFR-009.
- [x] **T1.3** Write `src/error.rs`: `LinkError` enum with stable `code()` values, `Display`, `std::error::Error`, and `Debug` that cannot print key or token material. Refs: FR-012, NFR-001, NFR-004.

## P2 - Claims and canonical payload

- [x] **T2.1** Write `src/claims.rs`: `Claims` with target, campaign, `platform-core::TenantId`, attribution window, single-use flag, issue and expiry instants; tenant encodes as canonical UUID text; window and campaign bounds enforced at construction. Refs: FR-002, FR-006, NFR-002.
- [x] **T2.2** Add the canonical payload codec: fixed field order, format-version prefix, sorted UTM pairs, strict decode that rejects unknown versions and truncation before allocating. Refs: FR-002, FR-003, NFR-004.
- [x] **T2.3** Write `src/utm.rs`: closed five-key `Utm` set, stable ordering, `set`/`from_pairs` rejection naming the unknown key, iteration that never invents defaults. Refs: FR-005, FR-014.

## P3 - Signing and verification

- [x] **T3.1** Write the key and configuration types in `src/signer.rs`: `SigningKey` (16-byte floor, 1 KiB ceiling, redacting `Debug`, no `Serialize`), `SignerConfig` (TTL, skew with documented defaults), and a constructor that takes the key explicitly. No environment reads, no persistence, no network. Refs: FR-001, FR-013, NFR-001, NFR-006.
- [x] **T3.2** Implement `sign`: parse and bound the target, enforce HTTPS unless the caller opted out, preserve existing query parameters, append `base64url(payload).base64url(HMAC-SHA256)` as the token, and return `SignedUrl`/`SignedToken` with redacted display. Refs: FR-002, FR-004, NFR-007.
- [x] **T3.3** Implement `verify`: split the token, enforce the byte ceiling, compare the signature in constant time, then check format version, expiry, and skew in that order, mapping each failure to its own `LinkError` code. Refs: FR-003, FR-004, NFR-004.

## P4 - Codes and store enforcement

- [x] **T4.1** Write `src/code.rs`: `Code` validation, base62 alphabet, configurable length within bounds (default ten), and generation that retries a store-reported collision up to the attempt budget, then fails with exhaustion. Refs: FR-007.
- [x] **T4.2** Write `src/store.rs`: `LinkStore` with native `impl Future` methods (`put`, `get`, `revoke`, `consume`, `is_revoked`, `is_consumed`) and `MemoryLinkStore` holding one `Mutex<HashMap>`; no SQL, no background tasks. Refs: FR-008, FR-009, NFR-005.
- [x] **T4.3** Implement `verify_with_store`: signature check first, then revoked and consumed checks, atomic `consume` for single-use claims, and propagation of store errors as typed failures rather than success. Refs: FR-010, NFR-002.

## P5 - axum redirect

- [x] **T5.1** Write feature-gated `src/redirect.rs`: `RedirectState` (signer, store, click hook), handler that verifies, invokes the hook, and responds `302` with `Location` and `Referrer-Policy: no-referrer`; docs state that `/l/:code` is unauthenticated and rate limiting is the server's job. Refs: FR-011, NFR-003, NFR-007.
- [x] **T5.2** Prove feature isolation: with `axum` off the crate exposes no HTTP types, and the feature matrix (`--no-default-features`, `serde`, `axum`, `--all-features`) builds on 1.87. Refs: FR-011, NFR-008.

## P6 - Serialization, docs, and example

- [x] **T6.1** Wire the optional `serde` feature for `Claims` and `Utm` only, keeping keys and tokens out of every `Serialize` impl. Refs: FR-014.
- [x] **T6.2** Write `README.md` and `CHANGELOG.md`: what the crate does, the token format, the store boundary in the first screen, and a minimal signing example. Refs: NFR-009.
- [x] **T6.3** Write `examples/sign_and_verify.rs`: mint, verify, revoke through `MemoryLinkStore`, and show the redirect shape. Refs: FR-011, NFR-009.

## P7 - Packaging and quality gates

- [x] **T7.1** Run the workspace gates: `cargo fmt --check`, `cargo clippy --workspace --all-features -- -D warnings`, `cargo doc --no-deps`, `cargo build --workspace --all-features` on 1.87. Refs: NFR-008.
- [ ] **T7.2** (deferred: platform-core 1.0.0 is not published; package contents verified offline) Package the crate: `cargo publish --dry-run -p signedlink`, confirm the `include` list ships only manifest, docs, sources, and the example, and record that the crate stays `0.1.0` with no API baseline. Refs: FR-001, NFR-008.
