# Architecture and Separation of Duties

## Governing model

The normative domain model is defined in [Context Execution Model](CONTEXT_EXECUTION_MODEL.md).

- **Workspace:** a spatial work area in the shared 3D world, with a Workspace-local frame, managed Window placements and a defined default view; each top-level window belongs to one Workspace at a time.
- **Context:** persistent owner of a containerised execution environment, its lifecycle and persistent data.
- **Environment profile:** reusable reference to a standard Dev Container configuration source; may be shared across Contexts.
- **Context configuration:** selected profile/source plus additive ORRERY metadata/policy; an ORRERY Context is its superset.
- **LaunchAttempt:** request and observable invocation outcome.
- **ApplicationInstance:** confirmed application process membership bound to exactly one Context for its lifetime.

Active Context changes future launch defaults only. Workspace placement is independent of execution policy and container lifecycle.

## Execution domains

1. Rust/Smithay native Wayland compositor and spatial presentation policy.
2. TypeScript/Node.js runtime and canonical domain model.
3. Hyrx messaging fabric and application-facing service boundary.
4. Container runtime behind an ORRERY-owned adapter.
5. Embedded persistence owned exclusively by Node.
6. Adopted terminal-emulator backend behind an ORRERY-owned terminal integration boundary.
7. Existing Wayland clients and desktop services integrated through supported protocols and bounded adapters.
8. Optional React/TypeScript interfaces for ORRERY-specific graphical functionality.

## Rust compositor

The bounded local control channel to the Node runtime is specified in [Compositor/Runtime IPC](COMPOSITOR_RUNTIME_IPC.md). It is a control-plane adapter, not a synchronous dependency of Wayland dispatch, frame scheduling, input or DRM paths.

Owns Wayland protocol server/state, XWayland, DRM/KMS, outputs, input devices, event dispatch, surfaces, buffers/DMA-BUF, native window geometry, spatial ray/plane primitives and deterministic camera-pose transition math, keyboard/pointer focus, frame scheduling and basic fallback window policy.

Rust MUST NOT own canonical Context, Environment-profile reference, Workspace, LaunchAttempt or ApplicationInstance semantics; container lifecycle policy; semantic graph; navigation policy; session database; or high-level presentation intelligence.

The compositor receives resolved native commands and reports native facts. It does not interpret semantic intent. No synchronous IPC/database dependency is permitted in frame or input paths. Hyrx requests that result in native compositor work MUST be translated into bounded, asynchronous commands consumed by the compositor event loop; Hyrx dispatch MUST NOT block rendering, input or DRM event processing.

### Wayland protocol baseline

The protocol inventory and recommended M001 implementation order are maintained in the [Wayland Protocol Reference](WAYLAND_PROTOCOL_REFERENCE.md); exact Smithay 0.4.4 helper coverage and enabled-feature gaps are recorded in the [Smithay API and Feature Audit](SMITHAY_0_4_API_FEATURE_AUDIT.md). The baseline covers core surfaces/buffers, XDG Shell, WLR Layer Shell, seats/input, outputs, linux-dmabuf and presentation feedback, with optional extensions staged by actual client requirements. The initial native backend is direct DRM/KMS using udev, libseat, libinput, GBM and EGL/GLES, as decided in [ADR-0013](../decisions/ADR-0013-native-drm-kms-compositor-backend.md). Protocol support is not equivalent to implemented ORRERY compositor policy.

## Node runtime

Owns canonical domain identity and lifecycle, Context definitions and ORRERY extensions, Dev Container configuration resolution, container-runtime adapter orchestration, LaunchAttempt records, confirmed ApplicationInstance associations, active Context selection, Workspace presentation policy, persistence coordination, native-handle reconciliation and protocol orchestration.

The Context Execution Manager coordinates container creation/start/stop/rebuild, process tracking, resource policy and host integration. It is a logical runtime subsystem, not a separate ontology object or necessarily a separate daemon. Node is the canonical owner of domain services and persistence; external applications access those services through Hyrx contracts, not database connections or internal module APIs.

