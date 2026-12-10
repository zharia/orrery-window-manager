# ORRERY

<p align="center"><a href="https://zharia.github.io/orrery-window-manager/">Project website ↗</a></p>

<p align="center">
  <img src="docs/assets/branding/Futuristic%20Orrery%20Orbital%20Logo.png" alt="ORRERY — original cinematic orbital logo" width="760" />
</p>

<p align="center"><strong>A spatial Linux desktop and containerised development-environment manager</strong></p>

ORRERY combines two concerns without conflating them:

1. **Development-environment management:** persistent Contexts that own containerised execution environments, based on standard Dev Container configurations and extended by ORRERY Context semantics.
2. **Spatial window management:** independent Workspaces for window presentation, navigation and interaction.

A **Context is a persistent owner of a containerised execution environment**. Applications launched into a Context execute inside its container and share its execution domain. Different Contexts have distinct container execution domains by default. A Context is not merely a host process group, cgroup, systemd scope or visual grouping.

**Isolation is foundational, not optional future work.** Required container isolation must fail closed. ORRERY MUST NOT silently launch a Context application directly on the host when container runtime capabilities are unavailable. A container is an OS isolation boundary, not a virtual machine or a guarantee against kernel compromise; claims must match tested enforcement.

The Dev Container specification and devcontainer.json are the definitive base specification for every Context. An ORRERY Context is a superset of a Dev Container: standard fields retain their native semantics, while ORRERY adds persistent Context identity, lifecycle and data policy, isolation enforcement, and mediated desktop integration. ORRERY does not maintain a parallel native schema for standard Dev Container concepts; it intends to leverage the upstream CLI and ecosystem as extensively as practicable. Implementation support is staged and documented, and unsupported required settings fail explicitly.

### Run ORRERY

From a Linux virtual terminal (TTY), log in, enter this repository and run `bash run.sh`. The script checks the active VT and graphics device, builds with the native host Rust toolchain and starts the interactive Wayland session. It deliberately refuses to run from a terminal inside another graphical desktop. Every launch attempt is saved under `~/.local/state/orrery/logs/`; on failure, the script offers to submit the log as a GitHub issue (with your confirmation). See the [Working Core MVP operator guide](project/WORKING_CORE_MVP.md) for controls and limitations.

**Core controls:** Super+Enter launches Kitty; Super+Shift+Q fades ORRERY to black over 440 ms and exits only after the final page flip retires; Ctrl+Alt+F1–F12 switches virtual terminals; Alt+F4 closes the focused window. Ctrl+C is forwarded normally to the focused application.

The first delivery target is a usable native Wayland compositor, not the complete spatial desktop. Only after the end-to-end client journey passes on target hardware will feature expansion resume.

### Development automation

Developers and coding agents can use the [GitHub-to-local OpenCode bridge](docs/development/OPENCODE_GITHUB_BRIDGE.md) to dispatch implementation assignments to a developer's local OpenCode installation. The guide documents queue authoring, agent operating rules, monitoring and failure diagnosis.

### Core ontology

| Concept | Meaning | Owns |
|---|---|---|
| Workspace | Spatial work area in the shared 3D world, with a defined default view | Work-area frame, Window placement/layout and durable view definition |
| Context | Persistent owner of a containerised execution environment | Container lifecycle, isolation policy, process population and persistent data |
| Environment profile | Reusable reference to standard Dev Container configuration | Configuration source/revision; may be shared without sharing Context identity or lifecycle |
| Dev Container configuration | Standard base specification for Context | Standard devcontainer.json semantics |
| ORRERY Context extensions | Additive Context-specific configuration | Persistent identity, lifecycle/data policy, isolation and host integration |
| LaunchAttempt | Record of an invocation request | Selected target, Context configuration revision and observable outcome |
| ApplicationInstance | Confirmed application invocation | Identity and immutable Context association |

Every managed native top-level window belongs to exactly one Workspace at a time. A Workspace is a work area positioned in the shared 3D world, with its own spatial frame and defined default camera view. Windows are arranged within that area. A Workspace switch is continuous spatial navigation: the camera moves smoothly from the current view to the destination Workspace's view. The scene is not replaced, Windows are not hidden merely because another Workspace is active, and running applications are unaffected. A Window may be moved explicitly between work areas, but is not cloned across Workspaces. An ApplicationInstance may own multiple windows; each window has one Workspace assignment.

