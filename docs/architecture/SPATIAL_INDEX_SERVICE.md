# Spatial Index Service

## Status

The Rust BVH builder and the AMQP request/reply path are experimental integration work. They are not yet the compositor's production query service, and the broker boundary is not wired into the Smithay frame or input hot paths.

The current proof uses the HyrxMQ AMQP 0-9-1 listener, Lapin 4.13.0 on Rust 1.89, and Node's `amqplib`. The versioned request contract is `spatial.index.build` (protocol v1); replies use `spatial.index.build.result` and preserve the AMQP correlation ID.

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
- Invalid JSON, unknown JSON fields, unsupported protocol versions, oversized payloads and invalid native bounds produce a correlated rejection response when reply properties are present.
- A delivery missing `reply_to` or `correlation_id` is rejected with `requeue=false`; it cannot be answered and must not become a poison-message redelivery loop.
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

## Next work

1. Verify the multi-scene registry unit tests and the live request/reply path in CI.
2. Add protocol tests for invalid bounds, generation zero, unknown fields, malformed JSON, missing AMQP properties and oversized messages.
3. Test worker queue saturation deterministically and document broker prefetch/backpressure interaction.
4. Introduce explicit scene close/drain and session epochs before running the registry persistently.
5. Integrate the transport only behind an asynchronous service boundary; never wait for AMQP or BVH completion in compositor frame/input dispatch.
6. Compare BVH alternatives against representative AABB, ray and frustum workloads before selecting a universal index.