## Context container boundary

Every Context MUST own a containerised execution environment. A supervisor, systemd user service/scope or cgroup alone is not a container boundary. The container runtime must provide a distinct filesystem view and the required Linux namespace/security/resource controls defined in [Context Execution Model](CONTEXT_EXECUTION_MODEL.md).

Separate Contexts have distinct container execution domains by default. Required isolation failure prevents launch; there is no host-process fallback. Prefer rootless operation and least privilege. Docker Engine is the initial compatibility-oriented runtime candidate; Docker/OCI are not mandatory domain dependencies and runtime selection remains behind an adapter.

## Dev Container architecture

The Dev Container specification and `devcontainer.json` are the definitive base configuration for a Context. ORRERY Contexts are supersets: standard fields retain native semantics and ORRERY adds namespaced, versioned extensions for Context identity/lifecycle, persistence, isolation and desktop integration. Use the upstream CLI/ecosystem rather than creating a parallel Environment profile schema. See [Dev Container Architecture](DEV_CONTAINER_ARCHITECTURE.md) and [ADR-0009](../decisions/ADR-0009-devcontainer-as-context-base-spec.md).

## Host integration

The container boundary must coexist with desktop usability through explicit mediation. Wayland, portals, D-Bus, PipeWire, clipboard, notifications, GPU/devices, filesystem and networking integrations must each define granted authority, mediation, failure behaviour and tests. Unrestricted host socket/home/device exposure is not the default.

## Workspace and presentation

A Workspace is a spatial work area in the persistent shared 3D world, not a virtual desktop whose contents are swapped in and out. Its USD Xform establishes the work-area origin/orientation; its Window placements are expressed relative to that frame; and it has a defined default view represented by a Workspace-local USD camera. Optional region bounds may describe the work area's extent but do not determine membership.

Every managed native top-level window has exactly one canonical Workspace assignment. Explicitly moving a window changes that assignment and relocates its presentation into the target work area while preserving its world-space placement unless the move operation explicitly requests a new local placement. Switching Workspaces changes the navigation destination: the presentation camera travels continuously and smoothly from its current pose to the destination Workspace's default view. It does not swap desktop contents, teleport the camera, hide/show Windows by Workspace membership, move Windows, or alter Context/process/container state. Workspaces and their Windows remain part of the shared scene; those outside the current view are naturally outside the view frustum, not semantically hidden. No window cloning or simultaneous multi-Workspace placement is supported.

The active Workspace is the current navigation destination/area, not an execution scope or visibility filter. Active-Workspace identity and navigation revision remain separate from the durable Workspace/window domain revision. The transition itself is transient session/presentation state: it must not overwrite the saved Workspace camera pose or durable Window arrangement. A new navigation request may supersede an in-flight transition from its current interpolated camera pose.

An ApplicationInstance may own multiple windows, each independently assigned to one Workspace. A Workspace may contain windows from multiple Contexts. One Context may appear in multiple Workspaces through different windows/instances.

The Presentation Engine uses OpenUSD as the canonical scene-description and scene-graph technology. A composed `UsdStage` owns spatial presentation composition; OpenUSD layers separate Workspace-authored arrangement, generated runtime projections, user overrides and transient session state. Node remains canonical for domain identity, Workspace assignment, Context/ApplicationInstance lifecycle, authorisation and persistence policy. Stable ORRERY IDs and scene revisions bridge the domain model and USD prims; USD paths are not durable entity IDs. Scene hierarchy is presentational and never creates ontology facts. Smithay remains authoritative for native Wayland surfaces, focus, input, outputs, buffers and frame scheduling; USD prims hold only opaque presentation bindings to native resources. The Presentation Engine projects revisioned USD snapshots into renderer-neutral scene work; Rust/wgpu is the preferred strategic/spatial rendering implementation under [ADR-0018](../decisions/ADR-0018-rust-openusd-wgpu-rendering.md), with a first-class 2D fallback. Bevy is not a production dependency. Hydra and Three.js may inform isolated experiments but do not supersede the selected direction. USD composition, asset resolution and mutation stay outside compositor frame/input paths and are mediated by a versioned scene service. See [ADR-0017](../decisions/ADR-0017-openusd-canonical-scene-graph.md), [ADR-0018](../decisions/ADR-0018-rust-openusd-wgpu-rendering.md) and the [wgpu/Smithay interop audit](WGPU_SMITHAY_INTEROP_AUDIT.md).

