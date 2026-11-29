---
title: Execution tasks - API freeze audit and 1.0 release
status: backlog
version: v1
created: 2026-11-28
updated: 2026-11-28
---

# Execution Tasks - API freeze audit and 1.0 release

Work happens in this order. Each task names the files it touches and the condition that makes it done; run `cargo build --workspace --all-features` after any source edit (CON-207).

## Phase P1 - Baseline and tooling

Capture what exists before changing it, and build the tool that keeps the record honest.

- [x] **T1.1** Implement `scripts/api-surface.js`
  - Modes: default check, `--update`, `--inventory`.
  - Runs `cargo public-api` per crate in `crates/<name>` with the pinned nightly; normalises output by dropping the banner and any version-bearing line, sorting, and forcing LF.
  - Check mode lists the crate and every differing item and exits non-zero; `--update` writes `api/<crate>.txt`; `--inventory` regenerates `docs/src/api-freeze-inventory.md` from the baselines plus `api/classification.json`.
  - Fails when a baseline item has no classification record or a record names an absent item.
  - Done when a deliberate edit to a public signature makes check mode fail with the item named, and reverting it passes.
- [x] **T1.2** Capture the 0.1.0 surface baselines
  - From the branch's starting commit, before any source edit, run the script in `--update` mode against a temporary output directory to write `api/0.1.0/<crate>.txt` for the six in-scope crates.
  - Done when six files exist, each non-empty, and `git diff` shows no source change alongside them.
- [x] **T1.3** Classify every public item
  - Create `api/classification.json` with one record per item in the 0.1.0 baselines: `keep`, `remove`, `non_exhaustive`, or `experimental`, each with a rationale.
  - Items whose stability is uncertain are `experimental`, not `keep`.
  - Generate `docs/src/api-freeze-inventory.md` and confirm the per-crate counts sum to the baseline line counts.
  - Done when the script reports no unclassified and no orphaned item.

## Phase P2 - Apply the audit decisions

- [x] **T2.1** Remove the items classified `remove`
  - Delete or re-privatise each item; update every in-workspace consumer in the same change.
  - Done when `cargo build --workspace --all-features` and `cargo doc --workspace --all-features --no-deps` succeed.
- [x] **T2.2** Apply `#[non_exhaustive]` where classified
  - Add the attribute to each type the classification names; several error enums already carry it, and those need no change but must stay listed.
  - Record in the inventory, per type, what downstream code stops compiling.
  - Done when `cargo build --workspace --all-features` succeeds and the inventory carries one line per type.
- [x] **T2.3** Record the 0.1.0 to 1.0.0 breaking changes
  - Diff `api/0.1.0/<crate>.txt` against the current surface and record every break in `docs/src/upgrading.md` under a new 0.1.0 to 1.0.0 section: crate, item, and the action a 0.x user takes.
  - Removals from T2.1 appear here too; this list is the input BP-032 consumes.
  - Done when every removed or changed item in the diff has a row.

## Phase P3 - Security-relevant surface record

One task per REQUIRED control. Each appends a subsection to `docs/src/api-freeze-inventory.md`, naming the item, the evidence checked, and the conclusion.

- [x] **T3.1** Record the authentication surface (CON-511)
  - List every public auth entry point in `wirekit` and `platform-core` with its flow; confirm Authorization Code + PKCE is the only browser flow; confirm secret fields redact in `Debug` and `Display` and are not `Serialize`.
- [x] **T3.2** Record the authorization surface (CON-512)
  - List every tenant and capability check; for each, name the argument a caller could supply to bypass it and record why it cannot be satisfied that way.
- [x] **T3.3** Record the rate-limiting surface (CON-514)
  - List the token bucket, the shared quota decision, and every per-provider override; confirm no public API disables limiting without an explicit documented call.
- [x] **T3.4** Record the public parsing surface (CON-515)
  - List every public parse entry point with the error type it returns; confirm none panics on malformed input.
- [x] **T3.5** Record the query-shaped backend surface (CON-516)
  - List the optional backend APIs that reach a store; record the parameterization; fail the audit if any public API accepts a string the crate concatenates.
- [x] **T3.6** Record the credential-entry surface (CON-519)
  - Record where credentials enter; confirm no public API reads the process environment and no `.env` file is tracked.
- [x] **T3.7** Record the transport surface (CON-520)
  - Record base-URL validation in every client constructor; confirm a non-HTTPS URL is rejected; note where HSTS is the deployment edge's responsibility.

## Phase P4 - Stability contract and enforcement

- [x] **T4.1** Write `STABILITY.md`
  - Per crate: what is frozen, what is experimental and therefore not frozen, the stable error-code rule, the feature policy (additive only, default set documented), and the MSRV rule (1.87 floor, raised only in a minor release with a changelog entry).
  - Done when every in-scope crate has a section and every `experimental` classification appears in it.
- [x] **T4.2** Publish the stability page and align the upgrade page
  - Add `docs/src/stability.md` summarising the contract and linking the root file; link it and the inventory from `docs/src/SUMMARY.md`.
  - Replace the "what 1.0 will promise" section of `docs/src/upgrading.md`, which still promises an adoption-evidence gate that this feature does not use.
  - Done when `node scripts/docs-check.js` passes.
- [x] **T4.3** Commit the 1.0.0 baselines
  - After the audit changes land, run `--update` to write `api/<crate>.txt`, and add `api/** text eol=lf` to `.gitattributes`.
  - Done when check mode passes on a clean tree twice in a row with identical output.
- [x] **T4.4** Add the CI job
  - New `api` job in `.github/workflows/ci.yml`: check out, install the pinned nightly, install the pinned `cargo-public-api`, run `node scripts/api-surface.js`.
  - No secrets, no network credential, and a job that fits the five-minute budget.
  - Done when the job fails on a deliberately changed baseline and passes when the baseline is regenerated.

## Phase P5 - 1.0 versions and status

- [x] **T5.1** Bump the six crates to 1.0.0
  - Set `version = "1.0.0"` in the six manifests and raise the `platform-core` requirement to `1.0.0` in `quota-ledger` and `hookgate`.
  - Done when `cargo package --workspace` succeeds and `cargo metadata` reports 1.0.0 for all six.
- [x] **T5.2** Regenerate status surfaces
  - Regenerate `docs/src/crates.md` and `docs/src/provider-matrix.md`, update the `README.md` status table, and write the 1.0.0 changelog entries (create the four changelogs that do not exist yet).
  - Done when no page states a version its manifest contradicts.

## Phase P6 - Release readiness and verification

- [x] **T6.1** Extend `RELEASING.md` with the 1.0 checklist
  - Pre-flight (all six package, baselines clean, `cargo audit` clean), then the human publish order, the tag, and the announcement. State plainly that these steps need credentials the repository does not hold and are not automated.
- [x] **T6.2** Run the CI-equivalent checks
  - `cargo fmt --all --check`; `cargo clippy --workspace --all-features -- -D warnings`; `node scripts/api-surface.js`; `node scripts/docs-check.js`; `sdrive verify api-freeze-audit-and-1-0-release`; `node .sdrive/scripts/validate-governance.js`.
  - Done when each command exits 0 or its failure is recorded in the handoff.
