# SQLite persistence comparison spike

This spike evaluates `better-sqlite3` 13.2.0 as an implementation of the existing `SceneSessionEpochRepository` port. It is deliberately isolated from production packages.

## Configuration

- SQLite journal mode: `WAL`
- SQLite synchronous mode: `FULL`
- Mutations: `BEGIN IMMEDIATE` transactions
- Busy timeout: 5 seconds
- One Node persistence owner; separate repository connections may share the database file

The adapter uses SQLite's transaction and journal implementation. ORRERY does not implement a WAL.

## Current gates

- Shared repository conformance suite with two independent SQLite connections
- Reserve/retire close and reopen
- SQLite backup API exercised to create a restorable copy
- Acknowledged reserve and retire commits survive SIGKILL without graceful close

## Still required before any production decision

- Backup/restore isolation and verification of source state
- Nix devShell/native-addon packaging on supported architectures
- Workload measurements against the SurrealKV spike (latency, memory, disk footprint); benchmark script has been added and awaits CI execution
- Clear comparison of SQLite's narrow transactional fit against the unified persistence requirements in ADR-0002

Passing this spike does not approve SQLite, SurrealDB, or a dual-store design. Keep vendor SDKs out of domain contracts and production composition until an explicit backend decision.
