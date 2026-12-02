---
title: Migration guide 0.x to 1.0
status: backlog
version: v1
created: 2026-11-30
updated: 2026-11-30
---

# Migration guide 0.x to 1.0

## Overview

- **Problem Statement**: The workspace is at `1.0.0` and the freeze is mechanical, but the upgrade path is not written down as a path. `docs/src/upgrading.md` explains what changed between the `0.1.0` tree and this one, yet it is a page about the release rather than a guide for a person holding a `0.1.0` consumer: it does not go crate by crate, its twelve `#[non_exhaustive]` enums are listed without the module a reader needs to import, it has no copy-pasteable dependency stanzas, and there is no ordered checklist with the commands that prove the migration worked. Nothing is published to crates.io, so a reader's first question — whether the guide describes a released version or a repository state — is not answered at all. BP-032 exists because the backlog says a `0.x` user must be able to upgrade without guessing.
- **Proposed Solution**: Write one canonical migration guide, `MIGRATING.md` at the repository root, covering `0.1.0` to `1.0.0`. It opens with the state of the world (nothing published; both dependency stanzas), gives every published crate its own section (its `1.0.0` version, the version requirement for each internal path dependency, what changed and what did not), lists each of the twelve `#[non_exhaustive]` enums with crate, module path, enum name and a compiling before/after snippet, states the feature and MSRV policy with a copy-pasteable feature stanza, records what did not change with the evidence that proves it, and ends with an ordered checklist of exact commands and their expected results. `docs/src/upgrading.md` stops owning the break list and points at the guide; a `docs/src/migrating.md` page includes the root document so the mdBook renders the same bytes; the root README and the six crate READMEs link it. The feature is documentation only: no crate code, version, or frozen surface changes.
- **Target Audience**: External Rust developers who have a `0.1.0` consumer and want `1.0.0` without guessing; maintainers answering upgrade questions who need one canonical document and a checklist they can paste into an issue.
- **Assumptions**:
  - The six published crates are the migration surface: `dado-yaml`, `wirekit`, `platform-core`, `quota-ledger`, `hookgate`, `syncforge`. `design-partner-program-docs` and `public-docs-site-and-provider-matrix` are `publish = false` acceptance-test shells and are excluded.
  - The only breaking change between the `0.1.0` tree and `1.0.0` is the twelve `#[non_exhaustive]` provider enums recorded by BP-031; no item was removed, no feature renamed, and the MSRV is still 1.87. The guide states this, and the specification assumes it holds unless the review finds otherwise.
  - Nothing is published to crates.io. The guide documents the repository/git dependency form as the one that works today and the registry form as the one that becomes valid after the human publish step in `RELEASING.md`.
  - The frozen inventory (`api/classification.json`, `api/1.0.0/*.txt`) and `STABILITY.md` are the sources of truth the guide cites; the guide MUST NOT introduce a fact those artifacts cannot back.
  - No external research was performed: the guide documents this repository, and the semver framing it reuses is already cited in the constitution and `STABILITY.md`. No external research available beyond those.

## User Stories

### US-001: Upgrade a 0.1.0 consumer in one pass
As an external Rust developer, I want a single guide that takes me from `0.1.0` to `1.0.0`, so that I do not have to reconstruct the move from changelogs.

**Acceptance Criteria:**
- AC-001: Given a consumer on the `0.1.0` tree, when the repository is checked out at `1.0.0`, then `MIGRATING.md` exists at the repository root, states the workspace version and the fact that nothing is published yet, and can be followed from dependency stanza to verification checklist without opening another document.
- AC-002: Given the guide, when a reader reaches a published crate, then that crate has its own section naming its `1.0.0` version, the version requirement for each internal path dependency it pulls in, and a changed/unchanged summary for that crate.
- AC-003: Given the twelve `#[non_exhaustive]` provider enums, when the reader reaches them, then each is listed with its crate, module path, enum name, and a before/after snippet whose wildcard arm compiles against `1.0.0`.

### US-002: Find the same guide from the docs and the READMEs
As a developer reading the published docs or a crate page, I want the migration guide reachable from where I already am, so that I do not have to know it lives at the repository root.

**Acceptance Criteria:**
- AC-004: Given a consumer who enables provider features, when the guide states the feature policy, then it states that the default feature set is empty, that features are additive-only (CON-204), and gives a copy-pasteable dependency stanza with the feature list a reader can edit.
- AC-005: Given `docs/src/`, when the docs are built, then a `migrating` page renders the canonical guide, `docs/src/upgrading.md` points at it instead of owning a second copy of the break list, and `node scripts/docs-check.js` passes with the page present in `SUMMARY.md`.
- AC-006: Given the root `README.md` and each published crate's `README.md`, when a reader looks for upgrade instructions, then the root README links the guide, and every crate README links the guide or its `CHANGELOG.md`.

