# ADR-0022: Node-Owned Scene-Session Epoch Authority

- Status: Accepted
- Date: 2026-12-08
- Related: ADR-0001, ADR-0002, ADR-0014, ADR-0015, ADR-0021

## Context

ADR-0021 establishes monotonic scene-session epochs, stable open request identity, and durable retirement on close. Its initial Rust `SceneSessionEpochStore` abstraction and in-memory adapter prove the state machine, but they do not establish production persistence.

ORRERY already has an explicit ownership boundary: Node/TypeScript owns persistence and canonical domain state; Rust owns native compositor facts and bounded native execution. Hyrx is the standard service boundary. A Rust process must not open SQLite, SurrealDB, SurrealKV, or any other database directly.

The scene-session epoch authority is technical coordination state, but its durability must obey the same ownership boundary. Duplicating a second database inside the Rust spatial server would violate ADR-0001 and create two authorities for session identity.

## Decision

1. **Node owns the authoritative session-epoch repository.** The repository and service live in `packages/persistence` and are owned by the Node runtime.
2. **Rust accesses the authority only through Hyrx.** The Rust spatial service sends versioned reserve and retire commands and awaits explicit outcomes. It never imports a database SDK or opens a database file.
3. **The reserve operation is atomic.** The Node repository compares the current epoch and request identity, then persists the new `Reserved` record in one transaction before returning `reserve`.
4. **The retire operation is atomic.** The Node repository retires the exact current epoch in one transaction before returning `retire`. A stale close cannot retire a newer epoch.
5. **Retry semantics are stable.** The same `openRequestId` at the same `Reserved` epoch returns `duplicate`; a different identity conflicts; a retired epoch returns `retired-epoch`; a higher epoch may supersede the previous record.
6. **Transport correlation is not operation identity.** Hyrx message/correlation IDs are independent of the stable `openRequestId`.
7. **Backend choice remains governed by ADR-0002.** This ADR does not select SurrealDB/SurrealKV or SQLite. The Node repository port must remain vendor-independent.
8. **The in-memory implementations remain test-only.** Neither the Rust `InMemorySceneSessionEpochStore` nor the TypeScript `InMemorySceneSessionEpochRepository` may be presented as restart-safe.

## Hyrx service contract

The transport-neutral command payloads are defined in `@orrery/contracts`:

- `scene.session.epoch.reserve` — contains the versioned `SceneSessionOpenRequest` with scene ID, positive epoch and stable open request ID.
- `scene.session.epoch.retire` — contains scene ID and the exact epoch to retire.
- Each command has a versioned result with an explicit outcome. Broker correlation metadata remains outside the domain request identity.

The Node service logic validates commands and delegates to `SceneSessionEpochRepository`. `SceneSessionEpochHyrxBinding` now defines the lifecycle-managed registration seam and its rollback/cleanup tests. It is not a concrete transport implementation. The binding requires an authorizer and passes authenticated principal, Context and transport-correlation metadata to it before mutation. The actual Hyrx adapter remains responsible for deriving that identity from peer credentials and for authenticated service registration, request/reply correlation, deadlines, duplicate delivery and reconnect behaviour. HyrxMQ documents Node `amqplib` interoperability and implements SASL PLAIN plus per-user operation ACLs, but current evidence does not establish that an AMQP consumer receives a broker-verified publisher principal. The AMQP `user-id` message property must not be trusted as identity unless HyrxMQ explicitly validates it against the authenticated connection. The adapter must prove identity binding through peer credentials, broker-enforced route isolation, or a separately authenticated message envelope before enabling mutations.

A candidate AMQP arrangement is a pair of isolated vhosts: a command vhost where the spatial service is the sole writer and Node is a reader, and a reply vhost where Node is the sole writer and the spatial service is a reader. The service principal can then be derived from the broker-enforced ACL boundary rather than an untrusted message property. This arrangement is only a candidate until the live HyrxMQ probe proves vhost isolation, positive delivery and every negative ACL case. No physical queue name or AMQP-specific routing convention is made canonical by this ADR.

## Failure and ordering requirements

- Node repository failure means Rust must fail the open/close operation closed. It must not fall back to local memory and claim success.
- Rust must not admit scene work before the reserve result is successful.
- Rust must not acknowledge close before the retire result is successful and local admitted work has drained.
- A lost response may be retried with the same stable operation identity; a new AMQP correlation ID must not create a new logical open.
- Node restart must preserve reserved and retired records. Rust restart must re-establish its local active worker state from explicit open/reconciliation, not infer that an old session is still active merely because a reservation exists.
- Node/Hyrx unavailability must not block frame, input, renderer or DRM/KMS paths. It may prevent a scene session from opening or closing successfully.

## Consequences

- Persistence ownership remains singular and consistent with the system architecture.
- Rust session-control code becomes an asynchronous Hyrx client rather than a database adapter.
- Backend migration remains isolated behind the Node repository port.
- Cross-process tests must cover the actual Hyrx service boundary, not only an in-memory Rust trait.

## Deferred work

- Implement the Node repository against the backend selected by ADR-0002.
- Implement the `HyrxRequestReplyEndpoint` port against the supported Hyrx runtime and verify the actual request/reply semantics, authenticated peer metadata, deadlines and reconnect behaviour.
- Replace the Rust server's production use of its synchronous in-memory store with an asynchronous Hyrx authority client. Retain the in-memory store only for isolated unit tests.
- Add Node process-restart, database crash-recovery, Hyrx reconnect, duplicate-delivery and Rust/Node integration tests.
- Add startup reconciliation for reserved/retired epochs and scene feed revisions.