## Desktop integration, components and terminal applications

ORRERY follows an integration-first strategy: adopt existing Linux/Wayland applications and services, use established protocols and APIs, integrate existing libraries/frameworks, and compose compatible software before considering a new implementation. The project is not intended to recreate conventional desktop facilities. Existing clients remain ordinary independent Wayland clients wherever possible; they do not need to become React components or ORRERY-specific plugins.

Rust/Smithay provides the native compositor foundation. ORRERY owns the policies necessary for its spatial desktop and the native integration points needed to host, position, focus and coordinate clients. It should support established Wayland protocols where required by selected integration targets rather than invent equivalent mechanisms. The compositor's desktop-component responsibilities apply where a client needs desktop-specific presentation policy, such as layer placement, output scope, exclusive zones or special focus behaviour. See [Desktop Component Model](DESKTOP_COMPONENT_MODEL.md).

TypeScript + React DOM is the preferred stack for ORRERY-authored graphical applications. Use standard HTML, CSS, SVG and browser APIs, hosted as ordinary Wayland clients through the system browser runtime; do not bundle a browser engine per application by default. React and the browser own application rendering only. Smithay remains authoritative for native surface lifecycle, placement, geometry, stacking, focus, input and output presentation; Node remains authoritative for domain state and privileged operations. The browser runtime is a user-session dependency, not a compositor dependency. Dioxus Desktop/WebView and React Native are not selected as the default Linux desktop stack. This application-host work is gated until the Working Core MVP is accepted. See [Desktop Component Model](DESKTOP_COMPONENT_MODEL.md) and [ADR-0023](../decisions/ADR-0023-react-dom-desktop-application-stack.md). OpenTUI remains the preferred framework for ORRERY-authored terminal applications, not for the compositor or spatial renderer. ORRERY adopts an existing terminal emulator behind a replaceable integration boundary. See [Terminal Hosting Architecture](TERMINAL_HOSTING_ARCHITECTURE.md).

## Hyrx messaging and application service boundary

HyrxCore and HyrxMQ are ORRERY's messaging stack. HyrxCore supplies the core messaging/runtime foundation; HyrxMQ supplies the brokered AMQP 0-9-1 interoperability path used by independent Node and Rust clients. ORRERY uses these components, not Hyrx++. The intended logical topology comprises a host-global messaging domain, independent Context messaging domains where supported, and host-controlled gateways for explicitly authorised forwarding. The precise deployment topology remains subject to capability and isolation validation. Applications that declare ORRERY integration MUST use Hyrx contracts for ORRERY service access. All Window Manager services intentionally made available to external applications MUST have versioned Hyrx contracts.

Hyrx is not the Wayland protocol, a replacement for Wayland, or a requirement imposed on arbitrary third-party Wayland clients. Wayland continues to carry native surface, rendering, input and window-system protocol traffic. Hyrx carries semantic commands, queries, events and service coordination. Ordinary GTK/Qt/other Wayland applications remain interoperable without Hyrx; ORRERY-aware applications use Hyrx to obtain ORRERY-specific integration and services.

Node owns canonical domain services and persistence. Public Hyrx service contracts expose those services without exposing internal modules, database handles or container-runtime APIs. Native compositor services are exposed through global Hyrx façades/adapters that submit bounded asynchronous commands to the compositor and publish observed native facts. No Hyrx request may synchronously enter the compositor's frame, input or DRM paths. The compositor remains minimally functional when Node or Hyrx is unavailable.

