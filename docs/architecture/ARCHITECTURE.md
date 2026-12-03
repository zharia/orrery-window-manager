# Architecture and Separation of Duties

## Governing design principles

[Design Principles](DESIGN_PRINCIPLES.md) and [Context and Execution Model](CONTEXT_EXECUTION_MODEL.md) are normative for ontology and cross-system consistency. Context is a persistent logical execution/resource grouping; Environment is functional composition; Workspace is spatial arrangement and interaction. A Workspace may present application instances from multiple Contexts, and a Context may be represented across multiple Workspaces. Entity and typed-relationship primitives support them. Information-space families are analytical views, not additional primary desktop containers. Applications remain autonomous functionality providers.

## Execution domains

1. Rust/Smithay native Wayland compositor.
2. TypeScript/Node.js Information Environment Runtime.
3. React/TypeScript Strategic Interface with an explicit Presentation Engine boundary; Three.js is the preferred candidate for spatial rendering, subject to M006 validation; WebGPU is preferred where supported.
4. Embedded database owned exclusively by Node.

Normative companion documents: Project Scope, Frame Lifecycle, Configuration Architecture, Extension Architecture, Presentation Engine, Scene Graph Model, LOD and Visibility, Scene Paging and Resources.

## Rust compositor owns native execution

Owns Wayland protocol server/state, XWayland, DRM/KMS, outputs, input devices, event dispatch, surfaces, buffers/DMA-BUF, native window geometry, keyboard/pointer focus, frame scheduling and presentation, basic fallback window policy.

Rust MUST NOT own canonical application/project/document ontology, semantic graph, embeddings, information-space registry, contextual/sheaf model, transformation registry, session database or high-level strategic navigation/layout intelligence.

Compositor receives resolved commands (focus surface, move window, set output) and reports native facts/capabilities. It does not interpret semantic intent. No synchronous IPC, database or Node dependency in frame/input paths. Rendering consumes prepared native state and performs no domain discovery.

## Node.js runtime owns information semantics

Owns stable ORRERY entity identity/lifecycle, typed relationships and provenance, Context/Environment/Workspace domain semantics, ApplicationInstance-to-Context affinity, Context execution policy, analytical view and transformation registries, geometry/layout policy, navigation intent, native-handle reconciliation, sessions/bookmarks, persistence coordination, configuration validation and protocol orchestration. Information-space families are typed analytical models over entities and relationships, not competing primary containers.

Node MUST NOT own Wayland protocol implementation, DRM/KMS, libinput, surface buffer lifecycle, frame scheduling or input dispatch. It is authoritative domain-state owner while running; database is durable storage. On restart it reconstructs consistent state and reconciles compositor facts.

Expensive graph, projection, layout and scene preparation work uses bounded asynchronous workers with immutable/versioned inputs, cancellation where meaningful and stale-result rejection. Presentation preparation is logically separate from domain truth and may be packaged as internal modules initially.

## Context execution boundary

The Context Execution Manager is a logical module within the Node runtime. It compiles canonical Context policy into Linux execution mechanisms, prepares launch domains, supervises launch hand-off and records process/surface associations. It does not define a new ontology object or require a separate daemon.

An ApplicationInstance is bound to exactly one Context at launch and remains bound until termination. The active Context is the default target for new launches; it is not inferred from keyboard focus. Workspace membership is presentation-only: a Workspace may show instances from several Contexts, and a Context may be represented across several Workspaces. Neither operation migrates processes or changes their execution policy.

Linux mechanism responsibilities remain distinct: mount namespaces and controlled mounts construct filesystem views; Landlock adds restrictions; user/PID/network namespaces isolate selected kernel namespaces; capabilities and seccomp reduce authority; cgroups v2 govern resources; systemd user scopes/services may assist lifecycle management. chroot alone is insufficient and cgroups are not access control. Prefer rootless operation, explicit host capability probing and narrow privileged helpers. GUI session sockets, D-Bus, portals, PipeWire, GPU devices and delegated activation require explicit mediation. The normative contract is [Context and Execution Model](CONTEXT_EXECUTION_MODEL.md).

