# Test Report: API freeze audit and 1.0 release (v1)

## 1. Summary
- **Date:** 2026-11-30
- **Feature:** api-freeze-audit-and-1-0-release
- **Version:** v1
- **Total ACs:** 18
- **Tested ACs:** 18
- **Coverage:** 100%
- **Tests Passed:** 18/18

## 2. AC → Test Mapping
| AC ID | Test ID | File | Status |
|-------|---------|------|--------|
| AC-001 | TEST-001 | crates/api-freeze-audit-and-1-0-release/tests/api-freeze-audit-and-1-0-release/inventory.rs | ✅ Pass |
| AC-002 | TEST-002 | crates/api-freeze-audit-and-1-0-release/tests/api-freeze-audit-and-1-0-release/inventory.rs | ✅ Pass |
| AC-003 | TEST-003 | crates/api-freeze-audit-and-1-0-release/tests/api-freeze-audit-and-1-0-release/inventory.rs | ✅ Pass |
| AC-004 | TEST-004 | crates/api-freeze-audit-and-1-0-release/tests/api-freeze-audit-and-1-0-release/stability.rs | ✅ Pass |
| AC-005 | TEST-005 | crates/api-freeze-audit-and-1-0-release/tests/api-freeze-audit-and-1-0-release/stability.rs | ✅ Pass |
| AC-006 | TEST-006 | crates/api-freeze-audit-and-1-0-release/tests/api-freeze-audit-and-1-0-release/stability.rs | ✅ Pass |
| AC-007 | TEST-007 | crates/api-freeze-audit-and-1-0-release/tests/api-freeze-audit-and-1-0-release/enforcement.rs | ✅ Pass |
| AC-008 | TEST-008 | crates/api-freeze-audit-and-1-0-release/tests/api-freeze-audit-and-1-0-release/enforcement.rs | ✅ Pass |
| AC-009 | TEST-009 | crates/api-freeze-audit-and-1-0-release/tests/api-freeze-audit-and-1-0-release/enforcement.rs | ✅ Pass |
| AC-010 | TEST-010 | crates/api-freeze-audit-and-1-0-release/tests/api-freeze-audit-and-1-0-release/versions.rs | ✅ Pass |
| AC-011 | TEST-011 | crates/api-freeze-audit-and-1-0-release/tests/api-freeze-audit-and-1-0-release/versions.rs | ✅ Pass |
| AC-012 | TEST-012 | crates/api-freeze-audit-and-1-0-release/tests/api-freeze-audit-and-1-0-release/inventory.rs | ✅ Pass |
| AC-013 | TEST-013 | crates/api-freeze-audit-and-1-0-release/tests/api-freeze-audit-and-1-0-release/versions.rs | ✅ Pass |
| AC-014 | TEST-014 | crates/api-freeze-audit-and-1-0-release/tests/api-freeze-audit-and-1-0-release/security_surface.rs | ✅ Pass |
| AC-015 | TEST-015 | crates/api-freeze-audit-and-1-0-release/tests/api-freeze-audit-and-1-0-release/security_surface.rs | ✅ Pass |
| AC-016 | TEST-016 | crates/api-freeze-audit-and-1-0-release/tests/api-freeze-audit-and-1-0-release/security_surface.rs | ✅ Pass |
| AC-017 | TEST-017 | crates/api-freeze-audit-and-1-0-release/tests/api-freeze-audit-and-1-0-release/security_surface.rs | ✅ Pass |
| AC-018 | TEST-018 | crates/api-freeze-audit-and-1-0-release/tests/api-freeze-audit-and-1-0-release/security_surface.rs | ✅ Pass |

Test names carry the AC ID:

