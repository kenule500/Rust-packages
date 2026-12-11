# M5 Gated Modules - Execution Tasks (v2)

## P1 - Module documentation

Depends on: none. Documentation-only; no network access.

| ID | Task | Requirements | Done when |
|---|---|---|---|
| T1.1 | Add a runnable `# Example` to the `wirekit::angi` module docs | FR-001, AC-001 | The example parses a sample lead with the public parser and asserts its dedupe key; it compiles as a doctest and uses no I/O |
| T1.2 | Add the Scope / Non-goals / Errors block to `wirekit::angi` | FR-003, AC-004 | The module header states scope, non-goals, and how parse failures map to `ParseError` / `WirekitError`, in that order |
| T1.3 | Add a runnable `# Example` to the `wirekit::google_lsa` module docs | FR-001, AC-002 | The example builds a typed report request from public constructors and asserts the mapped field values without sending a request |
| T1.4 | Add the Scope / Non-goals / Errors block to `wirekit::google_lsa` | FR-003, AC-004 | The header states scope, non-goals, and the 403 account-not-approved mapping through the public error-code constant, in that order |
| T1.5 | Add a runnable `# Example` to the `wirekit::sage_intacct` module docs | FR-001, AC-003 | The example builds the public config and client and asserts how an outcome reports success or an error, without sending a request |
| T1.6 | Add the Scope / Non-goals / Errors block to `wirekit::sage_intacct` | FR-003, AC-004 | The header states scope, non-goals, and the gateway-status mapping to `WirekitError`, in that order |
| T1.7 | Record the ADP deferral in the crate docs | FR-004, AC-005 | `lib.rs` names `wirekit::adp` as not provided, with partner access and the missing published contract as the reason |

## P2 - Verification

Depends on: P1.

| ID | Task | Requirements | Done when |
|---|---|---|---|
| T2.1 | Run the doctests offline and scan the examples for credentials | FR-002, NFR-001, NFR-002, AC-006, AC-007, AC-008 | `cargo test --doc -p wirekit` passes with no network, within the 10s budget, and the diff contains only obviously fake placeholder credentials |
| T2.2 | Confirm the public API and vocabulary are unchanged | NFR-003, AC-004 | `git diff` shows no new or changed `pub` item, and the added prose uses provider-agnostic vocabulary with no product noun |
| T2.3 | Confirm the cross-cutting tracing contract is already delivered | NFR-004, AC-009 | The existing redacted lifecycle events are located in `trace.rs` / `client.rs` and recorded as delivered; no new tracing code is added |

## Notes

- The v2 scope is T7.1 from v1 plus the missing deferral record. ADP (T5.1-T5.6) stays deferred, LSA status/booking (T3.3-T3.6) and Intacct named models (T4.2) stay superseded.
- No task adds runtime behaviour, a dependency, or a feature flag.
