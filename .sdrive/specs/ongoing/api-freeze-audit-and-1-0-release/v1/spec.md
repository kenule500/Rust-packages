---
title: API freeze audit and 1.0 release
status: backlog
version: v1
created: 2026-11-28
updated: 2026-11-28
---

# API freeze audit and 1.0 release

## Overview

- **Problem Statement**: All six publishable crates sit at `0.1.0` with no written stability contract. Public surface has grown by accretion across two provider waves: some items are public because a sibling module needed them internally, public error enums are open, and nobody has ever enumerated what an external consumer can actually reach. The consequence is a 1.0 that guarantees whatever happens to compile today, and a stability promise no reviewer can audit. BP-031 is an audit, not a version bump: the roadmap requires this pass to remove accidental surface, not just tag a release.
- **Proposed Solution**: Produce four artifacts and one mechanical gate. (1) A committed public-surface inventory that classifies every public item in every in-scope crate as `keep`, `remove`, `non_exhaustive`, or `experimental`. (2) The removals applied before the freeze, each recorded for the 0.x-to-1.0 migration guide (BP-032). (3) A written stability contract covering semver scope, error codes, Cargo features, MSRV, and which provider modules are frozen. (4) A machine-generated per-crate public API baseline plus a CI check that fails on any surface change the baseline does not record. Then the six crates move to `1.0.0` with a release checklist that leaves publish, tag, and announcement as explicit human steps. This feature produces release readiness, not a release.
- **Target Audience**: External Rust developers who depend on the crates and need to know exactly what 1.0 promises; maintainers who review pull requests after the freeze and need the contract enforced without relying on memory.
- **Assumptions**:
  - In scope for 1.0: `dado-yaml`, `wirekit`, `platform-core`, `quota-ledger`, `hookgate`, `syncforge`. The two `publish = false` workspace members (`design-partner-program-docs`, `public-docs-site-and-provider-matrix`) are acceptance-test shells and are excluded from versioning.
  - The workspace metadata is unchanged: edition 2021, `rust-version = "1.87"`, licence `MIT OR Apache-2.0`, inherited by each crate (CON-102).
  - BP-028, BP-029 and BP-030 are archived, so provider coverage, docs pages and design-partner evidence already exist and are not rebuilt here.
  - 1.0 is a readiness milestone. `cargo publish`, the git tag and the announcement require credentials the repository does not hold and stay human actions.
  - Adoption evidence gathered under BP-030 is recorded as context, not used as a hard gate for the freeze, per the confirmed scope decision. This answers the backlog open question for BP-031: no fixed partner count blocks 1.0; the audit itself is the gate.
  - The public-surface baseline generator is a plan decision. No tool is named or assumed to exist in this specification; the plan must verify the chosen tool before use.
  - No new external research was performed for this feature. The policy reuses the sources already cited by the constitution: the Rust API Guidelines and the Cargo semver chapter. No external research available beyond those.

## User Stories

### US-001: Audit the public surface before the freeze
As a maintainer, I want every public item classified, so that the 1.0 promise covers intended surface only.

**Acceptance Criteria:**
- AC-001: Given the six in-scope crates, when the audit runs, then a committed inventory lists every public item per crate with a classification of `keep`, `remove`, `non_exhaustive`, or `experimental`, and states the count per crate and per classification.
- AC-002: Given an item classified `remove`, when the feature is complete, then the item is no longer public, `cargo build --workspace --all-features` succeeds, and the removal appears in the migration input list with the crate, the item path, and the replacement guidance.
- AC-003: Given a type classified `non_exhaustive`, when a crate outside the workspace attempts to construct or exhaustively match it, then compilation fails, and the audit records that effect per type.

### US-002: Publish a written freeze contract
As an external Rust developer, I want a written statement of what 1.0 guarantees, so that I can depend on it without guessing.