| Test ID | Test function | Asserts |
|---------|---------------|---------|
| TEST-001 | `ac_001_inventory_counts_match_the_committed_baselines` | `api-surface.js --inventory --check` exits 0 when the nightly toolchain is present; the per-crate row states the item count read from `api/1.0.0/<crate>.txt` and the `non_exhaustive`/`experimental`/`remove` counts read from `api/classification.json`; every record names an in-scope crate, an item that existed in 0.1.0, a legal classification, a rationale, and appears on the page |
| TEST-002 | `ac_002_no_item_disappears_without_a_recorded_decision` | every `remove` record is absent from the 1.0.0 baseline, present in 0.1.0, and named in `upgrading.md`; any 0.1.0 line missing from 1.0.0 must be the recorded `#[non_exhaustive]` rewrite and be named in the migration page |
| TEST-003 | `ac_003_non_exhaustive_enums_carry_the_attribute_and_a_wildcard_note` | all twelve records carry `#[non_exhaustive]` on the actual `pub enum` in `crates/wirekit/src/<module>.rs`, are frozen with the attribute in the baseline, and are named in the migration page, which shows the wildcard arm |
| TEST-004 | `ac_004_stability_contract_names_frozen_and_unfrozen_surface_per_crate` | `STABILITY.md` names the baselines, says nothing outside them is frozen, carries the policy sections, and has a Features row for each of the six crates |
| TEST-005 | `ac_005_stability_states_the_1_87_msrv_floor_and_raise_rule` | the contract states the 1.87 floor, the `Raising the MSRV floor → minor, with a changelog entry` rule, and all six manifests report `rust_version = 1.87` |
| TEST-006 | `ac_006_stability_states_the_additive_feature_policy` | the contract names CON-204 and states that enabling one feature never enables another; the documented default set equals `cargo metadata`, every documented feature is declared, and every declared feature is named in the section |
| TEST-007 | `ac_007_check_rejects_an_undocumented_surface_change` | regenerates a scratch baseline, deletes one item, and asserts the check exits non-zero naming the crate, the item, and the `--update` fix (skips without the nightly toolchain) |
| TEST-008 | `ac_008_regenerated_baseline_passes_and_diffs_by_line` | a regenerated 1.0.0 baseline is byte-for-byte the committed one, one item per unindented line, passes its own check, and `--inventory --check` is clean (skips without the nightly toolchain) |
| TEST-009 | `ac_009_api_job_needs_no_credentials_and_fits_the_budget` | the `api` CI job declares `timeout-minutes: 10`, runs `node scripts/api-surface.js`, pins a dated nightly, and contains no `secrets.`, `CARGO_REGISTRY_TOKEN`, `cargo publish`, or `git push`; with the toolchain present, the single-crate check finishes inside five minutes |
| TEST-010 | `ac_010_six_crates_publish_as_1_0_0_with_shared_metadata` | all six packages are 1.0.0 with edition 2021, `rust-version` 1.87, and the licence; every in-scope path dependency carries `^1.0.0`; `cargo package --list` succeeds for each |
| TEST-011 | `ac_011_every_page_states_the_manifest_version` | `docs/src/crates.md` states each manifest version; each crate README's install snippets pin that version and no crate README still contains `0.1.0`; the root README states 1.0.0 |
| TEST-012 | `ac_012_migration_page_covers_every_breaking_change` | every 0.1.0→1.0.0 changed line has a `classification.json` record and a name in `upgrading.md`; every added line is the recorded `#[non_exhaustive]` rewrite; exactly twelve rewrites and no other change |
| TEST-013 | `ac_013_release_runbook_keeps_publishing_a_human_step` | `RELEASING.md` has the 1.0.0 section, the publish order, six `<crate>-v1.0.0` tags, states the repository holds no token and that push/tag/publish are run by a person; CI references none of `cargo publish`, `secrets.`, `CARGO_REGISTRY_TOKEN`, `git push`, or the registry API |
| TEST-014 | `ac_014_auth_surface_is_pkce_only_and_secrets_redact` | the CON-511 row names the auth types, `google_oauth`, PKCE, S256, redaction, and non-`Serialize`; `google_oauth.rs` uses `S256` and never `plain`; both secret types redact and neither implements `Serialize` in the frozen surface |
| TEST-015 | `ac_015_tenant_and_capability_audit_covers_the_scoped_surface` | the CON-512 row names the platform-core types; `TokenStore` is keyed by tenant and provider; `Capability` carries `key` and `mode`; no frozen platform-core item exposes `bypass`, `skip_tenant`, or `unchecked` |
| TEST-016 | `ac_016_rate_limit_surface_keeps_per_provider_overrides` | the CON-514 row names `TokenBucket`, the per-provider override, and `ReserveOutcome`; `rate_limit_for` and the key→prefix→default lookup exist; `ReserveOutcome` keeps its five decisions; no frozen rate-limit API exposes `disable`, `unlimited`, or `no_limit` |
| TEST-017 | `ac_017_parse_entry_points_return_typed_errors` | the CON-515 and CON-516 rows name the parse entries and the query stores; `dado_yaml::yaml::from_str` and `hookgate::Verifier` are frozen; the postgres backend binds parameters and builds no statement with `format!` |
| TEST-018 | `ac_018_credentials_come_from_configuration_and_https_is_enforced` | the CON-519 and CON-520 rows name the builder, the no-`std::env::var` rule, and the HTTPS rejection; no `crates/*/src` file reads the process environment; no `.env` is tracked; the client rejects a non-HTTPS URL |

