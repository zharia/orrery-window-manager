# Spatial Index Service

## Status

The Rust BVH builder and the AMQP request/reply path are experimental integration work. They are not yet the compositor's production query service, and the broker boundary is not wired into the Smithay frame or input hot paths.

The current proof uses the `orrery.spatial.requests` queue on the HyrxMQ AMQP 0-9-1 listener, Lapin 4.13.0 on Rust 1.89, and Node's `amqplib`. The versioned request contract is protocol v2. A scene owner must first send `spatial.scene.open` with a unique `sessionEpoch`; every `spatial.index.build` request carries that same epoch. `spatial.scene.close` retires the exact epoch and drains accepted builds. Build replies use `spatial.index.build.result`; lifecycle replies use the corresponding `.result` message type, and all preserve the AMQP correlation ID. Protocol v1 is not accepted by this spike. Live CI verifies a valid two-entity BVH build, duplicate-ID rejection, inverted-bounds rejection, generation-zero rejection, unsupported-protocol rejection, unknown-field rejection, repeated-generation rejection and regressed-scene-revision rejection.

## Scene isolation

A spatial BVH snapshot is immutable and belongs to one scene identity, scene revision and index generation. A publisher rejects a snapshot from another scene, a non-increasing generation, or a regressed scene revision.

The AMQP probe therefore uses a bounded `SceneWorkerRegistry`, not one process-global worker/publisher:

- One active session epoch per scene ID.
- One `SpatialBvhBuildWorker` and publisher per active scene ID, created lazily on the first build.
- Maximum eight resident scene workers.
- Four queued builds per scene worker.
- Worker admission is non-blocking. Queue saturation returns `worker_busy`.
- A new scene beyond the configured registry limit returns `scene_capacity_reached`.
- Worker startup and registry failures return explicit rejection codes.
- Worker completion is awaited away from the broker event loop's synchronous path; the response is published with the original correlation ID and the request is acknowledged only after publisher confirmation.

The registry mutex protects session validation, lookup/creation and non-blocking queue admission. It is not held while the BVH is built or while the AMQP response is published. `spatial.scene.open` is idempotent for the already-active epoch but cannot replace another active epoch. Builds without an opened session are rejected; a mismatched epoch is rejected as `stale_session_epoch`.

## Lifecycle limitation

The registry exposes versioned `spatial.scene.open` and `spatial.scene.close` control messages. The scene owner supplies a positive, monotonically increasing numeric `sessionEpoch` per scene; the same epoch is mandatory on every build request. The owner must persist the counter across restarts and never reset it. Open is idempotent for the active epoch, refuses a competing active epoch, and refuses an epoch already retired during this process lifetime. Close must match the active epoch, removes it from admission, marks the scene as closing, then drops the worker outside the registry mutex. Worker destruction closes its sender and joins the thread after draining accepted builds. New opens are refused while that drain is in progress. A subsequent incarnation may reuse the scene ID only with a different epoch.

The epoch is a per-scene monotonic integer, not an ephemeral per-process counter. The authoritative scene owner must allocate it durably and persist it with lifecycle state; otherwise a broker/service restart could forget the latest value and accept an old token again. The current spike keeps active sessions and the latest epoch per scene in memory only. It bounds active sessions to eight and remembers at most 1,024 distinct scene identities (128 times the active-scene limit); after that it refuses new scene identities rather than growing lifecycle history without bound. It does not yet implement restart persistence or authoritative ownership. Snapshot values already handed to readers remain valid immutable `Arc` objects; the registry currently exposes no independent reader lease or production query API.

Before persistent service operation, still define:

1. Authentication/authorization for the scene owner allowed to open and close sessions.
2. Durable epoch generation and reconciliation across broker/service restarts.
3. Explicit reader lease semantics if query consumers outlive registry ownership.
4. Observable lifecycle and overload metrics.

The wire lifecycle is now exercised in the spike, but it is not yet an authenticated or restart-durable production control plane.

## AMQP failure semantics

