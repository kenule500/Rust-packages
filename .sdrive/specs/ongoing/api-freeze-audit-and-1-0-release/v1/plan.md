---
title: API freeze audit and 1.0 release
status: backlog
version: v1
created: 2026-11-28
updated: 2026-11-28
---

# Technical Plan - API freeze audit and 1.0 release

## Approach

Freeze the surface by making it observable before changing it. The branch starts at the 0.1.0 code, so the first action captures the current public surface of all six crates as a committed baseline. Every later decision (keep, remove, non_exhaustive, experimental) is recorded against an item in that baseline, which means the audit cannot silently skip an item and the 1.0 baseline cannot drift from the review.

The enforcement mechanism is `cargo public-api` (crates.io `cargo-public-api`, rustdoc JSON under the hood). It is chosen because it produces one line per public item, diffs between revisions, and can snapshot to a file that a CI step compares byte for byte. Verified against the tool's README (https://github.com/cargo-public-api/cargo-public-api): the CLI installs on stable but needs a nightly toolchain of `nightly-2025-11-22` or later to build rustdoc JSON, which is why the nightly toolchain is pinned explicitly.

Nothing is published to crates.io (`docs/src/upgrading.md`), so the 0.1.0 comparison baseline is the surface captured from this branch's starting commit, not `cargo public-api diff 0.1.0`. See the decision note at the end of this plan.

## Architecture

### Data flow

1. `scripts/api-surface.js` runs `cargo public-api` once per in-scope crate against a pinned nightly toolchain.
2. Each run is normalised: banner and version-bearing lines are dropped, items are sorted, and line endings are forced to LF.
3. Default mode compares the normalised output with the committed `api/1.0.0/<crate>.txt` and exits non-zero listing the crate and every differing item.
4. `--update` rewrites the baseline files; `--inventory` regenerates `docs/src/api-freeze-inventory.md` from the baselines plus `api/classification.json`.
5. CI installs the pinned nightly and the pinned `cargo-public-api`, then runs the script in check mode plus the existing docs drift check.

### Why a script and not a `#[test]`

The recommended upstream pattern is a cargo test with a snapshot assertion. This repository keeps acceptance tests owned by the Test agent (`/sdrive:test`), so the enforcement lives in a check script next to `scripts/docs-check.js`, which already follows the generate-then-compare pattern. The Test agent can still call the script from a test for AC-007 and AC-008.

### Determinism

The baseline must be byte-stable across machines (NFR-004). Three things make it so: the tool and nightly are pinned; the normaliser sorts and strips version-bearing text; and `.gitattributes` gains `api/** text eol=lf` so a Windows checkout cannot rewrite the files. A nightly bump is a deliberate, separate change that regenerates every baseline in one commit.

## Components

| Component | Action | Purpose |
|---|---|---|
| `scripts/api-surface.js` | create | Generate, check and diff the per-crate public surface; regenerate the inventory page |
| `api/classification.json` | create | One record per public item: classification plus rationale, reviewed at this gate |
| `api/0.1.0/<crate>.txt` (6) | create | The 0.1.0 surface captured before any source edit; input for the breaking-change list |
| `api/1.0.0/<crate>.txt` (6) | create | The 1.0.0 baseline the check enforces |
| `STABILITY.md` | create | The written freeze contract: semver scope, error codes, features, MSRV, experimental modules |
| `docs/src/stability.md` | create | Book page summarising the contract and linking the root file, mirroring how `upgrading.md` links `RELEASING.md` |
| `docs/src/api-freeze-inventory.md` | create | Generated classification tables and counts, plus the recorded security-relevant surface |
| `.github/workflows/ci.yml` | modify | New `api` job: pinned nightly, pinned tool, check mode, no credentials |
| `crates/*/Cargo.toml` (6) | modify | Version 1.0.0 |
| `crates/quota-ledger/Cargo.toml`, `crates/hookgate/Cargo.toml` | modify | `platform-core` requirement 0.1.0 -> 1.0.0 |
| `crates/*/src/**/*.rs` | modify | The removals and `#[non_exhaustive]` applications the classification decides |
| `crates/{platform-core,quota-ledger,hookgate,syncforge}/CHANGELOG.md` | create | First release changelog, per the runbook rule that a changelog is created at first release |
| `crates/{dado-yaml,wirekit}/CHANGELOG.md` | modify | 1.0.0 entry |
| `docs/src/upgrading.md` | modify | 0.1.0 -> 1.0.0 breaking list (the BP-032 input) and a 1.0 promise aligned with the confirmed decision |
| `docs/src/SUMMARY.md` | modify | Link the stability and inventory pages |
| `docs/src/crates.md`, `docs/src/provider-matrix.md` | modify | Regenerated from the bumped manifests |
| `README.md` | modify | Status and version table |
| `RELEASING.md` | modify | 1.0 pre-flight and the human publish, tag and announce steps |
| `.gitattributes` | modify | `api/** text eol=lf` |

## Data Model

### `api/classification.json`

| Field | Type | Notes |
|---|---|---|
| `crate` | string | Crate name |
| `item` | string | Full item path as printed by the tool, e.g. `wirekit::error::WirekitError` |
| `classification` | string | `keep`, `remove`, `non_exhaustive` or `experimental` |
| `rationale` | string | Why, in one sentence; required for `remove` and `experimental` |

