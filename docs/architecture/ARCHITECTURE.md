# Architecture and Separation of Duties

## Execution domains

1. Rust/Smithay native Wayland compositor.
2. TypeScript/Node.js Information Environment Runtime.
3. React/TypeScript Strategic Interface; WebGPU preferred for accelerated visualisation.
4. Embedded database owned exclusively by Node.

Normative companion documents: [Project Scope](PROJECT_SCOPE.md), [Frame Lifecycle](FRAME_LIFECYCLE.md), [Configuration Architecture](CONFIGURATION_ARCHITECTURE.md), [Extension Architecture](EXTENSION_ARCHITECTURE.md).

## Rust compositor owns native execution

Owns Wayland protocol server/state, XWayland, DRM/KMS, outputs, input devices, event dispatch, surfaces, buffers/DMA-BUF, native window geometry, keyboard/pointer focus, frame scheduling and presentation, basic fallback window policy.

Rust MUST NOT own canonical application/project/document ontology, semantic graph, embeddings, information-space registry, contextual/sheaf model, transformation registry, session database or high-level strategic navigation/layout intelligence.

Compositor receives resolved commands (focus surface, move window, set output) and reports native facts/capabilities. It does not interpret semantic intent. No synchronous IPC, database or Node dependency in frame/input paths. Rendering consumes prepared native state and performs no domain discovery.

## Node.js runtime owns information semantics

Owns stable ORRERY identity/lifecycle, ontology and validation, information-space registry, relationships/provenance/confidence, context operations, transformations, geometry/layout policy, semantic graph traversal, optional embedding adapters, high-level navigation/focus intent, native-handle reconciliation, sessions/bookmarks, persistence coordination, configuration validation and protocol orchestration.

Node MUST NOT own Wayland protocol implementation, DRM/KMS, libinput, surface buffer lifecycle, frame scheduling or input dispatch. It is authoritative domain-state owner while running; database is durable storage. On restart it reconstructs consistent state and reconciles compositor facts.

Expensive graph, projection and layout work uses bounded asynchronous workers with immutable/versioned inputs, cancellation where meaningful and stale-result rejection. Runtime publishes prepared, revisioned view models; the UI does not query domain storage to build its own truth.

## React strategic UI owns presentation

Owns visual composition, controls, spatial/graph/hierarchy/temporal rendering, transient interaction state, animation and accessibility. MUST NOT generate canonical IDs, mutate database, own authoritative relationships or invent transformation results. It requests typed commands and consumes snapshots/events.

The UI maintains a client projection of runtime state. Rendering consumes prepared state and must not perform blocking IPC, database/network work, unbounded graph traversal or expensive transformation. Asynchronous layout/resource preparation is scheduled outside render callbacks. Visual tokens distinguish semantic encoding from decorative theme. Reduced-motion settings preserve destination, focus and context cues.

## Database boundary

Initial candidate: embedded SurrealDB/SurrealKV. Only Node opens it. Domain packages use repository ports, not vendor SDK types. Validate packaging, recovery, graph/vector semantics, memory and query/write performance. Database is not live geometry engine or compositor state store.

## IPC

Compositor ↔ Node: versioned typed Unix-domain-socket commands/events/acks/errors/snapshots, correlation IDs, monotonic sequence, bounded queues, backpressure, reconnect, capability negotiation, reconciliation and idempotency where appropriate.

UI ↔ Node: separately versioned client protocol. Never expose database queries or internal object graphs as UI protocol.

## Outputs and coordinate frames

Information-space/world coordinates are independent of output physical pixels. Distinguish world, region, output-logical, output-physical, viewport and surface frames. Conversions are explicit and tested. Output hotplug, scale, rotation, resolution and refresh changes must not mutate canonical entity identity or semantic relationships. Outputs schedule/present independently where backend capabilities allow.

## Configuration and extensions

Configuration is divided into system settings, user preferences, environment configuration, session state and ephemeral UI state. Schemas are versioned; candidate snapshots are validated before atomic activation; invalid reload retains the last known-good snapshot.

Extension/provider boundaries are designed but the public plugin runtime is deferred. Third-party code is not implicitly trusted. Extensions receive versioned contracts and explicitly granted capabilities; they never open the database or bypass ontology/provenance governance.

## Failure behaviour

Node exits: compositor continues basic desktop. Database unavailable: runtime signals degraded persistence and retries safely. UI exits: compositor/runtime continue; UI reconnects and requests snapshot. IPC disconnect: reconnect/reconcile. WebGPU unavailable: fallback renderer or reduced mode. Extension failure cannot compromise compositor operation or canonical state.

## Threading and UI host

Node workers are for expensive independent graph/layout/compatibility/projection work, not one worker per package. Use immutable/versioned inputs and reject stale results. Do not assume Linux WebView exposes WebGPU; M006 compares host strategies for drivers, focus, accessibility, GPU lifecycle, memory, packaging and tests, then records decision in ADR.