## Presentation Engine boundary

The Presentation Engine derives renderer-neutral scene snapshots from canonical runtime projections. It owns logical scene construction, LOD, visibility/culling policy, presentation layout coordination, paging demand, resource-demand metadata, transitions and derived presentation caches. It does not own entity identity, semantic truth, durable session state or renderer-specific GPU objects.

Keep three models distinct: canonical information model (runtime-owned); presentation scene graph (derived, immutable, revisioned); render graph (renderer/backend-owned GPU passes and resources).

Scene hierarchy, adjacency, visibility and omission MUST NOT be interpreted as semantic relationships or domain absence. Every scene node maps explicitly to canonical entity/representation references; aggregates declare membership. Multiple views may have independent scene snapshots while sharing canonical identity.

## React, Three.js and renderer ownership

React owns application composition, controls, panels, accessibility, transient interaction state and orchestration. Three.js is the preferred candidate for the M006 spatial renderer prototype, not a committed production dependency. It owns backend scene objects, camera, geometry, materials, renderer loop and GPU resources within its adapter.

React Three Fiber may be evaluated as an integration option, but renderer-neutral contracts MUST NOT depend on it. Direct Three.js and R3F are adapter implementation choices, not different domain architectures.

The renderer compiles prepared scene descriptions into backend resources. It resolves picking through explicit, revisioned presentation-to-canonical correspondence. Three.js Object3D identity, hierarchy and userData MUST NOT become canonical identity or semantic truth. WebGPU/WebGL capabilities and differences are adapter concerns. React/SVG/canvas remain valid for 2D views; dimensionality follows the information task.

The UI consumes prepared scene snapshots and runtime events, then sends typed commands. It MUST NOT build canonical truth, mutate the database, or run unbounded domain traversal, blocking IPC/storage, layout solves or resource preparation during render/frame callbacks.

## Contextual interaction boundary

The Contextual Interaction Engine is a logical subsystem of the Strategic Interface. It normalises pointer, keyboard, touch, gamepad and compositor input; manages armed/preview/commit/cancel/pending/result lifecycle; resolves the selected target, active Context, Environment, Workspace and capabilities; and presents typed commands through transient surfaces such as marking menus or keyboard palettes. The active Context is the default destination for new application launches, not an alias for the focused window's Context. Explicit launch commands may target another Context and are validated against its policy. Existing ApplicationInstances never switch Contexts. Command IDs and canonical target identity are independent of menu position, gesture direction and renderer objects. The UI previews and submits commands; Node validates semantic intent and owns domain mutation; the compositor reports native capabilities and executes authorised native operations. Preview never mutates. Context, target and capability are revalidated at commit, and success requires acknowledgement. See the CIE architecture and ADR-0006.

The radial/marking menu is optional and temporary. It is not the ontology, information-space hierarchy or persistent spatial layout. Stable directional placement is preferred for common actions to preserve motor memory; contextual availability/emphasis is favoured over arbitrary sector rearrangement. Essential commands retain keyboard and accessibility paths.

## Database boundary

Initial candidate: embedded SurrealDB/SurrealKV. Only Node opens it. Domain packages use repository ports, not vendor SDK types. Validate packaging, recovery, graph/vector semantics, memory and query/write performance. Database is not live geometry, scene cache or compositor state store. Transient scene pages/GPU resources are rebuildable.

## Messaging and IPC

Hyrx is the preferred typed messaging substrate between runtime logical subsystems. Use its in-process broker for local composition where practical; use HyrxMQ for brokered or external integration only when the requirement justifies that boundary. Messaging transports commands, events and acknowledgements; it is not canonical state or authority. Node validates semantic mutations and owns domain state.

Compositor ↔ Node remains a bounded, versioned native protocol over a Unix-domain socket, isolated behind an adapter. A Hyrx bridge may connect it to runtime messaging, but the compositor must not depend on the broker and must remain operational when Node/Hyrx is unavailable. The protocol uses typed commands/events/acks/errors/snapshots, correlation IDs, monotonic sequence, bounded queues, backpressure, reconnect, capability negotiation, reconciliation and idempotency where appropriate.