**Acceptance Criteria:**
- AC-004: Given the feature, when I read the stability document, then it names, per in-scope crate, what is frozen (public items, error codes, feature flags, MSRV) and what is explicitly not frozen (unstable or experimental modules, named item by item).
- AC-005: Given the stability document, when it states the MSRV, then it states 1.87 as the floor for the 1.x series and the rule for raising it: a minor release only, recorded in the changelog, never a silent bump (CON-102).
- AC-006: Given the stability document, when it states the feature policy, then it states that Cargo features are additive-only, that enabling one feature never disables another, and that the default feature set is documented (CON-204).

### US-003: Enforce the freeze mechanically
As a maintainer, I want an automated surface check, so that the freeze holds without relying on review memory.

**Acceptance Criteria:**
- AC-007: Given the committed public API baseline for each in-scope crate, when a pull request adds, removes, or changes a public item without updating that baseline, then the API-surface check fails and names the crate and the item.
- AC-008: Given an intentional surface change, when the baseline is regenerated and committed in the same pull request, then the check passes and the change appears as a readable diff in the baseline file.
- AC-009: Given CI, when the API-surface check runs on a pull request, then it needs no network credentials, no crates.io token and no publish access, and it completes within five minutes of the existing job budget.

### US-004: Ship the 1.0 versions
As an external Rust developer, I want the six crates at 1.0.0 with accurate status pages, so that installing them communicates stability.

**Acceptance Criteria:**
- AC-010: Given the six in-scope crates, when the feature is complete, then each declares version 1.0.0, inherits edition 2021, `rust-version = "1.87"` and the `MIT OR Apache-2.0` licence from `[workspace.package]` (CON-102), every internal path dependency carries the matching version requirement, and `cargo package --list` succeeds for each.
- AC-011: Given the six crates at 1.0.0, when I read a crate README or a docs page, then every page states that crate's version and status consistently with its manifest, and no page still claims 0.1.0.
- AC-012: Given each crate's published 0.1.0 surface, when I compare it with 1.0.0, then every breaking change is listed in the migration input list with the affected item and the action a 0.x user must take.
- AC-013: Given release readiness, when a maintainer follows the checklist, then publishing, tagging and announcing are explicit human steps that the checklist neither performs nor automates, and the repository requires no credential for them.

### US-005: Freeze the security-relevant surface deliberately
As a security reviewer, I want the security-relevant public API recorded before the freeze, so that 1.0 cannot freeze a control that is already broken.

**Acceptance Criteria:**
- AC-014: Given the public auth surface of `wirekit` and `platform-core`, when the audit records it, then every auth entry point is listed with the flow it implements, and the audit confirms Authorization Code + PKCE is the only browser flow exposed and that every secret field is redacted in `Debug` and `Display` (CON-212, CON-214).
- AC-015: Given the tenant and capability surface of `platform-core`, `quota-ledger` and `hookgate`, when the audit records it, then every API that checks a tenant or a capability is listed, and no listed API lets a caller skip the check by choosing an argument.
- AC-016: Given the rate-limiting and quota surface, when the audit records it, then the per-provider override path is listed and no public API can disable limiting without an explicit, documented call.
- AC-017: Given every public parsing and query entry point, when the audit records it, then each is listed with the error type it returns, and no listed entry point panics on malformed input or builds a query by string concatenation.
- AC-018: Given the configuration and transport surface, when the audit records it, then credentials arrive through caller-supplied configuration rather than process environment reads, and every client rejects a non-HTTPS base URL.

## Requirements

