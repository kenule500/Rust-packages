# Test Report: Migration guide 0.x to 1.0 (v1)

## 1. Summary
- **Date:** 2026-12-01
- **Feature:** migration-guide-0-x-to-1-0
- **Version:** v1
- **Total ACs:** 9
- **Tested ACs:** 9
- **Coverage:** 100%
- **Tests Passed:** 351/353 (workspace run; 2 skipped were already skipped before this feature, 0 failed)

## 2. AC → Test Mapping
| AC ID | Test ID | File | Status |
|-------|---------|------|--------|
| AC-001 | TEST-001 | crates/api-freeze-audit-and-1-0-release/tests/migration-guide-0-x-to-1-0/guide.rs | ✅ Pass |
| AC-002 | TEST-002 | crates/api-freeze-audit-and-1-0-release/tests/migration-guide-0-x-to-1-0/guide.rs | ✅ Pass |
| AC-003 | TEST-003 | crates/api-freeze-audit-and-1-0-release/tests/migration-guide-0-x-to-1-0/guide.rs | ✅ Pass |
| AC-004 | TEST-004 | crates/api-freeze-audit-and-1-0-release/tests/migration-guide-0-x-to-1-0/guide.rs | ✅ Pass |
| AC-005 | TEST-005 | crates/api-freeze-audit-and-1-0-release/tests/migration-guide-0-x-to-1-0/guide.rs | ✅ Pass |
| AC-006 | TEST-006 | crates/api-freeze-audit-and-1-0-release/tests/migration-guide-0-x-to-1-0/guide.rs | ✅ Pass |
| AC-007 | TEST-007 | crates/api-freeze-audit-and-1-0-release/tests/migration-guide-0-x-to-1-0/guide.rs | ✅ Pass |
| AC-008 | TEST-008 | crates/api-freeze-audit-and-1-0-release/tests/migration-guide-0-x-to-1-0/guide.rs | ✅ Pass |
| AC-009 | TEST-009 | crates/api-freeze-audit-and-1-0-release/tests/migration-guide-0-x-to-1-0/guide.rs | ✅ Pass |

## 3. Failures
| Test | Reason | Blocking |
|------|--------|----------|
| None | — | — |

## 4. Notes
- Framework: the Rust built-in harness, run through `node scripts/rust-tests.js`, which executes `cargo test --workspace --all-features` (CON-401, CON-402). The nine new tests live at `crates/api-freeze-audit-and-1-0-release/tests/migration-guide-0-x-to-1-0/guide.rs` and are declared as the `guide` target in that crate manifest, because Cargo only auto-discovers files directly under `tests/` while CON-404/406 requires the feature-named folder.
- The tests read committed artifacts only: `MIGRATING.md`, `api/0.1.0/*.txt`, `api/1.0.0/*.txt`, `api/classification.json`, `docs/src/{migrating,upgrading,SUMMARY}.md`, and the seven READMEs. Counts and the 12/12 line diff are recomputed from the baselines, so a later baseline change cannot leave the guide silently wrong.
- Resolved after the round-2 review: `MIGRATING.md:205-208` no longer claims the diff removes zero lines; it now states that no item name is missing from the 1.0.0 surface, and the 12/12 line count stays in the next bullet (T6.2). The test file is also rustfmt-clean and passes clippy with `-D warnings` (T6.3), so the repository format and lint gates are green again.
- Not covered by a test: the rendered mdBook page. It was verified by hand during review round 2: `mdbook build docs` exits 0 and `docs/book/migrating.html` carries the guide title, Step 4 and the 10,880 count. The tests still check the `{{#include}}` directive, its resolved target, and byte equality with `MIGRATING.md`.
- The nine tests declare no state: they create nothing, delete nothing, and can run in any order under the default harness.
