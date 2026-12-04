# Architecture and Separation of Duties

## Governing model

The normative domain model is defined in [Context Execution Model](CONTEXT_EXECUTION_MODEL.md).

- **Workspace:** spatial presentation/navigation; each top-level window belongs to one Workspace at a time.
- **Context:** persistent owner of a containerised execution environment, its lifecycle and persistent data.
- **Environment profile:** reusable reference to a standard Dev Container configuration source; may be shared across Contexts.
- **Context configuration:** selected profile/source plus additive ORRERY metadata/policy; an ORRERY Context is its superset.
- **LaunchAttempt:** request and observable invocation outcome.
- **ApplicationInstance:** confirmed application process membership bound to exactly one Context for its lifetime.

Active Context changes future launch defaults only. Workspace placement is independent of execution policy and container lifecycle.

## Execution domains

1. Rust/Smithay native Wayland compositor and spatial presentation policy.
2. TypeScript/Node.js runtime and canonical domain model.
3. Container runtime behind an ORRERY-owned adapter.
4. Embedded persistence candidate owned exclusively by Node.
5. Adopted terminal-emulator backend behind an ORRERY-owned terminal integration boundary.
6. Existing Wayland clients and desktop services integrated through supported protocols and bounded adapters.
7. Optional React/TypeScript interfaces for ORRERY-specific graphical functionality.

## Rust compositor

Owns Wayland protocol server/state, XWayland, DRM/KMS, outputs, input devices, event dispatch, surfaces, buffers/DMA-BUF, native window geometry, keyboard/pointer focus, frame scheduling and basic fallback window policy.

Rust MUST NOT own canonical Context, Environment-profile reference, Workspace, LaunchAttempt or ApplicationInstance semantics; container lifecycle policy; semantic graph; navigation policy; session database; or high-level presentation intelligence.

The compositor receives resolved native commands and reports native facts. It does not interpret semantic intent. No synchronous IPC/database dependency is permitted in frame or input paths.

### Wayland protocol baseline

The protocol inventory and recommended M001 implementation order are maintained in the [Wayland Protocol Reference](WAYLAND_PROTOCOL_REFERENCE.md); exact Smithay 0.4.4 helper coverage and enabled-feature gaps are recorded in the [Smithay API and Feature Audit](SMITHAY_0_4_API_FEATURE_AUDIT.md). The baseline covers core surfaces/buffers, XDG Shell, WLR Layer Shell, seats/input, outputs, linux-dmabuf and presentation feedback, with optional extensions staged by actual client requirements. The initial native backend is direct DRM/KMS using udev, libseat, libinput, GBM and EGL/GLES, as decided in [ADR-0013](../decisions/ADR-0013-native-drm-kms-compositor-backend.md). Exact Smithay 0.4.4 helper coverage and enabled-feature gaps are recorded in the [Smithay API and Feature Audit](SMITHAY_0_4_API_FEATURE_AUDIT.md). Protocol support is not equivalent to implemented ORRERY compositor policy.

## Node runtime

Owns canonical domain identity and lifecycle, Context definitions and ORRERY extensions, Dev Container configuration resolution, container-runtime adapter orchestration, LaunchAttempt records, confirmed ApplicationInstance associations, active Context selection, Workspace presentation policy, persistence coordination, native-handle reconciliation and protocol orchestration.

The Context Execution Manager coordinates container creation/start/stop/rebuild, process tracking, resource policy and host integration. It is a logical runtime subsystem, not a separate ontology object or necessarily a separate daemon.

## Context container boundary

Every Context MUST own a containerised execution environment. A supervisor, systemd user service/scope or cgroup alone is not a container boundary. The container runtime must provide a distinct filesystem view and the required Linux namespace/security/resource controls defined in [Context Execution Model](CONTEXT_EXECUTION_MODEL.md).