### US-003: Trust every claim in the guide
As a maintainer reviewing an upgrade question, I want every claim in the guide to be backed by a committed artifact, so that a support answer and the guide cannot disagree.

**Acceptance Criteria:**
- AC-007: Given any claim in the guide, when it is checked against `api/classification.json`, `api/1.0.0/*.txt`, `STABILITY.md` and the crate `CHANGELOG.md` files, then the claim is either identical to those artifacts or explicitly cites them, and the no-removals / no-renames / stable-error-code statements match the frozen inventory.
- AC-008: Given a reader at the end of the guide, when they work through the checklist, then it lists exact commands (workspace build and test, a per-crate feature build, the MSRV check) in order, with the expected result of each and the 1.87 toolchain step.
- AC-009: Given every example in the guide, when it is inspected for credentials, then no real key, token, or password appears and every secret-shaped value is a placeholder (CON-505).

## Requirements

### Functional Requirements
- FR-001: A `MIGRATING.md` at the repository root MUST be the canonical `0.1.0` to `1.0.0` migration guide and MUST be self-contained from dependency stanza to verification checklist.
- FR-002: The guide MUST give each of the six published crates its own section, naming the crate's `1.0.0` version, the version requirement for every internal path dependency, and what changed versus what did not.
- FR-003: The guide MUST list every `#[non_exhaustive]` type recorded by BP-031 with its module path and a before/after snippet whose wildcard arm compiles against `1.0.0`.
- FR-004: The guide MUST state that Cargo features are additive-only and the default set is empty, and MUST provide a copy-pasteable dependency stanza per dependency form in use.
- FR-005: `docs/src/upgrading.md` MUST stop duplicating the break list and point at the canonical guide, and a `docs/src/migrating.md` page MUST render the guide and appear in `SUMMARY.md`.
- FR-006: The root `README.md` MUST link the guide, and each published crate's `README.md` MUST link the guide or its `CHANGELOG.md`.
- FR-007: Every factual claim in the guide MUST be backed by `api/classification.json`, an `api/1.0.0/<crate>.txt` baseline, `STABILITY.md`, or a `CHANGELOG.md`, and MUST NOT contradict them.
- FR-008: The guide MUST end with an ordered verification checklist of exact commands and their expected results, including the toolchain step.
- FR-009: Every example in the guide MUST use placeholders for secret-shaped values and MUST NOT contain a credential (CON-505).
- FR-010: The guide MUST state the things that did not change (no public item removed, no feature renamed, stable error codes unchanged) and MUST cite the artifact that proves each statement.

### Non-Functional Requirements
- NFR-001: Every Rust snippet in the guide MUST be valid against the `1.0.0` surface as recorded in the baselines; no snippet may call an item the baselines do not contain.
- NFR-002: Every page MUST render correctly in both mdBook and GitHub Markdown, using relative links and no HTML-only construct.
- NFR-003: The guide MUST remain the single source for the break list: `docs/src/upgrading.md` and the docs page MUST reference it rather than restate it, while `CHANGELOG.md` stays the per-release record.
- NFR-004: The feature MUST be documentation-only: no crate source, version, or frozen surface changes, and `node scripts/api-surface.js` MUST stay green.
- NFR-005 (CON-505, CON-519): The feature MUST NOT add or expose credentials; examples use placeholders and callers remain responsible for supplying configuration.
- NFR-006: The existing docs checks MUST pass: `node scripts/docs-check.js` resolves every link and finds every page in `SUMMARY.md`, and the mdBook build succeeds.

## UI/UX & Data Requirements

- **UI/UX**: None. The repository ships no application UI (CON-301); the guide is repository documentation rendered by the existing mdBook pipeline.
- **Data**: One new document (`MIGRATING.md`), one new docs page (`docs/src/migrating.md`), edits to `docs/src/upgrading.md`, `docs/src/SUMMARY.md`, `README.md` and the six crate READMEs. No data model, no persisted state.
- **Traceability data**: `traceability.json` links every FR and NFR to acceptance criteria, and at Gate 2 to plan sections, task IDs and (from the Test agent) test IDs.

## Security Baseline (CON-51x)