Every item in a 0.1.0 baseline must appear exactly once. The script fails when a baseline item has no record or a record names an item the baseline does not contain, so the inventory cannot silently omit a public item.

### Baseline files

One public item per line, sorted, LF, no version text. The file name is the crate name.

### Inventory page

Generated sections per crate (counts per classification, then the item table) followed by a hand-recorded security section, one subsection per CON-51x control.

## API Contracts

None. No crate in this workspace owns an HTTP endpoint and this feature adds no route.

## Security Considerations

The seven REQUIRED controls are audited, not re-implemented. No dependency is added for a control: each one already exists in code, and the plan's dependency rows record `no_change` with the mechanism it rests on.

| Control | NFR | What the audit records |
|---|---|---|
| CON-511 | NFR-005 | Every auth entry point, its flow, the PKCE constraint, and `Debug`/`Display` redaction on secret fields |
| CON-512 | NFR-006 | Every tenant/capability check, with the argument that could bypass it named |
| CON-514 | NFR-007 | The token-bucket and shared-quota decision surfaces, including per-provider overrides |
| CON-515 | NFR-008 | Every public parse entry point and the error type it returns |
| CON-516 | NFR-009 | Query-shaped backend APIs and the parameterization that keeps them safe |
| CON-519 | NFR-010 | Where credentials enter; the absence of process-environment reads in public APIs |
| CON-520 | NFR-011 | Base-URL validation in every client constructor |

## Performance Considerations

- NFR-003: the check is one process per crate over an already-warm target directory. Six crates sit well inside the five-minute budget; the job is separate from `test`, so a slow run cannot block the matrix.
- NFR-004: normalisation and pinning keep the comparison a byte comparison, so the check does not need a semantic diff engine.

## Dependencies

| Dependency | Type | Action | Notes |
|---|---|---|---|
| `cargo-public-api` | external | add | Pinned version in the workflow; installs on stable, builds rustdoc JSON via nightly. No skill covers it; it is a single CLI documented in `STABILITY.md` and the failure message. |
| nightly toolchain `nightly-2025-11-22` | external | add | Minimum accepted by the tool; pinned in the `api` job only |
| `rust` 1.87 stable | external | no_change | MSRV floor stays (CON-102) |
| `node` 20 | external | no_change | Already used by the docs jobs |
| `scripts/docs-check.js` and generators | internal | no_change | The new script follows the same generate-and-compare shape |
| `wirekit`, `platform-core`, `quota-ledger`, `hookgate`, `syncforge`, `dado-yaml` | internal | update | Version 1.0.0; quota-ledger and hookgate path requirements updated |
| `wirekit` auth surface (CON-511) | internal | no_change | PKCE helper and redacted secret type already exist; audited, not rebuilt |
| `platform-core` capability checks (CON-512) | internal | no_change | Checked server-side today; audited for bypass arguments |
| `wirekit` token bucket and `quota-ledger` shared quota (CON-514) | internal | no_change | Per-provider overrides exist; audited |
| positioned parse errors (CON-515) | internal | no_change | `dado-yaml` and the provider parsers already return typed errors |
| parameterized backends (CON-516) | internal | no_change | Optional backend APIs already take typed parameters |
| caller-supplied configuration (CON-519) | internal | no_change | No public API reads the environment |
| HTTPS enforcement (CON-520) | internal | no_change | Client constructors reject non-HTTPS base URLs |

## Risks

- **RISK-001** A removal breaks an external 0.1.0 user silently. Mitigation: every removal lands in the `docs/src/upgrading.md` breaking list and in the classification rationale.
- **RISK-002** The surface check becomes a tax maintainers disable. Mitigation: the failure message prints the regeneration command, and only public-surface changes touch a baseline.
- **RISK-003** The freeze locks in an unintended item for all of 1.x. Mitigation: uncertain items are classified `experimental`, not `keep`, and the classification file is reviewed at this gate.
- **RISK-004** Six crates bump together and one fails to package. Mitigation: `cargo package --workspace` is part of the bump task's completion condition.
- **RISK-005** BP-030 adoption evidence never arrives. Mitigation: recorded as context, not a gate; `docs/src/upgrading.md` is corrected so it no longer promises otherwise.
- **RISK-006** A nightly bump changes rustdoc JSON output and every baseline diffs at once. Mitigation: the nightly is pinned in one workflow variable, and bumping it is a deliberate change that regenerates all six baselines in a single commit.

## Decisions and deviations

- **AC-012 premise.** AC-012 compares against the "published 0.1.0 surface", but no crate is published (`docs/src/upgrading.md`: "Nothing is published to crates.io yet"). The comparison is therefore made against `api/0.1.0/<crate>.txt`, captured from this branch's starting commit before any edit. The AC ID and intent are unchanged; only the source of the baseline differs, and the task that produces it is T1.2.
- **No dependency for CON-51x.** The controls are already implemented; adding a library would be a fabricated dependency. Each control has an `internal` dependency row with action `no_change` and one audit task.
- **No new top-level release file.** `RELEASING.md` already exists and is linked from `docs/src/upgrading.md`, so the 1.0 checklist extends it rather than creating a parallel document.