UI ↔ Node uses a separately versioned client protocol. It carries typed view requests, prepared scene snapshots/deltas, selection mappings, commands and acknowledgements. Never expose database queries or internal object graphs as UI protocol. Snapshot revisions and request generations support stale-result rejection. Prefer snapshot-plus-event recovery to polling; do not imply global ordering or cross-system atomicity unless guaranteed.

## Outputs and coordinate frames

Information-space/world coordinates are independent of output physical pixels. Distinguish world, region, output-logical, output-physical, viewport and surface frames. Conversions are explicit and tested. Output hotplug, scale, rotation, resolution and refresh changes must not mutate canonical entity identity or semantic relationships. Large-world CPU calculations may use double precision; GPU coordinates may be camera-relative/local precision after explicit rebasing. Outputs schedule/present independently where backend capabilities allow.

## Configuration and extensions

Configuration is divided into system settings, user preferences, environment configuration, session state and ephemeral UI state. Schemas are versioned; candidate snapshots are validated before atomic activation; invalid reload retains the last known-good snapshot.

Extension/provider boundaries are designed but the public plugin runtime is deferred. Third-party code is not implicitly trusted. Extensions receive versioned contracts and explicitly granted capabilities; they never open the database or bypass ontology/provenance governance.

## Spatial and interaction invariants

Spatial layout is a presentation/workspace concern, not ontology. Preserve focused content against unrelated window changes where practical; new resources must not gratuitously rearrange established placements. Navigation changes viewpoint; movement changes persistent placement. Overview is an active navigation/manipulation mode. Animations never delay semantic state changes and are interruptible by newer intent. Scrollable tiling is an available layout technique, not a universal workspace rule.

All input modalities resolve to stable typed command identities through the Contextual Interaction Engine. Preview does not mutate; commit revalidates context, target and capability; success requires authoritative acknowledgement. Marking menus are transient and optional.

## Failure behaviour

Node exits: compositor continues basic desktop. Database unavailable: runtime signals degraded persistence and retries safely. UI exits: compositor/runtime continue; UI reconnects and requests snapshot. IPC disconnect: reconnect/reconcile. WebGPU unavailable: fallback renderer or reduced mode. Scene preparation failure retains last valid snapshot where safe and surfaces degraded/loading state; paging/resource allocation failure falls back to lower LOD/reduced concurrency. Extension failure cannot compromise compositor operation or canonical state.

## Threading and UI host

Node workers are for expensive independent graph/layout/compatibility/projection/scene preparation work, not one worker per package. Use immutable/versioned inputs and reject stale results. Do not assume Linux WebView exposes WebGPU; M006 compares host strategies for drivers, focus, accessibility, GPU lifecycle, memory, packaging and tests.
## Context host integration

The normative [Context Integration and Host Capability Model](CONTEXT_INTEGRATION_MODEL.md) defines how isolated Contexts integrate with host desktop facilities. ORRERY adopts Dev Container lessons—declarative environment configuration, reproducible setup, explicit resource mappings, bounded lifecycle hooks, reusable Features and port forwarding—without requiring an OCI runtime or adopting a tool-specific implementation wholesale.

A logical Host Capability Broker coordinates policy and grants. Native enforcement remains with the appropriate authority: the compositor for Wayland and clipboard; XDG Desktop Portal for supported desktop operations; PipeWire and its session manager for media; the kernel for namespaces, filesystem restrictions and devices; and network adapters for port forwarding. These are responsibilities and adapters, not necessarily separate ORRERY daemons.

Host access is explicit and least-privilege. Do not expose unrestricted host home directories, session D-Bus, Wayland/PipeWire sockets, credentials or device trees by default. A Workspace presenting windows from multiple Contexts does not merge their capabilities. Cross-Context data transfer is explicit and policy-governed.
