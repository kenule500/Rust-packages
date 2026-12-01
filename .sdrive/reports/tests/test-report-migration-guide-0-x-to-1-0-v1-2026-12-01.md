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
- Observation for the apply phase (not a test failure): `MIGRATING.md:205-207` says the 0.1.0→1.0.0 diff "removes zero lines", while `MIGRATING.md:208-210` states the same diff as "12 removed and 12 added". The artifacts show 12 lines removed and 12 added, so the first sentence should be reworded (for example "no item name disappears from the surface"). The tests assert the 12/12 figure and do not encode the contradictory sentence as true; fix it with the round-1 remediation (T6.1) before the next review.
- Not covered by a test: the rendered mdBook page (F3 from the round-1 review). `mdbook` is not installed in this environment, so `{{#include}}` rendering is verified structurally — the include directive, its resolved target, and byte equality with `MIGRATING.md` — rather than by a build.
- The nine tests declare no state: they create nothing, delete nothing, and can run in any order under the default harness.
