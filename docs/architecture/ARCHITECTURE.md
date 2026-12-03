# Architecture and Separation of Duties

## Governing model

The normative ontology is defined in [Context Execution Model](CONTEXT_EXECUTION_MODEL.md):

- **Workspace:** spatial presentation/navigation; each top-level window belongs to one Workspace at a time.
- **Context:** persistent shared execution and lifecycle domain, implemented by one supervisor and process population.
- **Environment:** reusable configuration profile resolved to an immutable launch snapshot.
- **LaunchAttempt:** request and observable invocation outcome.
- **ApplicationInstance:** confirmed invocation bound to exactly one Context for its lifetime.

Active Context changes future launch defaults only. Workspace placement is independent of execution policy.

## Execution domains

1. Rust/Smithay native Wayland compositor.
2. TypeScript/Node.js runtime and canonical domain model.
3. React/TypeScript strategic interface and presentation orchestration.
4. Embedded persistence candidate owned exclusively by Node.

## Rust compositor

Owns Wayland protocol server/state, XWayland, DRM/KMS, outputs, input devices, event dispatch, surfaces, buffers/DMA-BUF, native window geometry, keyboard/pointer focus, frame scheduling and basic fallback window policy.

Rust MUST NOT own canonical Context, Environment, Workspace, LaunchAttempt or ApplicationInstance semantics; semantic graph; navigation policy; session database; or high-level presentation intelligence.

The compositor receives resolved native commands and reports native facts. It does not interpret semantic intent. No synchronous IPC/database dependency is permitted in frame or input paths.

## Node runtime

Owns canonical domain identity and lifecycle, Context definitions and Context Supervisor orchestration, Environment profiles/snapshots, LaunchAttempt records, confirmed ApplicationInstance associations, active Context selection, Workspace presentation policy, navigation intent, persistence coordination, native-handle reconciliation and protocol orchestration.

The Context Execution Manager is a logical runtime module coordinating systemd user services/scopes, process supervision and cgroups v2. It is not a separate ontology object or necessarily a separate daemon.

Node MUST NOT own Wayland protocol implementation, DRM/KMS, libinput, surface buffer lifecycle, frame scheduling or input dispatch.

## Context execution boundary

Initial implementation uses one supervisor and one process population per Context, managed under a systemd user service/scope and cgroup v2. Applications are descendants of the supervisor and inherit the resolved Environment snapshot.

Contexts share host UID, mount/PID/network/IPC/UTS namespaces, filesystem view and desktop session services. This is an operational/lifecycle boundary, not a security sandbox. cgroups provide process grouping and resource accounting/limits, not access control. Do not claim hostile-code isolation. Per-Context namespaces or mandatory access-control policies require a future threat model and ADR.

If the host cannot provide the required supervision/process ownership semantics, fail Context-managed launch explicitly. A direct-supervisor fallback is permitted only when those guarantees are demonstrated.

## Environment configuration

One versioned Environment reference per Context in the initial implementation. Resolve to an immutable snapshot before launch. Running processes retain their snapshot. Shared configuration directories are read-only by default; secrets are separate and redacted. Composition, inheritance and lifecycle hooks are deferred.

## Workspace and presentation

Workspace owns spatial presentation, layout and navigation. Every managed native top-level window has exactly one Workspace assignment. Explicitly moving a window changes that assignment; switching Workspaces only changes the presented set. No window cloning or simultaneous multi-Workspace placement is supported.

An ApplicationInstance may own multiple windows, each independently assigned to one Workspace. A Workspace may contain windows from multiple Contexts. One Context may appear in multiple Workspaces through different windows/instances.

The Presentation Engine derives renderer-neutral scene snapshots from canonical runtime projections. Keep canonical domain model, renderer-neutral revisioned scene graph and backend render graph distinct. Scene hierarchy/visibility is not semantic identity or evidence of domain absence.

## React and renderer

React owns application composition, controls, accessibility, transient interaction and orchestration. Three.js remains a candidate for the spatial-renderer prototype, not a production commitment. Renderer objects never become canonical identity. WebGPU/WebGL differences are adapter concerns; SVG/canvas/2D views remain valid where appropriate.

## Contextual interaction and launcher

The active Context is the default target for new launches, not an alias for the focused window's Context. An explicit launch may target another Context. Every request creates a LaunchAttempt. Only verified process membership under the selected Context supervisor creates a Context-bound ApplicationInstance. Delegated/unattributed launches remain attempts; do not infer Context membership from a successful activation response.

Application-specific single-instance, D-Bus activation and forwarding semantics are not generalised by ORRERY. Preview never mutates; commit revalidates target and policy; authoritative acknowledgement determines request outcome.

## Database, messaging and IPC

Only Node opens the database. Domain packages use repository ports rather than vendor SDK types. Database choice remains subject to packaging, recovery, query and performance gates.

Hyrx is the preferred typed messaging substrate for runtime logical subsystems. It is transport, not canonical authority. Use HyrxMQ only for justified brokered/external integration.

Compositor ↔ Node uses a bounded, versioned Unix-domain-socket protocol behind an adapter. The compositor must not depend on the broker and remains operational if runtime/messaging is unavailable. UI ↔ Node uses a separately versioned client protocol with typed requests, snapshots/deltas, commands and acknowledgements.

## Configuration and extensions

System configuration, user preferences, Environment profiles, Context policy, session state and ephemeral UI state are separate classes. Schemas are versioned and validated before activation.

Public plugin runtime is deferred. Third-party code is not implicitly trusted. Future extension permissions are separate from application metadata and do not justify a general Host Capability Broker.

## Failure behaviour

- Runtime exits: compositor continues basic desktop operation.
- Context supervisor exits: runtime records Context degradation and reconciles descendants.
- Database unavailable: runtime signals degraded persistence and retries safely.
- UI exits: compositor/runtime continue; UI reconnects and requests a snapshot.
- IPC disconnect: reconnect and reconcile.
- Context host supervision unavailable: fail Context-managed launch; do not claim a Context boundary.
- Renderer unavailable: fallback renderer or reduced mode.
- Scene preparation failure: retain last valid snapshot where safe.

## Coordinate and spatial invariants

World, region, output-logical, output-physical, viewport and surface frames are distinct. Conversions are explicit and tested. Output changes do not mutate canonical identity. Navigation changes viewpoint; explicit movement changes persistent Workspace placement.

## Related documents

[Project Scope](PROJECT_SCOPE.md), [Configuration Architecture](CONFIGURATION_ARCHITECTURE.md), [Context Integration Model](CONTEXT_INTEGRATION_MODEL.md), [Architecture Closure](ARCHITECTURE_CLOSURE.md), [System Specification](SYSTEM_SPECIFICATION.md), [Testing Strategy](../testing/TESTING_STRATEGY.md).