The global Context Manager owns Context lifecycle and provisions each Context broker and its host-side gateway binding. A Context broker is local messaging infrastructure, not the authority for Context identity or host policy. The gateway derives Context identity from trusted host provisioning/runtime evidence; it does not trust Context-supplied identity claims. Context brokers are treated as potentially compromised by Context root. Global services independently authorise forwarded requests. Local messaging continues, where possible, when the global broker or a gateway is unavailable.

HyrxCore/HyrxMQ provide transport and service invocation infrastructure, not canonical state. Data payloads MAY be transmitted through Hyrx when appropriate; there is no blanket out-of-band-only rule. Select transport per payload class using measured throughput, latency, memory pressure, size limits, backpressure, security and recovery behaviour. The physical topology must respect HyrxMQ's demonstrated capabilities and known limitations; do not assume clustering, federation or unsupported consumer multiplexing. See [Messaging Architecture](MESSAGING_ARCHITECTURE.md), [ADR-0014](../decisions/ADR-0014-hyrx-standard-application-messaging.md) and [ADR-0015](../decisions/ADR-0015-hierarchical-context-messaging.md).

## Contextual interaction and launcher

The active Context is the default target for new launches, not an alias for the focused window's Context. An explicit launch may target another Context. Every request creates a LaunchAttempt. Only verified process membership inside the selected Context container creates a Context-bound ApplicationInstance. Delegated/unattributed launches remain attempts; do not infer membership from a successful activation response.

Application-specific single-instance, D-Bus activation and forwarding semantics are not generalised by ORRERY. Preview never mutates; commit revalidates target and policy; authoritative acknowledgement determines request outcome.

## Persistence and failure behaviour

Only Node opens the database. Domain packages use repository ports rather than vendor SDK types.

- Runtime exits: compositor continues basic desktop operation.
- Container runtime unavailable or required isolation unsupported: Context launch fails explicitly; never run directly on host.
- Context container exits: runtime records degradation and reconciles process/container state.
- Database unavailable: runtime signals degraded persistence and retries safely.
- Hyrx/UI disconnect: clients reconnect, renegotiate contract versions and request authoritative snapshots.
- UI exits: compositor/runtime continue.
- Renderer unavailable: fallback renderer or reduced mode.

## Ontology

Canonical domain and architectural terms, relationship cardinalities and authority boundaries are defined in the [ORRERY Ontology](../ontology/ORRERY_ONTOLOGY.md), with the machine-readable registry at [packages/ontology/ontology.json](../../packages/ontology/ontology.json). The ontology distinguishes domain entities from protocol objects, presentation roles and infrastructure.

## Related documents

[Wayland Protocol Reference](WAYLAND_PROTOCOL_REFERENCE.md), [Smithay API and Feature Audit](SMITHAY_0_4_API_FEATURE_AUDIT.md), [ADR-0013: Native DRM/KMS Backend](../decisions/ADR-0013-native-drm-kms-compositor-backend.md), [Context Execution Model](CONTEXT_EXECUTION_MODEL.md), [Dev Container Architecture](DEV_CONTAINER_ARCHITECTURE.md), [Configuration Architecture](CONFIGURATION_ARCHITECTURE.md), [System Specification](SYSTEM_SPECIFICATION.md), [Terminal Hosting Architecture](TERMINAL_HOSTING_ARCHITECTURE.md), [Desktop Component Model](DESKTOP_COMPONENT_MODEL.md), [Messaging Architecture](MESSAGING_ARCHITECTURE.md), [ADR-0014: Hyrx Standard Application Messaging](../decisions/ADR-0014-hyrx-standard-application-messaging.md), [ADR-0015: Hierarchical Context Messaging](../decisions/ADR-0015-hierarchical-context-messaging.md).


## OpenUSD scene architecture

