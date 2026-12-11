---
title: M5 gated modules - runnable examples and documented contract (v2)
status: backlog
version: 2
created: 2026-12-10T11:50:11Z
updated: 2026-12-10T11:50:11Z
---

# M5 gated modules - runnable examples and documented contract (v2)

## Overview

- **Problem Statement**: v1 shipped three gated provider modules behind default-off features - `wirekit::angi`, `wirekit::google_lsa`, and `wirekit::sage_intacct` - with full rustdoc prose but almost no runnable example. T7.1 was deferred at v1 review, and the crate-level docs never record that a fourth module, `wirekit::adp`, was descoped because ADP partner access and a published contract do not exist. A developer reading the generated docs therefore sees no executable usage path and no explanation of the missing provider, which is exactly the gap T7.1 named. `#![deny(missing_docs)]` already keeps every public item documented, so the open work is the examples and the contract statement, not coverage of items.
- **Proposed Solution**: A documentation-only change to `crates/wirekit`: one runnable `# Example` block in each of the three module docs, each exercising the module's primary public surface against values built in the example itself (no network, no credentials, no environment variables), plus a short Scope / Non-goals / Errors section in each module doc and a crate-level note that ADP remains deferred. No runtime behaviour, public API, or dependency changes; the doctests are the regression guard, so an example that stops compiling or starts needing the network fails `cargo test --doc`.
- **Target Audience**: External Rust developers integrating Angi lead exports, Google Local Services Ads, or Sage Intacct through `wirekit`, who read docs.rs before source; and maintainers of this repository who need the deferral record visible next to the code.
- **Assumptions**: `wirekit` builds on the current `main`; `cargo doc` and `cargo test --doc` run offline against a populated cargo registry cache; the three modules' existing public constructors are sufficient to build every example value, so no public API needs to be widened for documentation purposes.
- **Out of Scope**: The ADP module and its tasks T5.1-T5.6 stay deferred - ADP partner access was never granted and `developers.adp.com` publishes no machine-readable contract, so no endpoint can be verified. The Local Services Ads lead-status and booking tasks T3.3-T3.6 stay superseded because the published `localservices:v1` discovery document defines no such methods. Intacct named models (T4.2) stay superseded in favour of the documented generic `call()`. No new endpoints, models, retries, or transports are introduced.

## User Stories

### US-001: See a working call before reading source
As a Rust developer adopting a gated `wirekit` provider module, I want a runnable example in its module docs, so that I can see a correct call and its assertions without reconstructing one from the source.

**Acceptance Criteria:**
- AC-001: Given the `wirekit::angi` module, when its documentation example runs, then it parses a sample lead through the public parser and asserts the resulting dedupe key.
- AC-002: Given the `wirekit::google_lsa` module, when its documentation example runs, then it builds a typed report request from public constructors and asserts the mapped field values, with no request sent.
- AC-003: Given the `wirekit::sage_intacct` module, when its documentation example runs, then it builds the public configuration and client and asserts how a gateway outcome reports success or an error, with no request sent.

### US-002: Read the module contract, including what is missing
As a maintainer of this repository, I want each gated module's scope, non-goals, and error mapping stated in its docs and the ADP deferral stated at crate level, so that generated documentation matches the governance record instead of implying a complete provider set.

**Acceptance Criteria:**
- AC-004: Given the rendered docs for each of the three modules, when I read the module header, then it states scope, non-goals, and how provider failures map to `WirekitError`, and uses only provider-agnostic vocabulary.
- AC-005: Given the crate-level docs, when I read the gated-module list, then `wirekit::adp` is named as not provided, with the reason that ADP partner access and a published contract are unavailable.
- AC-006: Given the crate and its three modules, when `cargo doc -p wirekit` runs with `#![deny(missing_docs)]`, then it completes without an undocumented public item.
- AC-007: Given a machine with no network access, when `cargo test --doc -p wirekit` runs, then every example in scope passes without a request, credential, or environment variable.
- AC-008: Given the example source in the three modules, when I inspect it for credentials, then it contains only obviously fake placeholders and no real key, token, password, or account identifier.
- AC-009: Given the redacted tracing events the v1 cross-cutting contract asked for, when the shipped modules are inspected, then those events already exist and this version adds no new tracing code.