- A valid request is validated into the native `SpatialSceneIndexBuildRequest` before worker admission.
- Invalid JSON, unknown JSON fields, unsupported protocol versions, oversized payloads and invalid native bounds produce a correlated rejection response when reply properties are present. The live contract suite explicitly exercises malformed JSON, unknown fields, unsupported protocol v3, inverted bounds and generation zero. A unit test verifies the inclusive 64 MiB payload boundary without allocating an oversized broker message.
- A delivery missing `reply_to` or `correlation_id` is rejected with `requeue=false`; it cannot be answered and must not become a poison-message redelivery loop. Live CI sends both malformed-property variants and then a correlated sentinel request, proving that the poison deliveries were not requeued ahead of it.
- A request is acknowledged only after its response publish receives broker confirmation. If publication fails, the delivery remains unacknowledged and channel/connection recovery is left to the broker/client.
- Queue saturation is a normal overload outcome, not a reason to block the compositor or grow memory without bound.

## Verification

The live CI workflow builds HyrxMQ from a pinned commit and verifies:
- Lapin Tokio and smol publish/consume/correlation/ack round trips.
- Node `amqplib` publisher confirms, consumption and unroutable-message handling.
- Node-to-Rust spatial request/reply through the live broker.
- A valid two-entity build and deterministic duplicate-entity rejection.
- Unit tests for independent per-scene publishers, bounded scene admission, invalid registry limits, close/drain of admitted work and permanent retirement of a closed scene identity.
- A deterministic worker backpressure test holds one build active, fills the bounded queue, and verifies the next submission receives `QueueFull`.
- A delivery-grouping unit test verifies same-scene messages retain their relative order while different scenes form independent concurrent groups.
- The live client submits open/build/close for one scene without waiting between publishes and verifies the responses arrive in lifecycle order.
- TypeScript contract tests cover protocol v2 build envelopes, positive safe-integer session epochs, and scene open/close control messages.

AMQP delivery processing uses prefetch eight and bounded batches of up to eight. It waits for the first delivery, then polls only immediately-ready deliveries to fill the batch; it never waits for a full batch, because request/reply publishers may wait for each response before publishing the next request. Each batch is grouped by validated scene ID in first-seen order; messages for one scene execute in broker-delivery order, while independent scene groups execute concurrently. The server waits for all groups in the current batch before consuming the next, preserving per-scene order across batch boundaries. Requests without a valid scene identity are handled independently.

Same-scene builds are admitted synchronously in broker order. Their completion receivers and original deliveries are retained in a bounded pending deque, capped at one active build plus the worker's four queued slots (five pending requests per scene). A request beyond that allowance, or rejected by the native worker queue, receives a correlated `worker_busy` response. No additional task is spawned per build. Pending results are published and acknowledged in admission order, regardless of worker completion timing.

Every non-build delivery is an ordering barrier. In particular, `close` first flushes all preceding build results through broker confirmation, then closes and drains the scene worker, then publishes the close response. Thus a close response cannot overtake a build response. Pending results are also flushed at the end of each scene group. Independent scenes remain concurrent.

The native worker queue's deterministic backpressure test remains useful, but does not alone prove broker-facing saturation. Live HyrxMQ run [62](https://github.com/zharia/orrery-window-manager/actions/runs/48015722354) passed an eight-build same-scene burst between open and close, requiring at least one correlated `worker_busy`. The strengthened live probe records reply arrival order and asserts that every build response precedes the close response; live runs [63](https://github.com/zharia/orrery-window-manager/actions/runs/48016200943) and [64](https://github.com/zharia/orrery-window-manager/actions/runs/48016826788) passed `SPATIAL_SAME_SCENE_FIFO`, `SPATIAL_SAME_SCENE_BOUNDED_ADMISSION`, `SPATIAL_SAME_SCENE_CLOSE_BARRIER`, the complete spatial contract and `NODE_INTEROP`. Ordinary CI [829](https://github.com/zharia/orrery-window-manager/actions/runs/48016200997) and [830](https://github.com/zharia/orrery-window-manager/actions/runs/48016826448) passed all three jobs; CI 830 also verifies the pending-admission limit at, below and above its boundary. This proves the observed live burst and response-order contract, though a deterministic test gate is still needed to force worker saturation independently of scheduler timing.

