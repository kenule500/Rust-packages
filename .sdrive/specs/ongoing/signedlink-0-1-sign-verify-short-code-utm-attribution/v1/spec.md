---
title: signedlink 0.1 - sign, verify, short code, UTM, attribution
status: backlog
version: v1
created: 2026-12-10
updated: 2026-12-10
---

# signedlink 0.1 - sign, verify, short code, UTM, attribution

## Overview

- **Problem Statement**: Every share, checkout, and affiliate flow needs links that prove where they came from and that cannot be edited by the person holding them. Without a link layer, teams either publish guessable URLs and hope, or hand-roll signing once per product and get expiry, clock skew, revocation, and UTM normalisation subtly wrong in each. The link is a capability: whoever holds it can redirect traffic and attribute revenue, so the difference between a signed link and an unsigned one is the difference between a campaign report and a forgery.
- **Proposed Solution**: A standalone `signedlink` crate that signs a compact, versioned claim payload with HMAC-SHA256 and appends it to a target URL as a URL-safe token. Claims carry the target, optional campaign, tenant, UTM parameters, an explicit attribution window, an issue instant, an expiry, and an optional single-use flag. `verify` checks the signature in constant time, the expiry, and the allowed clock skew without any storage. An optional `LinkStore` adds revocation and atomic single use, and `verify_with_store` enforces them. An optional `axum` feature provides the `/l/:code` redirect handler with a `no-referrer` policy and a caller-supplied click hook. Short codes are base62 with bounded collision retry; the code is an identifier, never the authorisation.
- **Target Audience**: Rust teams running affiliate, checkout, or share flows over an existing service; OmniStream-Pro's `link-service`, which wraps this crate and keeps attribution joins and checkout policy.
- **Assumptions**:
  - A working implementation exists on `feature/m4-media-links` (8 commits ahead of `main`, unmerged, 255 behind) and is ported and adapted as prior art rather than redesigned.
  - `main` has no `[workspace.dependencies]`; every dependency is declared in the crate manifest, as `hookgate` and `platform-core` do.
  - The port replaces the branch's private `TenantId` with `platform-core::TenantId`, encoded in the payload as canonical UUID text so the crate keeps one identity vocabulary with the rest of the workspace (CON-106).
  - HMAC-SHA256 only in 0.1. Ed25519 public verification is deferred because no consumer needs third-party verification yet.
  - The store is optional: stateless verification works without it, and revocation or single use require it. The crate documents that split rather than implying stateless links can be revoked.
  - Tests are not ported. `/sdrive:test` authors them against this specification.
- **Out of Scope**:
  - Analytics storage or rollups; the redirect handler takes a click callback and records nothing itself.
  - A database or Redis backend; only the `LinkStore` trait and an in-memory implementation ship.
  - Ed25519 signing, key rotation, or key persistence.
  - Anonymous public URL shortening, QR generation, or a marketing site.
  - An HTTP server; `axum` integration is a handler, not a service.
  - Session or user authentication; a signed link is a capability, not a login.

## User Stories

### US-001: Sign a target with claims
As a service author, I want to mint a signed link for a target with campaign and tenant claims, so that I can share it and later prove it was mine.

**Acceptance Criteria:**
- AC-001: Given a valid target and claims, when `sign` runs, then it returns a `SignedUrl` carrying a URL-safe token whose verification returns exactly those claims.
- AC-002: Given a target that already has query parameters, when it is signed, then its existing parameters are preserved, no key is duplicated, and the token is appended.

### US-002: Verify an untouched link and reject a tampered one
As a service author, I want verification to return the claims only for the exact bytes I signed, so that an edited target or tenant cannot redirect my traffic.

**Acceptance Criteria:**
- AC-003: Given an untouched signed URL, when `verify` runs at a time inside the window, then it returns the original target, campaign, tenant, UTM, attribution window, and single-use flag.
- AC-004: Given a token whose payload or signature was altered by one byte, when `verify` runs, then it fails with a typed integrity error and produces no claims.

### US-003: Enforce expiry and tolerate bounded clock skew
As a service author, I want expired links refused but slightly skewed clocks tolerated, so that a link does not expire for the wrong reason on a machine that is a few seconds off.

**Acceptance Criteria:**
- AC-005: Given a token whose expiry is before the verifier's clock, when `verify` runs, then it fails as expired and produces no claims.
- AC-006: Given a token issued or expiring within the configured skew, when `verify` runs, then it is accepted; beyond that skew it is rejected rather than silently accepted.

### US-004: Mint short codes without guessing collisions
As a service author, I want bounded, retried base62 codes, so that a collision is handled rather than shipped as a duplicate link.