## Requirements

### Functional Requirements
- FR-001: `wirekit::angi`, `wirekit::google_lsa`, and `wirekit::sage_intacct` MUST each carry at least one `# Example` rustdoc section in their module-level documentation.
- FR-002: Every example MUST be a runnable doctest that compiles and passes under `cargo test --doc -p wirekit`, and MUST NOT perform network I/O, read environment variables, or require credentials.
- FR-003: Each module-level doc MUST state its scope, its non-goals, and how provider failures map to `WirekitError`, in a consistent order across the three modules.
- FR-004: Crate-level documentation MUST record that `wirekit::adp` is not provided, and why: ADP partner access and a published contract are unavailable, so its v1 tasks remain deferred.

### Non-Functional Requirements
- NFR-001: The doctest run for the three modules MUST complete without network access and without exceeding 10 seconds on a developer machine, so it can run in the default test job.
- NFR-002: Examples and docs MUST NOT contain a real or plausible credential: keys, tokens, passwords, and account identifiers appear only as unmistakably fake placeholders (CON-214, CON-511).
- NFR-003: Documentation MUST stay within the existing public API - no new public item may be added solely to make an example compile - and MUST use provider-agnostic vocabulary with no product noun (CON-104, CON-201).
- NFR-004: The cross-cutting contract of v1 task T6.2 MUST be recorded as delivered by the existing `wirekit` tracing surface, and this version MUST NOT add a second tracing path.

## UI/UX & Data Requirements

- **UI/UX:** None. The deliverable is rustdoc rendered by `cargo doc`; no application view, component, or interaction is introduced (CON-301).
- **Data:** No data is captured, stored, or transmitted. Examples construct sample values in memory and asserted outputs only; nothing is written to disk.

## Security Baseline

- The v1 expansion of the Security Baseline (CON-511, CON-512, CON-514, CON-515, CON-519, CON-520 as NFR-001 to NFR-008, and CON-516 recorded NOT APPLICABLE) still governs the shipped modules; this version adds no network surface, no input handling, and no new dependency, so no new control becomes REQUIRED.
- The one control this version exercises directly is secret hygiene (CON-511, CON-214): NFR-002 requires every example credential to be an obviously fake placeholder, so documentation cannot become a leak vector.

## Edge Cases & Error States

- EC-001: An example needs an HTTP response to demonstrate a mapping -> build the typed value or the error directly from public constructors inside the doctest; never issue a request.
- EC-002: `cargo test --doc` runs in a sandbox without DNS or network -> examples must not resolve a host or open a socket, and the run must pass unchanged.
- EC-003: A doc example introduces a new public type and trips `#![deny(missing_docs)]` -> the type needs its own rustdoc, or the example is rewritten to use existing public items (NFR-003).

## Out of Scope

- ADP (`wirekit::adp`) and tasks T5.1-T5.6: deferred, no partner access or published contract.
- LSA lead-status and booking (T3.3-T3.6) and Intacct named models (T4.2): superseded on verified grounds, not reopened here.
- Any change to runtime behaviour, retry policy, rate limiting, authentication, or transports.
- Network-backed integration tests and doctests that require live credentials.

## Dependencies & Risks

- `wirekit` on `main`, already carrying the three modules and `#![deny(missing_docs)]`; no new library is required.
- RISK-001: Examples drift from behaviour as the modules change. Mitigation: the examples are doctests compiled and run by `cargo test --doc`, so drift fails the build.
- RISK-002: An example needs a transport stub that the public API does not expose. Mitigation: examples use public constructors only; if a value cannot be built that way, the example demonstrates the reachable public surface and the limitation is recorded in the task notes rather than widening the API (NFR-003).
