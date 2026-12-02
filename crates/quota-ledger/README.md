# quota-ledger

[![crates.io](https://img.shields.io/crates/v/quota-ledger.svg)](https://crates.io/crates/quota-ledger) [![docs.rs](https://docs.rs/quota-ledger/badge.svg)](https://docs.rs/quota-ledger)

Per-tenant, per-provider quota reservations with commit, release, exhaustion
policies, and an optional Postgres ledger.

`quota-ledger` answers one question before an outbound call: may this tenant
spend one more unit of this provider's quota right now, and what happens if
they cannot?

## Install

```sh
cargo add quota-ledger
```

Add a persistent backend when you need one:

```sh
cargo add quota-ledger --features postgres
cargo add quota-ledger --features redis
```

## Features

| Feature | Default | Adds |
|---|---|---|
| `postgres` | no | `PostgresQuotaStore` and the SQL schema |
| `redis` | no | `RedisQuotaStore` and the Lua scripts |

The default build is dependency-light and uses `MemoryQuotaStore`. Both
backends are opt-in and neither is compiled by default; enabling one does not
compile the other.

## Flow

1. `reserve` checks capacity and records a hold atomically.
2. The caller performs the outbound call.
3. `commit` consumes the reservation exactly once, or `release` returns it.
4. `usage` reports the limit, used, held, overage, and the next reset instant.

Every operation is scoped by the tenant carried in the `QuotaKey`, so one
tenant can never read or spend another tenant's quota.

Reservations carry an optional caller idempotency key. Repeating the same key
with the same unit count returns the same reservation; repeating it with a
different count is a `QuotaError::IdempotencyConflict`. When the budget is
exhausted, the `ExhaustionPolicy` decides the outcome: `HardStop` returns a
typed `QuotaExceeded`, while `Overage`, `Degrade`, and `Queue` report the
caller's chosen result.

## Non-goals

- No process-local rate limiting; that remains the `wirekit` token bucket.
- No billing, invoicing, currency conversion, or tax logic.
- No backend beyond the in-memory store and the optional `postgres` and `redis` stores.
- No `no_std` core.

## Postgres

Enable the `postgres` feature. The backend adds three tables:

- `quota_budget` - one row per tenant, provider, metric, and window, with
  `used_units`, `held_units`, and overage counters.
- `quota_reservation` - one row per hold, with a partial unique index on
  `(tenant_id, provider_id, metric, idempotency_key)` and an index for TTL
  reclaim.
- `quota_dead_hold` - one row per reclaimed hold, used to return held units
  exactly once.

Reserve is a single transaction: a per-budget advisory lock, a conditional
`UPDATE` that only succeeds while `used + held + units <= limit`, and the hold
insert. Commit and release settle the reservation once; a repeated or late
settlement is a typed no-op. Every statement is parameterized.

Apply `src/postgres/schema.sql` with your migration tool. For local development
and tests, `PostgresQuotaStore::apply_schema` executes the same file.

```rust
use quota_ledger::postgres::PostgresQuotaStore;

let store = PostgresQuotaStore::connect("postgres://user:pass@db/app").await?;
store.apply_schema().await?;
```

`connect` requires TLS. `connect_insecure_for_tests` disables TLS explicitly and
must never be used in production. Connection strings are never stored in the
store or rendered in `Debug`, `Display`, or errors.

The default reservation TTL is five minutes; set it per request with
`ReserveRequest::with_ttl`. Run `PostgresQuotaStore::reclaim_expired` from a
periodic job. Reclaim is idempotent: the hold is settled once, recorded in
`quota_dead_hold` once, and its units are returned once.

## Redis

Enable the `redis` feature. The backend implements the same `QuotaStore` trait
over a caller-supplied `ConnectionManager`, so a service that already runs Redis
can share quota without adding Postgres.

```rust
use quota_ledger::RedisQuotaStore;

let store = RedisQuotaStore::connect("rediss://redis.example:6380/0").await?;
// or wrap a client you already configured:
// let store = RedisQuotaStore::from_manager(manager);
```

`connect` parses the URL but never stores or renders it, and the crate reads no
environment variable and disables no TLS — use `rediss://` in production.

Reserve is one Lua script (`EVALSHA`): the capacity check, the hold write, and
the counters are atomic on the server, so two pods cannot both take the final
unit. Commit and release run a second script that marks the reservation settled
before touching the budget, so a repeated settlement is a no-op.

Keys are tenant-scoped, and provider, metric, and caller keys are
percent-escaped so a `:` cannot forge a key segment:

| Key | Holds |
|---|---|
| `quota:budget:{tenant}:{provider}:{metric}:{window_start_ms}` | limit, used, held, overage, window bounds |
| `quota:res:{tenant}:{reservation_id}` | units, policy, unit cost, expiry, budget key, settlement flag |
| `quota:residx:{reservation_id}` | the reservation key, so `commit`/`release` can settle by id |
| `quota:idem:{tenant}:{provider}:{metric}:{window_start_ms}:{key}` | the reservation an idempotency key produced |
| `quota:index:{tenant}:{provider}:{metric}` | window starts this bucket has used |

Budget keys expire at the window end plus a margin; reservation, idempotency,
and index keys expire with the hold TTL. A reservation that outlives its TTL is
gone, and settling it returns `QuotaError::ReservationNotFound` rather than a
synthetic success.

## Related crates

- [`platform-core`](../platform-core/README.md) - tenant and provider
  identity, consumed here rather than redefined.
- [Workspace README](../../README.md) - package table, status, and reading
  order.

## Upgrading

From an earlier `0.x` release: the guide is
[`MIGRATING.md`](https://github.com/kenule500/Rust-packages/blob/main/MIGRATING.md);
the per-release record is
[`CHANGELOG.md`](https://github.com/kenule500/Rust-packages/blob/main/crates/quota-ledger/CHANGELOG.md).

## License

MIT OR Apache-2.0.