Passing these checks establishes interoperability and the tested contract. It does not establish production reliability, authorization, durable epoch reconciliation across restarts, overload handling through a persistent broker consumer, or integration into compositor queries.

## Verification already completed

- Live interop run [25](https://github.com/zharia/orrery-window-manager/actions/runs/48005291181) passed against the pinned HyrxMQ listener, exercising the initial six Node-to-Rust spatial request cases.
- Live interop run [28](https://github.com/zharia/orrery-window-manager/actions/runs/48005762271) passed with 39 server-binary unit tests and all eight initial Node-to-Rust cases, including repeated-generation and regressed-revision rejection.
- Live interop run [30](https://github.com/zharia/orrery-window-manager/actions/runs/48006304305) passed with 40 server-binary unit tests. It also proved malformed-JSON rejection, missing-`reply_to` and missing-`correlation_id` rejection without requeue, and successful processing of a subsequent sentinel request.
- Live interop run [33](https://github.com/zharia/orrery-window-manager/actions/runs/48007704724) passed with 43 server/spatial tests, including deterministic bounded-queue overload and close/drain lifecycle. Lapin Tokio/smol, all Node-to-Rust spatial cases and HyrxMQ's Node `amqplib` interoperability gate passed.
- Live interop run [51](https://github.com/zharia/orrery-window-manager/actions/runs/48010608273) passed against the pinned HyrxMQ listener with protocol v2. It exercised scene open, a valid build carrying epoch 1, stale epoch 2 rejection, scene close/drain, all previous malformed/invalid request cases, Lapin Tokio/smol round trips and HyrxMQ's Node `amqplib` gate.
- Live interop run [54](https://github.com/zharia/orrery-window-manager/actions/runs/48011159250) passed the bounded eight-delivery handler and four independent scene open/build/close sequences. The Node/Rust spatial contract and HyrxMQ Node interoperability gates passed.
- Live interop run [56](https://github.com/zharia/orrery-window-manager/actions/runs/48012514423) exposed a request/reply deadlock in the first batching implementation: it waited for eight deliveries even when the publisher awaited each response. The consumer now uses `futures_lite::future::poll_once` to drain only already-ready deliveries after the first, then processes the bounded batch. The correction passed live HyrxMQ run [57](https://github.com/zharia/orrery-window-manager/actions/runs/48012895041) and ordinary CI [823](https://github.com/zharia/orrery-window-manager/actions/runs/48012894902). The live client verified same-scene open/build/close FIFO, four independent scene sessions, all protocol cases and Node `amqplib` interoperability.
- Ordinary CI run [817](https://github.com/zharia/orrery-window-manager/actions/runs/48010608247) passed all three jobs: TypeScript build/typecheck/tests, Rust formatting/Clippy/full workspace tests/compositor Wayland smoke, and Lapin Tokio/smol compilation plus all 47 server/spatial tests.
- Ordinary CI runs [783](https://github.com/zharia/orrery-window-manager/actions/runs/48005762235) and [785](https://github.com/zharia/orrery-window-manager/actions/runs/48006304137) passed the TypeScript workspace, Rust compositor, and Lapin runtime compatibility jobs.
- Ordinary CI run [794](https://github.com/zharia/orrery-window-manager/actions/runs/48008240795) passed all three jobs, including formatting, Clippy with warnings denied, the full Rust workspace tests, compositor build/Wayland smoke, TypeScript build/typecheck/tests, both Lapin runtime compile profiles and the newly added spatial worker lifecycle/backpressure test suite.

## Next work

1. Add a deterministic worker-completion gate to the broker-facing service tests, so the active build and bounded queue can be held full on demand; prove correlated `worker_busy` and the close drain barrier without scheduler-timing assumptions.
2. Add a failure-path test for a broker publish-confirmation failure while pending builds exist; unconfirmed deliveries must remain unacknowledged and recover through broker redelivery.
3. Persist/restore authoritative session epochs and reconcile active scenes after broker/service restart.
4. Test actual oversized-message transport behaviour and broker restart/reconciliation.
5. Add authentication/authorization, metrics and a reconnect policy before persistent service operation.
6. Integrate the transport only behind an asynchronous service boundary; never wait for AMQP or BVH completion in compositor frame/input dispatch.
7. Compare BVH alternatives against representative AABB, ray and frustum workloads before selecting a universal index.


### Full-capacity worker backpressure verification

The worker-level saturation test now uses a deterministic completion gate: generation 1 is held active while four additional requests fill the configured sync_channel queue. A sixth submission must return QueueFull. The test releases the gate before assertions and verifies that all five accepted generations complete in FIFO order. This establishes the actual configured capacity (one active plus four queued), rather than merely testing a one-slot queue.

Ordinary CI [831](https://github.com/zharia/orrery-window-manager/actions/runs/48017870765) passed all three jobs, including the Rust compositor workspace, TypeScript workspace, Lapin runtime profiles and 49 spatial-server/spatial tests. Live HyrxMQ run [65](https://github.com/zharia/orrery-window-manager/actions/runs/48017870707) passed the complete Node/Rust spatial contract, same-scene FIFO, bounded worker_busy rejection, close response barrier and Node amqplib interoperability. The broker-facing eight-build burst remains a live integration test; the deterministic gate directly controls the native worker, not the AMQP broker scheduler.


### Deterministic broker-admission saturation

The server test suite now exercises the broker adapter's actual build-admission function with synthetic Lapin deliveries and a gated native worker. It opens a scene, admits one active build plus four queued builds, then submits a sixth delivery. The sixth is rejected as worker_busy while retaining its original correlation ID. The gate is released before assertions, and all five accepted completion receivers are checked in generation order. This proves deterministic saturation at the AMQP-to-worker admission boundary without depending on broker scheduling or build-speed races.

CI [834](https://github.com/zharia/orrery-window-manager/actions/runs/48018453998) passed all three jobs; the spatial server suite now contains 50 passing tests. Live HyrxMQ run [68](https://github.com/zharia/orrery-window-manager/actions/runs/48018453861) passed the full spatial contract, same-scene FIFO, bounded worker_busy response, close barrier, and Node amqplib interoperability.


## Durable session epoch recovery contract

ADR-0021 now defines restart fencing without making derived spatial state durable. The authoritative scene/session owner allocates positive monotonic epochs; the spatial service records the highest accepted reservation. Each logical open carries a stable openRequestId, reused across retries independently of the AMQP correlation ID.

The durable reservation operation is atomic and linearizable per scene. A first or higher epoch reserves; the same epoch plus the same openRequestId is an idempotent retry; the same epoch with another request ID is a conflict; lower epochs are stale. Reservation durability precedes the opened response and build admission. Close does not erase the watermark.

A process restart restores no active sessions and no queryable BVH snapshots. The owner must reopen and reconcile the canonical scene feed; only a complete index for the reconciled revision becomes queryable. This prevents accidental resurrection of a pre-crash worker or stale snapshot.

The transport-neutral TypeScript contract is in packages/contracts/src/scene-session.ts. It validates open requests and durable watermark records and exposes a pure reservation decision function. The function deliberately does not claim atomicity: the eventual persistence adapter must serialize the decision and durable write as one operation.

No storage engine has been selected. SQLite, RocksDB, filesystem records and remote databases remain candidates; the adapter decision requires crash-consistency, locking, backup/restore and deployment analysis. The current Lapin spike remains in-memory and is not restart-safe. Protocol integration of openRequestId, durable storage, startup reconciliation and query-readiness gating remain outstanding.
