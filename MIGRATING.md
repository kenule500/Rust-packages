# Migrating from 0.x to 1.0

This guide moves a Rust consumer from the `0.1.0` tree of this workspace to
`1.0.0`. It covers the six published crates — `dado-yaml`, `wirekit`,
`platform-core`, `quota-ledger`, `hookgate`, and `syncforge` — and nothing else.

Two workspace members are outside it on purpose: `design-partner-program-docs`
and `public-docs-site-and-provider-matrix` are `publish = false` shells that hold
acceptance tests. Nobody depends on them, so they are neither published nor part
of a migration.

**Scope: `0.1.0` to `1.0.0`.** This is not a guide to later `1.x` minors. A
change added in a future minor is not described here, and the section
[What did not change](#step-6--what-did-not-change) is a statement about
`1.0.0` only.

## Where things stand

The workspace is at `1.0.0`. Nothing is on crates.io yet: publishing is a manual,
human-run step in [RELEASING.md](https://github.com/kenule500/Rust-packages/blob/main/RELEASING.md),
and no release tag exists until that step has run. Until then a consumer builds
from the repository, either from a checkout (a `path` dependency) or from a
commit it tracks. The registry stanza below is the form that becomes valid once
the release has been published; it is shown so that the move is one edit, not
two.

## Step 1 — Point your manifest at 1.0.0

From a checkout of this repository:

```toml
[dependencies]
dado-yaml = { path = "../Rust-packages/crates/dado-yaml", features = ["yaml"] }
wirekit = { path = "../Rust-packages/crates/wirekit", features = ["twilio"] }
platform-core = { path = "../Rust-packages/crates/platform-core" }
quota-ledger = { path = "../Rust-packages/crates/quota-ledger" }
hookgate = { path = "../Rust-packages/crates/hookgate" }
syncforge = { path = "../Rust-packages/crates/syncforge" }
```

From the repository at a commit you track:

```toml
wirekit = { git = "https://github.com/kenule500/Rust-packages", branch = "main", features = ["twilio"] }
```

Once the `1.0.0` release has been published, the same dependencies read:

```toml
wirekit = { version = "1.0", features = ["twilio"] }
```

`"1.0"` means `>=1.0.0, <2.0.0`. Use `"1.0.0"` when you need at least the
first frozen release and no later minor.

`quota-ledger` and `hookgate` declare `platform-core` at requirement `1.0.0`,
so a `0.1.0` `platform-core` cannot satisfy them: Cargo will resolve a second,
`1.0.0` copy if one is already in your graph. Check that outcome in step 7.

## Step 2 — Read your crate's section

Each crate below states its `1.0.0` version, the internal requirement it pulls
in, what changed for a `0.1.0` consumer, and what did not. The per-release
record is the crate's `CHANGELOG.md`, linked in each section.

### `dado-yaml` 1.0.0

- **Internal requirements:** none.
- **Changed:** the crate version. The `yaml` feature no longer pulls the
  `winnow` dependency — it was declared and never used, and the 1.0 audit
  removed it. No code change for callers.
- **Unchanged:** every public item and signature. The `0.1.0` and `1.0.0`
  baselines are identical (252 items, 0 removed, 0 added).
- **Record:** [`crates/dado-yaml/CHANGELOG.md`](https://github.com/kenule500/Rust-packages/blob/main/crates/dado-yaml/CHANGELOG.md).

### `wirekit` 1.0.0

- **Internal requirements:** none.
- **Changed:** twelve provider enums are now `#[non_exhaustive]`, so a `match` on
  one of them needs a wildcard arm. This is the one change in the release that
  can stop a `0.1.0` consumer from compiling; step 3 covers each enum.
- **Unchanged:** every other item and signature (8,305 items: 12 rewritten with
  the attribute, none removed, none added), every provider module, and every
  feature name. `adp` is still declared without a module, exactly as in `0.1.0`.
- **Record:** [`crates/wirekit/CHANGELOG.md`](https://github.com/kenule500/Rust-packages/blob/main/crates/wirekit/CHANGELOG.md).

### `platform-core` 1.0.0

- **Internal requirements:** none. This is the crate the other two depend on,
  so upgrade it first.
- **Changed:** the crate version, and therefore the requirement every dependent
  declares.
- **Unchanged:** every public item and signature (331 items, 0 removed, 0 added),
  and the default feature set `registry` + `memory`.
- **Record:** [`crates/platform-core/CHANGELOG.md`](https://github.com/kenule500/Rust-packages/blob/main/crates/platform-core/CHANGELOG.md).

### `quota-ledger` 1.0.0

- **Internal requirements:** `platform-core = "1.0.0"`.
- **Changed:** the crate version and the `platform-core` requirement.
- **Unchanged:** every public item and signature (695 items, 0 removed, 0 added);
  the `postgres` and `redis` features keep their names and meaning, and the
  default set is still none.
- **Record:** [`crates/quota-ledger/CHANGELOG.md`](https://github.com/kenule500/Rust-packages/blob/main/crates/quota-ledger/CHANGELOG.md).

### `hookgate` 1.0.0

- **Internal requirements:** `platform-core = "1.0.0"`.
- **Changed:** the crate version and the `platform-core` requirement.
- **Unchanged:** every public item and signature (673 items, 0 removed, 0 added);
  the `presets` feature is still the default, and the default keeps its name.
- **Record:** [`crates/hookgate/CHANGELOG.md`](https://github.com/kenule500/Rust-packages/blob/main/crates/hookgate/CHANGELOG.md).

### `syncforge` 1.0.0

- **Internal requirements:** none.
- **Changed:** the crate version.
- **Unchanged:** every public item and signature (624 items, 0 removed, 0 added),
  and the crate still declares no features.
- **Record:** [`crates/syncforge/CHANGELOG.md`](https://github.com/kenule500/Rust-packages/blob/main/crates/syncforge/CHANGELOG.md).

## Step 3 — Give the twelve `#[non_exhaustive]` enums a wildcard arm

In `0.1.0` each of these enums could be matched exhaustively. In `1.0.0` it
carries `#[non_exhaustive]`, because each mirrors a value set the provider owns
and a new provider value must be a minor release, not a major one. A `match`
without a wildcard arm stops compiling with error `E0004`.

The shape is the same for all twelve; only the type and its module change.

```rust
// 0.1.0: exhaustive, no wildcard arm needed.
match region {
    // your arms
}

// 1.0.0: the same arms, plus one wildcard.
match region {
    // your arms
    _ => fallback(), // required by #[non_exhaustive]
}
```

| Crate | Module path | Enum |
|---|---|---|
| `wirekit` | `wirekit::klarna` | `KlarnaRegion` |
| `wirekit` | `wirekit::yelp` | `SortBy` |
| `wirekit` | `wirekit::lob` | `PostcardSize` |
| `wirekit` | `wirekit::lob` | `MailKind` |
| `wirekit` | `wirekit::twilio` | `MfaChannel` |
| `wirekit` | `wirekit::eagleview` | `SegmentKind` |
| `wirekit` | `wirekit::eagleview` | `MeasurementStatus` |
| `wirekit` | `wirekit::deepgram` | `AudioSource` |
| `wirekit` | `wirekit::pagerduty` | `Severity` |
| `wirekit` | `wirekit::pagerduty` | `Urgency` |
| `wirekit` | `wirekit::pagerduty` | `IncidentStatus` |
| `wirekit` | `wirekit::meta` | `AttachmentKind` |

Four modules carry more than one: add the arm once per `match`, not once per
type — a single `_` arm satisfies every non-exhaustive enum in that `match`.

If you never `match` on these types, nothing here applies to you. Constructing a
variant, comparing with `==`, or passing the value on is unaffected: the
attribute constrains matching and struct-literal construction, not use.

## Step 4 — Keep your feature set

Features are additive (CON-204): enabling one never enables another, a provider
module is reached only through its own feature, and the default set is what it
was in `0.1.0`. Nothing was renamed, removed, or re-defaulted, so the feature
list you shipped still resolves.

| Crate | Default | Features |
|---|---|---|
| `dado-yaml` | none | `yaml`, `diag`, `graph`, `emit`, `glob` |
| `wirekit` | none | `native-tls`, and one per provider module: `noaa`, `twilio`, `sendgrid`, `slack`, `google-oauth`, `meta`, `angi`, `google-lsa`, `sage-intacct`, `eagleview`, `quickbooks`, `accuweather`, `lob`, `pagerduty`, `deepgram`, `yelp`, `klarna` |
| `platform-core` | `registry`, `memory` | `registry`, `memory` |
| `quota-ledger` | none | `postgres`, `redis` |
| `hookgate` | `presets` | `presets` |
| `syncforge` | none | none |

`wirekit` also declares `adp`, which has no module: it is kept declared for
compatibility and enabling it does nothing. That was true in `0.1.0` and is
still true in `1.0.0`.

## Step 5 — Confirm your toolchain

The MSRV floor is Rust **1.87**, unchanged by `1.0.0` (CON-102). Every crate
inherits `rust-version = "1.87"` from the workspace. A later raise is a minor
release with a changelog entry, never a patch.

```sh
rustc --version
# expect 1.87.0 or newer
```

If your build pins a toolchain, confirm the pin is 1.87 or later; nothing else
in the move requires a toolchain change.

## Step 6 — What did not change

These statements are about `1.0.0` and are checked against committed artifacts,
not recalled:

- **No public item was removed.** The six `api/0.1.0/*.txt` and
  `api/1.0.0/*.txt` baselines hold 10,880 items between them, and no item name
  is missing from the `1.0.0` surface: every name declared by `0.1.0` is still
  declared.
- **No signature changed, and no feature was renamed or re-defaulted.** The only
  differing lines are the twelve `wirekit` enums that gained
  `#[non_exhaustive]`: 12 removed and 12 added, nothing else.
- **Stable error codes are unchanged.** A published code keeps its meaning for
  the life of the crate and is never reused (CON-205); the reference is
  generated from source at
  [docs/src/errors.md](https://github.com/kenule500/Rust-packages/blob/main/docs/src/errors.md).
- **The freeze is new, not retroactive.** `0.x` could break in a minor release.
  From `1.0.0`, a break waits for `2.0.0`; the contract is
  [STABILITY.md](https://github.com/kenule500/Rust-packages/blob/main/STABILITY.md).

Provider payload shapes were never part of the promise in `0.1.0`, and are still
not: they belong to the provider.

## Step 7 — Verify the migration

Run these in your own workspace, in order. Each line states the expected result,
so a failure tells you which step to revisit.

```sh
# 1. Toolchain. Expect 1.87.0 or newer.
rustc --version

# 2. Build. Expect success.
#    E0004 on one of the twelve enums means a match in step 3 needs its wildcard arm.
cargo build

# 3. Duplicate check. Expect a single platform-core 1.0.0 and no 0.1.0 branch.
cargo tree -i platform-core

# 4. Your own tests. Expect your suite to pass; it exercises your call sites.
cargo test
```

Then search your sources for the twelve types and confirm each `match` has a
wildcard arm:

```sh
rg 'KlarnaRegion|SortBy|PostcardSize|MailKind|MfaChannel|SegmentKind|MeasurementStatus|AudioSource|Severity|Urgency|IncidentStatus|AttachmentKind' src
```

If a build still fails, the error names the type and the non-exhaustive `match`
— add `_ => …` and rebuild. A `cargo` error that names a version conflict is a
manifest question: make every `platform-core` edge resolve to `1.0.0`.

## Where the evidence lives

| Record | What it proves |
|---|---|
| [`api/classification.json`](https://github.com/kenule500/Rust-packages/blob/main/api/classification.json) | The twelve `non_exhaustive` decisions and their rationale; no item was classified `remove` |
| `api/0.1.0/<crate>.txt`, `api/1.0.0/<crate>.txt` | The before and after surface, one public item per line |
| [STABILITY.md](https://github.com/kenule500/Rust-packages/blob/main/STABILITY.md) | The `1.0` contract: semver, error codes, features, MSRV, experimental items |
| `crates/<crate>/CHANGELOG.md` | The per-release record, including every break |
| [docs/src/errors.md](https://github.com/kenule500/Rust-packages/blob/main/docs/src/errors.md) | The stable error codes, generated from source |
| [RELEASING.md](https://github.com/kenule500/Rust-packages/blob/main/RELEASING.md) | Publish order, tags, and the human publish steps |

## Not covered here

- Later `1.x` minors. Each is documented in the crate `CHANGELOG.md`; this guide
  is the move into `1.0.0`.
- Items classified `experimental` in `api/classification.json`. They are exempt
  from the freeze and may change in a minor release.
- Provider request and response payloads, tracing output, and performance: none
  of these is part of the frozen surface.
- Publishing, tagging, and announcing the release. Those are human steps in
  `RELEASING.md`.
