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

This initial registry deliberately has **no scene eviction or close operation**. Scene workers remain resident until process shutdown. The hard scene limit prevents unbounded thread and publisher creation, but it also means a long-lived process that encounters eight distinct scenes will reject further new scenes even if earlier scenes are no longer active.

Do not add opportunistic LRU eviction by simply dropping a worker: worker destruction joins its thread, and outstanding completions, published snapshots and readers need an explicit lifecycle contract. Before this registry becomes a persistent service, define:

1. An explicit scene-close protocol and owner/authorization rule.
2. In-flight admission accounting and a drain/cancel policy.
3. Snapshot-reader lifetime semantics during scene retirement.
4. A session epoch so a reopened scene cannot accept stale work from a prior incarnation.
5. A deterministic capacity policy and observable metrics.

A safe first production lifecycle is explicit close plus drain, not time-based eviction. The registry is a proof-of-isolation and boundedness step, not the final lifecycle manager.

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
- Unit tests for independent per-scene publishers, bounded scene admission and invalid registry limits.

Passing these checks establishes interoperability and the tested contract. It does not establish production reliability, authorization, broker restart reconciliation, persistent scene lifecycle, or integration into compositor queries.

## Verification already completed

- Live interop run [25](https://github.com/zharia/orrery-window-manager/actions/runs/48005291181) passed against the pinned HyrxMQ listener, exercising the initial six Node-to-Rust spatial request cases.
- Live interop run [28](https://github.com/zharia/orrery-window-manager/actions/runs/48005762271) passed with 39 server-binary unit tests and all eight initial Node-to-Rust cases, including repeated-generation and regressed-revision rejection.
- Live interop run [30](https://github.com/zharia/orrery-window-manager/actions/runs/48006304305) passed with 40 server-binary unit tests. It also proved malformed-JSON rejection, missing-`reply_to` and missing-`correlation_id` rejection without requeue, and successful processing of a subsequent sentinel request.
- Ordinary CI runs [783](https://github.com/zharia/orrery-window-manager/actions/runs/48005762235) and [785](https://github.com/zharia/orrery-window-manager/actions/runs/48006304137) passed the TypeScript workspace, Rust compositor, and Lapin runtime compatibility jobs.

## Next work

1. Add explicit scene close/drain and session epochs before running the registry persistently.
2. Add deterministic worker-queue saturation tests and test malformed JSON, missing AMQP properties, oversized messages and broker restart/reconciliation.
3. Add malformed raw JSON, missing AMQP properties and oversized-message cases to the live broker contract suite.
4. Introduce authentication/authorization, metrics and a reconnect policy before persistent service operation.
5. Integrate the transport only behind an asynchronous service boundary; never wait for AMQP or BVH completion in compositor frame/input dispatch.
6. Compare BVH alternatives against representative AABB, ray and frustum workloads before selecting a universal index.
