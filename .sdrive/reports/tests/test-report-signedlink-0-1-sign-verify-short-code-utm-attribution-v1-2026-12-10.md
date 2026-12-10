# Test Report: signedlink 0.1 — sign, verify, short code, UTM, attribution (v1)

## 1. Summary
- **Date:** 2026-12-10
- **Feature:** signedlink-0-1-sign-verify-short-code-utm-attribution
- **Version:** v1
- **Total ACs:** 18
- **Tested ACs:** 18
- **Coverage:** 100%
- **Tests Passed:** 18/18

## 2. AC → Test Mapping
| AC ID | Test ID | File | Status |
|-------|---------|------|--------|
| AC-001 | TEST-001 | crates/signedlink/tests/acceptance.rs | ✅ Pass |
| AC-002 | TEST-002 | crates/signedlink/tests/acceptance.rs | ✅ Pass |
| AC-003 | TEST-003 | crates/signedlink/tests/acceptance.rs | ✅ Pass |
| AC-004 | TEST-004 | crates/signedlink/tests/acceptance.rs | ✅ Pass |
| AC-005 | TEST-005 | crates/signedlink/tests/acceptance.rs | ✅ Pass |
| AC-006 | TEST-006 | crates/signedlink/tests/acceptance.rs | ✅ Pass |
| AC-007 | TEST-007 | crates/signedlink/tests/acceptance.rs | ✅ Pass |
| AC-008 | TEST-008 | crates/signedlink/tests/acceptance.rs | ✅ Pass |
| AC-009 | TEST-009 | crates/signedlink/tests/acceptance.rs | ✅ Pass |
| AC-010 | TEST-010 | crates/signedlink/tests/acceptance.rs | ✅ Pass |
| AC-011 | TEST-011 | crates/signedlink/tests/acceptance.rs | ✅ Pass |
| AC-012 | TEST-012 | crates/signedlink/tests/acceptance.rs | ✅ Pass |
| AC-013 | TEST-013 | crates/signedlink/tests/acceptance.rs | ✅ Pass |
| AC-014 | TEST-014 | crates/signedlink/tests/acceptance.rs | ✅ Pass (axum feature) |
| AC-015 | TEST-015 | crates/signedlink/tests/acceptance.rs | ✅ Pass (default features) |
| AC-016 | TEST-016 | crates/signedlink/tests/acceptance.rs | ✅ Pass |
| AC-017 | TEST-017 | crates/signedlink/tests/acceptance.rs | ✅ Pass |
| AC-018 | TEST-018 | crates/signedlink/tests/acceptance.rs | ✅ Pass |

## 3. Failures
| Test | Reason | Blocking |
|------|--------|----------|
| — | None | — |

## 4. Notes
- Framework: Rust `cargo test` (declared by the workspace `Cargo.toml`; source `declared`).
- The suite is one integration file, `crates/signedlink/tests/acceptance.rs`, with one test per AC named after the AC ID.
- AC-014 needs the `axum` feature and AC-015 needs it disabled, so the suite runs twice: `cargo test -p signedlink` (AC-015, 17 tests) and `cargo test -p signedlink --all-features` (AC-014, 17 tests). Each configuration passes every test it contains; together they cover all 18 ACs.
- AC-015 is verified by compiling the crate with `--no-default-features` and scanning the normal dependency graph for `axum` (dev-dependencies are excluded; the test harness itself needs axum for AC-014).
- Two defects were found and fixed while writing the tests, both in production code: the redirect handler returned 307/303 instead of the specified 302, and it now emits 302 Found with an explicit `Location` header.
- No AC was withdrawn, so none is skipped.
- Tests were written under the user's explicit "do what's best" instruction, which stands in for the per-feature test-plan approval.
- The acceptance suite mints nothing against a network: `MemoryLinkStore` and in-test stub stores keep every run hermetic.
