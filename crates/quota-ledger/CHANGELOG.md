# Changelog

All notable changes to `quota-ledger` are documented in this file. Per-tenant quota accounting with exhaustion policies and optional Postgres and Redis backends.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.0.0] - 2026-11-29

The first version prepared for publication, and the one that starts the
stability promise in [`STABILITY.md`](https://github.com/kenule500/Rust-packages/blob/main/STABILITY.md). The
public API is frozen in `api/1.0.0/quota-ledger.txt`: the 1.0 audit removed no item,
changed no signature, and left nothing classified experimental.

### Changed

- The public API is frozen: a breaking change now waits for `2.0.0`, and a new
  item is a minor release.

[1.0.0]: https://github.com/kenule500/Rust-packages/releases/tag/quota-ledger-v1.0.0