An ApplicationInstance is created only when process membership inside the selected Context container is confirmed. A delegated single-instance or D-Bus activation whose process cannot be attributed remains an unattributed LaunchAttempt.

An Environment profile is a reusable reference to standard Dev Container configuration and may be shared. Each Context records the source revision/snapshot it has adopted; profile updates require explicit adoption and do not silently mutate running or configured Contexts. The selected source plus per-Context ORRERY policy resolves into an immutable execution plan for each container creation/rebuild. Persistent Context data is distinguished from disposable container state. Secrets are handled separately from ordinary configuration.

### Technical overview

- TypeScript + Node.js LTS: canonical domain model, Context and Dev Container configuration semantics, container lifecycle orchestration, Workspace policy and persistence.
- Docker Engine is the initial compatibility-oriented container runtime candidate, accessed behind an ORRERY-owned adapter; the canonical Context configuration remains Dev Container-based.
- Rust + Smithay: native Wayland compositor foundation; ORRERY adds only the presentation policy and integration required for its spatial desktop.
- Existing Wayland applications, desktop utilities, protocols, libraries and frameworks are preferred for conventional desktop functionality. ORRERY integrates and composes them rather than recreating launchers, panels, docks, notification systems, status utilities or settings applications by default.
- React + TypeScript: preferred stack for ORRERY-authored graphical desktop applications and interfaces. Use standard React DOM, HTML, CSS and browser APIs, hosted as ordinary Wayland clients on the system browser runtime. Do not bundle a separate browser engine per application by default. React does not own native surface lifecycle, placement, focus, input routing or compositor authority. Existing desktop applications remain ordinary independent Wayland clients; React is not a requirement imposed on them. See [ADR-0023](docs/decisions/ADR-0023-react-dom-desktop-application-stack.md).
- OpenTUI: preferred framework for independent terminal applications, not the graphical desktop renderer.
- Existing terminal emulator behind an ORRERY-owned host adapter; Ghostty/libghostty is the embedded-backend candidate, while Ghostty, Kitty and compatible terminals can host applications externally. ORRERY does not implement terminal emulation.
- OpenUSD: canonical composed scene-description and scene graph; the stage is consumed through an isolated, versioned scene-service boundary. Three.js, Hydra and native renderers are consumers/adapters, not competing scene authorities.
- SQLite via the maintained Node binding (`better-sqlite3`): preferred persistence core, owned by Node and still gated for production integration. SQLite supplies its own WAL/transaction machinery; ORRERY does not implement a WAL. SurrealKV remains an isolated comparison spike, not the runtime default.
- HyrxCore/HyrxMQ: the sole ORRERY-owned messaging and service-contract substrate, including compositor/runtime communication and Context gateways. Node/amqplib and Rust/Lapin broker-level interoperability against HyrxMQ is verified; Context broker isolation/topology and ORRERY-specific application request/reply remain integration gates. Hyrx may carry application payload data where workload measurements and transport limits justify it; out-of-band transfer is an option, not a mandate. Standard Wayland protocols remain the client-facing interface for Wayland applications.
- OpenUSD-backed spatial presentation and modality-independent 3D interaction are foundational. Conventional Wayland surfaces are 2D content planes in the shared 3D scene; native 3D objects use the same target-resolution and semantic-action model.
- Native Rust/Cargo, Node.js and pnpm toolchains for development.

### Why OpenUSD is a strategic advantage

OpenUSD is not being added as a fashionable 3D dependency. It replaces an entire class of infrastructure ORRERY would otherwise have to invent, maintain and eventually translate: a mature, composable description of a spatial world.

ORRERY's interface is not merely a collection of rectangles on a monitor. It is intended to let people arrange, navigate and reason about applications, Workspaces and information in a persistent spatial environment. OpenUSD gives that environment a canonical scene model shared by the desktop's presentation engine and any future spatial tools.

**The principal advantages are structural:**