### Functional Requirements
- FR-001: A committed public-surface inventory MUST classify every public item in the six in-scope crates as `keep`, `remove`, `non_exhaustive`, or `experimental`, with counts per crate.
- FR-002: Every item classified `remove` MUST leave the crate's public surface before the freeze, and `cargo build --workspace --all-features` MUST still succeed afterwards.
- FR-003: Every type classified `non_exhaustive` MUST carry `#[non_exhaustive]`, and the audit MUST record the compile-time effect per type.
- FR-004: A stability document MUST be committed that names, per crate, what is frozen and what is not.
- FR-005: A machine-generated public API baseline MUST be committed for each in-scope crate.
- FR-006: An API-surface check MUST run in CI and MUST fail on any public change the committed baseline does not record.
- FR-007: The six in-scope crates MUST declare version 1.0.0, MUST keep the inherited workspace metadata, and MUST carry matching version requirements on internal path dependencies.
- FR-008: Crate READMEs and docs pages MUST state each crate's version and status consistently with its manifest.
- FR-009: Every breaking change between 0.1.0 and 1.0.0 MUST be recorded in a migration input list for BP-032, including every removal produced by FR-002.
- FR-010: A release checklist MUST document the publish, tag and announcement steps as human actions and MUST NOT automate them or require credentials.
- FR-011: The audit MUST record the security-relevant public surface for every REQUIRED control in the CON-51x baseline, with the evidence each classification rests on.

### Non-Functional Requirements
- NFR-001: The 1.x series MUST keep 1.87 as its MSRV floor and MUST raise it only in a minor release with a changelog entry (CON-102).
- NFR-002: Cargo features MUST remain additive-only, and the default feature set MUST stay documented (CON-204).
- NFR-003: The API-surface check MUST run without network credentials and MUST complete within five minutes of the existing CI job budget.
- NFR-004: The baseline files MUST be deterministic: identical source produces byte-identical output, with no timestamps and no toolchain-specific paths.
- NFR-005 (CON-511): The frozen auth surface MUST expose only PKCE-based flows, and no public type MAY implement `Serialize` for a secret field (CON-212, CON-214).
- NFR-006 (CON-512): The frozen tenant and capability APIs MUST keep their checks server-side, so a caller cannot satisfy one by supplying a tenant identifier it was never issued.
- NFR-007 (CON-514): The frozen rate-limiting surface MUST keep per-provider overrides and MUST expose the quota decision, not only its side effect.
- NFR-008 (CON-515): Every public parsing entry point MUST return a positioned or typed error and MUST NOT panic on malformed input (CON-206).
- NFR-009 (CON-516): Query construction in the optional backends MUST remain parameterized; no public API MAY accept a raw SQL or command string that the crate then concatenates.
- NFR-010 (CON-519): Credentials MUST arrive through caller-supplied configuration; public APIs MUST NOT read process environment variables, and no `.env` file may be committed.
- NFR-011 (CON-520): Every HTTP client MUST reject a non-HTTPS base URL, and server integrations MUST document HSTS at the deployment edge.

## UI/UX & Data Requirements

- **UI/UX**: None. This repository ships no application UI (CON-301); the stability document and inventory are repository documentation, rendered by the existing docs pipeline.
- **Data**: Four durable artifacts — the public-surface inventory (classification per item, counts per crate), the per-crate API baseline files, the stability document, and the migration input list for BP-032. Exact paths are a plan decision and must be recorded there.
- **Traceability data**: `traceability.json` links every FR and NFR to acceptance criteria, and at Gate 2 to plan sections, task IDs and (from the Test agent) test IDs.

## Security Baseline (CON-51x)

