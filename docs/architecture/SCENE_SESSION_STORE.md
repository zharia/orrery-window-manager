# Scene Session Store

## Purpose

The session store fences stale scene-session opens independently of the spatial index, worker queues, and canonical scene state. It stores only the durable high-water mark for each stable scene identity.

## Rust API

The `orrery-session-store` workspace crate exposes:

- `SceneSessionEpochStore`: storage-neutral interface;
- `SceneSessionEpochRecord`: scene ID, highest reserved epoch, and stable open-request ID;
- `ReservationOutcome`: `Reserved`, `Duplicate`, `StaleEpoch`, or `EpochConflict`;
- `SceneSessionStoreError`: invalid input, unavailable store, or corrupt state;
- `InMemorySceneSessionEpochStore`: ephemeral test/development adapter.

## Required semantics

A store implementation must perform comparison and mutation as one linearizable operation across every process sharing the store. Returning `Reserved` means the new record has crossed the implementation's documented durability boundary. The same epoch and same open-request ID returns `Duplicate`; the same epoch with another request ID returns `EpochConflict`; a lower epoch returns `StaleEpoch`.

The service must fail closed on store errors. It must reserve before publishing open success or admitting work. Closing a session does not erase its watermark.

## Current implementation and limitations

The Lapin spatial server is wired to the `SceneSessionEpochStore` trait through dependency injection. Its default constructor still selects `InMemorySceneSessionEpochStore`, so the running spike is explicitly **not restart-safe**. The server does not claim production durability or cross-process linearizability.

Scene-control protocol v3 requires a stable `openRequestId` on open, independent of the AMQP correlation ID. The server reserves before activating the session, echoes the request ID, and distinguishes stale epochs, same-epoch identity conflicts, and store failures. The live Node probe covers same-operation retry and conflicting opens.

The registry also retains a process-local closed-epoch fence: after a scene is closed, that registry will not reopen the same or an older epoch. This volatile lifecycle marker is not represented in the store record. Consequently, a process restart after a completed close cannot yet distinguish that closed reservation from an open whose acknowledgement was lost. This is a known lifecycle gap, not a supported recovery guarantee.

## Next required work

1. Extend the durable record/state machine to represent an epoch as reserved/openable versus retired/closed, without breaking retry after a crash between reservation and open acknowledgement.
2. Add an atomic store operation for retiring the exact active epoch. A stale close must not retire a newer epoch.
3. Add reusable store conformance tests covering reopen after close, crash/reopen, concurrent open/close races, and fail-closed behaviour.
4. Implement and fault-test a durable adapter only after the contract is complete; compare SQLite and other embedded transactional stores against the actual concurrency, durability, backup and deployment requirements.
5. Add startup watermark validation and canonical scene-feed reconciliation before query readiness.

The spatial build protocol remains v2; session-control protocol is v3. No database engine has been selected.
