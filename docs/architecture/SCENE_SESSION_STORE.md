# Scene Session Store

## Purpose

The scene-session epoch authority fences stale opens independently of the spatial index, worker queues, and canonical scene state. Node/TypeScript owns the authoritative repository and is the only database owner. Rust spatial services invoke it through Hyrx; Rust never opens a persistence backend.

## Rust test seam

The `orrery-session-store` workspace crate exposes an in-process state-machine seam for unit tests and the Lapin spike. Its synchronous `InMemorySceneSessionEpochStore` is ephemeral only; it is not the production persistence boundary.

## Node repository and service

The `@orrery/persistence` package defines the Node-owned `SceneSessionEpochRepository` port and `SceneSessionEpochService`. It consumes the transport-neutral Hyrx command contracts exported by `@orrery/contracts`. The selected database adapter remains governed by ADR-0002.

The Rust test crate exposes:

- `SceneSessionEpochStore`: storage-neutral interface;
- `SceneSessionEpochRecord`: scene ID, highest reserved epoch, stable open-request ID, and `Reserved`/`Retired` state;
- `ReservationOutcome`: `Reserved`, `Duplicate`, `StaleEpoch`, `EpochConflict`, or `RetiredEpoch`;
- `RetirementOutcome`: exact-epoch `Retired`, idempotent `AlreadyRetired`, `StaleEpoch`, or `EpochNotReserved`;
- `SceneSessionStoreError`: invalid input, unavailable store, or corrupt state;
- `InMemorySceneSessionEpochStore`: ephemeral test/development adapter;
- optional `test-support` feature: reusable `test_support::run_store_contract` checks for reservation, retirement, enumeration, conflicting-open races, and retire-versus-advance races.

## Required semantics

A store implementation must perform comparison and mutation as one linearizable operation across every process sharing the store. Returning `Reserved` means the new record has crossed the implementation's documented durability boundary. The same epoch and same open-request ID returns `Duplicate` only while the record is `Reserved`; the same identity after retirement returns `RetiredEpoch`. The same epoch with another request ID returns `EpochConflict`; a lower epoch returns `StaleEpoch`.

The service must fail closed on store errors. It must reserve before publishing open success or admitting work. Closing a session does not erase its watermark.

## Current implementation and limitations

The Lapin spatial server is wired to the synchronous `SceneSessionEpochStore` test seam through dependency injection. Its default constructor selects `InMemorySceneSessionEpochStore`, so the spike is explicitly **not restart-safe**. This trait is not the production persistence boundary and must not be implemented by opening a database in Rust.

The Node persistence package now defines the repository port, service logic and in-memory test adapter. The versioned Hyrx reserve/retire payloads are defined in `@orrery/contracts`, but the Hyrx transport binding and asynchronous Rust authority client are not yet connected. No durable backend has been selected or implemented.

Scene-control protocol v3 requires a stable `openRequestId` on open, independent of the AMQP correlation ID. The server reserves before activating the session, echoes the request ID, and distinguishes stale epochs, same-epoch identity conflicts, and store failures. The live Node probe covers same-operation retry and conflicting opens.

The store record now includes a lifecycle state: `Reserved` or `Retired`. The in-memory adapter implements atomic `retire(sceneId, sessionEpoch)`; an exact close transitions the record to retired, repeated retirement is idempotent, and a retired epoch cannot be reserved again even with the same `openRequestId`. A strictly higher epoch may replace a retired record. The Lapin registry retires the store record before it removes local admission and drains the worker, so a store failure prevents the close from being acknowledged as successful.

The same semantics are exercised across a simulated registry restart using a shared store instance. This proves the contract at the adapter boundary, not process-crash durability: the current adapter is still in-memory, and no production implementation exists.

## Next required work

1. Bind the Node `SceneSessionEpochService` to the supported Hyrx runtime and implement the asynchronous Rust Hyrx client. Open/close must await the Node authority and fail closed on timeout, disconnect or malformed response.
2. Complete the ADR-0002 persistence evaluation (SurrealDB/SurrealKV versus SQLite) and implement the selected backend behind the Node repository port. Run the reusable conformance suite plus process-restart, crash-recovery, backup/restore and multi-connection tests against it.
3. Add startup watermark validation and canonical scene-feed reconciliation before query readiness.

The spatial build protocol remains v2; session-control protocol is v3. No database engine has been selected.
