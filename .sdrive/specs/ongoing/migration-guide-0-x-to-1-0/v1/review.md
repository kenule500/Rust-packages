---
status: FAIL
feature: migration-guide-0-x-to-1-0
version: v1
commit: 3403226c7ae6f48f388d28e7b09f407e23de7710
branch: feature/BP-032
base: main
reviewedBy: kenule500
reviewedAt: 2026-12-01T17:17:31.932Z
coverage: 100
evidence: .sdrive/governance/migration-guide-0-x-to-1-0/v1/test-evidence.json
---

# Review Report: Migration guide 0.x to 1.0 (v1)

## 1. Audit Summary
- **Status:** FAIL (round 2 of 3)
- **Date:** 2026-12-01
- **Reviewer:** kenule500 (owner review; the agent performed the audit, an independent confirmation is still required before any PASS)
- **Version:** v1
- **Commit:** 3403226c7ae6f48f388d28e7b09f407e23de7710
- **Branch / base:** feature/BP-032 / main

## 2. Evidence
- Test evidence: `.sdrive/governance/migration-guide-0-x-to-1-0/v1/test-evidence.json` — exit 0, 351 passed / 0 failed / 2 skipped, commit `3403226` (HEAD), 347 s.
- Test report: `.sdrive/reports/tests/test-report-migration-guide-0-x-to-1-0-v1-2026-12-01.md` — 9/9 ACs, 100% coverage.
- Verification: `.sdrive/governance/migration-guide-0-x-to-1-0/v1/verification.json` — pass, 28 matched, 0 missing.
- Audit chain: `sdrive check`, `sdrive validate` and `sdrive audit:verify` all return ok with no blockers; the CLI persists no audit file, so this line is the record.
- Docs: `node scripts/docs-check.js` — 9 pages, generated pages current, links resolve, every page in SUMMARY.md. `mdbook build docs` — exit 0; `docs/book/migrating.html` carries the guide title, Step 4 and the 10,880 count.
- CI: not verified — the repository has `.github/workflows/ci.yml`, but `gh` is not installed, so no run for `3403226` could be read.

## 3. Criteria Check
- [x] Spec Convergence: AC-001..AC-006, AC-008, AC-009 met and tested. AC-007 not met — MIGRATING.md:205-207 (F1).
- [x] Task Completion: 15/15 planned tasks were complete; this round added T6.2 and T6.3 for its two findings, and both are open.
- [x] Traceability: 16 rows, all `complete`, every row carries its `testIds`.
- [x] Coverage: 100% (9/9 ACs tested, 351/353 tests passing, 2 pre-existing `#[ignore]` in BP-031's `release_readiness.rs`).
- [x] Test Report: present, canonical template, newer than `spec.md` and `plan.md`.
- [x] Test Evidence: exit 0, zero failures, 353 results, `commit` equals HEAD.
- [x] Change Scope: 12 commits, all BP-032; 23 files — the nine planned artifacts, the test file and its target, the report, the governance files. Untracked none; tree clean; branch based on `main` (CON-612).
- [x] Test Quality: names carry AC IDs; no `.only`, `xit`, `#[ignore]`, `todo!` or `unimplemented!`; assertions compare artifacts rather than existence. Red-green proof is not required by this project.
- [ ] Code Quality: `cargo fmt --all --check` reports two diffs in `guide.rs`; `cargo clippy -p api-freeze-audit-and-1-0-release --tests -- -D warnings` fails on `manual_is_multiple_of` (F2).
- [x] Security: not applicable — documentation-only, no dependency, no executable surface (section 7).
- [x] Testing: `cargo test --workspace --all-features` green for HEAD.
- [ ] Documentation: deliverables exist and are wired, but one statement in the guide is false (F1).
- [x] NFR Evidence: NFR-001..NFR-006 verified, including the mdBook build (section 7).
- [ ] Definition of Done: not satisfied while AC-007 has a false claim and the code-quality gates are red.
- [x] Spec-to-Code Verification: pass — 28 matched, 0 missing, 0 renamed, 0 extra.
- [ ] CI: not verified — `gh` unavailable.
- [x] Permission: `check-permission.js slash /sdrive:review` allows kenule500 (admin).
- [x] Reviewer Independence: warned — the reviewer is the feature owner (section 6).

## 4. Change Scope
- Files changed: 23
- Planned files changed: 20 (MIGRATING.md, docs page, SUMMARY, upgrading.md, root README, six crate READMEs, nine governance/spec files)
- Authorised but not in the original plan: `guide.rs`, its `[[test]]` target in the crate manifest, the test report — all created under T6.1 by `/sdrive:test`.
- Unplanned files: none
- Other-feature commits: none
- Working tree: clean at `3403226`

## 5. Issues Found (If any)
| Severity | Issue | Location | AC | Fix Required | Fix with |
|----------|-------|----------|----|--------------|----------|
| Medium | Step 6 says the diff "removes zero lines", while the same step says "12 removed and 12 added"; the baselines confirm 12 removed and 12 added (wirekit only). | MIGRATING.md:205-207 | AC-007 | Yes | `/sdrive:apply` |
| Low | The new test file is not rustfmt-clean and fails clippy `-D warnings` (`manual_is_multiple_of`). | crates/api-freeze-audit-and-1-0-release/tests/migration-guide-0-x-to-1-0/guide.rs:70 | AC-007 | Yes | `/sdrive:test` |
| Info | spec.md AC-004 asks the guide to say the default feature set is empty; the manifests default platform-core to `registry`+`memory` and hookgate to `presets`, and the guide documents those defaults correctly, so the criterion wording is what is wrong. | spec.md:37 | AC-004 | No | spec revision |

## 6. Recommendations
- Fix F1 by stating that no item name disappears from the surface, and keep the 12/12 figure the test asserts. The contradiction is contained: the following sentence already states the correct figure.
- Treat the AC-004 clause as a specification defect and correct it the next time the spec is revised; do not edit the guide to match it, because that would make the guide false.
- Independent confirmation: `reviewedBy` is the feature owner, so a PASS in a later round should be countersigned by someone who did not write the guide.

## 7. Security & Performance
| Area | Status | Reason / measurement |
|------|--------|----------------------|
| Security — secrets, dependencies, CON-51x baseline | not_applicable | Documentation-only: no dependency added, no executable surface, no credential handling. The diff secret scan is clean apart from the test's own forbidden-pattern literals. All twelve CON-51x controls are not_applicable with reasons in `spec.md`. |
| Performance — NFRs, SEO | not_applicable | The spec declares no performance, accessibility, or SEO target. NFR-001..006 are correctness properties of the documentation and are recorded under criterion 13. |

## 8. Handoff
- **If FAIL:** run `/sdrive:apply migration-guide-0-x-to-1-0` for F1 (T6.2), `/sdrive:test migration-guide-0-x-to-1-0` for F2 (T6.3), then `sdrive test migration-guide-0-x-to-1-0`, then `/sdrive:review migration-guide-0-x-to-1-0` (round 3 of 3).
- **Round cap:** this is round 2 of 3. If round 3 fails on the same finding, stop and hand it to a human.
- No merge and no lifecycle move were performed. The feature stays in `specs/ongoing/`.

## Withdrawn Criteria
- None: all nine criteria are in scope.
