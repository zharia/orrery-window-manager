# Architecture and Separation of Duties

## Execution domains

1. Rust/Smithay native Wayland compositor.
2. TypeScript/Node.js Information Environment Runtime.
3. React/TypeScript Strategic Interface; WebGPU preferred for accelerated visualisation.
4. Embedded database owned exclusively by Node.

## Rust compositor owns native execution

Owns Wayland protocol server/state, XWayland, DRM/KMS, outputs, input devices, event dispatch, surfaces, buffers/DMA-BUF, native window geometry, keyboard/pointer focus, frame scheduling and presentation, basic fallback window policy.

Rust MUST NOT own canonical application/project/document ontology, semantic graph, embeddings, information-space registry, contextual/sheaf model, transformation registry, session database or high-level strategic navigation/layout intelligence.

Compositor receives resolved commands (focus surface, move window, set output) and reports native facts/capabilities. It does not interpret semantic intent. No synchronous IPC, database or Node dependency in frame/input paths.

## Node.js runtime owns information semantics

Owns stable ORRERY identity/lifecycle, ontology and validation, information-space registry, relationships/provenance/confidence, context operations, transformations, geometry/layout policy, semantic graph traversal, optional embedding adapters, high-level navigation/focus intent, native-handle reconciliation, sessions/bookmarks, persistence coordination and protocol orchestration.

Node MUST NOT own Wayland protocol implementation, DRM/KMS, libinput, surface buffer lifecycle, frame scheduling or input dispatch. It is authoritative domain-state owner while running; database is durable storage. On restart it reconstructs consistent state and reconciles compositor facts.

## React strategic UI owns presentation

Owns visual composition, controls, spatial/graph/hierarchy/temporal rendering, transient interaction state, animation and accessibility. MUST NOT generate canonical IDs, mutate database, own authoritative relationships or invent transformation results. It requests typed commands and consumes snapshots/events.

## Database boundary

Initial candidate: embedded SurrealDB/SurrealKV. Only Node opens it. Domain packages use repository ports, not vendor SDK types. Validate packaging, recovery, graph/vector semantics, memory and query/write performance. Database is not live geometry engine or compositor state store.

## IPC

Compositor ↔ Node: versioned typed Unix-domain-socket commands/events/acks/errors/snapshots, correlation IDs, monotonic sequence, bounded queues, backpressure, reconnect, capability negotiation, reconciliation and idempotency where appropriate.

UI ↔ Node: separately versioned client protocol. Never expose database queries or internal object graphs as UI protocol.

## Failure behaviour

Node exits: compositor continues basic desktop. Database unavailable: runtime signals degraded persistence and retries safely. UI exits: compositor/runtime continue; UI reconnects and requests snapshot. IPC disconnect: reconnect/reconcile. WebGPU unavailable: fallback renderer or reduced mode.

## Threading and UI host

Node workers are for expensive independent graph/layout/compatibility/projection work, not one worker per package. Use immutable/versioned inputs and reject stale results. Do not assume Linux WebView exposes WebGPU; M006 compares host strategies for drivers, focus, accessibility, GPU lifecycle, memory, packaging and tests, then records decision in ADR.
