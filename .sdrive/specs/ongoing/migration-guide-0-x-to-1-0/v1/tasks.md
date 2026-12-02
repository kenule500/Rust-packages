# Tasks - Migration guide 0.x to 1.0

> Tasks describe production work only. Acceptance tests are authored by `/sdrive:test`
> in the Test phase and must never be pre-created here. Never run a test suite from this phase.

## Phase P1: Guide skeleton and world state

- [x] T1.1 Author `MIGRATING.md`: scope line (`0.1.0` to `1.0.0`), the publish state, both dependency forms (repository/git today, registry after the `RELEASING.md` publish step), and the reading order of the rest of the guide.
- [x] T1.2 Add one section per published crate in dependency order (`dado-yaml`, `wirekit`, `platform-core`, `quota-ledger`, `hookgate`, `syncforge`): the `1.0.0` version, each internal path dependency and its version requirement, a changed/unchanged summary, and a link to the crate `CHANGELOG.md`.

## Phase P2: The break list

- [x] T2.1 Add the twelve `#[non_exhaustive]` entries: crate, module path, enum name, the E0004 error a reader will see, and a before/after snippet with the wildcard arm.
- [x] T2.2 Add the `what did not change` section: no public item removed, no feature renamed, stable error codes unchanged; cite `api/classification.json`, the six `api/1.0.0/*.txt` baselines and `STABILITY.md` for each statement.

## Phase P3: Features, MSRV and the checklist

- [x] T3.1 Add the feature policy section: the default set is empty, features are additive-only (CON-204), and a copy-pasteable dependency stanza per dependency form with the reader's provider feature list.
- [x] T3.2 Add the MSRV section: `1.87` is unchanged, the toolchain step to select it, and the rule that a later raise ships in a minor release with a changelog entry (CON-102).
- [x] T3.3 Add the ordered verification checklist: exact commands (workspace build, workspace test, per-crate feature build, MSRV check) with the expected result of each step.
- [x] T3.4 Sweep every example for credentials: real keys, tokens and passwords are replaced with placeholders (CON-505, NFR-005).

## Phase P4: Docs and README wiring

- [x] T4.1 Create `docs/src/migrating.md` as an `{{#include ../../MIGRATING.md}}` page and add it to `docs/src/SUMMARY.md` beside Upgrading.
- [x] T4.2 Rewrite `docs/src/upgrading.md` so it points at the guide and no longer duplicates the twelve-enum table, keeping its semver framing and record table.
- [x] T4.3 Link the guide from `README.md` and from each published crate's `README.md` (or its `CHANGELOG.md` where that is the better local pointer).

## Phase P5: Verification

- [x] T5.1 Run `node scripts/docs-check.js` and confirm every link resolves, the Migrating page is in `SUMMARY.md`, and the docs build passes.
- [x] T5.2 Run `node scripts/api-surface.js` and `sdrive verify` to confirm the frozen surface is untouched and every planned component exists.
- [x] T5.3 Read the guide against `api/classification.json`, the six baselines and `STABILITY.md`, and correct any claim that disagrees with them.

## Phase P6: Fix from review round 1

Round 2 added two items to this phase; both are open.

- [x] T6.1 Author the guide's acceptance tests and record the test report — no criterion has a test, so coverage is 0% and CON-404 blocks the release. Assert the artifacts the guide cites: enum names and module paths against `api/classification.json`, per-crate item counts against `api/1.0.0/*.txt`, the seven README links, the `SUMMARY.md` entry, the `{{#include}}` target, the checklist commands, and placeholder-only examples; then link the tests in `traceability.json` and write the test report.
- [x] T6.2 Reword the Step 6 no-removals sentence to match the diff — `MIGRATING.md:205-207` says the diff "removes zero lines", while the same step says "12 removed and 12 added" and the baselines confirm exactly twelve replaced lines. Say that no item name disappears from the surface, and keep the 12/12 figure the acceptance test asserts.
- [x] T6.3 Make the guide acceptance test rustfmt- and clippy-clean — `guide.rs` is not rustfmt-clean and trips clippy `manual_is_multiple_of` under `-D warnings`, so the repository code-quality gates fail. Reformat and replace the modulo check with `is_multiple_of` without weakening an assertion.
