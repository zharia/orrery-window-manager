# Persistence

Repository ports, storage adapters, migrations, persistence coordinator, ordered mutation queue, coalescing, journal, checkpoints and recovery. Node runtime is the sole database owner. Keep vendor SDKs behind adapters. Ordinary persistence must not block compositor or UI interaction.

## Scene-session epoch authority

The package now defines the Node-owned `SceneSessionEpochRepository` port and `SceneSessionEpochService`. The service handles versioned reserve/retire commands from the transport-neutral Hyrx contract in `@orrery/contracts`.

The repository must atomically reserve a monotonically increasing epoch and atomically retire the exact active epoch. A retired epoch cannot be reopened with the same request identity. These operations are required to commit before the Rust spatial service acknowledges open or close.

`InMemorySceneSessionEpochRepository` is only a single-process test/development adapter. It is not durable and is not a production implementation. The selected persistent backend remains governed by ADR-0002; only the Node runtime may access it. Rust and UI packages consume Hyrx service contracts and must not import database SDKs.

The current package supplies service logic and the repository port; a concrete Hyrx transport binding and production repository adapter remain subsequent integration work.

### Backend comparison status

The production backend is **not selected**. The embedded SurrealKV spike is a unified-store candidate; the separate SQLite spike in `spikes/sqlite-node` evaluates whether the epoch authority can be implemented with a mature relational transaction engine using the same repository contract. SQLite is configured for WAL and `synchronous=FULL` in the spike; no custom WAL or journal implementation is being written.

The SQLite adapter remains experimental until its CI conformance, durability, crash-recovery, backup/restore, packaging and workload measurements pass. Do not wire either spike into production composition yet, and do not create a permanent dual-store design without an explicit decision.


The package also exports `runSceneSessionEpochRepositoryContract` from `test-support`. Backend adapter tests should pass two independently opened repository instances pointing at the same database to exercise cross-connection reservation and retire/advance races. The suite validates semantic and transactional outcomes; adapter-specific tests must still prove process restart, crash recovery, backup/restore and configured durability.

### Hyrx binding seam

`SceneSessionEpochHyrxBinding` registers the Node service's reserve and retire handlers through the narrow `HyrxRequestReplyEndpoint` port. It is a lifecycle-managed ORRERY adapter seam, not a concrete Hyrx transport implementation. Its tests cover route registration, validation, rollback after partial startup, unregister failure, and cleanup retry.

The handler port carries an authenticated principal ID, Context identity and transport correlation ID. The binding requires an injected authorizer and invokes it before either mutation, so an unauthenticated or unauthorised peer cannot reserve or retire an epoch. The concrete binding must still be supplied by the supported Hyrx runtime and demonstrate that principal/Context metadata is derived from authenticated peer credentials, as well as request/reply correlation, deadline/cancellation behaviour, reconnect semantics, and route removal. Until that exists, the runtime must not register this service as production-ready. The current binding is intentionally transport-agnostic so that the Hyrx implementation can be integrated without contaminating domain or persistence code with transport SDK details.