- **One scene model, many consumers.** The same composed `UsdStage` can feed a 2D overview, a Three.js-based spatial view, Hydra or a native renderer, inspection tools and future scene-processing services. Renderer changes need not force a rewrite of the scene model or a second graph with lossy translations.
- **Layer composition instead of ad-hoc state merging.** Workspace-authored arrangements, generated live-window projections, user overrides and temporary session state can remain separate contributions. OpenUSD composes them under explicit strength rules. A temporary selection or a user's layout preference need not overwrite runtime facts or the durable Workspace arrangement.
- **Reusable spatial structures.** References, variants and payloads provide standard mechanisms for reusable Workspace templates, application constellations, scene variants and selectively loaded regions. Payloads can keep large or optional scene branches out of the active working set.
- **A mature transform and geometry vocabulary.** Standard schemas such as `UsdGeom` supply transforms, hierarchy, bounds, cameras and geometry descriptions. ORRERY can build spatial placement, anchors, region boundaries, viewport framing and future geometric navigation on an established substrate instead of a bespoke collection of matrix and node conventions.
- **Interoperability and inspectability.** USD is used across visual-effects, animation, design, simulation and 3D tooling. This gives ORRERY a path to inspect, generate, exchange and validate scene assets with an existing ecosystem rather than trapping its spatial model in a private format.
- **A sound foundation for spatial evolution.** Saved Workspace layouts, multi-display arrangements, application groupings, alternate views, spatial bookmarks, scene previews and future 3D environments can all be expressed as compositions of the same scene model. These capabilities can be introduced incrementally; they do not require a 3D desktop to be the first usable interface.
- **A stronger separation of concerns.** USD describes what is spatially composed and how it is presented. It does not decide who owns a Context, whether a process exists, whether a user is authorised, whether a Wayland surface is alive, or which surface has keyboard focus. Those authorities remain with Node and Smithay.

**Concrete ORRERY use-cases**

| Use-case | OpenUSD's contribution |
|---|---|
| Persistent Workspace layouts and views | Durable work-area frames, Window arrangements and default camera views in Workspace-owned layers |
| Live application/window map | Replaceable runtime projection of currently mapped windows, keyed by stable ORRERY IDs |
| User-customised arrangements | Stronger user-override opinions without rewriting generated runtime projections |
| Navigation, selection and previews | Transient session-layer opinions that can be discarded cleanly |
| Workspace templates and application constellations | Reusable referenced scene structures and variants |
| Large or optional spatial regions | Payloads and bounded composition/working sets |
| Multi-output and alternate views | Explicit coordinate frames and view-specific composition, without confusing output pixels with world units |
| Renderer evolution | One canonical scene consumed through replaceable 2D, Three.js, Hydra or native adapters |
| Future spatial information tools | A common spatial substrate for regions, anchors, geometry, visualisation and simulation-oriented extensions |

**Why not write our own scene graph?** A bespoke graph would still need stable identity, transform semantics, hierarchy, layer precedence, composition, references, variants, payload/loading policy, asset resolution, persistence, tooling and renderer adapters. Implementing those independently would consume effort without differentiating ORRERY. It would also create a proprietary format and a permanent translation boundary between the desktop and the wider 3D ecosystem. OpenUSD lets the project spend its complexity budget on its actual differentiators: Context isolation, semantic navigation, spatial interaction and the integration of a secure Wayland desktop.

This choice has real costs. OpenUSD is a substantial native C++ dependency; composition and asset resolution need resource limits and security policy; its layer model needs disciplined ownership; and the TypeScript runtime requires a well-defined service boundary. Those costs are being measured rather than hidden. The current Python binding spike is evaluation-only, not a production runtime decision.

**The authority boundary is deliberate:** OpenUSD is canonical for the composed spatial scene; Node remains canonical for domain identity, Workspace assignment, Context lifecycle and authorisation; Smithay remains canonical for native Wayland surfaces, input, focus, buffers and actual presentation. Coordinate conversion is explicit and calibrated per output/frame owner, identified explicitly in the mapping—there is no assumed universal DPI. USD prim paths are mutable scene addresses, never ORRERY identity. USD hierarchy and visibility never become semantic membership or existence facts.

Read the [OpenUSD adoption decision](docs/decisions/ADR-0017-openusd-canonical-scene-graph.md), [prim schema](docs/architecture/OPENUSD_PRIM_SCHEMA.md) and [scene-service design](docs/architecture/OPENUSD_SCENE_SERVICE.md) for the implementation contract.

