# M5 Gated Modules - Technical Plan (v2)

## Approach

A documentation-only change to `crates/wirekit`. Each of the three gated provider modules gains one runnable `# Example` doctest built entirely from public constructors and in-memory sample values, plus a uniform Scope / Non-goals / Errors block in its module docs. `lib.rs` gains a short note that `wirekit::adp` is intentionally absent and why. No runtime code, public signature, feature flag, or dependency changes: the diff is comments and doc attributes only.

The doctests are the guard, not decoration. `cargo test --doc -p wirekit` compiles and runs every example in the default test job, so an example that stops matching the API or starts needing the network fails the build (FR-002, NFR-001). Because examples must not widen the public API (NFR-003), a mapping that cannot be reached without a transport stub is demonstrated through the public value constructors or the documented error constant rather than by adding a test-only constructor.

## Module Map

| Module | File | Change | Requirement |
|---|---|---|---|
| `wirekit::angi` | `crates/wirekit/src/angi.rs` | Module-level `# Example` parsing a sample lead and asserting the dedupe key; Scope / Non-goals / Errors block | FR-001, FR-003 |
| `wirekit::google_lsa` | `crates/wirekit/src/google_lsa.rs` | Module-level `# Example` building a typed report request and asserting mapped values; Scope / Non-goals / Errors block | FR-001, FR-003 |
| `wirekit::sage_intacct` | `crates/wirekit/src/sage_intacct.rs` | Module-level `# Example` building config and client and asserting outcome reporting; Scope / Non-goals / Errors block | FR-001, FR-003 |
| `wirekit` crate | `crates/wirekit/src/lib.rs` | Gated-module list records the ADP deferral and its reason | FR-004 |

All four are `modify`, not `create`: the modules and their docs already exist on `main`, and no new module is introduced.

## Cross-Cutting Decisions

- **Public surface only.** Examples use existing public constructors and fields; adding a public item to make an example compile is forbidden (NFR-003, CON-104).
- **No I/O.** Examples never resolve a host, open a socket, read an environment variable, or touch the filesystem (FR-002, EC-002).
- **Fake credentials only.** Any key, token, password, or account identifier in an example is an unmistakable placeholder such as `sender-password-placeholder` (NFR-002, CON-214, CON-511).
- **Consistent section order.** Every module doc states Scope, then Non-goals, then Errors, so the three modules read the same way (FR-003).
- **Deferral stays visible.** ADP is documented as absent with its reason at crate level, not silently omitted (FR-004).

## Data Model

- No entity, field, migration, or persistence change. `dataModel.entities` is empty because this version stores nothing.
- The sample values in the examples are literals inside the doc comment, not fixtures or shared data.

## Security Baseline Expansion

- No new REQUIRED control: this version adds no HTTP surface, no input handling, no authentication, and no dependency, so the v1 expansion (NFR-001 to NFR-008, CON-516 NOT APPLICABLE) continues to govern the shipped modules.
- The controls this version exercises are secret hygiene (CON-511, CON-214) through NFR-002: example credentials must be obviously fake, so documentation cannot become a leak vector.
- No secret value is read, written, or referenced. The examples are scanned for credential-shaped strings as part of T2.1.

## Performance

- The added doctests must run offline and add no more than 10 seconds to `cargo test --doc -p wirekit` (NFR-001); they are compile-and-assert snippets with no I/O.
- `cargo doc -p wirekit` gains prose and code blocks only; no change to doc build time worth measuring.

## Dependencies

- `wirekit` itself, already on `main` (`no_change`). No new library, feature flag, or dev-dependency is required: every example compiles against the crate's existing public API.
- `wirekit::trace` (`reuse`). The redacted started, finished-with-duration, retry, rate-limit, and error events that v1 task T6.2 asked for already ship in `trace.rs` and `client.rs`; this version records that as delivered and adds no second tracing path (NFR-004).

## Risks

- **RISK-001 - docs drift from behaviour.** Mitigation: every example is a doctest that runs in the default test job, so drift breaks the build.
- **RISK-002 - an example needs a stub the API does not expose.** Mitigation: build values through public constructors; where a mapping is unreachable, demonstrate the reachable surface and record the limitation in the task note instead of widening the API (NFR-003).

## Open Questions

- None. The one question worth naming - whether the LSA 403 mapping can be demonstrated without a transport stub - is resolved in T1.4 by asserting against the public error-code constant and the client's documented mapping, with the limitation recorded if the path stays unreachable.

## Verification

- `cargo test --doc -p wirekit` passes offline (FR-002, AC-006, AC-007).
- `cargo doc -p wirekit` completes with `#![deny(missing_docs)]` (AC-006).
- `git diff` contains no change to a `pub` signature and no new public item (NFR-003).
- The three module headers each contain Scope, Non-goals, and Errors sections; `lib.rs` names `wirekit::adp` and the deferral reason (FR-003, FR-004, AC-004, AC-005).
- Credential scan over the diff finds only placeholder values (NFR-002, AC-008).
