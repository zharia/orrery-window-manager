# Spatial Index Service

## Status

The Rust BVH builder and the AMQP request/reply path are experimental integration work. They are not yet the compositor's production query service, and the broker boundary is not wired into the Smithay frame or input hot paths.

The current proof uses the HyrxMQ AMQP 0-9-1 listener, Lapin 4.13.0 on Rust 1.89, and Node's `amqplib`. The versioned request contract is `spatial.index.build` (protocol v1); replies use `spatial.index.build.result` and preserve the AMQP correlation ID. Live CI verifies a valid two-entity BVH build, duplicate-ID rejection, inverted-bounds rejection, generation-zero rejection, unsupported-protocol rejection, unknown-field rejection, repeated-generation rejection and regressed-scene-revision rejection.

## Scene isolation

A spatial BVH snapshot is immutable and belongs to one scene identity, scene revision and index generation. A publisher rejects a snapshot from another scene, a non-increasing generation, or a regressed scene revision.

The AMQP probe therefore uses a bounded `SceneWorkerRegistry`, not one process-global worker/publisher:

- One `SpatialBvhBuildWorker` and publisher per scene ID.
- Maximum eight resident scene workers.
- Four queued builds per scene worker.
- Worker admission is non-blocking. Queue saturation returns `worker_busy`.
- A new scene beyond the configured registry limit returns `scene_capacity_reached`.
- Worker startup and registry failures return explicit rejection codes.
- Worker completion is awaited away from the broker event loop's synchronous path; the response is published with the original correlation ID and the request is acknowledged only after publisher confirmation.

The registry mutex protects only lookup/creation and non-blocking queue admission. It is not held while the BVH is built or while the AMQP response is published.

## Lifecycle limitation

The registry now has an internal explicit close/drain operation. Close atomically removes the worker from admission, marks the scene identity retired, then drops the worker outside the registry mutex. Worker destruction closes its sender and joins the thread after draining every accepted request. Unknown-scene close is a no-op error; repeated close is reported as `scene_already_closed`. A retired scene ID cannot be reused during that registry lifetime.

This is intentionally stricter than opportunistic LRU eviction. Reusing a scene ID with a reset publisher would permit stale requests from the previous incarnation to collide with fresh generations. A future reopen protocol must include a distinct session epoch and bind every request, publisher and query to that epoch. Snapshot values already handed to readers remain valid immutable `Arc` objects; the registry currently exposes no independent reader lease or production query API.

Before persistent service operation, still define:

1. A wire-level scene-close message and owner/authorization rule.
2. Session-epoch allocation and persistence/reconciliation across broker or service restarts.
3. Explicit reader lease semantics if query consumers outlive registry ownership.
4. A deterministic capacity policy and observable lifecycle metrics.

The close/drain method is an internal lifecycle primitive, not yet a production control-plane protocol.

## AMQP failure semantics

- A valid request is validated into the native `SpatialSceneIndexBuildRequest` before worker admission.
- Invalid JSON, unknown JSON fields, unsupported protocol versions, oversized payloads and invalid native bounds produce a correlated rejection response when reply properties are present. The live contract suite explicitly exercises malformed JSON, unknown fields, unsupported protocol v2, inverted bounds and generation zero. A unit test verifies the inclusive 64 MiB payload boundary without allocating an oversized broker message.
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

Passing these checks establishes interoperability and the tested contract. It does not establish production reliability, authorization, broker restart reconciliation, persistent scene lifecycle, or integration into compositor queries.

## Verification already completed

- Live interop run [25](https://github.com/zharia/orrery-window-manager/actions/runs/48005291181) passed against the pinned HyrxMQ listener, exercising the initial six Node-to-Rust spatial request cases.
- Live interop run [28](https://github.com/zharia/orrery-window-manager/actions/runs/48005762271) passed with 39 server-binary unit tests and all eight initial Node-to-Rust cases, including repeated-generation and regressed-revision rejection.
- Live interop run [30](https://github.com/zharia/orrery-window-manager/actions/runs/48006304305) passed with 40 server-binary unit tests. It also proved malformed-JSON rejection, missing-`reply_to` and missing-`correlation_id` rejection without requeue, and successful processing of a subsequent sentinel request.
- Live interop run [33](https://github.com/zharia/orrery-window-manager/actions/runs/48007704724) passed with 43 server/spatial tests, including deterministic bounded-queue overload and close/drain lifecycle. Lapin Tokio/smol, all Node-to-Rust spatial cases and HyrxMQ's Node `amqplib` interoperability gate passed.
- Ordinary CI runs [783](https://github.com/zharia/orrery-window-manager/actions/runs/48005762235) and [785](https://github.com/zharia/orrery-window-manager/actions/runs/48006304137) passed the TypeScript workspace, Rust compositor, and Lapin runtime compatibility jobs.
- Ordinary CI run [794](https://github.com/zharia/orrery-window-manager/actions/runs/48008240795) passed all three jobs, including formatting, Clippy with warnings denied, the full Rust workspace tests, compositor build/Wayland smoke, TypeScript build/typecheck/tests, both Lapin runtime compile profiles and the newly added spatial worker lifecycle/backpressure test suite.

## Next work

1. Expose scene close/drain as a versioned wire control message; then add session epochs so a reopened scene cannot accept stale work from an earlier incarnation.
2. Replace the probe's serial consume/await loop with bounded concurrent delivery handling. Preserve broker prefetch and per-scene queue limits, and prove overload returns a correlated `worker_busy` response without unbounded task creation.
3. Test actual oversized-message transport behaviour and broker restart/reconciliation.
4. Add authentication/authorization, metrics and a reconnect policy before persistent service operation.
5. Integrate the transport only behind an asynchronous service boundary; never wait for AMQP or BVH completion in compositor frame/input dispatch.
6. Compare BVH alternatives against representative AABB, ray and frustum workloads before selecting a universal index.
