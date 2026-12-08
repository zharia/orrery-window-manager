# SQLite persistence comparison spike

This spike evaluates `better-sqlite3` 13.2.0 as an implementation of the existing `SceneSessionEpochRepository` port. It is isolated from production packages and follows the SQLite-preferred direction in [ADR-0002](../../docs/decisions/ADR-0002-persistence-candidate.md).

## Configuration

- SQLite journal mode: `WAL`
- SQLite synchronous mode: `FULL`
- Mutations: `BEGIN IMMEDIATE` transactions
- Busy timeout: 5 seconds
- One Node persistence owner; independent repository connections may share the database file

SQLite owns its WAL, locking, transaction and recovery implementation. ORRERY does not write a custom WAL or duplicate SQLite's transaction machinery.

## Verified prototype gates

- Shared repository conformance suite with two independent SQLite connections
- Atomic reserve/retire semantics, duplicate and conflicting requests, stale epoch and no-resurrection rules
- Close/reopen persistence
- SQLite online backup API producing a cold restorable copy
- Acknowledged reserve and retire commits survive child-process `SIGKILL` without a clean close, followed by fresh-process recovery
- Contract and recovery tests are included in the `sqlite-node-spike` CI job

These results establish prototype behaviour for the tested session-epoch workload. They do not establish power-loss durability, target-filesystem behaviour or production deployment readiness.

## Remaining before production integration

- Nix development-shell/native-addon packaging on supported architectures
- Representative persistence workload comparison (latency, memory, disk footprint and write/read mix)
- Backup/restore isolation, retention and migration policy
- Target filesystem and deployment validation
- Explicit review before promoting the adapter into `packages/persistence`

SurrealDB/SurrealKV remains a comparative spike only. Do not introduce a permanent dual-database architecture without a concrete workload and measured requirement. Keep vendor SDKs out of domain contracts and Rust packages.