## 3. Failures
| Test | Reason | Blocking |
|------|--------|----------|
| — | No failing tests in the final run. The first run failed TEST-005 and TEST-011 against real documentation drift; both defects were repaired before this report (section 4). | No |

## 4. Notes
- **Framework:** Rust's built-in harness (CON-401/402). The suite ran as `cargo test --workspace --all-features` through `sdrive test`: **342 passed, 0 failed, 2 skipped** (344 total), the 326 pre-existing tests plus these 18.
- **Placement:** a new `publish = false` package, `crates/api-freeze-audit-and-1-0-release`, with targets declared by path so sources live at `tests/api-freeze-audit-and-1-0-release/<subfeature>.rs` (CON-406). It mirrors the two existing acceptance-test packages and drives the shipped tooling rather than re-implementing it.
- **The tests drive the shipped tooling.** TEST-001, TEST-007, TEST-008 and TEST-009 shell out to `scripts/api-surface.js`; TEST-006 and TEST-010 read `cargo metadata`; TEST-010 runs `cargo package --list`. A second implementation of the freeze rules would agree with the script only until one of the two was edited.
- **The negative case is real, not assumed.** TEST-007 deletes one item from a regenerated baseline and requires the check to fail, so a checker that silently passed everything would fail the test. The mutation lives in a scratch directory under `target/`, never in the committed baselines.
- **Two defects were found by the first run and repaired before this report** (both documentation drift the implementation phase missed; no API, manifest, or test was changed to turn a test green):
  1. **TEST-011 / AC-011.** `crates/dado-yaml/README.md` pinned `0.1.0` in both install snippets, called 0.1.0 the baseline release, and said the crate was pre-1.0; `crates/wirekit/README.md` pinned `0.1.0`. Both now pin `1.0.0`, and dado-yaml's status states the semver promise and names its frozen baseline.
  2. **TEST-005 / AC-005.** `STABILITY.md` carried the MSRV raise rule but never the floor; the short published page said 1.87. `STABILITY.md` now states the 1.87 floor (CON-102) next to the semver table.
- **AC-015 caveat for review:** the CON-512 row lists `Registry` among the APIs that check a tenant or a capability, but `Registry::get` takes only a `ProviderId`; the tenant-scoped surface is `TokenStore` (`tenant: TenantId, provider: ProviderId`). TEST-015 asserts the invariants that hold (tenant-keyed store, `Capability { key, mode }`, no bypass argument in the frozen surface); the row's wording should be tightened during review.
- **Skips:** the stable CI matrix installs neither the pinned nightly nor `cargo-public-api`, so TEST-007, TEST-008, and the page-freshness half of TEST-001 print a skipped line and pass. TEST-009 asserts that the `api` CI job runs them, so the enforcement is still checked on every pull request. The rest of TEST-001 (counts, records, page contents) runs on stable.
- **Generated pages were regenerated** because the new package is a workspace member: `docs/src/crates.md` and `docs/src/errors.md` are built from `crates/*/Cargo.toml` and `crates/*/src`. The docs-site acceptance suite was re-run and stayed green.
- **Nothing was descoped:** all eighteen criteria are in scope and tested; there are no withdrawn criteria.
