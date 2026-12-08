# Persistence

Repository ports, storage adapters, migrations, persistence coordinator, ordered mutation queue, coalescing, journal, checkpoints and recovery. Node runtime is the sole database owner. Keep vendor SDKs behind adapters. Ordinary persistence must not block compositor or UI interaction.

## Scene-session epoch authority

The package now defines the Node-owned `SceneSessionEpochRepository` port and `SceneSessionEpochService`. The service handles versioned reserve/retire commands from the transport-neutral Hyrx contract in `@orrery/contracts`.

The repository must atomically reserve a monotonically increasing epoch and atomically retire the exact active epoch. A retired epoch cannot be reopened with the same request identity. These operations are required to commit before the Rust spatial service acknowledges open or close.

`InMemorySceneSessionEpochRepository` is only a single-process test/development adapter. It is not durable and is not a production implementation. The selected persistent backend remains governed by ADR-0002; only the Node runtime may access it. Rust and UI packages consume Hyrx service contracts and must not import database SDKs.

The current package supplies service logic and the repository port; a concrete Hyrx transport binding and production repository adapter remain subsequent integration work.

The package also exports `runSceneSessionEpochRepositoryContract` from `test-support`. Backend adapter tests should pass two independently opened repository instances pointing at the same database to exercise cross-connection reservation and retire/advance races. The suite validates semantic and transactional outcomes; adapter-specific tests must still prove process restart, crash recovery, backup/restore and configured durability.
