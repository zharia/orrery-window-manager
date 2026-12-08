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

## Current limitations

The in-memory adapter uses a process-local mutex. It is neither durable nor coordinated across processes and must not be used to claim restart safety. The Lapin spike is not yet wired to this crate. The AMQP open message still requires a protocol-versioned stable `openRequestId` field before end-to-end idempotency can be implemented.

No storage engine has been selected. The next implementation step is to define and version the session-control wire contract, then inject the store into the server's open path and test failure ordering. A durable adapter follows only after those semantics are exercised against the real service boundary.
