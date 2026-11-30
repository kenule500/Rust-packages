# Stability

From `1.0.0`, the six released crates follow semver: a breaking change waits for
a major version, and a public item does not move without a reviewed diff.

## The contract

[`STABILITY.md`](https://github.com/kenule500/Rust-packages/blob/main/STABILITY.md)
is the contract in full: what is frozen, what semver covers, how features and
`#[non_exhaustive]` behave, and which items are exempt because they are still
experimental. This page is the short version.

- **Frozen:** every item in `api/1.0.0/<crate>.txt`, checked on every pull request.
- **Not frozen:** private and `#[doc(hidden)]` items, documentation wording,
  tracing output, performance, and the contents of a provider's payloads.
- **Error codes** keep their meaning for the life of the crate (CON-205).
- **MSRV** is 1.87 and may rise in a minor release with a changelog entry.

## Where the decisions live

The baselines are the complete record: every public item of every crate, one per
line. The [freeze inventory](api-freeze-inventory.md) is the decision log on top
of them — per-crate counts, the handful of items that are not plain `keep`
(`non_exhaustive`, `experimental`, or `remove`), and the security-relevant
surface record. It is generated from `api/classification.json` and the baselines,
so the page cannot claim a decision the audit did not take.

## Changing the surface on purpose

```sh
node scripts/api-surface.js            # names every added and removed item
node scripts/api-surface.js --update   # rewrites api/1.0.0/<crate>.txt
node scripts/api-surface.js --inventory
```

Then record the break in [Upgrading](upgrading.md). The `api` job fails until the
baseline and the classification agree with the code, which is the point: a
public change is a decision someone wrote down, not an accident that shipped.

## Before 1.0

Sections of this site written for `0.x` still apply to anyone upgrading from
`0.1.0`: the [upgrade guide](upgrading.md) records every break between `0.1.0`
and `1.0.0`.