**Acceptance Criteria:**
- AC-007: Given a store that reports a collision, when a code is minted, then it retries up to the configured attempt budget and fails with a typed exhaustion error when the budget runs out.
- AC-008: Given any minted code, then it consists only of base62 characters and its length is within the documented bounds, defaulting to ten characters.

### US-005: Normalise UTM instead of trusting it
As a marketer's engineer, I want only the five UTM keys accepted and ordered, so that reports do not fragment on spelling or case and unknown keys do not ride along silently.

**Acceptance Criteria:**
- AC-009: Given UTM pairs, when they are normalised, then only `utm_source`, `utm_medium`, `utm_campaign`, `utm_term`, and `utm_content` are kept, in a stable order, and any unknown key is rejected with a typed error.
- AC-010: Given claims with no UTM parameters, when they are signed and verified, then the result carries an empty UTM set rather than invented defaults.

### US-006: Revoke and enforce single use through a store
As a service author, I want revocation and single use to fail closed, so that a leaked link can be stopped before its expiry.

**Acceptance Criteria:**
- AC-011: Given a revoked code whose signature is still valid, when `verify_with_store` runs, then it fails closed with a revoked error and produces no claims.
- AC-012: Given a single-use code, when it is verified through the store, then the first caller succeeds and consumes it, and a second caller fails as consumed.
- AC-013: Given stateless `verify` with no store, then revocation and single use are not enforced and the crate documents that boundary instead of claiming the guarantee; a store error propagates as a typed error rather than a success.

### US-007: Redirect through axum without leaking the token
As a service author, I want an optional redirect handler, so that `/l/:code` resolves, verifies, records the click, and redirects without putting the token where a browser will forward it.

**Acceptance Criteria:**
- AC-014: Given the `axum` feature and a valid request, when the handler runs, then it verifies the link, calls the click hook, and responds `302` with the target as `Location` and `Referrer-Policy: no-referrer`.
- AC-015: Given the `axum` feature disabled, then the crate compiles without exposing any `axum` types or HTTP handler.

### US-008: Keep keys and tokens out of logs and refuse unsafe targets
As a security reviewer, I want secrets redacted, input bounded, and insecure targets refused, so that the link layer cannot become the leak.

**Acceptance Criteria:**
- AC-016: Given a `SigningKey`, `SignedToken`, `SignedUrl`, or `LinkError`, when it is formatted with `Debug` or `Display`, then no key bytes and no token material appear.
- AC-017: Given an oversized or malformed token, target, or code, when it is parsed or verified, then a typed `LinkError` is returned and no panic occurs.
- AC-018: Given an `http://` target, when a link is minted, then it is rejected unless the caller explicitly opts into insecure targets for local testing.

## Requirements

### Functional Requirements
- FR-001: The crate MUST expose `Signer`, `SigningKey`, `Claims`, `Utm`, `Code`, `SignedToken`, `SignedUrl`, `LinkError`, the `LinkStore` trait, and `MemoryLinkStore` as its public surface.
- FR-002: `sign` MUST build a versioned canonical payload (format version, target, campaign, tenant, UTM, attribution window, single-use flag, issued-at, expires-at) and append `base64url(payload).base64url(HMAC-SHA256(key, payload))` to the target URL.
- FR-003: `verify` MUST check the signature in constant time, the format version, the expiry, and the issued-at skew, in that order of precedence, and MUST fail closed.
- FR-004: Targets MUST be parsed as URLs, MUST be bounded in length, and MUST reject non-HTTPS schemes unless the caller opts in (AC-018).
- FR-005: UTM handling MUST use the closed five-key set, stable ordering, and MUST reject unknown keys (AC-009).
- FR-006: The attribution window MUST be explicit in every payload, bounded, and MUST NOT be defaulted at verification time.
- FR-007: Short-code minting MUST use base62, honour configured length bounds, and retry collisions up to a bounded attempt budget (AC-007, AC-008).
- FR-008: The `LinkStore` trait MUST offer `put`, `get`, `revoke`, `consume`, `is_revoked`, and `is_consumed`, returning futures without requiring `async-trait`.
- FR-009: `MemoryLinkStore` MUST implement the trait for tests and single-process callers.
- FR-010: `verify_with_store` MUST enforce revocation and, for single-use claims, atomic consumption, before returning claims.
- FR-011: The optional `axum` feature MUST provide the redirect handler, a click hook, and the no-referrer response policy (AC-014).
- FR-012: `LinkError` MUST expose stable codes and implement `Display` and `std::error::Error` (CON-205).
- FR-013: The crate MUST NOT perform network I/O, persist keys, or read secrets from the environment.
- FR-014: The optional `serde` feature MUST serialize claims for callers that store them, without ever serializing key material.

