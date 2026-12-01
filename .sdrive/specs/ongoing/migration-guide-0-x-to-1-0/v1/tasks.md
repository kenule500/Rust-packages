# Tasks - Migration guide 0.x to 1.0

> Tasks describe production work only. Acceptance tests are authored by `/sdrive:test`
> in the Test phase and must never be pre-created here. Never run a test suite from this phase.

## Phase P1: Guide skeleton and world state

- [ ] T1.1 Author `MIGRATING.md`: scope line (`0.1.0` to `1.0.0`), the publish state, both dependency forms (repository/git today, registry after the `RELEASING.md` publish step), and the reading order of the rest of the guide.
- [ ] T1.2 Add one section per published crate in dependency order (`dado-yaml`, `wirekit`, `platform-core`, `quota-ledger`, `hookgate`, `syncforge`): the `1.0.0` version, each internal path dependency and its version requirement, a changed/unchanged summary, and a link to the crate `CHANGELOG.md`.

## Phase P2: The break list

- [ ] T2.1 Add the twelve `#[non_exhaustive]` entries: crate, module path, enum name, the E0004 error a reader will see, and a before/after snippet with the wildcard arm.
- [ ] T2.2 Add the `what did not change` section: no public item removed, no feature renamed, stable error codes unchanged; cite `api/classification.json`, the six `api/1.0.0/*.txt` baselines and `STABILITY.md` for each statement.

## Phase P3: Features, MSRV and the checklist

- [ ] T3.1 Add the feature policy section: the default set is empty, features are additive-only (CON-204), and a copy-pasteable dependency stanza per dependency form with the reader's provider feature list.
- [ ] T3.2 Add the MSRV section: `1.87` is unchanged, the toolchain step to select it, and the rule that a later raise ships in a minor release with a changelog entry (CON-102).
- [ ] T3.3 Add the ordered verification checklist: exact commands (workspace build, workspace test, per-crate feature build, MSRV check) with the expected result of each step.
- [ ] T3.4 Sweep every example for credentials: real keys, tokens and passwords are replaced with placeholders (CON-505, NFR-005).

## Phase P4: Docs and README wiring

- [ ] T4.1 Create `docs/src/migrating.md` as an `{{#include ../../MIGRATING.md}}` page and add it to `docs/src/SUMMARY.md` beside Upgrading.
- [ ] T4.2 Rewrite `docs/src/upgrading.md` so it points at the guide and no longer duplicates the twelve-enum table, keeping its semver framing and record table.
- [ ] T4.3 Link the guide from `README.md` and from each published crate's `README.md` (or its `CHANGELOG.md` where that is the better local pointer).

## Phase P5: Verification

- [ ] T5.1 Run `node scripts/docs-check.js` and confirm every link resolves, the Migrating page is in `SUMMARY.md`, and the docs build passes.
- [ ] T5.2 Run `node scripts/api-surface.js` and `sdrive verify` to confirm the frozen surface is untouched and every planned component exists.
- [ ] T5.3 Read the guide against `api/classification.json`, the six baselines and `STABILITY.md`, and correct any claim that disagrees with them.
