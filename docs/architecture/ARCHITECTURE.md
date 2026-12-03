# Architecture and Separation of Duties

## Governing model

The normative ontology is defined in [Context Execution Model](CONTEXT_EXECUTION_MODEL.md):

- **Workspace:** spatial presentation and navigation.
- **Context:** persistent shared Linux execution domain.
- **Environment:** reusable configuration profile applied to a Context.
- **ApplicationInstance:** one invocation, bound to exactly one Context for its lifetime.

Applications launched into one Context share its execution domain. Active Context selection changes the default destination for future launches, not the affinity of running applications. Workspace membership and window placement are independent of execution policy.

## Execution domains

1. Rust/Smithay native Wayland compositor.
2. TypeScript/Node.js runtime and canonical domain model.
3. React/TypeScript strategic interface and presentation orchestration.
4. Embedded persistence candidate owned exclusively by Node.

## Rust compositor

Owns Wayland protocol server/state, XWayland, DRM/KMS, outputs, input devices, event dispatch, surfaces, buffers/DMA-BUF, native window geometry, keyboard/pointer focus, frame scheduling and basic fallback window policy.

Rust MUST NOT own canonical Context, Environment, Workspace or ApplicationInstance semantics; semantic graph; navigation policy; session database; or high-level presentation intelligence.

The compositor receives resolved native commands and reports native facts. It does not interpret semantic intent. No synchronous IPC/database dependency is permitted in frame or input paths.

## Node runtime

Owns canonical domain identity and lifecycle, Context definitions and execution policy, Environment profiles and resolved snapshots, ApplicationInstance-to-Context association, active Context selection, Workspace presentation policy, navigation intent, persistence coordination, native-handle reconciliation and protocol orchestration.

The Context Execution Manager is a logical runtime module. It translates Context policy into Linux execution mechanisms and coordinates launch preparation. It does not create a new ontology object or require a separate daemon.

Node MUST NOT own Wayland protocol implementation, DRM/KMS, libinput, surface buffer lifecycle, frame scheduling or input dispatch.

## Context execution

The selected topology is shared execution per Context. The exact namespace topology and host interface policy require explicit specification and host testing. Potential mechanisms include mount/user/PID/network namespaces, Landlock, seccomp, Linux capabilities, cgroups v2 and systemd user scopes. These mechanisms provide different properties; do not conflate resource accounting with access control.

The Context Execution Manager owns Context lifecycle orchestration and truthful launch outcomes. It does not implement universal application launch compatibility. Application-specific invocation semantics remain outside ORRERY's generic contract.

## Environment configuration

Environment profiles are versioned configuration inputs. The runtime resolves them to immutable snapshots for launches. Running processes are not silently rewritten when profile definitions change. Shared configuration directories are read-only by default. Secrets are separate from ordinary Environment values. Initial implementation uses one Environment reference per Context; composition and inheritance are deferred unless a concrete use case justifies them.

## Workspace and presentation

Workspace owns spatial presentation, layout and navigation. The Presentation Engine derives renderer-neutral scene snapshots from canonical runtime projections. It owns scene construction, LOD, visibility/culling policy, layout coordination, paging demand and derived caches.

Keep three models distinct:
1. Canonical domain model (runtime-owned).
2. Renderer-neutral presentation scene graph (derived, immutable and revisioned).
3. Backend render graph (renderer-owned GPU passes/resources).

Scene hierarchy, adjacency and visibility are not semantic relationships or evidence of domain absence. Every scene node maps explicitly to canonical entity/representation references.

A native surface has one current compositor placement. Any future multi-Workspace representation must be explicit and must not duplicate process identity or imply multiple simultaneous native positions without a defined mechanism.

## React and renderer

React owns application composition, controls, accessibility, transient interaction and orchestration. Three.js remains a candidate for the spatial-renderer prototype, not a production commitment. It owns backend scene objects, camera, geometry, materials, render loop and GPU resources inside its adapter.

Renderer objects never become canonical identity. WebGPU/WebGL differences are adapter concerns. SVG/canvas/2D views remain valid where appropriate.

## Contextual interaction and launcher

All input modalities resolve to stable typed command identities. The active Context is the default target for new launches, not an alias for the focused window's Context. An explicit launch may target another Context. The launcher resolves application and Context, invokes the application according to its applicable contract, and reports the outcome honestly.

Do not model or manage application capabilities. The launcher and runtime validate commands against their actual policy and native execution boundaries. Preview never mutates; commit revalidates target and policy; authoritative acknowledgement determines success.

## Database, messaging and IPC

Only Node opens the database. Domain packages use repository ports rather than vendor SDK types. Database choice remains subject to packaging, recovery, query and performance gates.

Hyrx is the preferred typed messaging substrate for runtime logical subsystems. It is transport, not canonical authority. Use HyrxMQ only for justified brokered/external integration.

Compositor ↔ Node uses a bounded, versioned Unix-domain-socket protocol behind an adapter. The compositor must not depend on the broker and remains operational if runtime/messaging is unavailable. UI ↔ Node uses a separately versioned client protocol with typed requests, snapshots/deltas, commands and acknowledgements.

## Configuration and extensions

System configuration, user preferences, Environment profiles, Context policy, session state and ephemeral UI state are separate classes. Schemas are versioned and validated before activation.

Public plugin runtime is deferred. Third-party code is not implicitly trusted. Future extension permissions are separate from application metadata and do not justify a general Host Capability Broker.

## Failure behaviour

- Runtime exits: compositor continues basic desktop operation.
- Database unavailable: runtime signals degraded persistence and retries safely.
- UI exits: compositor/runtime continue; UI reconnects and requests a snapshot.
- IPC disconnect: reconnect and reconcile.
- Required Context isolation unavailable: fail closed.
- Optional desktop integration unavailable: explicit degraded outcome, never silent privilege broadening.
- Renderer unavailable: fallback renderer or reduced mode.
- Scene preparation failure: retain last valid snapshot where safe.

## Coordinate and spatial invariants

World, region, output-logical, output-physical, viewport and surface frames are distinct. Conversions are explicit and tested. Output changes do not mutate canonical identity. Navigation changes viewpoint; explicit movement changes persistent Workspace placement.

## Related documents

[Project Scope](PROJECT_SCOPE.md), [Configuration Architecture](CONFIGURATION_ARCHITECTURE.md), [Context Integration Model](CONTEXT_INTEGRATION_MODEL.md), [Architecture Closure](ARCHITECTURE_CLOSURE.md), [System Specification](SYSTEM_SPECIFICATION.md), [Testing Strategy](../testing/TESTING_STRATEGY.md).
