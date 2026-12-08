# Compositor/Runtime Communication

> **Architecture status:** The bespoke Unix-domain-socket protocol described in the historical implementation notes below is superseded by [ADR-0001](../adr/0001-spatial-interaction-and-hyrx.md). It is not the target architecture and must not be extended into a second permanent IPC system.

## Decision

HyrxCore/HyrxMQ are the sole ORRERY-owned messaging substrate, including communication between the Rust/Smithay compositor and the Node.js runtime. Define typed, versioned Hyrx service contracts for this boundary. HyrxMQ may carry payload data when appropriate; choose bulk-data transfer per workload rather than imposing a references-only rule. Do not add a parallel ORRERY-specific socket framing, envelope, RPC or handshake protocol.

The standard Wayland protocol remains the client-facing protocol for Wayland applications. It is not replaced by Hyrx.

The compositor/runtime boundary remains asynchronous and bounded:

- Rust/Smithay owns native Wayland state, surface and output lifecycle, input acquisition and dispatch, focus/capture enforcement, DRM/KMS and frame scheduling.
- Node.js owns canonical ORRERY identities, domain policy, Context/Workspace semantics, service orchestration and persistence.
- The compositor reports observed native facts and applies validated native commands. It must not block waiting for runtime policy, database access or a broker response in frame, input, DRM or Wayland dispatch hot paths.
- Hyrx work is dispatched asynchronously and translated into bounded native command queues or state updates.
- Transport connectivity is not authorization. Context identity, peer identity, command authorization and routing policy must be independently enforced.
- Hyrx disconnect, broker restart and queue saturation require explicit failure and reconciliation behaviour.

## Traffic classes

The compositor/runtime Hyrx contracts must distinguish:

| Class | Examples | Required semantics |
|---|---|---|
| Continuous state | Pointer pose, hover position, controller pose | Bounded, latest-value/coalescing where valid |
| Discrete transitions | Button/key transitions, grab begin/end, focus changes | Ordered, loss-detectable; never silently coalesced |
| Commands | Activate, move, resize, assign Workspace | Correlated outcome, deadline and explicit idempotency policy |
| Observations | Surface mapped/unmapped, output changed, frame presented | Stable identity, sequence/reconciliation semantics |
| Snapshots | Current surfaces, focus, capture and output state | Authoritative recovery after reconnect |

These classes are semantic requirements, not a prescription for a particular Hyrx wire encoding. Measure the actual Hyrx implementation under representative input and control workloads before fixing queue and latency budgets.

## Migration status

The repository previously implemented a custom versioned Unix-domain-socket transport with a 4-byte big-endian frame prefix, JSON envelopes, hello/welcome negotiation, request correlation, deadlines, bounded queues and Linux SO_PEERCRED verification. Those primitives were tested independently, but the end-to-end Rust/Node endpoint was not completed.

That work is now a migration source, not a competing architecture. Retain useful requirements and tests as Hyrx acceptance criteria; do not extend the custom protocol. Once Hyrx integration provides equivalent identity, authorization, bounded delivery, correlation, backpressure and recovery behaviour, remove the bespoke UDS codec/client/server implementation and its obsolete fixtures.

## Required Hyrx integration evidence

1. A Rust compositor service and Node runtime service exchange typed Hyrx contracts end to end.
2. Peer/service identity and Context-boundary authorization are enforced independently of broker connectivity.
3. Continuous samples demonstrate bounded latency, coalescing and backpressure under pointer/controller-rate load.
4. Discrete input transitions preserve ordering and are detectably lost rather than silently dropped.
5. Commands have explicit correlation, deadlines, idempotency and outcome semantics.
6. Disconnect and broker restart trigger authoritative state reconciliation without unsafe command replay.
7. The compositor remains responsive when the runtime or broker is slow or unavailable.
8. The previous bespoke UDS protocol is removed after the Hyrx path passes equivalent integration tests.

See [ADR-0001: Spatial interaction and Hyrx](../adr/0001-spatial-interaction-and-hyrx.md) for the full architectural decision. The experimental scene-scoped BVH request/reply boundary and its lifecycle limitations are documented in [Spatial Index Service](SPATIAL_INDEX_SERVICE.md).
