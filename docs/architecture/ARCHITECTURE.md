# Architecture and Separation of Duties

## Execution domains

1. Rust/Smithay native Wayland compositor.
2. TypeScript/Node.js Information Environment Runtime.
3. React/TypeScript Strategic Interface with an explicit Presentation Engine boundary; WebGPU preferred for accelerated rendering subject to Linux validation.
4. Embedded database owned exclusively by Node.

Normative companion documents: [Project Scope](PROJECT_SCOPE.md), [Frame Lifecycle](FRAME_LIFECYCLE.md), [Configuration Architecture](CONFIGURATION_ARCHITECTURE.md), [Extension Architecture](EXTENSION_ARCHITECTURE.md), [Presentation Engine](PRESENTATION_ENGINE.md), [Scene Graph Model](SCENE_GRAPH_MODEL.md), [LOD and Visibility](LOD_AND_VISIBILITY.md), [Scene Paging and Resources](SCENE_PAGING_AND_RESOURCES.md).

## Rust compositor owns native execution

Owns Wayland protocol server/state, XWayland, DRM/KMS, outputs, input devices, event dispatch, surfaces, buffers/DMA-BUF, native window geometry, keyboard/pointer focus, frame scheduling and presentation, basic fallback window policy.

Rust MUST NOT own canonical application/project/document ontology, semantic graph, embeddings, information-space registry, contextual/sheaf model, transformation registry, session database or high-level strategic navigation/layout intelligence.

Compositor receives resolved commands (focus surface, move window, set output) and reports native facts/capabilities. It does not interpret semantic intent. No synchronous IPC, database or Node dependency in frame/input paths. Rendering consumes prepared native state and performs no domain discovery.

## Node.js runtime owns information semantics

Owns stable ORRERY identity/lifecycle, ontology and validation, information-space registry, relationships/provenance/confidence, context operations, transformations, geometry/layout policy, semantic graph traversal, optional embedding adapters, high-level navigation/focus intent, native-handle reconciliation, sessions/bookmarks, persistence coordination, configuration validation and protocol orchestration.

Node MUST NOT own Wayland protocol implementation, DRM/KMS, libinput, surface buffer lifecycle, frame scheduling or input dispatch. It is authoritative domain-state owner while running; database is durable storage. On restart it reconstructs consistent state and reconciles compositor facts.

Expensive graph, projection, layout and scene preparation work uses bounded asynchronous workers with immutable/versioned inputs, cancellation where meaningful and stale-result rejection. The runtime exposes prepared, revisioned view models. Presentation preparation is logically separate from domain truth and may be packaged as internal modules initially.

## Presentation Engine boundary

The Presentation Engine derives renderer-neutral scene snapshots from canonical runtime projections. It owns logical scene construction, LOD, visibility/culling policy, presentation layout coordination, paging demand, resource-demand metadata, transitions and derived presentation caches. It does not own entity identity, semantic truth, durable session state or renderer-specific GPU objects.

Keep three models distinct:
- canonical information model (runtime-owned);
- presentation scene graph (derived, immutable, revisioned);
- render graph (renderer/backend-owned GPU passes and resources).

Scene hierarchy, adjacency, visibility and omission MUST NOT be interpreted as semantic relationships or domain absence. Every scene node maps explicitly to canonical entity/representation references; aggregates declare membership. Multiple views may have independent scene snapshots while sharing canonical identity.

## React strategic UI owns interaction and presentation

Owns visual composition, controls, accessibility, transient interaction state, view/camera state and animation. It consumes prepared scene snapshots and runtime events, then sends typed commands. It MUST NOT build canonical truth, mutate the database, or run unbounded domain traversal, blocking IPC/storage, layout solves or resource preparation during render/frame callbacks.

The renderer compiles scene descriptions into backend resources. Backend-specific handles never leak into canonical contracts or persisted scene descriptions. WebGPU remains preferred pending host/driver validation; fallback/reduced modes are required.

## Database boundary

Initial candidate: embedded SurrealDB/SurrealKV. Only Node opens it. Domain packages use repository ports, not vendor SDK types. Validate packaging, recovery, graph/vector semantics, memory and query/write performance. Database is not live geometry, scene cache or compositor state store. Transient scene pages/GPU resources are rebuildable.

## IPC

Compositor ↔ Node: versioned typed Unix-domain-socket commands/events/acks/errors/snapshots, correlation IDs, monotonic sequence, bounded queues, backpressure, reconnect, capability negotiation, reconciliation and idempotency where appropriate.

UI ↔ Node: separately versioned client protocol. It carries typed view requests, prepared scene snapshots/deltas, selection mappings, commands and acknowledgements. Never expose database queries or internal object graphs as UI protocol. Snapshot revisions and request generations support stale-result rejection.

## Outputs and coordinate frames

Information-space/world coordinates are independent of output physical pixels. Distinguish world, region, output-logical, output-physical, viewport and surface frames. Conversions are explicit and tested. Output hotplug, scale, rotation, resolution and refresh changes must not mutate canonical entity identity or semantic relationships. Large-world CPU calculations may use double precision; GPU coordinates may be camera-relative/local precision after explicit rebasing. Outputs schedule/present independently where backend capabilities allow.

## Configuration and extensions

Configuration is divided into system settings, user preferences, environment configuration, session state and ephemeral UI state. Schemas are versioned; candidate snapshots are validated before atomic activation; invalid reload retains the last known-good snapshot.

Extension/provider boundaries are designed but the public plugin runtime is deferred. Third-party code is not implicitly trusted. Extensions receive versioned contracts and explicitly granted capabilities; they never open the database or bypass ontology/provenance governance.

## Failure behaviour

Node exits: compositor continues basic desktop. Database unavailable: runtime signals degraded persistence and retries safely. UI exits: compositor/runtime continue; UI reconnects and requests snapshot. IPC disconnect: reconnect/reconcile. WebGPU unavailable: fallback renderer or reduced mode. Scene preparation failure retains last valid snapshot where safe and surfaces degraded/loading state; paging/resource allocation failure falls back to lower LOD/reduced concurrency. Extension failure cannot compromise compositor operation or canonical state.

## Threading and UI host

Node workers are for expensive independent graph/layout/compatibility/projection/scene preparation work, not one worker per package. Use immutable/versioned inputs and reject stale results. Do not assume Linux WebView exposes WebGPU; M006 compares host strategies for drivers, focus, accessibility, GPU lifecycle, memory, packaging and tests.