### Integration-first principle

ORRERY is an integration and orchestration project, not an attempt to recreate a conventional Linux desktop stack. Prefer, in order: adopt an existing application or service; use an established Wayland/Linux protocol or API; integrate an existing library/framework; compose compatible components; and implement new ORRERY-specific functionality only where a concrete requirement remains unmet. Existing applications remain independent clients wherever possible. Do not introduce a bespoke component framework, protocol, service or UI implementation merely to make software look native to ORRERY. Compatibility is validated against the actual protocols and behaviours required; it is not assumed from a project's name or toolkit.

### Architecture and governance

- [ADR-0023: React DOM as the First-Party Desktop Application Stack](docs/decisions/ADR-0023-react-dom-desktop-application-stack.md)
- [ADR-0017: OpenUSD as the Canonical Scene Graph](docs/decisions/ADR-0017-openusd-canonical-scene-graph.md) · [OpenUSD Prim Schema](docs/architecture/OPENUSD_PRIM_SCHEMA.md) · [OpenUSD Scene Service](docs/architecture/OPENUSD_SCENE_SERVICE.md)

- [ORRERY Ontology](docs/ontology/ORRERY_ONTOLOGY.md) · [Machine-readable ontology registry](packages/ontology/ontology.json) · [Ontology Governance](docs/ontology/ONTOLOGY_GOVERNANCE.md) · [Ontology Changelog](docs/ontology/ONTOLOGY_CHANGELOG.md)
- [Design Principles](docs/architecture/DESIGN_PRINCIPLES.md)
- [Architecture and Separation of Duties](docs/architecture/ARCHITECTURE.md)
- [Spatial Input Model](docs/architecture/SPATIAL_INPUT_MODEL.md)
- [Spatial Workspaces and Continuous Navigation — ADR-0019](docs/decisions/ADR-0019-spatial-workspaces-and-continuous-navigation.md)
- [Wayland Protocol Reference](docs/architecture/WAYLAND_PROTOCOL_REFERENCE.md) · [Smithay 0.4.4 API and Feature Audit](docs/architecture/SMITHAY_0_4_API_FEATURE_AUDIT.md)
- [Context Execution Model](docs/architecture/CONTEXT_EXECUTION_MODEL.md)
- [Dev Container Architecture](docs/architecture/DEV_CONTAINER_ARCHITECTURE.md)
- [ADR-0009: Dev Container as Context Base Specification](docs/decisions/ADR-0009-devcontainer-as-context-base-spec.md)
- [Context Integration Model](docs/architecture/CONTEXT_INTEGRATION_MODEL.md)
- [Configuration Architecture](docs/architecture/CONFIGURATION_ARCHITECTURE.md)
- [Project Scope](docs/architecture/PROJECT_SCOPE.md)
- [Architecture Closure and Decision Register](docs/architecture/ARCHITECTURE_CLOSURE.md)
- [Architecture Review Checklist](docs/architecture/ARCHITECTURE_REVIEW_CHECKLIST.md)
- [System Specification](docs/architecture/SYSTEM_SPECIFICATION.md)
- [Testing Strategy](docs/testing/TESTING_STRATEGY.md)
- [Gesture-Driven Application Launcher](docs/architecture/GESTURE_DRIVEN_LAUNCHER.md)
- [Desktop Component Model](docs/architecture/DESKTOP_COMPONENT_MODEL.md)
- [Integration and Reuse Review](docs/architecture/INTEGRATION_REUSE_REVIEW.md)
- [ADR-0011: Compositor-Owned Native Presentation and Desktop Integration](docs/decisions/ADR-0011-compositor-owned-desktop-component-model.md)
- [ADR-0012: Integration-First Desktop Ecosystem](docs/decisions/ADR-0012-integration-first-desktop-ecosystem.md)
- [Terminal Hosting Architecture](docs/architecture/TERMINAL_HOSTING_ARCHITECTURE.md)
- [Messaging Architecture](docs/architecture/MESSAGING_ARCHITECTURE.md)
- [ADR-0014: Hyrx Standard Application Messaging](docs/decisions/ADR-0014-hyrx-standard-application-messaging.md)
- [ADR-0015: Hierarchical Context Messaging](docs/decisions/ADR-0015-hierarchical-context-messaging.md)
- [ADR-0010: Existing Terminal Emulator and Native Terminal Surfaces](docs/decisions/ADR-0010-existing-terminal-emulator-and-native-terminal-surfaces.md)