OpenUSD is ORRERY's canonical scene-description and composed spatial scene graph. A `UsdStage` provides the common representation for persistent Workspace arrangements, generated live-window projections, user-authored presentation overrides and transient session state. OpenUSD's layer composition keeps these contributions independently owned and applies explicit precedence; references, variants and payloads support reusable spatial templates and bounded optional scene branches. Standard `UsdGeom` schemas provide the initial transform, hierarchy, bounds and geometry vocabulary.

This is strategically important because ORRERY intends to support more than one visual representation of its desktop. A 2D overview, optional 3D spatial renderer, inspection tooling and future spatial-information services should consume the same composed scene rather than each maintaining a private graph. USD also creates an interoperability path to the wider visualisation, animation, design and simulation ecosystem.

The canonical scene does not absorb domain or compositor authority:
- Node owns entity identity, Context lifecycle, authorisation and the canonical Workspace assignment.
- OpenUSD owns spatial composition and presentation-authored state.
- Smithay owns native Wayland surface lifecycle, input, focus, buffers, output and actual presentation.
- Renderer adapters consume composed scene data; they do not own or redefine it.

A prim path is a mutable address, not an ORRERY identifier. Hierarchy is presentational rather than semantic containment. Visibility is not existence or authorisation. OpenUSD work is isolated behind a versioned scene-service boundary and kept off input/frame-critical paths. The native binding and process arrangement remain an evaluation gate.

See [ADR-0017](../decisions/ADR-0017-openusd-canonical-scene-graph.md), [the normative prim schema](OPENUSD_PRIM_SCHEMA.md) and [the scene-service boundary](OPENUSD_SCENE_SERVICE.md).


## Spatial indexing and volumetric presentation

OpenUSD remains the canonical composed scene description; it is not treated as the universal spatial acceleration structure or as a volume renderer. ORRERY's derived Spatial Index and Field Engine may use a BVH/R-tree for discrete object broad phase, OpenVDB point grids for point/landmark queries where benchmarks justify them, and OpenVDB sparse grids for volumetric density/occupancy/level-set data. OpenUSD owns scene placement, transforms and asset composition; OpenVDB owns sparse sampled field data; the Presentation Engine owns sampling, compositing and rendering. NanoVDB is an optional GPU-side evaluation candidate, not an unconditional dependency.

This enables optional clouds, smoke, fog, dust and mist as scene content. The initial target is bounded precomputed volume playback, not real-time fluid simulation. Derived indexes are revisioned and rebuildable, keyed by stable ORRERY IDs rather than USD paths or voxel coordinates. All index building, volume loading and expensive queries remain asynchronous and outside compositor input/frame-critical paths. See [ADR-0020](../decisions/ADR-0020-spatial-indexing-and-volumetric-fields.md) and [Spatial Index and Volumetric Fields](SPATIAL_INDEX_AND_VOLUMETRIC_FIELDS.md).


[Lessons from COSMIC Comp](COSMIC_COMP_LESSONS.md) records the external compositor review and the resulting input, rendering, event-loop and XWayland guardrails.


## Window layout policies

Each Workspace supports three first-class window-layout policies: tiling, scrolling and floating. Tiling is the default and follows the i3/Sway container-tree model; scrolling follows Niri's horizontally navigable columns; floating provides independently positioned, overlapping windows. A Workspace selects one primary policy, while individual windows may opt into a floating overlay without changing the Workspace policy. Different Workspaces may use different policies simultaneously.

Node owns canonical durable Workspace policy and arrangement state; Smithay owns native surface geometry, focus, configure sequencing and presentation; OpenUSD projects the arrangement and spatial transforms without becoming the policy authority. Layout is Workspace-local and independent of Workspace membership, Context/process lifecycle and camera navigation. Niri-style column scrolling within a Workspace is distinct from ORRERY's camera transition between Workspaces. Layout computation and policy changes must be deterministic, revisioned and kept off frame/input-critical paths.

The normative behaviour, conversion rules, persistence contract and acceptance criteria are defined in [Window Layout Policies](WINDOW_LAYOUT_POLICIES.md). The requirements are scheduled under M004 and do not expand the active M001 Working Core scope.
