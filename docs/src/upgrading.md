# Upgrading

The workspace is at `1.0.0`. Nothing is published to crates.io yet — publishing is
a manual step in [`RELEASING.md`](https://github.com/kenule500/Rust-packages/blob/main/RELEASING.md) —
so every consumer today builds from the repository, and the upgrade notes below
are the record of what changed between the last `0.1.0` tree and this one.

## What `0.x` promised

`0.x` was explicitly unstable in semver terms, and this workspace did not pretend
otherwise:

- A **patch** release (`0.1.0` to `0.1.1`) fixes defects and adds nothing that
  breaks existing code.
- A **minor** release (`0.1` to `0.2`) may break the API. That is what the major
  position means before `1.0`.
- **Stable error codes are the exception to every version rule.** A published
  code such as `W2004` or `QL-EXCEEDED` keeps its meaning for the life of the
  crate; a new failure gets a new code (CON-205).

Because a minor release could break, the upgrade path for `0.x` was the changelog,
not a deprecation window. That is the whole of what `0.1.0` promised, and the
section below is the single move out of it.

## What `1.0` promises

`1.0` is a freeze, not a date. The evidence that the crates are used — external
projects building on them, and GIA in production — is recorded in the
design-partner tracker and did not gate the release: no crate was held back
waiting for a third party to adopt it.

[\`STABILITY.md\`](https://github.com/kenule500/Rust-packages/blob/main/STABILITY.md) is the contract:

- a breaking change waits for `2.0.0`;
- new items, provider features, and error codes arrive in a minor release;
- an item marked experimental is exempt until it is promoted, and the list lives
  in the [freeze inventory](api-freeze-inventory.md);
- the MSRV, 1.87, may rise in a minor release with a changelog entry — never in a
  patch;
- stable error codes keep their meaning for the life of the crate (CON-205).

## Upgrading from `0.1.0` to `1.0.0`

The 1.0 audit removed nothing and changed no signature. One change can break a
consumer.

**Twelve `wirekit` provider enums are now `#[non_exhaustive]`.** A `match` on one
of them needs a wildcard arm. They mirror a value set the provider owns, so a new
provider value is a minor release instead of a major one:

| Module | Enum |
|---|---|
| `klarna` | `KlarnaRegion` |
| `yelp` | `SortBy` |
| `lob` | `PostcardSize`, `MailKind` |
| `twilio` | `MfaChannel` |
| `eagleview` | `SegmentKind`, `MeasurementStatus` |
| `deepgram` | `AudioSource` |
| `pagerduty` | `Severity`, `Urgency`, `IncidentStatus` |
| `meta` | `AttachmentKind` |

```rust
match region {
    KlarnaRegion::Us => quote_us(),
    _ => quote_international(), // new markets arrive in a minor release
}
```

Everything else in `0.1.0` compiles unchanged: no item was removed, no feature
was renamed, and the MSRV is still 1.87.

## Where breaking changes are recorded

| Record | What it covers | Location |
|---|---|---|
| `CHANGELOG.md` | Per-crate user-visible changes, including every break | `crates/<crate>/CHANGELOG.md` |
| Release runbook | The mechanical steps, tags, and pre-flight checks for a release | [`RELEASING.md`](https://github.com/kenule500/Rust-packages/blob/main/RELEASING.md) |
| Catalogue design note | The intended surface of a provider module | [`catalogue/`](https://github.com/kenule500/Rust-packages/tree/main/catalogue) |

Each released crate has a `CHANGELOG.md`, and it is where a break is announced
before it ships. The two test-only shells (`design-partner-program-docs` and
`public-docs-site-and-provider-matrix`) are not published and have none: a crate
that has never been released has no published API to break.

## Upgrading a provider dependency

`wirekit` provider modules are additive Cargo features: enabling one never
enables another (CON-204), and the default feature set enables none of them. An
upgrade never has to reason about a provider you did not ask for.

```toml
wirekit = { version = "1.0", features = ["twilio", "sendgrid"] }
```

If a provider feature disappears, the change is a break and is listed in the
`wirekit` changelog.

## Checklist for an upgrade

1. Read the changelog entry for the version you are moving to, and the entries
   for every version in between. A `0.x` minor could break in several places at
   once; from `1.0` on, only a major may, and a break is listed there first.
2. Build with the same feature set you shipped. A provider you did not enable
   cannot break you; a provider you did enable is the one to test.
3. Search your code for the stable error codes you match on. Those do not
   change, so a match arm that stops compiling means the code was renamed by
   mistake — report it rather than working around it.
4. Run your own test suite. This repository's suite proves the crate, not your
   call sites.
