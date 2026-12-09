# ORRERY System Specification

**ID:** ORR-SPEC-001 | **Status:** Foundational baseline

The canonical term definitions and relationship cardinalities are maintained in the [ORRERY Ontology](../ontology/ORRERY_ONTOLOGY.md) and [machine-readable registry](../../packages/ontology/ontology.json). In case of terminology ambiguity, the ontology governs term meaning; this specification governs system requirements and operational behaviour.

## 1. Purpose

Deliver a Linux desktop combining Context-based containerised development-environment management with independent spatial Workspaces.

## 2. Canonical domain concepts

**Context:** persistent identity and lifecycle owner of a containerised execution environment. Applications launched into the Context execute inside its container. Separate Contexts have distinct container execution domains by default. Context definitions and explicitly persistent data survive container recreation; process state follows explicit lifecycle policy.

**Environment profile:** reusable reference to a standard Dev Container configuration source, normally a directory containing `devcontainer.json` and referenced files. It is not a separate ORRERY schema and may be shared by Contexts. Each Context records the source revision/snapshot it has adopted; profile updates do not silently update existing Contexts.

**Context configuration:** selected Environment profile/source plus additive, namespaced ORRERY metadata/policy for persistent identity, lifecycle/data policy, isolation enforcement and mediated desktop integration. Standard Dev Container fields retain native semantics.

**Workspace:** a spatial work area in the shared 3D world. Each Workspace has a spatial frame, Window placements and a defined default view. Each native top-level window has exactly one Workspace assignment. Workspace operations do not affect container or process lifecycle.

**LaunchAttempt:** durable record of invocation request and observable outcome. A request does not prove process creation or Context membership.

**ApplicationInstance:** confirmed invocation whose process membership inside a Context container is established. It belongs to exactly one Context for its lifetime.

## 3. Core requirements

- Runtime is canonical owner of Context, LaunchAttempt and ApplicationInstance domain state; standard Dev Container configuration remains the authoritative base input, not a separate ORRERY ontology entity.
- Every Context owns a containerised execution environment.
- Separate Contexts have distinct container execution domains by default.
- Required isolation failure prevents launch; no host-process fallback.
- Dev Container configuration plus ORRERY extensions resolve to an immutable, versioned execution plan for create/rebuild.
- Persistent Context data is distinguished from disposable container state.
- Host integrations are explicit and mediated; no unrestricted host filesystem/session/device exposure by default.
- Workspace presentation/window placement is independent of Context membership.
- Each top-level window has exactly one Workspace assignment; no cloning or simultaneous multi-Workspace placement.
- Context switching does not migrate running processes.
- Only confirmed process membership inside the target container creates an ApplicationInstance.
- Delegated/unattributed activation is recorded without false Context attribution.
- Basic compositor operation survives runtime failure.

## 4. Subsystem ownership

Rust/Smithay provides the native Wayland compositor foundation and owns native protocol/surface facts, focus, outputs, input, DRM/KMS and frame scheduling. ORRERY adds the spatial presentation policy and protocol integration required by selected clients; it MUST prefer established Wayland protocols and existing desktop services over bespoke component mechanisms. Existing applications remain independent Wayland clients and retain their own toolkit/rendering. Node/TypeScript owns canonical domain, Context, Environment-profile reference and Dev Container configuration semantics, container-runtime adapter orchestration, launch records, Workspace policy, persistence and protocol coordination. React/TypeScript is an optional implementation framework for ORRERY-specific graphical interfaces; it is not a universal desktop component renderer and does not own native surface lifecycle or presentation. Container runtime implements OS execution/isolation behind an adapter. Database is accessed exclusively by Node.

## 5. Context execution contract

Use an ORRERY-owned container-runtime adapter. The concrete runtime is a technical decision. Required container properties include distinct filesystem view, user/mount/PID/IPC/UTS namespaces, network isolation or explicit network policy, cgroups v2 resource governance where supported, reduced capabilities, seccomp and available LSM enforcement. Prefer rootless operation.

systemd services/scopes may manage outer lifecycle; cgroups govern resources. Neither alone constitutes container isolation. If required container properties cannot be established, fail Context launch explicitly. Never launch directly on the host as a fallback.

## 6. Configuration contract

`devcontainer.json` is the definitive base specification. ORRERY-specific extensions are additive and namespaced. Resolve an immutable execution plan for create/rebuild using the upstream Dev Container CLI/ecosystem wherever possible. Persistent workspace/home/configuration data is explicit and survives rebuild only according to declared policy. Secrets are separate and redacted. Unsupported configuration is reported/rejected, not silently ignored.

## 7. Host integration contract

Wayland, portals, D-Bus, PipeWire, clipboard, notifications, GPU/devices, filesystem and networking require explicit integration policy, mediation and failure semantics. No unrestricted host session sockets or host-home mounts by default. Direct device access must document security implications.

## 8. Workspace contract

Every managed native top-level window has exactly one Workspace assignment. A Workspace is a spatial work area in the shared 3D world, with its own frame and default camera view. Windows are placed relative to that frame; optional region bounds describe the area but do not establish membership.

Moving a Window explicitly changes its Workspace assignment and spatial placement. Switching Workspaces navigates the view continuously and smoothly from the current camera pose to the destination Workspace's default view. It does not replace the scene, teleport the view, hide/show windows by Workspace membership, move windows, or change process/container lifecycle. Workspaces and their Windows remain in the shared scene even when outside the current view frustum. The active Workspace is a navigation destination, not an execution scope or visibility filter.

The camera transition is transient presentation/session state and does not overwrite durable Workspace view definitions or Window placement. An interrupted transition continues from its current interpolated pose. An ApplicationInstance may own multiple windows, each assigned to one Workspace. No window cloning.