### Branding assets

- [Original cinematic logo — README artwork](docs/assets/branding/Futuristic%20Orrery%20Orbital%20Logo.png)
- [Cosmic orbital emblem — project website logo](docs/assets/branding/ORRERY_%20Cosmic%20Orbital%20Emblem.png)

### Monorepo

```text
apps/runtime/             Node process composition root
apps/strategic-ui/        React graphical strategic interface and renderer adapter
apps/terminal/             independently launchable terminal applications (planned)
rust/compositor/          Rust / Smithay compositor
packages/contracts/       Versioned domain and IPC contracts
packages/ontology/        Canonical ontology definitions
packages/information-spaces/
packages/transformations/
packages/geometry/
packages/navigation/
packages/presentation/    Renderer-neutral scene model and layout contracts
packages/persistence/
packages/test-support/
docs/architecture/ development/ ontology/ testing/ decisions/
project/milestones/ project/sprints/ project/templates/ project/tracking/
```


### First live display test

A non-destructive hardware probe cannot show pixels. To put ORRERY's diagnostic test pattern on the physical display, use the live DRM presentation runner:

```sh
bash show.sh
```

Run it from the **active Linux virtual terminal**, not from a terminal emulator inside COSMIC or another graphical session. For the established hardware setup, switch to VT4 (Ctrl+Alt+F4), log in, enter the repository checkout and run the command. The launcher checks that it is running on the foreground VT, pulls the latest fast-forwardable revision, builds the Rust compositor and starts `--monitor-drm` against `/dev/dri/card1` by default. Override the device with `ORRERY_DRM_DEVICE=/dev/dri/cardN bash show.sh` only when the selected primary node differs.

**This is an actual display takeover test:** ORRERY applies a KMS modeset and continuously submits GBM-backed diagnostic frames. It will replace the active VT's display while running; it is not a read-only probe and does not preserve the previous desktop image. Stop the monitor with an external `SIGTERM` (for example, from another VT). `Ctrl-C` is forwarded to the focused Wayland client and is not a compositor shutdown shortcut; in terminal applications it retains its conventional interrupt meaning. `SIGINT`/`SIGTERM` remain available as process-level shutdown signals when delivered externally. `run.sh` retains a local launch log and, on a non-zero exit, automatically creates a GitHub issue with a bounded excerpt of that log when the GitHub CLI (`gh`) is installed and authenticated. This error report excludes screenshots, strace traces and profiling artefacts; the local log is retained. Do not run it from the graphical desktop session. No `sudo`, permission changes or process termination are required.

The test pattern is a dark-blue field with a cyan frame counter and orientation markers. A white, dark-outlined software mouse arrow is composited into every GBM frame. Relative mouse deltas are scaled against the selected output extent; absolute pointing-device coordinates are mapped directly into the normalised output space. The pointer begins at the centre of the display and is clamped to the output bounds. This is a visible diagnostic cursor only: pointer focus, buttons, grabs, window hit-testing and Wayland client delivery are not yet implemented. The complete console output is retained in `reports/presentation/<timestamp>/`. A successful build is not proof of presentation: look for `Initial diagnostic frames queued`, subsequent DRM vblank/page-flip completions, and a non-zero completed-frame count in the shutdown summary. Report the generated directory if the screen remains unchanged or the command fails.


### Current status

**ORRERY is not yet a usable desktop. The active strategy is Working Core MVP first; M001 is the only active milestone.** The repository has a persistent diagnostic DRM/KMS/GBM output path, a live Wayland client protocol path, XDG/SHM lifecycle handling and client-buffer presentation groundwork. These components do not yet amount to a complete interactive desktop: functional keyboard/pointer delivery and focus, basic window-management operations and full target-hardware acceptance remain outstanding.