| ID | Control | Decision | Rationale |
|----|---------|----------|-----------|
| CON-511 | Authentication | NOT APPLICABLE | The feature documents the existing auth surface; it adds no authentication code and changes no auth entry point. Examples must not embed a secret (FR-009). |
| CON-512 | Authorization | NOT APPLICABLE | No tenant or capability API is added or changed; the guide documents the frozen surface only. |
| CON-513 | Security Headers (Helmet) | NOT APPLICABLE | No HTTP server or response pipeline is involved. |
| CON-514 | Rate Limiting | NOT APPLICABLE | No rate-limiting code is added or changed. |
| CON-515 | Input Validation | NOT APPLICABLE | No parser or input path is added; snippets copy existing signatures. |
| CON-516 | NoSQL / Injection Protection | NOT APPLICABLE | No query or backend code is touched. |
| CON-517 | XSS Protection | NOT APPLICABLE | No HTML or user-facing markup is rendered at runtime. |
| CON-518 | CSRF Protection | NOT APPLICABLE | No browser session or cookie-based state exists in this repository. |
| CON-519 | Environment Security | NOT APPLICABLE - CON-505 applies to examples | No credential handling changes; the guide's examples use placeholders only (FR-009, NFR-005). |
| CON-520 | HTTPS / HSTS | NOT APPLICABLE | No HTTP client or transport is added; the guide only documents the frozen behaviour. |

## Edge Cases & Error States

- EC-001: A reader's `match` has no wildcard arm, so `cargo build` fails with E0004. The guide shows the compiler error, the wildcard arm, and the reason the enum is `#[non_exhaustive]`.
- EC-002: A reader depends on one of the two `publish = false` shells. The guide names both and states they are acceptance-test crates that are neither published nor part of the migration.
- EC-003: A reader expects a crates.io version. The guide states that nothing is published, gives the repository/`git` dependency form that works today, and gives the registry form that becomes valid after the `RELEASING.md` publish step.
- EC-004: An existing crate README already has an upgrading paragraph. The guide is linked from it rather than duplicated; the README keeps only the link and its changelog reference.
- EC-005: `docs-check` rejects a link from `docs/src/` to a file outside `docs/src/`. The docs page uses the include mechanism or a repository URL, and the check stays green (NFR-006).
- EC-006: A future `1.x` minor adds an item. The guide is scoped to `0.1.0` to `1.0.0` and says so in its first paragraph, so a reader does not read later additions into it.

## Out of Scope

- Any automated migration tool, codemod, or consumer-side scanner.
- A new crate, script, or CI job for the guide.
- Per-patch `0.x` history beyond the `0.1.0` tree, and migration paths from a released `0.x` registry version (none exists).
- Editing `STABILITY.md`, `api/classification.json`, or the baselines; the guide cites them and does not extend them.
- Translating the guide, publishing it as a standalone site, or annotating the crates.io pages.
- Publishing to crates.io, tagging, or announcing `1.0.0` (human steps in `RELEASING.md`).

## Dependencies & Risks

- **Dependencies**: the mdBook pipeline and `scripts/docs-check.js` (`internal`, no change); `docs/src/upgrading.md`, `docs/src/SUMMARY.md`, `README.md` and six crate READMEs (`internal`, modify); `api/classification.json`, `api/1.0.0/*.txt`, `STABILITY.md` and the crate `CHANGELOG.md` files (`internal`, reuse). No external dependency is added.
- **RISK-001**: The guide drifts from the baselines and becomes a second, wrong source of truth. Mitigation: every claim cites an artifact (FR-007) and the review reads `api/classification.json` beside the guide.
- **RISK-002**: A future minor release makes a snippet stale. Mitigation: the guide is scoped to `0.1.0` to `1.0.0`, snippets stay minimal, and the changelog remains the record for later versions.
- **RISK-003**: The break list ends up in two places and they disagree. Mitigation: `docs/src/upgrading.md` stops owning the list and points at the guide (FR-005, NFR-003).
- **RISK-004**: The guide over-promises because nothing is published and the registry stanza is aspirational. Mitigation: EC-003 states the publish state explicitly and ties the registry stanza to `RELEASING.md`.
- **RISK-005**: Documentation-only work is under-tested and a snippet does not compile. Mitigation: NFR-001 and AC-003 require snippets to match the baselines, and the review spot-checks the twelve enum snippets.

## Open Questions

- None blocking. Whether the docs page uses `{{#include}}` or a full page copy is a plan decision; either way the guide stays the single source (NFR-003).