## 9. Window layout policy contract

Every Workspace MUST support three primary layout policies: `tiling`, `scrolling` and `floating`. New Workspaces default to `tiling`. Policy is Workspace-scoped; different Workspaces may select different policies concurrently. A window may carry an explicit floating-overlay override in a tiling or scrolling Workspace.

Tiling MUST use an i3/Sway-style persistent container tree with horizontal/vertical splits, directional focus and movement, adjustable split weights, and preservation of the underlying tree across fullscreen. Scrolling MUST use a Niri-inspired ordered horizontal sequence of columns, vertically arranged windows within each column, configurable column-width modes, keyboard navigation and smooth focus-follow scrolling. Floating MUST support independent Workspace-local position/size, overlap, stacking, pointer/keyboard move and resize, and click-to-focus baseline behaviour.

Policy and arrangement are durable Workspace presentation state. Node owns canonical policy and arrangement; Smithay applies native geometry and owns focus/surface/configure lifecycle; OpenUSD projects the result. Layout changes MUST NOT alter Workspace assignment, Context membership, process/container lifecycle or spatial Workspace navigation. Niri-style scrolling is intra-Workspace viewport movement, not Workspace switching. Transient dialogs/popups/subsurfaces retain protocol parent semantics and are not automatically inserted as independent layout leaves. Fullscreen and floating overrides MUST preserve the underlying tiling/column arrangement.

The full normative policy, edge cases, persistence and acceptance contract is [Window Layout Policies](WINDOW_LAYOUT_POLICIES.md). These requirements belong to M004 and do not expand M001.

## 10. Launch contract

Every invocation request creates a LaunchAttempt with outcomes: requested, handed_off, confirmed, delegated_unattributed, failed, timed_out or unknown. Only confirmed creates an ApplicationInstance. Confirmation requires process membership inside the selected Context container. App-specific single-instance and D-Bus activation semantics are not generalised.

## 11. Desktop integration and component contract

ORRERY MUST follow an integration-first strategy. Prefer existing Linux/Wayland applications and services, established Wayland protocols/APIs, and existing libraries/frameworks before implementing replacements. Ordinary compatible Wayland clients remain independent clients; they are not required to become React components, ORRERY plugins or new domain entities. Conventional launchers, panels, docks, notification daemons, status utilities and settings applications SHOULD be adopted where they meet requirements.

Rust/Smithay provides the native compositor foundation. ORRERY owns native surface management and the additional spatial-desktop policy required to host, place, focus and coordinate clients. Established Wayland protocols SHOULD be preferred over bespoke ORRERY protocols. Smithay protocol availability and client compatibility MUST be verified for the selected version and implementation. React/TypeScript is an optional implementation framework for ORRERY-specific graphical interfaces, not a universal component renderer. Canonical domain state and operations remain runtime-owned and use explicit versioned contracts. Hyrx is used where asynchronous coordination or process decoupling justifies it, not as mandatory transport for every UI interaction. Component/client failure must not compromise compositor integrity or unrelated desktop operation. See [Desktop Component Model](DESKTOP_COMPONENT_MODEL.md), [ADR-0011](../decisions/ADR-0011-compositor-owned-desktop-component-model.md) and [ADR-0012](../decisions/ADR-0012-integration-first-desktop-ecosystem.md).

## 12. Terminal application and hosting contract

ORRERY MUST adopt an existing terminal emulator and MUST NOT implement its own terminal protocol parser, terminal screen-state engine, glyph renderer or terminal graphics implementation. OpenTUI is the preferred framework for ORRERY-authored terminal applications; it is not the compositor or Strategic Interface renderer. Terminal applications use ordinary PTY and terminal I/O and remain usable in external terminal emulators.

ORRERY SHOULD provide a native terminal surface for embedding terminal sessions in Workspaces, desktop panels and configuration interfaces. The terminal emulator owns terminal emulation and rendering; the compositor/presentation system owns native surface placement and focus; Context owns process execution and lifecycle; the application owns its functionality. Terminal integration is replaceable and must not leak emulator-specific types into domain contracts. Ghostty/libghostty is an embedded-backend candidate pending feasibility validation; Kitty is an external-host compatibility target. Initial sessions have one interactive presentation attachment and one effective PTY geometry. See [Terminal Hosting Architecture](TERMINAL_HOSTING_ARCHITECTURE.md) and [ADR-0010](../decisions/ADR-0010-existing-terminal-emulator-and-native-terminal-surfaces.md).

## 13. Protocol and recovery

Compositor/runtime protocol is versioned, bounded and asynchronous outside latency-critical compositor paths. Runtime state is authoritative; compositor native facts are reconciled after restart. Container handles and process IDs are transient and must be reconciled against durable Context definitions. UI reconnect obtains a revisioned snapshot.

## 14. Acceptance journey

Select or create a reusable Environment profile/source containing standard `devcontainer.json`; create a Context that references it and adds ORRERY Context metadata/policy; resolve the execution plan; build/start its isolated container; launch an application inside it; confirm process membership; assign its window to one spatial Workspace; switch to another Workspace through a continuous camera transition while the first Workspace remains in the scene and its applications continue running; then launch into a second Context and verify distinct container identities, process/filesystem isolation, explicit host integration and fail-closed behaviour.

## 15. Non-goals

Virtual-machine equivalence; protection against kernel compromise; no mandatory Docker Engine/OCI runtime domain dependency (Docker Engine remains the initial candidate); general Resource ontology; application capabilities; Host Capability Broker; universal app-launch compatibility; per-app containers; automatic process migration; multi-Workspace window cloning.