Separate Contexts have distinct container execution domains by default. Required isolation failure prevents launch; there is no host-process fallback. Prefer rootless operation and least privilege. Docker Engine is the initial compatibility-oriented runtime candidate; Docker/OCI are not mandatory domain dependencies and runtime selection remains behind an adapter.

## Dev Container architecture

The Dev Container specification and `devcontainer.json` are the definitive base specification for a Context. ORRERY Contexts are supersets: standard fields retain native semantics and ORRERY adds namespaced, versioned extensions for Context identity/lifecycle, persistence, isolation and desktop integration. Use the upstream CLI/ecosystem rather than creating a parallel Environment profile schema. See [Dev Container Architecture](DEV_CONTAINER_ARCHITECTURE.md) and [ADR-0009](../decisions/ADR-0009-devcontainer-as-context-base-spec.md).

## Host integration

The container boundary must coexist with desktop usability through explicit mediation. Wayland, portals, D-Bus, PipeWire, clipboard, notifications, GPU/devices, filesystem and networking integrations must each define granted authority, mediation, failure behaviour and tests. Unrestricted host socket/home/device exposure is not the default.

## Workspace and presentation

Workspace owns spatial presentation, layout and navigation. Every managed native top-level window has exactly one Workspace assignment. Explicitly moving a window changes that assignment; switching Workspaces only changes the presented set. No window cloning or simultaneous multi-Workspace placement is supported.

An ApplicationInstance may own multiple windows, each independently assigned to one Workspace. A Workspace may contain windows from multiple Contexts. One Context may appear in multiple Workspaces through different windows/instances.

The Presentation Engine derives renderer-neutral scene snapshots from canonical runtime projections. Keep canonical domain model, renderer-neutral revisioned scene graph and backend render graph distinct.

## Desktop integration, components and terminal applications

ORRERY follows an integration-first strategy: adopt existing Linux/Wayland applications and services, use established protocols and APIs, integrate existing libraries/frameworks, and compose compatible software before considering a new implementation. The project is not intended to recreate conventional desktop facilities. Existing clients should remain ordinary independent Wayland clients wherever possible; they do not need to become React components or ORRERY-specific plugins.

Rust/Smithay provides the native compositor foundation. ORRERY owns the policies necessary for its spatial desktop and the native integration points needed to host, position, focus and coordinate clients. It should support established Wayland protocols where required by selected integration targets (for example, shell-surface and layer-surface protocols), rather than inventing equivalent ORRERY-specific mechanisms. Smithay does not automatically provide every protocol or ORRERY-specific policy: each required protocol and compatibility target must be validated against the chosen Smithay version and implementation. Do not assume that wlroots-specific libraries or compositor internals are portable; protocol-compatible clients are the preferred interoperability boundary.

The compositor's desktop-component responsibilities apply where a client needs desktop-specific presentation policy, such as layer placement, output scope, exclusive zones or special focus behaviour. They do not imply a bespoke registry, custom process per widget, or a new UI framework for every visible element. Ordinary applications remain ordinary Wayland clients. Existing launchers, panels, notification daemons, status utilities, settings applications and other desktop software should be evaluated for adoption before ORRERY builds replacements.

React/TypeScript is available for ORRERY-specific graphical interfaces and composition where needed. It is not a required renderer for third-party desktop components and does not own native surface lifecycle or placement. The semantic runtime remains authoritative for canonical domain state and domain operations. Hyrx supports coordination where asynchronous events, decoupling or process boundaries justify it; it is not mandatory for local UI state or latency-sensitive compositor operations. See [Desktop Component Model](DESKTOP_COMPONENT_MODEL.md), [ADR-0011](../decisions/ADR-0011-compositor-owned-desktop-component-model.md) and [ADR-0012](../decisions/ADR-0012-integration-first-desktop-ecosystem.md).

Three.js remains a candidate for the spatial-renderer prototype, not a production commitment. Renderer objects never become canonical identity.

