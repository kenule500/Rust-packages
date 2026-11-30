---
title: Migration guide 0.x to 1.0
status: backlog
version: v1
created: 2026-11-30
updated: 2026-11-30
---

# Technical Plan - Migration guide 0.x to 1.0

## Approach

Treat the guide as derived content, not as a second specification. Every sentence that states a fact about the `1.0.0` surface is written against an artifact that already exists and is committed: `api/classification.json` (the twelve `non_exhaustive` decisions and the zero removals), `api/1.0.0/<crate>.txt` (the items a snippet may name), `STABILITY.md` (semver, MSRV, features, experimental items) and each crate's `CHANGELOG.md` (the release record). The guide is therefore reviewable by diffing it against those files rather than by trusting prose.

One document is canonical: `MIGRATING.md` at the repository root. The docs site must not grow a second copy, so `docs/src/migrating.md` is an mdBook include of the root file (`{{#include ../../MIGRATING.md}}`), and `docs/src/upgrading.md` stops carrying the twelve-enum table and links the guide instead. The include keeps one source of bytes for both renderings, which is what makes AC-005 and NFR-003 hold at the same time.

The per-crate sections are ordered by dependency depth (`dado-yaml`, then `wirekit`, then `platform-core`, then `quota-ledger`, `hookgate`, `syncforge`) so a reader upgrading the workspace meets a crate before the crate that depends on it. The twelve enum entries are grouped by provider module and each carries the module path, because the `0.1.0` page named the enum without saying where to import it - the exact friction this feature exists to remove.

## Architecture

### Document flow

1. `MIGRATING.md` is authored at the root: state of the world (nothing published), dependency stanzas, per-crate sections, the break list, feature and MSRV sections, what did not change, and the checklist.
2. `docs/src/migrating.md` includes the root document; `docs/src/SUMMARY.md` lists the page next to Upgrading.
3. `docs/src/upgrading.md` keeps its "what 1.0 promises" framing and its record table, drops the duplicated twelve-enum table, and links the guide for the migration itself.
4. `README.md` and the six published crate READMEs link the guide (crate READMEs may link their `CHANGELOG.md` instead, which is the per-release record).
5. `node scripts/docs-check.js` verifies the page renders, links resolve, and the page is in `SUMMARY.md`; `sdrive verify` confirms the planned components exist.

### Why an include and not a copy

mdBook expands `{{#include}}` at build time, so both renderings are the same bytes and a fix lands once. A copy would pass today's link check and drift on the first edit. The root file therefore must stay valid standalone Markdown (no mdBook-only constructs), which NFR-002 already requires.

### Snippet policy

Snippets are minimal and name only items present in `api/1.0.0/<crate>.txt`. The twelve wildcard-arm examples are four-line `match` fragments, not compilable programs, so the review checks them against the baseline rather than pretending they are a test suite (AC-003, NFR-001).

## Components

| Component | Action | Purpose |
|---|---|---|
| `MIGRATING.md` | create | Canonical guide: publish state, stanzas, per-crate sections, twelve breaks, features, MSRV, checklist |
| `docs/src/migrating.md` | create | mdBook page that includes the root guide |
| `docs/src/upgrading.md` | modify | Point at the guide; drop the duplicated break table |
| `docs/src/SUMMARY.md` | modify | List the Migrating page |
| `README.md` | modify | Link the migration guide |
| `crates/dado-yaml/README.md` | modify | Link the guide |
| `crates/wirekit/README.md` | modify | Link the guide and its changelog |
| `crates/platform-core/README.md` | modify | Link the guide |
| `crates/quota-ledger/README.md` | modify | Link the guide |
| `crates/hookgate/README.md` | modify | Link the guide |
| `crates/syncforge/README.md` | modify | Link the guide |
| `STABILITY.md` | reuse | Evidence for the semver, MSRV and feature statements |
| `api/classification.json` | reuse | Evidence for the twelve decisions and the zero removals |
| `api/1.0.0/dado-yaml.txt` and five sibling baselines | reuse | The only items a snippet may name |
| `crates/*/CHANGELOG.md` | reuse | The per-release record each crate section links |

## Data Model

No runtime data. The guide is a document with a fixed section order; the plan records it as an entity so `sdrive verify` can confirm the sections exist.

| Entity | Action | Fields |
|---|---|---|
| `MIGRATING.md` | create | `scope` (string), `dependencyForms` (array), `crateSections` (array), `breakList` (array), `checklist` (array) |
| `docs/src/migrating.md` | create | `include` (string) |
| `docs/src/upgrading.md` | update | `breakList` (array, removed) |
| `docs/src/SUMMARY.md` | update | `migratingEntry` (string) |
| `README.md` | update | `migrationLink` (string) |

## API Contracts

None. This feature adds no function, type, endpoint or CLI; it documents the already-frozen surface and must not change it (NFR-004).

## Security Considerations

- **NFR-005 (CON-505, CON-519):** every example uses placeholders (`\"$TOKEN\"`, `<your-key>`); no real credential, token or password is added. The review inspects each example rather than trusting the author.

## Performance Considerations

- **NFR-006:** the guide renders in the existing mdBook build; no page runs code. `docs-check` and the build must stay green, and the guide stays within the docs pipeline's current budget.

## Decisions and deviations

- **Include over copy.** `docs/src/migrating.md` is a one-line include of the root guide. Recorded because a full page copy is the obvious alternative and it is the one that drifts.
- **No automated checker.** A consumer-side scanner that flags `match` arms was considered and rejected: it would add a script, a CI job and a parser to a documentation feature, and the compiler already emits E0004 with a precise span. The guide shows that error instead.
- **Scope is `0.1.0 -> 1.0.0`.** Nothing is published to crates.io, so there is no released `0.x` line to document patch by patch. The guide says so in its first paragraph and gives the registry stanza as the one that becomes valid after the human publish step.
- **The crate READMEs may link the changelog instead of the guide** when the changelog is the better local pointer; FR-006 allows either and the guide is linked from the root README regardless.