| ID | Control | Decision | Rationale |
|----|---------|----------|-----------|
| CON-511 | Authentication | REQUIRED - expanded to NFR-005 | The freeze fixes the auth entry points of `wirekit` and `platform-core`, so their flow and redaction guarantees must be audited before they are frozen. |
| CON-512 | Authorization | REQUIRED - expanded to NFR-006 | `platform-core`, `quota-ledger` and `hookgate` expose tenant and capability checks that the freeze must not preserve in a bypassable shape. |
| CON-513 | Security Headers (Helmet) | NOT APPLICABLE | No crate in the workspace owns an HTTP server or a response pipeline; this feature adds documentation and manifests only. |
| CON-514 | Rate Limiting | REQUIRED - expanded to NFR-007 | `wirekit`'s token bucket and `quota-ledger`'s shared quota decision are part of the frozen API surface. |
| CON-515 | Input Validation | REQUIRED - expanded to NFR-008 | Every audit classification of a public parser depends on its error behaviour, so the error contract is frozen with it. |
| CON-516 | NoSQL / Injection Protection | REQUIRED - expanded to NFR-009 | The optional `quota-ledger` and `hookgate` backends expose query-shaped APIs that the freeze must keep parameterized. |
| CON-517 | XSS Protection | NOT APPLICABLE | No crate renders HTML or user-facing markup; the docs site is static content, not a runtime template surface. |
| CON-518 | CSRF Protection | NOT APPLICABLE | No crate owns a browser session or cookie-based state; tokens and signatures are the security boundary. |
| CON-519 | Environment Security | REQUIRED - expanded to NFR-010 | Freezing configuration types freezes how credentials reach the client, so caller-supplied configuration must be verified before the freeze. |
| CON-520 | HTTPS / HSTS | REQUIRED - expanded to NFR-011 | Base-URL validation is a public constructor contract; freezing it silently would freeze whatever validation exists today, including none. |

## Edge Cases & Error States

- EC-001: An item marked `remove` is used by an example or by another workspace crate, which is updated in the same change; if a 0.x consumer could have used it, the removal is also recorded as breaking for BP-032.
- EC-002: Two focused branches change the surface concurrently, which regenerates the baseline rather than hand-merging it; the check fails instead of accepting a union of both surfaces.
- EC-003: A provider module sits behind partner access that was never granted, which keeps the module feature-gated and classified `experimental` rather than frozen; the crate still ships 1.0.
- EC-004: The `platform-core` bump breaks the `quota-ledger` and `hookgate` path dependency requirements, which are updated in the same task and verified by `cargo package --list` per crate.
- EC-005: `cargo package` fails because a path dependency carries no version, which is corrected before 1.0.0 is declared; packaging is the gate, not a review note.
- EC-006: A docs page still claims 0.1.0 after the bump, which fails the existing docs drift check and is fixed by regenerating from manifests rather than hand-editing the page.

## Out of Scope

- Publishing to crates.io, creating the git tag, and writing the announcement.
- Authoring the BP-032 migration guide; this feature produces its input list only.
- Crates that do not exist in the workspace yet: `ffscene`, `mixbus`, `replay-recorder`, `studio-protocol`, `rtmp-publish`, `signedlink`.
- Renaming crates, changing crate boundaries, or splitting a crate (CON-104 territory, an amendment).
- Lowering the MSRV, changing the edition, or introducing `unsafe` (CON-201).
- A 2.0 plan, and any deprecation cycle beyond marking items `experimental`.

## Dependencies & Risks

- **Dependencies**: the workspace crates themselves (`internal`, no change); the Rust toolchain 1.87 (`external`, no change); the existing CI workflow (`service`, modify); a public-surface baseline generator (`external`, add — tool choice deferred to the plan and verified before use); the existing docs generators (`internal`, modify).
- **RISK-001**: A removal breaks an external 0.1.0 user silently. Mitigation: every removal is recorded for BP-032, and the stability document states that 1.0 is breaking relative to 0.1.
- **RISK-002**: The surface check becomes a tax that maintainers disable. Mitigation: its failure message contains the regeneration command, and only public-surface changes require a baseline update.
- **RISK-003**: The freeze locks in an unintended item for all of 1.x. Mitigation: items whose stability is uncertain are classified `experimental` rather than `keep`, and the inventory is reviewed at Gate 2.
- **RISK-004**: Six crates bump together and one fails to package. Mitigation: the checklist runs `cargo package --list` per crate and 1.0.0 is declared only when all six pass.
- **RISK-005**: BP-030 adoption evidence never arrives. Mitigation: it is recorded as context, not a gate, and the backlog open question for BP-031 is answered explicitly in this specification.

## Open Questions

- None blocking. The baseline generator tool is intentionally unnamed here and must be verified in the plan before any task depends on it.
