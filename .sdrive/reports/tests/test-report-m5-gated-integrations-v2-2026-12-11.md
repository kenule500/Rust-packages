# Test Report: m5-gated-integrations v2 — documentation criteria

## 1. Summary
- **Date:** 2026-12-11
- **Feature:** m5-gated-integrations
- **Version:** v2
- **Total ACs:** 9
- **Tested ACs:** 9
- **Coverage:** 100%
- **Tests Passed:** 9/9

## 2. AC → Test Mapping
| AC ID | Test ID | File | Status |
|-------|---------|------|--------|
| AC-001 | TEST-001 | crates/wirekit/tests/wirekit-gated-integrations-docs/main.rs (`ac_001_the_angi_example_parses_a_lead_and_asserts_its_dedupe_key`) | ✅ Pass |
| AC-002 | TEST-002 | crates/wirekit/tests/wirekit-gated-integrations-docs/main.rs (`ac_002_the_lsa_example_builds_a_request_and_sends_nothing`) | ✅ Pass |
| AC-003 | TEST-003 | crates/wirekit/tests/wirekit-gated-integrations-docs/main.rs (`ac_003_the_intacct_example_asserts_how_an_outcome_reports_success_or_error`) | ✅ Pass |
| AC-004 | TEST-004 | crates/wirekit/tests/wirekit-gated-integrations-docs/main.rs (`ac_004_every_module_header_states_scope_non_goals_and_error_mapping`) | ✅ Pass |
| AC-005 | TEST-005 | crates/wirekit/tests/wirekit-gated-integrations-docs/main.rs (`ac_005_the_crate_docs_name_adp_as_not_provided_and_why`) | ✅ Pass |
| AC-006 | TEST-006 | crates/wirekit/tests/wirekit-gated-integrations-docs/main.rs (`ac_006_cargo_doc_builds_the_crate_without_an_undocumented_item`) | ✅ Pass |
| AC-007 | TEST-007 | crates/wirekit/tests/wirekit-gated-integrations-docs/main.rs (`ac_007_every_example_passes_offline_without_a_credential`) | ✅ Pass |
| AC-008 | TEST-008 | crates/wirekit/tests/wirekit-gated-integrations-docs/main.rs (`ac_008_the_examples_carry_only_obviously_fake_credentials`) | ✅ Pass |
| AC-009 | TEST-009 | crates/wirekit/tests/wirekit-gated-integrations-docs/main.rs (`ac_009_no_tracing_code_is_added_by_this_version`) | ✅ Pass |

## 3. Failures
| Test | Reason | Blocking |
|------|--------|----------|
| — | None | — |

## 4. Notes
- Framework: Rust `cargo test` (declared by the workspace `Cargo.toml`; source `declared`), run through `scripts/rust-tests.js` as `cargo test --workspace --all-features`.
- Suite: `crates/wirekit/tests/wirekit-gated-integrations-docs/main.rs`, one test per criterion, named after its AC ID. Commit 30985fc.
- Every v2 criterion is a claim about the published documentation, so the tests assert against the artifact the criterion names rather than against runtime behaviour.
- AC-006 and AC-007 run the real toolchain as a subprocess (`cargo doc --offline`, `cargo test --doc --offline`), so a network-dependent example would fail them. AC-007 therefore proves both that every example passes and that it needs no network.
- AC-004 and AC-008 read each module header; the feature-gated modules degrade to a skip when their feature is off, so the suite also builds without all features.
- The evidence run is the full workspace suite; the counts above are this feature’s nine criteria, and no criterion is withdrawn.