OpenTUI is the preferred framework for ORRERY-authored terminal applications, not for the compositor or Strategic Interface renderer. ORRERY does not build a terminal emulator. It adopts an existing emulator behind a replaceable terminal-host integration boundary and presents embedded terminal sessions as native compositor-managed surfaces. The same applications remain usable in external terminals. See [Terminal Hosting Architecture](TERMINAL_HOSTING_ARCHITECTURE.md) and [ADR-0010](../decisions/ADR-0010-existing-terminal-emulator-and-native-terminal-surfaces.md).

## Contextual interaction and launcher

The active Context is the default target for new launches, not an alias for the focused window's Context. An explicit launch may target another Context. Every request creates a LaunchAttempt. Only verified process membership inside the selected Context container creates a Context-bound ApplicationInstance. Delegated/unattributed launches remain attempts; do not infer membership from a successful activation response.

Application-specific single-instance, D-Bus activation and forwarding semantics are not generalised by ORRERY. Preview never mutates; commit revalidates target and policy; authoritative acknowledgement determines request outcome.

## Database, messaging and IPC

Only Node opens the database. Domain packages use repository ports rather than vendor SDK types. Database choice remains subject to packaging, recovery, query and performance gates.

Hyrx is the preferred typed messaging substrate for runtime logical subsystems. It is transport, not canonical authority. Use HyrxMQ only for justified brokered/external integration.

Compositor ↔ Node uses a bounded, versioned Unix-domain-socket protocol behind an adapter. The compositor must not depend on the broker and remains operational if runtime/messaging is unavailable.

## Failure behaviour

- Runtime exits: compositor continues basic desktop operation.
- Container runtime unavailable or required isolation unsupported: Context launch fails explicitly; never run directly on host.
- Context container exits: runtime records degradation and reconciles process/container state.
- Database unavailable: runtime signals degraded persistence and retries safely.
- UI exits: compositor/runtime continue; UI reconnects and requests a snapshot.
- IPC disconnect: reconnect and reconcile.
- Renderer unavailable: fallback renderer or reduced mode.

## Related documents

[Wayland Protocol Reference](WAYLAND_PROTOCOL_REFERENCE.md), [Smithay API and Feature Audit](SMITHAY_0_4_API_FEATURE_AUDIT.md), [ADR-0013: Native DRM/KMS Backend](../decisions/ADR-0013-native-drm-kms-compositor-backend.md), [Context Execution Model](CONTEXT_EXECUTION_MODEL.md), [Dev Container Architecture](DEV_CONTAINER_ARCHITECTURE.md), [Project Scope](PROJECT_SCOPE.md), [Configuration Architecture](CONFIGURATION_ARCHITECTURE.md), [Context Integration Model](CONTEXT_INTEGRATION_MODEL.md), [Architecture Closure](ARCHITECTURE_CLOSURE.md), [System Specification](SYSTEM_SPECIFICATION.md), [ADR-0008: Presentation, Input Routing and Rendering Lifecycle](../decisions/ADR-0008-presentation-input-and-rendering-clarifications.md), [Terminal Hosting Architecture](TERMINAL_HOSTING_ARCHITECTURE.md), [ADR-0010: Existing Terminal Emulator and Native Terminal Surfaces](../decisions/ADR-0010-existing-terminal-emulator-and-native-terminal-surfaces.md), [Desktop Component Model](DESKTOP_COMPONENT_MODEL.md), [Integration and Reuse Review](INTEGRATION_REUSE_REVIEW.md), [ADR-0011: Compositor-Owned Native Presentation and Desktop Integration](../decisions/ADR-0011-compositor-owned-desktop-component-model.md), [ADR-0012: Integration-First Desktop Ecosystem](../decisions/ADR-0012-integration-first-desktop-ecosystem.md), [Presentation and Interaction Review Checklist](PRESENTATION_INTERACTION_REVIEW_CHECKLIST.md), [Testing Strategy](../testing/TESTING_STRATEGY.md).
