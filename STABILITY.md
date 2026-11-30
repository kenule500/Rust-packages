# Stability policy for 1.0

Six crates carry the 1.0 promise: `dado-yaml`, `wirekit`, `platform-core`,
`quota-ledger`, `hookgate`, and `syncforge`. Two workspace members are outside it
on purpose: `design-partner-program-docs` and `public-docs-site-and-provider-matrix`
are `publish = false` shells that exist to hold acceptance tests, so nobody
depends on them and there is nothing to freeze.

This file is the contract. The [upgrade guide](docs/src/upgrading.md) explains
what to do when it changes; the
[freeze inventory](docs/src/api-freeze-inventory.md) records the decision taken
for every public item.

## What 1.0 freezes

Every item in `api/1.0.0/<crate>.txt` is frozen: its name, its kind, its signature, its
generic bounds, and its trait implementations as printed by `cargo public-api`.
Those files are generated, committed, and compared on every pull request, so a
public change is a reviewed diff rather than a discovery.

Nothing outside those files is frozen. Private modules, `#[doc(hidden)]` items,
test helpers, and internal macros are not part of the promise, and neither is
the shape of a provider's JSON payload — that belongs to the provider.

## What semver covers

| Change | Version it needs |
|---|---|
| Removing or renaming a public item | major (`2.0.0`) |
| Changing a signature, generic bound, or trait implementation | major |
| Removing, renaming, or re-defaulting a Cargo feature | major |
| Adding an item, feature, or error code | minor |
| Adding a variant to a `#[non_exhaustive]` enum | minor |
| Raising the MSRV floor | minor, with a changelog entry — never a patch |
| Fixing behaviour without changing the surface | patch |

The floor for the 1.x series is Rust 1.87 (CON-102): every released crate
inherits `rust-version = "1.87"` from the workspace, and raising that floor is a
minor release with a changelog entry, never a patch or a silent bump.

A break that only affects an item classified **experimental** is not a semver
event; see below.

## Error codes

A published error code keeps its meaning for the life of the crate and is never
reused for a different failure (CON-205). Codes are documented in
[Error codes](docs/src/errors.md), which is generated from the crates' source so
the reference cannot drift from what the code returns. Adding a code is a minor
release; changing what an existing code means is a break.

## Features

Features are additive (CON-204): enabling one never enables another, and a
provider module is reached only through its own feature. Adding a feature is a
minor release. Removing or renaming one is a major release, because a
downstream `Cargo.toml` stops resolving.

| Crate | Default | Features |
|---|---|---|
| `dado-yaml` | none | `yaml`, `diag`, `graph`, `emit`, `glob` |
| `wirekit` | none | `native-tls`, and one feature per provider module: `noaa`, `twilio`, `sendgrid`, `slack`, `google-oauth`, `meta`, `angi`, `google-lsa`, `sage-intacct`, `eagleview`, `quickbooks`, `accuweather`, `lob`, `pagerduty`, `deepgram`, `yelp`, `klarna` |
| `platform-core` | `registry`, `memory` | `registry`, `memory` |
| `quota-ledger` | none | `postgres`, `redis` |
| `hookgate` | `presets` | `presets` |
| `syncforge` | none | none |

`wirekit` also declares `adp`, which has no module: its documentation could not
be obtained, so no client was written. The feature stays declared for
compatibility and enabling it does nothing. It is not a promise that a module
will appear.

## `#[non_exhaustive]`

An enum marked `#[non_exhaustive]` may gain variants in a minor release, and a
struct marked the same way may gain fields. Downstream code that matches or
constructs those types must carry a wildcard arm or a constructor call. The
attribute is part of the frozen surface: removing it later is a break, adding it
is a break for code that constructed the type by literal.

## Experimental items

An item classified `experimental` in `api/classification.json` is exempt from
the freeze: it may change in a minor release with a changelog entry. Uncertain
items are classified experimental rather than frozen, so 1.0 does not promise
stability for a decision that was still open.

The authoritative list is the [freeze inventory](docs/src/api-freeze-inventory.md),
generated from the classification file. Promoting an item to `keep` is a
documentation change plus a minor release note, and it starts the freeze then.

## How the freeze is enforced

`node scripts/api-surface.js` runs `cargo public-api` for each crate and compares
the result with `api/1.0.0/<crate>.txt`. The `api` job in `.github/workflows/ci.yml`
runs it on every pull request, with the toolchain and the tool both pinned.

To change the surface on purpose:

1. Make the change and run `node scripts/api-surface.js` — it names the crate and
   every added and removed item.
2. Run `node scripts/api-surface.js --update` and review the diff of the baseline
   files.
3. Record any break in [Upgrading](docs/src/upgrading.md), and any new decision
   in `api/classification.json`.
4. Regenerate the inventory with `node scripts/api-surface.js --inventory`.

Bumping the nightly toolchain or `cargo-public-api` can change the printed
output without a code change. That is a deliberate, separate commit that
regenerates all six baselines at once (RISK-006).

## What is not covered

Semver does not promise the content of provider payloads, the wording of
documentation, the format of tracing output, or performance. Dependency
upgrades follow their own semver, and a dependency whose API leaks into a public
signature is frozen only as far as that signature names it.
