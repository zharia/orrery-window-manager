# Scene Session Store

## Purpose

The session store fences stale scene-session opens independently of the spatial index, worker queues, and canonical scene state. It stores only the durable high-water mark for each stable scene identity.

## Rust API

The `orrery-session-store` workspace crate exposes:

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

The Lapin spatial server is wired to the `SceneSessionEpochStore` trait through dependency injection. Its default constructor still selects `InMemorySceneSessionEpochStore`, so the running spike is explicitly **not restart-safe**. The server does not claim production durability or cross-process linearizability.

Scene-control protocol v3 requires a stable `openRequestId` on open, independent of the AMQP correlation ID. The server reserves before activating the session, echoes the request ID, and distinguishes stale epochs, same-epoch identity conflicts, and store failures. The live Node probe covers same-operation retry and conflicting opens.

The store record now includes a lifecycle state: `Reserved` or `Retired`. The in-memory adapter implements atomic `retire(sceneId, sessionEpoch)`; an exact close transitions the record to retired, repeated retirement is idempotent, and a retired epoch cannot be reserved again even with the same `openRequestId`. A strictly higher epoch may replace a retired record. The Lapin registry retires the store record before it removes local admission and drains the worker, so a store failure prevents the close from being acknowledged as successful.

The same semantics are exercised across a simulated registry restart using a shared store instance. This proves the contract at the adapter boundary, not process-crash durability: the current adapter is still in-memory, and no production implementation exists.

## Next required work

1. Run the reusable conformance suite against each future adapter and extend it with adapter-specific crash/reopen and fail-closed fault injection.
2. Implement and fault-test a durable adapter only after comparing SQLite and other embedded transactional stores against actual concurrency, durability, backup and deployment requirements.
3. Add startup watermark validation and canonical scene-feed reconciliation before query readiness.

The spatial build protocol remains v2; session-control protocol is v3. No database engine has been selected.