### Non-Functional Requirements
- NFR-001: Signing keys MUST be caller-supplied, at least 16 bytes, never serialized, and redacted from every diagnostic surface (CON-511, CON-214).
- NFR-002: Claims MUST carry the tenant, and store operations MUST remain scoped to it, so one tenant cannot read or consume another's links (CON-512).
- NFR-003: The crate performs no network I/O and enforces no rate limit; the `axum` handler MUST document that `/l/:code` is unauthenticated and that the caller's server is responsible for rate limiting (CON-514).
- NFR-004: Every untrusted input (token, target, code, UTM, tenant, window) MUST be bounded and validated before use, producing a typed error rather than a panic (CON-515).
- NFR-005: The crate issues no SQL or command language; the store is a trait, and `MemoryLinkStore` uses in-process maps only (CON-516).
- NFR-006: No environment reads, no `.env` handling, and no key persistence in any form (CON-519).
- NFR-007: Minting MUST reject non-HTTPS targets by default, and the redirect handler MUST emit `Referrer-Policy: no-referrer`; deployment HSTS stays the caller's edge responsibility (CON-520).
- NFR-008: The crate MUST compile on Rust 1.87, declare `#![forbid(unsafe_code)]` and `#![deny(missing_docs)]`, and contain no product vocabulary (CON-102, CON-201, CON-202, CON-106).
- NFR-009: Every module MUST document its scope and non-goals (CON-203).

## UI/UX & Data Requirements

- **UI/UX**: None. The crate returns redirects and typed data; it renders no HTML and owns no design tokens (CON-301, CON-302).
- **Data**: The signed payload fields are format version, target URL, optional campaign, tenant UUID, UTM set, attribution window seconds, single-use flag, issued-at, and expires-at. `LinkStore` owns the `code -> claims` mapping plus revoked and consumed state. The crate stores no analytics.

## Security Baseline

| Control | Decision | Where it lands |
|---|---|---|
| CON-511 Authentication | Expanded | NFR-001: caller-supplied key, bounded, redacted |
| CON-512 Authorization | Expanded | NFR-002: tenant carried in claims and enforced by store scope |
| CON-513 Security Headers | Not applicable | No HTTP server; the `axum` handler sets only `Referrer-Policy` (AC-014) and imposes no other header policy |
| CON-514 Rate Limiting | Expanded | NFR-003: documented as the caller's responsibility, not claimed by the crate |
| CON-515 Input Validation | Expanded | NFR-004 and AC-017: bounded, typed errors |
| CON-516 Injection | Expanded | NFR-005: no SQL in-crate; the trait leaves storage to the caller |
| CON-517 XSS | Not applicable | The crate emits no HTML or markup (CON-517) |
| CON-518 CSRF | Not applicable | No cookies or sessions; the signature is the boundary (CON-518) |
| CON-519 Environment Security | Expanded | NFR-006: no environment reads or key persistence |
| CON-520 HTTPS / HSTS | Expanded | NFR-007 and AC-018: HTTPS required, no-referrer emitted, HSTS documented for the edge |

## Edge Cases & Error States
- EC-001: The target already carries a token-shaped parameter -> signing appends its own token and verification uses the last one, never a mix.
- EC-002: Expiry equals the verifier's clock -> treated as expired, because the boundary is inclusive of the instant it passes.
- EC-003: A store returns an error during revocation check -> the call fails with a typed store error and does not return claims.
- EC-004: Code minting exhausts its attempt budget -> typed exhaustion error, no partial link.
- EC-005: An unknown UTM key arrives -> typed rejection naming the key, not silent dropping.
- EC-006: A token exceeds the byte bound -> typed `LinkError`, no allocation proportional to attacker input.
- EC-007: A key shorter than the minimum -> typed error at construction, before any signing.
- EC-008: The `axum` feature is disabled but a caller imports the handler -> compile error by absence, not a runtime 404.
- EC-009: A signature-valid link is revoked -> `verify_with_store` fails closed while stateless `verify` still succeeds, as documented.

## Dependencies & Risks
- `platform-core` for the tenant identity shared with the rest of the workspace.
- `hmac`, `sha2`, `base64`, `url`, and optional `serde`/`axum`, at the versions the workspace already resolves.
- Risk: the store is optional, so a caller may believe revocation applies when they only called stateless `verify`. Mitigation: AC-013 and module docs state the boundary, and `verify_with_store` is the documented path for revocable links.
- Risk: clock skew tolerance widens the replay window. Mitigation: the skew is a configured bound, defaults small, and single use exists for links that need it.
- Risk: the redirect handler becomes an open redirect if the target is caller-controlled. Mitigation: verification returns only targets that were signed with the key, and minting is the only way to create one.