The immediate objective is deliberately narrow: start on the target VT, display an ordinary XDG/SHM client on one physical output, operate it with keyboard and pointer, manage two ordinary clients with basic focus/stacking/move/resize/close behaviour, and shut down cleanly. The current development increment now creates real Smithay keyboard/pointer handles when libinput discovers devices, forwards physical key and pointer events, hit-tests mapped XDG surfaces and applies click-to-focus/raise. This input path is committed but has not yet passed a complete CI run or target-hardware acceptance; move/resize/close policy remains outstanding. No Node runtime, Hyrx, OpenUSD, strategic UI, launcher, terminal hosting, multi-output policy or advanced rendering feature may block this core. M002–M012 are parked until M001 passes its target-hardware acceptance gate. Existing work in those areas is retained as groundwork, not active scope.

Future messaging integration may use HyrxCore/HyrxMQ only; Hyrx++ is not part of ORRERY. See the [Working Core delivery plan](project/DELIVERY_PLAN.md), [M001 acceptance criteria](project/milestones/m001-native-compositor-foundation.md) and [sprint status](project/tracking/SPRINT_STATUS.md).

### Delivery plan

- [Implementation Plan and 47-sprint breakdown](project/DELIVERY_PLAN.md)
- [Architecture and delivery audit](project/ARCHITECTURE_AND_DELIVERY_AUDIT.md)
- [Roadmap](project/ROADMAP.md) · [Sprint index](project/sprints/SPRINT_INDEX.md) · [Project status](project/tracking/STATUS.md)

### Development

See [Development Bootstrap](docs/development/BOOTSTRAP.md) for native host toolchain installation, verification and test commands.

```sh
Install the native host toolchains listed in [Development Bootstrap](docs/development/BOOTSTRAP.md)
corepack prepare pnpm@9.15.9 --activate
pnpm install
pnpm build
pnpm typecheck
pnpm test
cargo test --manifest-path rust/Cargo.toml --workspace
```

### Governance

Every change traces to a requirement, ontology term, ADR, milestone or defect. Changes to Context ownership, container isolation, persistent data or host integration require an ADR and affected-document review. Do not weaken the Context container boundary for implementation convenience. Apply the [Architecture Review Checklist](docs/architecture/ARCHITECTURE_REVIEW_CHECKLIST.md) to all changes touching Context execution or host integration. Tests and tracking updates accompany implementation. Do not claim completion without reproducible evidence.

**Licence:** TBD. No licence is asserted until selected by the repository owner.


### OpenUSD implementation evidence

The current evaluation path is no longer a mocked boundary: the Node Workspace coordinator talks to a separately supervised Python/OpenUSD process over a private Unix-domain socket. It reuses ORRERY's length-prefixed protocol and version handshake; the service checks Linux peer credentials and enforces a private socket directory/file. Node sends revisioned mutations, requests domain-snapshot reconciliation and receives composed USD snapshots. The end-to-end test verifies Workspace/Window lifecycle delivery, independent Node/USD revisions, preservation of a user-authored transform and visibility through reconciliation, world-placement preservation during Workspace moves, and stale projection cleanup. This proves that OpenUSD can sit behind a process boundary without entering Smithay's compositor hot path.

This is an evaluation harness, not a final production binding decision. The Python `usd-core` process remains a candidate against a native C++ service or a Rust/native adapter; process supervision, durable outbox/recovery, asset sandboxing, production resource limits and target-hardware integration remain gates.


### wgpu / GBM / Smithay hardware gate

The wgpu GLES software-rendering and DMA-BUF API compile checks are complete, but the physical-device interop experiment is not. ORRERY must render into an actual GBM allocation from its selected DRM device and have Smithay consume that same allocation with verified synchronization before zero-copy is claimed.

See the [wgpu ↔ Smithay source audit](docs/architecture/WGPU_SMITHAY_INTEROP_AUDIT.md) and the [hardware experiment protocol](docs/testing/WGPU_GBM_HARDWARE_EXPERIMENT.md). The protocol is documented; the executable hardware harness and physical run remain outstanding.


The first selected-device GBM hardware increment is implemented as `--probe-gbm-export`: it allocates and exports a real single-plane BO through the existing generation-owned DRM/GBM resource owner and reports the allocation metadata. See the [hardware experiment protocol](docs/testing/WGPU_GBM_HARDWARE_EXPERIMENT.md). This is allocation/export groundwork only; wgpu import, rendering, synchronization and same-BO Smithay consumption remain unverified.
