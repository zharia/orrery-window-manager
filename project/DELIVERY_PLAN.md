# ORRERY Implementation Plan

- Plan revision: 2026-12-14
- Execution directive: preserve the accepted native core; advance one bounded golden-path sprint at a time
- Status: Approved planning baseline; implementation status remains tracked separately
- Normative architecture: `docs/architecture/`, `docs/decisions/` and `docs/ontology/`
- Tracking: [Project Status](tracking/STATUS.md) · [Sprint Status](tracking/SPRINT_STATUS.md) · [Risk Register](tracking/RISKS.md)

This is the canonical implementation plan. Per-milestone and per-sprint files link here to avoid competing copies of the schedule. Sprint completion requires evidence, not merely implementation intent or a green unrelated CI run.

## 1. Delivery strategy

The project is governed by a core-first delivery strategy, not an indefinite freeze. The product owner has accepted the current native desktop as the interim baseline and authorised downstream work. Preserve compositor correctness and independence, but do not hold runtime, ontology, Workspace or visual-system work hostage to deferred hardware validation.

**Working Core MVP (M001):** the defined technical target remains a native Smithay compositor hosting ordinary XDG/SHM clients with input/focus, basic window operations and clean shutdown. The product owner has accepted the current native desktop as an interim baseline, explicitly deferring target-hardware and two-client acceptance evidence. This releases the roadmap to proceed; it does not convert unverified criteria into passed tests. Keep the compositor independently usable without Node, Hyrx, OpenUSD or strategic UI.

A sprint closes only when its user-visible behaviour works end to end. A protocol harness, compiled scaffold, unit tests, design document or unrelated green CI run is supporting evidence—not acceptance. Hardware-dependent claims require a run on the target machine. Keep one active implementation sprint at a time.

\`\`\`mermaid
flowchart TD
  M001[M001 Working native compositor core] --> GATE{Owner accepts interim native baseline}
  GATE --> M002[M002 Runtime and messaging]
  M002 --> M003[M003 Ontology and semantic validation]
  M003 --> M008[M008 Context execution and Dev Containers]
  M003 --> M004[M004 Workspace and spatial navigation]
  M008 --> M006[M006 Strategic interface and desktop integration]
  M004 --> M006
  M005[M005 Transformation engine] -. deferred .-> M007[M007 Geometric engine]
  M006 -. deferred .-> M007
  M005 -. deferred .-> M009[M009 Multidimensional representation]
  M007 -. deferred .-> M009
  M008 -. deferred .-> M011[M011 Persistence and recovery]
  M011 -. deferred .-> M010[M010 Temporal information]
  M001 --> M012[M012 Production hardening and release]
  M002 --> M012
  M003 --> M012
  M004 --> M012
  M005 --> M012
  M006 --> M012
  M007 --> M012
  M008 --> M012
  M009 --> M012
  M010 --> M012
  M011 --> M012
\`\`\`

**Immediate critical path:** M001 has been accepted by the product owner as the interim native-desktop baseline, with hardware verification deferred. Proceed through M002 → M003 → M008/M004 → M006, respecting the declared dependencies and keeping one sprint active. M004 establishes canonical spatial Workspace semantics; M006 delivers the first visual implementation of the articulated-workspace metaphor. M005, M007, M009 and M010 remain deferred enhancements and must not displace the first usable desktop.

**Accepted graphical application direction (post-M001):** ORRERY-authored graphical applications use TypeScript + React DOM with standard HTML/CSS/browser APIs, hosted as ordinary Wayland clients through the system browser runtime. No WebView framework, React Native renderer, browser host, launcher or strategic UI is introduced during M001. With the interim M001 baseline accepted and M002/M003/M004/M008 dependencies satisfied, M006 may begin with a bounded React DOM client-host proof; the acceptance evidence and authority boundaries are specified in [ADR-0023](../docs/decisions/ADR-0023-react-dom-desktop-application-stack.md) and [Desktop Component Model](../docs/architecture/DESKTOP_COMPONENT_MODEL.md).

## Product design direction

The approved post-M001 visual direction is documented in [ORRERY Art Direction](../docs/design/ART_DIRECTION.md): an articulated origami application workspace within a procedural 3D environment, with activity-responsive visual emphasis and genuine environmental evolution. Settled application content surfaces are regular rectangles, while limited triangular facets may create non-rectangular intermediate transition geometry that resolves back to valid rectangular surfaces; applications remain legible; folding and camera navigation are independent; transient HUD controls auto-hide during inactivity; and environmental visibility gradually increases when the user is not interacting. Spatial composition keeps the active application dominant while retaining environmental context through independent camera framing, application-prominence and environmental-depth controls: zoom changes visible extent, not workspace layout or fold state, and zooming must not mechanically scale away active-app priority. The default visual hierarchy places the active application in a crisp foreground tier, secondary applications in a recognisable middle tier, and the environment in an expansive background/peripheral tier. The world is not merely animated scenery: it evolves coherently through day/night, seasons, weather, ecological response and, at slower scales, geological or architectural ageing. Environmental state has continuity and history, respects configurable geographic/climatic context, and supports natural, accelerated and curated time. The environment remains subordinate to applications and independent of application identity, layout and lifecycle. This direction is the approved product target; implementation follows the revised milestone dependencies and active-sprint discipline. M004 owns spatial semantics/navigation, M006 owns the first visual identity and time-aware presentation contracts, M007 owns optional advanced geometry/volumetrics, and M010 remains the planned home for general temporal information and durable temporal semantics.

## 2. Milestone register

| ID | Milestone | Depends on | Sprints | Status |
|---|---|---|---:|---|
| M001 | Native Compositor Foundation / Working Core MVP | Repository bootstrap | 5 | **Product-owner accepted as interim baseline** — target-hardware and two-client verification remain deferred, not claimed |
| M002 | Runtime and Messaging Foundation | M001 interim baseline accepted | 4 | **Active** — S002-01 runtime shell/contracts; S002-02 transport integration foundations |
| M003 | Ontology and Semantic Record Foundation | M002 | 3 | Existing registry/envelope groundwork retained; S003-03 remains to complete |
| M004 | Workspace, Spatial Model and Navigation | M001, M002, M003 | 3 | Sequenced after M002/M003; first spatial-semantic milestone for the metaphor |
| M005 | Transformation Engine | M003 | 3 | Parked — blocked by core-first gate |
| M006 | Strategic Interface and Desktop Integration | M001, M002, M003, M004, M008 | 5 | Visual delivery milestone; follows Workspace and Context foundations |
| M007 | Geometric Engine | M004, M005, M006 | 5 | Parked — blocked by core-first gate |
| M008 | Context Execution and Dev Container Integration | M002, M003; minimum durable registry port | 6 | Parked — blocked by core-first gate |
| M009 | Multidimensional Representation and Interpolation | M005, M006, M007 | 2 | Parked — blocked by core-first gate |
| M010 | Temporal and Dynamic Information | M003, M005, M008, M011 | 3 | Parked — blocked by core-first gate |
| M011 | Persistence and Recovery | M002, M003, M008 | 4 | Parked — blocked by core-first gate |
| M012 | Production Hardening and Release | M001–M011 | 4 | Parked — blocked by core-first gate |

Total: **47 bounded sprints**. IDs are retained from the existing repository; dependency order is explicit and is not required to follow numeric milestone order.

## 3. Milestones and sprint breakdown

### Active execution sequence — M001 only

The following sequence overrides any broader feature inventory in this plan. Historical implementation notes record what exists; they do not authorise parallel expansion.

| Sprint | Deliverable | Required user-visible result | Gate |
|---|---|---|---|
| S001-01 | Minimal reproducible compositor build and VT/session lifecycle | Clean checkout builds; compositor acquires/releases target VT and DRM device safely | Repeatable launch/shutdown on target hardware |
| S001-02 | Native output plus client buffer presentation | Ordinary XDG toplevel attaches SHM content and those pixels are composited to the DRM/KMS output | Visible client window on physical output |
| S001-03 | Real Wayland seat and input delivery | Dynamic seat capabilities, keyboard/pointer forwarding, hit-testing and click-to-focus are implemented; preserve millisecond timestamps and verify with real clients | Physical keyboard and pointer operate the focused client on target hardware |
| S001-04 | Minimal window-management policy | Map/unmap, stacking, click-to-focus, middle-button drag move, Alt+Arrow resize and Alt+F4 close; verify two-client operation | Two ordinary clients can be focused, moved, resized and closed in one session |
| S001-05 | Working Core MVP integration and target-hardware acceptance | Start compositor, launch ordinary clients through manual/external path, operate them, shut down cleanly | Complete end-to-end target-hardware acceptance |

**Scope control:** SHM is the mandatory first client-buffer path. GPU/DMA-BUF optimisation must not block SHM presentation. One output is sufficient. Do not add layer-shell, clipboard, XWayland, multi-output policy, OpenUSD projection, spatial navigation, launcher, terminal hosting, Hyrx runtime IPC or additional rendering modalities unless a concrete defect prevents the defined journey. Sprints are sequential, not parallel.

**Downstream gate:** the product owner's interim acceptance of M001 releases M002. M003 and M004 follow their declared dependencies; M004 is the spatial-semantic foundation for the metaphor, and M006 is its visual/presentation delivery. Existing groundwork should be reused rather than rewritten. HyrxCore/HyrxMQ is the only Hyrx component eligible for ORRERY use; Hyrx++ is explicitly out of scope.


## M001 — Native Compositor Foundation

**Objective:** Deliver a real, minimal DRM/KMS-backed Smithay Wayland compositor that hosts ordinary native Wayland clients independently of Node and Hyrx.

**Scope:** Rust/Smithay; one DRM/KMS output, libseat, udev, GBM/EGL/GLES; Wayland core, SHM and XDG Shell; input/focus; client buffer presentation; basic move/resize/close; safe output lifecycle.

**Non-goals:** Strategic renderer, Context runtime, bespoke shell utilities, in-house terminal emulator, broad protocol implementation without a client requirement.

### S001-01 — Repository and Toolchain Baseline *(In progress; target-machine acceptance outstanding)*
- **Goal:** Reproducible clean-checkout build and engineering gates.
- **Work:** Pin Rust/Node/pnpm; validate Nix shell and lockfiles; align package scripts/CI; document clean Linux bootstrap and agent onboarding.
- **Exit:** Clean locked build; Rust format/clippy/test and TS build/typecheck/test in CI; commands match docs; lockfiles committed; reproducible clean-run evidence attached.

### S001-02 — DRM/KMS and Client Presentation *(Implementation path present; target-machine acceptance outstanding)*
- **Goal:** Convert hardware preflight into interactive Smithay backend bootstrap.
- **Work:** libseat session, DRM device selection, udev, GBM/EGL/GLES, calloop, backend lifecycle, diagnostics and clean shutdown.
- **Implemented diagnostic slice:** `--probe-drm` registers libseat, udev and DRM event sources with calloop and dispatches a bounded 100 ms smoke cycle without modesetting or presentation. `--monitor-drm` uses a persistent calloop dispatch loop, integrates SIGINT/SIGTERM through calloop's signalfd source, and handles session pause/resume by retiring the old DRM notifier/resource owner and acquiring a fresh, master-verified resource generation through the still-live libseat session. Replacement is sequenced as five fallible stages (retire notifier, release owner, acquire replacement, register notifier, publish generation); failure-injection tests verify short-circuit ordering. Owner/monitor generation equality and checked increment prevent stale or wrapped generations. Each persistent generation owns EGL/GLES, KMS output surfaces and GBM buffered surfaces; format/modifier intersection and atomic test-only validation occur during buffered-surface construction. The monitor queues a deterministic diagnostic frame per output, thereby performing the initial diagnostic modeset, then retires exact frame IDs and queues one successor only on that output's vblank. A monotonic three-second pending-frame deadline is checked on a 250 ms dispatch poll; mismatched completion, timeout, notifier error, render/queue failure, selected-device removal or failed session reacquisition requests terminal shutdown. The renderer, buffers, surfaces and DRM/GBM descriptors are generation-owned and reconstructed before a resumed generation is published. This path remains diagnostic: it does not register libinput, create a Wayland display/socket or protocol globals, accept clients, render client content or implement compositor scene/focus policy. No target-hardware execution has yet verified the diagnostic modeset/page-flip or VT-resume behaviour.
- **Verification:** CI run [139](https://github.com/zharia/orrery-window-manager/actions/runs/47719316477) passed the event callback changes. CI run [145](https://github.com/zharia/orrery-window-manager/actions/runs/47719908272) passed Rust format, Clippy and tests plus TypeScript build/typecheck/tests for the persistent monitor. Final dispatch-error teardown hardening is in commits `388f0418d225f0b98275d53a5861c858ab8154f2` and `170a578cd8fa771a01040fe058719f434460b79f`; CI run [147](https://github.com/zharia/orrery-window-manager/actions/runs/47720113208) passed both Rust and TypeScript jobs. Added an explicit backend lifecycle state (`Acquiring`, `Active`, `Paused`, `Stopping`, `Failed`) with terminal failure semantics and transition tests in commit `580ec97b29bfe04568dd99a76fc95ec808baa47c` / follow-up `1b7ae4df14c02b7658af5c23c4905b6b8a59cfd4`; CI run [150](https://github.com/zharia/orrery-window-manager/actions/runs/47720514091) exposed a formatting-only failure before Clippy/tests; corrected in commit `40bfc297961bcf9f69ff2025b7d15c6d31139405`. The corrected head's CI run is [pending](https://github.com/zharia/orrery-window-manager/actions/runs/47721072091).
- **Session-resume safety and replacement:** Smithay 0.4.4's `DrmDevice::activate(false)` can suppress DRM-master reacquisition failure and still return success; its FD privilege flag is private. ORRERY never reuses that path. The monitor now removes the old DRM notifier, drops the old GBM/DRM owner, opens a fresh libseat-managed FD, constructs and explicitly master-verifies a replacement DRM/GBM graph, registers its notifier, and publishes the next generation only after all steps succeed. Any failure is terminal. This is same-device session-resume recovery for the diagnostic DRM/GBM graph; EGL/GLES renderer, output configuration and compositor state are not yet present and therefore are not rebuilt. See `docs/architecture/SMITHAY_0_4_API_FEATURE_AUDIT.md` §§4.2–4.4.
- **KMS discovery, planning and surface construction:** the diagnostic obtains a connector inventory through the master-verified DRM device using non-forced connector queries; the snapshot may reflect cached metadata and is not hotplug reconciliation. A hardware-independent planner proposes independent connector/encoder/CRTC assignments. It reserves compatible current assignments across connectors before fallback, then chooses the lowest unreserved compatible free CRTC; seven planner tests cover deterministic ordering, current-assignment preservation, uniqueness and failure cases. Mode selection prefers an explicitly preferred mode, otherwise maximum pixel area then refresh rate with deterministic tie-breaks; four additional tests cover mode selection. A read-only Smithay plane inventory reports primary/cursor/overlay availability and primary-plane format counts for each proposed CRTC. The construction phase then resolves the selected mode to the kernel mode object and creates generation-owned `DrmSurface` instances, claiming Smithay primary planes without applying a modeset. Eleven hardware-independent KMS tests cover planning and mode selection; registry tests cover duplicate connector/CRTC rejection. This remains a baseline heuristic, not a user-configurable display policy; clone/mirror groups, primary-output policy, bandwidth/format validation and actual output presentation remain outstanding.
- **Smithay output lifecycle and validation audit:** `DrmDevice::create_surface` constructs a CRTC/primary-plane surface and claims a primary plane without applying the modeset; `DrmSurface::use_mode` changes pending state; `commit` applies pending state and can modeset; `page_flip` is for steady-state framebuffer changes. The DRM event source must be registered before event-producing commits/page flips. `DrmSurface::test_state` requires concrete plane/framebuffer state. Smithay's `GbmBufferedSurface::new` is the supported next boundary: it intersects GBM/renderer/primary-plane formats and modifiers, allocates an initial GBM buffer, creates a DRM framebuffer and invokes atomic test-only validation with `allow_modeset=true`; legacy mode cannot provide equivalent non-mutating validation. ORRERY still needs EGL display/context, GlesRenderer and GbmAllocator initialisation before this can be integrated. The compositor-owned resource generation must own buffered surfaces and drop them before GBM/DRM. See `docs/architecture/SMITHAY_0_4_API_FEATURE_AUDIT.md` §4.5.
- **Verification:** plane inventory format-count correction passed full CI in [run 47729332788](https://github.com/zharia/orrery-window-manager/actions/runs/47729332788). Global current-CRTC reservation passed Rust formatting, Clippy with warnings denied, all 25 Rust tests, TypeScript build/typecheck/tests in [run 47729830672](https://github.com/zharia/orrery-window-manager/actions/runs/47729830672). Smithay surface lifecycle audit Pages build/deploy passed in [run 47729995972](https://github.com/zharia/orrery-window-manager/actions/runs/47729995972).
- **Outstanding:** Promote the diagnostic resource-generation coordinator into compositor-owned backend state; add hotplug/device-selector re-resolution and replacement; register/dispatch libinput; integrate the Wayland display/socket and core globals into the compositor-owned event loop; implement XDG Shell surface lifecycle, configure/ack and client buffer attachment; integrate client rendering and frame callbacks; extend failure injection into descriptor/master/GBM acquisition internals and validate diagnostic modeset, sustained page-flip and VT/session-resume behaviour on target hardware.
- **Exit:** Interactive compositor starts on supported TTY; session/DRM resources release cleanly; connector detected; failure paths safe. Diagnostic probe/monitor is not counted as compositor implementation.

### S001-03 — Wayland Globals and Surface Lifecycle
- **Goal:** Host ordinary Wayland clients.
- **Implemented protocol bootstrap and client exercise:** a separate `--wayland-smoke` mode creates `wayland_server::Display`, registers an automatically selected Wayland socket and exposes Smithay's `wl_compositor`/`wl_subcompositor`, `wl_shm` and `xdg_wm_base` globals. It accepts clients and dispatches protocol requests through calloop. Smithay's SHM buffer hooks process surface commits; XDG toplevels receive an initial configure, and popup objects are tracked. A minimal `SeatHandler`/`SeatState` satisfies Smithay's XDG Shell delegate contract, but no `wl_seat` global is advertised. `WaylandServer::register` now exposes a reusable source-registration boundary: the new `--compositor-smoke` mode registers the Wayland listening socket and display fd on the same calloop event loop as libseat, udev and DRM sources. The standalone `--wayland-smoke` remains available for protocol testing. The integrated mode still runs the diagnostic DRM frame pattern; it does not advertise output or seat globals, map client surfaces into a scene, import client buffers or present client content. CI run [47754924824](https://github.com/zharia/orrery-window-manager/actions/runs/47754924824) passed formatting, Clippy, all Rust workspace tests, the compositor build, TypeScript build/typecheck/tests and the live client harness on the shared event-loop implementation. No physical DRM/VT execution of `--compositor-smoke` is claimed. A native `libwayland-client` integration harness verifies registry discovery, XDG toplevel creation, initial configure/ack, SHM pool and XRGB8888 buffer creation, buffer attachment/commit, protocol-object destruction and client disconnect. CI installs `libwayland-dev`, `wayland-protocols` and `wayland-utils`, generates xdg-shell client bindings, compiles the harness and runs it against the compositor's live local socket. The initial CI attempts exposed and corrected a rustfmt discrepancy (`2456765`), an unused socket callback parameter (`0c22195`) and missing client-side callbacks for newer XDG toplevel events (`b4c1037`). CI run [47754170198](https://github.com/zharia/orrery-window-manager/actions/runs/47754170198) passed Rust formatting, Clippy, all Rust workspace tests, compositor build, TypeScript build/typecheck/tests and the live registry/XDG/SHM client lifecycle. The harness also waits for the server's `ClientData::disconnected` callback after the client closes its socket; CI run [47754359046](https://github.com/zharia/orrery-window-manager/actions/runs/47754359046) passed this assertion and the full suite on `18f3941`.
- **Work:** Wayland display/compositor state; SHM; required XDG Shell toplevel/popup lifecycle; seat/focus; configure/ack; map/unmap/destroy/disconnect.
- **Exit:** Test client maps, draws, resizes, receives input and closes; popup/client failure cleanup works; no Node dependency.

### S001-04 — Input, Outputs and Desktop Protocol Interoperability
- **Goal:** Reliable input/output handling and selected desktop protocols.
- **Work:** libinput; output announce/hotplug/reconfigure; coordinate frames; layer-shell and clipboard only for selected integrations; record XWayland decision from actual client requirements.
- **Exit:** Input/output lifecycle works; hotplug does not crash; selected clients interoperate; clipboard paths and protocol gaps documented.

### S001-05 — GPU Buffers and Frame Scheduling
- **Goal:** Complete minimum reliable native presentation.
- **Work:** GBM allocation; EGL/GLES; buffer import/commit; frame scheduling; linux-dmabuf/presentation-time assessment; SHM fallback; GPU loss/allocation handling; frame metrics.
- **Exit:** SHM and supported GPU clients work; callbacks/scheduling coherent; unsupported paths fail/fallback explicitly; compositor works without runtime/broker/storage.

## M002 — Runtime and Messaging Foundation

**Objective:** Deliver the Node/TypeScript composition root, bounded versioned compositor/runtime IPC, and an evidence-based Hyrx topology decision.

**Scope:** Runtime lifecycle; typed contracts; Unix socket IPC; peer identity; Hyrx capability audit; global broker/service contracts; health and supervision.

**Non-goals:** Hyrx as canonical state; arbitrary broker federation; compositor hot-path dependency on Node; production Context lifecycle before M008.

### S002-01 — Runtime Shell and Typed Contracts *(In progress)*
- **Goal:** Deterministic Node runtime and public contracts.
- **Work:** Runtime configuration/lifecycle; service composition; command/query/event/error/snapshot envelopes; schema/version validation; structured logs/correlation/health; startup rollback.
- **Exit:** Deterministic start/stop/restart; malformed/unsupported contracts rejected; strict public types; domain packages independent of app entrypoints and storage SDKs.

### S002-02 — Compositor/Runtime IPC and Peer Identity *(In progress — transport primitives)*
- **Goal:** Bounded asynchronous local control protocol.
- **Work:** Unix-domain-socket framing/negotiation; OS peer credentials; size/deadline/rate limits; correlation/ack/error taxonomy; bounded queues/backpressure; reconnect/snapshot; Rust/TS fixtures.
- **Implemented foundations:** TypeScript framing/client, correlated ack/error handling, deadlines, bounded outstanding requests/bytes, backpressure and no automatic replay; Rust framing, private socket binding and Linux SO_PEERCRED process-identity verification. Tests cover codecs, partial/coalesced frames, malformed input, ack/error, deadline ambiguity, queue saturation and disconnect.
- **Implemented since initial transport:** The TypeScript client performs a nonce-bound `hello`/`welcome` exchange on every connection and holds queued application traffic until the selected protocol version is verified. Rust now decodes bounded JSON protocol messages and enforces a per-connection `IpcProtocolSession` inside `IpcConnection::read_ready`; handshake responses are queued, and application payloads are returned only after negotiation. Both languages consume the shared handshake fixtures in tests. CI run [132](https://github.com/zharia/orrery-window-manager/actions/runs/47718278894) passed both Rust and TypeScript jobs, including formatting, Clippy, build, typecheck and tests.
- **Outstanding:** Register the non-blocking Rust listener/connection with Smithay's calloop loop; connect runtime supervision and process identity refresh; add real Rust/Node endpoint integration; implement snapshot reconciliation/sequence gaps and command idempotency/deduplication.
- **Exit:** Both sides reject malformed/unsupported frames; process identity is verified from trusted supervisor evidence; reconnect reconciles snapshot; retries bounded/idempotent as declared; compositor frame/input/DRM paths never block.

### S002-03 — Hyrx Capability and Hierarchical Topology Spike
- **Goal:** Prove actual Hyrx semantics before choosing deployment topology.
- **Work:** Inspect Hyrx source; test independent broker namespaces, Unix sockets/shared memory, inter-broker transport/forwarding, request/reply, delivery/order/ack/duplicate semantics, quotas/backpressure/restart; prototype global broker + two Context brokers + two gateways; adversarial identity/lateral tests.
- **Exit:** Capability matrix marks proven/unsupported/unknown; local traffic isolated; unapproved lateral traffic denied; authorised forwarding preserves correlation and safe reply routing; gateway identity host-bound; failures/resource overhead measured; topology ADR recorded.

### S002-04 — Global Service Contracts and Broker Supervision
- **Goal:** Implement minimal global messaging plane after capability gate.
- **Work:** Service catalogue independent of queue topology; global command/query/event contracts; provision queues only for real consumers; broker health/restart; idempotency/outbox integration point; audit/redaction.
- **Exit:** Versioned service ownership/auth/visibility; broker health distinct from runtime health; retries explicit; compositor survives broker failure. If Hyrx fails the gate, preserve logical architecture with an evidenced alternative.

## M003 — Ontology and Semantic Record Foundation

**Objective:** Complete registry-aware semantic validation over the canonical ontology, including graph-scope-aware relationship cardinalities.

**Scope:** Canonical registry/governance; generated identifiers/cardinalities; object/relationship envelopes; term resolution; property validation; endpoint resolution; provenance; graph-scope completeness.

**Non-goals:** Persistence schema; scene graph as semantic graph; semantic facts inferred from geometry or embeddings.

### S003-01 — Canonical Ontology Registry *(Complete)*
- **Delivered:** Canonical JSON registry, schema, validator, generated TypeScript IDs/cardinalities, governance/changelog and positive/negative tests.
- **Exit evidence:** Registry/schema validate; duplicate IDs and dangling endpoints reject; generation deterministic.

### S003-02 — Semantic Record Envelopes and Identity Contracts *(Complete)*
- **Delivered:** Object/relationship envelope types; separate record and ontology identities; explicit endpoint refs; structural guard; generated relationship cardinality types; ADR-0016 and tests.
- **Exit evidence:** Malformed envelopes reject; guard explicitly does not claim registry resolution; contracts build/typecheck/test.

### S003-03 — Registry-Aware Semantic and Graph Validation
- **Goal:** Validate actual records and scoped graph snapshots.
- **Work:** Resolve ontology versions/status; validate terms, property names/types/cardinalities/controlled values; resolve endpoint records and actual kinds; distinguish missing/unknown/deprecated/incompatible; model partial/complete graph scopes; enforce directional bounds only when scope permits; preserve explicit/inferred/derived/predicted provenance.
- **Exit:** Namespace-shaped but unregistered IDs reject; typed diagnostics; partial projections do not falsely fail minimum cardinalities; complete scopes enforce both directions; deterministic non-mutating validation with property tests.

## M004 — Workspace, Spatial Model and Navigation

**Objective:** Implement canonical Workspace/window assignment and deterministic spatial navigation independently of Context execution.

**Scope:** Workspace/window state; OpenUSD stage/layer contracts; stable ORRERY-ID-to-prim correspondence; coordinate frames; regions/anchors; deterministic layout; focus/navigation/history/bookmarks.

**Non-goals:** Hyperbolic/conformal requirement; scene hierarchy as semantic containment; multi-Workspace window cloning.

### S004-01 — Workspace and Coordinate-Frame Contracts *(In progress — OpenUSD stage evaluation)*
- **Work:** One-Workspace-per-window invariant; canonical OpenUSD `UsdStage`, layer ownership and persistence; separate surface/window/application/process identity; typed world/Workspace/Window/surface/camera/viewport/output frames; explicit move versus navigation; stable IDs, scene revisions and prim correspondence; revisioned projection of Node-authorised Workspace moves; cross-language snapshot contract; per-owner source-to-world frame mappings with explicit logical-units-per-metre calibration; Workspace work-area frame and default camera-view contract.
- **Implemented:** Node-owned in-memory Workspace registry with one-Workspace-per-window assignment, stable presentation-ID correspondence, move/switch separation and independent domain/navigation revisions; transport-neutral TypeScript SceneSnapshot v2 contracts including Workspace-local frames and default camera views; explicit right-handed Y-up metre world and OpenUSD Gf matrix convention; isolated Python OpenUSD stage spike; four-layer composition; stable ID correspondence independent of SdfPath; transactional revision checks and rollback; durable Workspace round-trip; runtime projection non-persistence; shared Python/TypeScript snapshot fixture; revisioned projection operation for an already-authorised Workspace move; typed Workspace/Window upsert and presentation-removal mutations with layer ownership enforcement; atomic multi-layer rollback when deleting a Workspace; duplicate Window/surface-binding identity guards; explicit per-owner frame calibration mappings validated against affine matrix scale; a versioned `SceneDomainProjection` contract; bounded Workspace event journal and ordered batch planner; acknowledged Node projection coordinator with independent revision cursors and snapshot reconciliation; Node Unix IPC port; and an isolated Python/OpenUSD process using the shared framed protocol, peer-credential checks and private socket permissions.
- **Exit:** Exactly one canonical Workspace assignment owned by Node; move changes assignment only and is reflected in USD only after Node acceptance; Workspace switch navigates continuously to its default camera view without scene replacement, Workspace-based hide/show or execution side effects; all Workspaces remain composed; coordinate frames and conversion scales explicit and validated against affine matrices per owner; no assumed global DPI; Wayland handles are not canonical IDs; USD prim paths are not durable ORRERY IDs; stale scene/view revisions reject; durable Workspace view/arrangement is separate from transient navigation state; persistence excludes runtime/session state; duplicate/dangling identities reject; the production scene-service process/binding is selected and hardened, and the end-to-end Node event integration is verified against that production binding. The current Python process integration is evaluation evidence only.

### S004-02 — Deterministic Spatial Layout, Regions and Anchors
- **Work:** OpenUSD-backed work-area/region hierarchy; Workspace-local spatial frames; one durable default `UsdGeomCamera` view per Workspace (the v2 contract, rigid camera-pose validation and evaluation adapter are implemented; production adapter integration remains); reusable references and variants for Workspace templates/constellations; payload-backed bounded optional regions; explicit layer/edit-target policy; layout inputs/constraints; deterministic Euclidean layout; anchor/pin/lock; replaceable spatial index; stable canonical correspondence; output topology handling; sandboxed asset resolution and resource budgets.
- **Exit:** Identical inputs yield stable layout within tolerance; anchors survive camera/view/output changes; each Workspace has a valid default camera view in its local frame; all Workspaces remain in the composed scene; layer strength and session-layer isolation are tested; scene hierarchy creates no ontology facts; USD asset resolution is sandboxed and budgeted; large/optional scene branches are bounded and cancellable.

### S004-03 — Navigation, Focus and Spatial Memory
- **Work:** Continuous, smooth and interruptible camera navigation between Workspace default views; world-space position interpolation and stable orientation interpolation (pure Rust `CameraPose`/`CameraTransition` and revision-aware `WorkspaceNavigationController` now implemented; live WorkspaceRegistry/Hyrx/session/renderer wiring remains); transition duration/easing policy; separate navigation from Window movement and input focus; history/bookmarks; deterministic focus; stale scene/view-result cancellation; keyboard-first operations; reduced-motion policy.
- **Exit:** Navigation deterministic and non-mutating; no teleport or Workspace-membership hide/show; transition can be superseded from the current interpolated pose; camera reaches the destination view; focus survives unrelated changes; history restores expected view; stale work cannot override newer intent; reduced-motion behaviour remains understandable and preserves destination/focus cues.

## M005 — Transformation Engine

**Objective:** Deliver typed, composable, verifiable transformations while preserving source identity and provenance.

**Scope:** Contracts/registry; pre/postconditions; projection/restriction; aggregation/decomposition; correspondence; composition/differencing.

**Non-goals:** Implicit canonical-source mutation; undocumented loss; geometric transforms confused with semantic transforms.

### S005-01 — Transformation Contracts and Registry
- **Work:** Typed input/output, pre/postconditions, correspondence/coverage, loss/reversibility, deterministic errors and versioning.
- **Exit:** Invalid transforms reject; loss/reversibility explicit; provenance traceable; contracts renderer/storage independent.

### S005-02 — Projection, Restriction and Aggregation
- **Work:** Projection/restriction; aggregation/decomposition; membership/omission records; identity/correspondence; missing/filtered semantics; epistemic status.
- **Exit:** Sources unchanged; lossy outputs disclose coverage; restriction preserves retained data; aggregation deterministic.

### S005-03 — Composition, Differencing and Verification
- **Work:** Compatibility/composition; semantic diffs; identity/provenance propagation; bounded execution/cancellation.
- **Exit:** Incompatible compositions reject; lineage inspectable; deterministic output; cancellation cannot leave partial canonical mutation.

## M006 — Strategic Interface and Desktop Integration

**Objective:** Deliver the first usable ORRERY desktop interface: strategic spatial view, safe commands/launcher and native terminal surface.

**Scope:** React DOM client UI; runtime client; OpenUSD scene service and revisioned stage snapshots; 2D-first/optional 3D renderer adapters; Chromatic Engine and shared design tokens; organic multi-scale visual language; activity-responsive and time-aware environmental presentation; command engine; launcher/gesture adapters; adopted terminal emulator and PTY integration. See [Art Direction](../docs/design/ART_DIRECTION.md).

**Non-goals:** React as compositor component model; in-house terminal emulator; replacement of conventional desktop utilities where integration suffices.

### S006-01 — Integration/Reuse and React DOM Client Host Gate
- **Work:** Inventory existing Wayland utilities and decide adopt/integrate/compose/build. Implement a bounded proof of one TypeScript + React DOM application hosted by the system browser runtime as an ordinary Wayland client. Validate browser launch/application mode, process and profile reuse/isolation, cold startup, resident memory, CPU/GPU use, focus/input, accessibility, native window lifecycle, permissions and failure isolation. Select a supported browser-host mechanism from evidence; do not reopen the framework decision. Define renderer-neutral contracts and evaluate 2D/Three.js/React Three Fiber and WebGPU/WebGL separately.
- **Constraints:** No WebKit/Dioxus WebView dependency, no React Native renderer, no per-application bundled browser engine by default, no custom browser engine and no bespoke compositor UI protocol. The browser is a user-session runtime dependency; it is not a compositor dependency.
- **Exit:** At least one React DOM application operates end to end as an ordinary Wayland client; startup/resource/acceleration/accessibility/lifecycle evidence is recorded; browser or application failure cannot impair compositor or unrelated clients; Smithay owns native surfaces and components; renderer-neutral contracts contain no backend-specific types; 2D fallback works.

### S006-02 — Strategic Overview and Presentation Engine
- **Work:** Runtime snapshot/event client; OpenUSD stage service and layer composition; immutable revisioned scene snapshots; stable presentation IDs/canonical correspondence; 2D-first overview; renderer adapter evaluation; selection/picking; LOD/visibility; stale-result rejection; demand-driven rendering and bounded payload/asset paging.
- **Exit:** UI derives from runtime; selection resolves canonical identity; stale results reject; visibility states distinct; scene hierarchy is not domain truth; USD mutations are revision-checked and transactional at the scene-service boundary; asset loading is sandboxed/budgeted; renderer failure cannot corrupt compositor/domain.

### S006-03 — Contextual Interaction Engine and Safe Commands
- **Work:** Stable command IDs/schemas/scope/risk/idempotency; preview/commit/pending/result/cancel state machine; keyboard palette; optional radial surface; focus capture/restore; target/Context/policy revalidation; authoritative acknowledgement.
- **Exit:** Preview/cancel never mutate; commit revalidates; retries explicit; keyboard reaches essential commands; focus released on all paths; success only after authoritative result.

### S006-04 — Semantic Launcher and Gesture Adapters
- **Work:** Evaluate Kando and standard discovery/launch; explicit Context target; keyboard/search baseline; separate adapters/recogniser/profile mapper/resolver/executor; deterministic trace/replay; visible/learned marking; collision reporting; delegated activation handling.
- **Exit:** Modalities resolve to stable command IDs; ambiguity never executes; Context change does not migrate processes; launch outcomes truthful; keyboard/accessibility complete.

### S006-05 — Terminal Host, PTY and Native Terminal Surface
- **Work:** libghostty API/licence/packaging/render/input/focus/resize/clipboard/accessibility feasibility; embedded adapter or external-host fallback; PTY/session coordination; compositor-managed terminal surface; session independent of placement; one interactive attachment/geometry; OpenTUI authored apps; external terminal compatibility.
- **Exit:** No in-house parser/glyph renderer; emulator owns VT/rendering; Context owns process lifecycle; compositor owns surface/focus/geometry; external terminal works; moving surface does not restart process; unsupported embedding degrades cleanly.



**Visual-system architecture:** S006-02 is the principal visual delivery sprint. Introduce a small pure TypeScript design-system package with deterministic OKLCH palette generation, user-adjustable seed hue/temperature/chroma/lightness/contrast/accent parameters, semantic tokens, material/surface roles and a serialisable theme format. Keep environmental, interface and semantic colour domains distinct; semantic status/focus colours cannot be remapped by ambient theme changes. The package has no compositor, OpenUSD, renderer or Hyrx dependency. Renderer adapters consume tokens without leaking backend objects into canonical contracts. Advanced effects are optional and the interface remains usable with them disabled.

**Sprint visual responsibilities (retain the five existing IDs):**
- S006-01: prove the React DOM host and accelerated rendering/resource isolation; consume shared tokens without owning native surface lifecycle.
- S006-02: Chromatic Engine, visual tokens, organic composition, material/surface roles, multi-scale hierarchy, spatial landmarks, LOD-aware presentation, contrast and reduced-effects mode.
- S006-03: tokenised focus/selection/command states; explicit keyboard-first interaction that remains legible without animation.
- S006-04: branching/radial/clustered launcher presentation and theme-derived iconography, with complete keyboard/search and accessibility paths.
- S006-05: terminal palette/typography integration, Kitty config export for the current external-host path, and evidence-based libghostty feasibility evaluation.

**M006 acceptance additions:** theme generation is deterministic and user-adjustable; semantic colours and focus survive environmental changes; visual identity is coherent across interface/launcher/terminal surfaces; 2D is a complete fallback; low-effects mode preserves all functionality; performance, accessibility and hardware acceleration are demonstrated. The terminal remains emulator-rendered and text remains crisp and rectangular.
## M007 — Geometric Engine

**Objective:** Provide efficient spatial queries and optional advanced geometric/volumetric capabilities that improve spatial comprehension and enable rich 3D environments without burdening the first usable desktop.

**Scope:** Metric interfaces; Euclidean baseline; spatial acceleration structures; OpenUSD-derived index snapshots; point/landmark indexing; deterministic procedural organic geometry; multi-scale/adaptive detail; sparse volumetric fields and assets; bounded precomputed clouds/smoke/fog playback; Poincaré/hyperbolic prototype; conformal scale fields; numerical stability and landmarks.

**Non-goals:** Advanced geometry or volumetrics as a prerequisite for desktop; projection mislabelled as intrinsic geometry; visual transforms as canonical entity movement; OpenVDB as the universal object index; real-time fluid/weather simulation as a first-release requirement.

### S007-01 — Metric and Euclidean Foundations
- **Work:** Declare metrics/units/frames/tolerances; Euclidean operations; numerical errors; projection/model separation.
- **Exit:** APIs declare metric/units; invalid combinations reject; numerical bounds tested.

### S007-02 — Hyperbolic Model and Projection
- **Work:** Selected Poincaré model; distances/geodesics; model-to-view projection; boundary/crowding; landmarks; compare Euclidean zoom.
- **Exit:** Intrinsic operations and projection distinct; reference values meet tolerance; landmarks stable; Euclidean fallback.

### S007-03 — Conformal Fields and Adaptive Detail
- **Work:** Bounded conformal scale field; angle-preservation tests; LOD integration; anchors/crowding/focus; user/reduced-motion control.
- **Exit:** Conformal properties and scale bounds tested; anchors/focus stable; dense regions navigable; geometry disablement loses no canonical state.

### S007-04 — Spatial Indexing and Scene-Derived Queries
- **Work:** Define revisioned, transport-neutral index snapshots and query contracts; derive stable-ID object bounds and points from composed OpenUSD snapshots; benchmark BVH/R-tree, OpenVDB PointIndexGrid/PointDataGrid and simpler alternatives; implement broad-phase ray/frustum/range/nearest queries; invalidate/rebuild atomically on scene revisions; enforce explicit world/index transforms and bounded asynchronous work.
- **Exit:** Representative workloads establish the selected index per query class; stable IDs survive USD reparenting; stale scene/index results reject; updates publish atomically; no USD/index work blocks compositor input or frame scheduling; clean Linux build and memory/latency budgets are recorded.

- **Implementation evidence (S007-04, in progress):** linear reference queries and revisioned contracts; OpenUSD evaluation bound extraction; committed root Wayland logical-size snapshot; calibrated surface AABB; immutable generation publisher; median-split BVH candidate with linear-parity tests and benchmark comparison. Remaining exit criteria include complete surface-tree geometry policy, R-tree/OpenVDB workload comparison, scene-delta invalidation/build orchestration, and hot-path isolation proof.

### S007-05 — Sparse Volumes and Volumetric Presentation
- **Work:** Validate OpenUSD volume-schema and OpenVDB asset/plugin interoperability; define volume asset/grid/material/transform contracts; prototype bounded precomputed cloud, smoke and fog assets; implement a wgpu volume-sampling/compositing prototype; compare CPU, GPU texture/brick and NanoVDB paths; add LOD, streaming, eviction, voxel/byte limits and graceful 2D fallback.
- **Exit:** USDA/USD composition and asset round-trip are verified on supported builds; at least one precomputed volume renders correctly with depth-aware compositing during camera movement; coordinate transforms and bounds are validated; memory/upload/frame-time budgets and hardware limitations are documented; volume failure cannot impair desktop/input/navigation. Real-time simulation is explicitly not required.


**Organic geometry responsibility:** M007 may evaluate bounded L-systems/recursive branching, phyllotaxis, fractal motifs, reaction-diffusion and mycelial fields where they improve spatial comprehension. S007-03 is the natural home for conformal/adaptive multi-scale detail; S007-04 supplies spatial queries, culling and landmark lookup; S007-05 may supply bounded precomputed atmospheric volumes. These are optional techniques, not a required checklist. Generated geometry must be deterministic where it affects layout/navigation, cancellable, LOD-aware and budgeted. Transient decorative detail remains renderer-owned; it does not become canonical ontology. OpenVDB remains specialised for sparse fields/volumes. Real-time weather, fluid and particle simulation is not required. M007 remains deferred and cannot be a prerequisite for M006 acceptance. See [Art Direction](../docs/design/ART_DIRECTION.md).

## M008 — Context Execution and Dev Container Integration

**Objective:** Implement persistent Context ownership of containerised execution, standard Dev Container configuration, fail-closed isolation, verified app attribution and Context-bound Hyrx gateway lifecycle.

**Scope:** Context registry; reusable Environment profile references; immutable Dev Container plans; runtime adapter/supervisor; namespaces/filesystem/resource/security policy; LaunchAttempt/ApplicationInstance; process attribution; mediated desktop; Context brokers/gateways.

**Non-goals:** Host process-group substitute; host fallback; parallel schema for Dev Container fields; per-app containers; universal app capability/launch framework; VM-equivalence claim.

### S008-01 — Context Registry, Environment Profiles and Minimum Durable State
- **Work:** Context identity/lifecycle; Environment profile as reusable source/revision reference; per-Context adopted revision/policy; secret references; minimal persistence behind repository port with ADR; CRUD/adoption.
- **Exit:** Context survives runtime restart; profiles may be shared without shared Context lifecycle/data; profile updates do not silently mutate; no parallel base schema; secrets not logged.

### S008-02 — Dev Container Resolution and Immutable Execution Plans
- **Work:** Upstream CLI integration; resolve pinned source/referenced files; supported feature matrix; validate namespaced extensions; immutable plan/source/policy hashes; reject unsupported required settings; safe secret handling.
- **Exit:** Standard fields retain semantics; pinned inputs deterministic; denied requirements fail explicitly; deviations documented.

### S008-03 — Container Runtime Adapter, Lifecycle and Supervisor
- **Work:** Runtime adapter/conformance; Docker/rootless evaluation; prepare/create/start/stop/rebuild/recreate/delete; supervisor/process tree; desired/actual reconciliation; persistent/disposable data classes.
- **Exit:** Distinct container per Context; deterministic/idempotent lifecycle; runtime types behind adapter; unsupported operations fail explicitly.

### S008-04 — Isolation Enforcement and Fail-Closed Host Policy
- **Work:** User/mount/PID/IPC/UTS namespaces; filesystem/rootfs; network/egress; cgroups v2; capabilities/seccomp/LSM; rootless/user mapping; deny privileged mounts/devices by default.
- **Exit:** Two Contexts isolated; required failure blocks launch; negative tests prove no host fallback; quotas verified; residual risk documented.

### S008-05 — Launch Attribution, Workspace Association and Desktop Mediation
- **Work:** LaunchAttempt state machine; explicit Context launch; trusted process/container membership; ApplicationInstance only after confirmation; Wayland client/window correlation; delegated-unattributed state; least-privilege portal/Wayland/clipboard/D-Bus/PipeWire/GPU/filesystem mediation; one Workspace per window.
- **Exit:** No false attribution; Context switch does not migrate; Workspace move does not alter process membership; host integrations mediated/audited; unknown remains unknown.

### S008-06 — Context Hyrx Gateway Lifecycle and Two-Context Journey
- **Work:** Per-Context broker/gateway provisioning; trusted identity binding; allowlisted contracts/credentials; revocation on stop/quarantine/delete; correlation/causation/idempotency; loop prevention; audit; failure/restart; full two-Context journey.
- **Exit:** Local traffic stays local; global traffic explicitly authorised; A cannot directly message B; gateway restart safe; compromised Context cannot obtain host/global credentials; two-Context journey passes.

## M009 — Multidimensional Representation and Interpolation

**Objective:** Support multiple coherent representations and interruptible transitions without identity duplication or invented correspondence.

**Scope:** Representation contracts/providers; canonical identity correspondence; interpolation; transition coordinator; reduced motion.

**Non-goals:** Interpolation without declared correspondence; visual morph as semantic transformation.

### S009-01 — Representation Registry and Identity Correspondence
- **Work:** Representation kinds/providers/validity; correspondence to canonical record IDs; lifecycle/resource ownership; independent views.
- **Exit:** Representations resolve to canonical identity or declare non-semantic visual role; ownership explicit; cross-view selection consistent.

### S009-02 — Interpolation and Transition Coordinator
- **Work:** Interpolation domains/functions; transition state machine; cancel/supersede/reverse where valid; preserve focus/selection/anchors; reduced motion.
- **Exit:** Undefined interpolation rejects; interruption safe; domain changes do not wait for animation; provenance/loss visible.

## M010 — Temporal and Dynamic Information

**Objective:** Represent historical, current and projected information without conflating observation, assertion, derivation and prediction.

**Scope:** Temporal event/interval/snapshot contracts; valid/observation/recording time; temporal slicing/diffs/timeline; projections/provenance.

**Non-goals:** Prediction presented as observation; ordering treated as causation; hidden local-time assumptions.

### S010-01 — Temporal Semantics and Snapshot Model
- **Work:** Event/interval/snapshot contracts; canonical UTC instants and explicit local/realm interpretation; separate valid/observation/recording time; epistemic statuses.
- **Exit:** Time semantics/precision explicit; slices reproducible; ordering not causation; predictions not observations.

### S010-02 — Temporal Slicing, Differencing and Timeline
- **Work:** Temporal filters/snapshot selection; revision comparison; deterministic record/property diffs; timeline view model; provenance; late/out-of-order event policy.
- **Exit:** Historical slices reproducible; diffs identify exact changes; late events handled by policy; history immutable.

### S010-03 — Projected Views and Epistemic Presentation
- **Work:** Projection inputs/model versions/assumptions; justified confidence/provenance; structural/visual separation; forecast-vs-observation comparison; expiry/retraction.
- **Exit:** Projected data never emitted as observed; assumptions inspectable; stale projections invalidated.

## M011 — Persistence and Recovery

**Objective:** Generalise the initial Context registry into durable, ordered, recoverable runtime state.

**Scope:** Backend selection; repository ports; migrations; journal/WAL; ordered queue/outbox; checkpoints; recovery/reconciliation; backup/restore.

**Non-goals:** Database SDK in domain packages; DB access from Rust/UI; premature vendor coupling; cross-provider transactions.

### S011-01 — Persistence Backend Evaluation and Adapter Contract
- **Work:** Compare SurrealDB/SurrealKV and SQLite against workload, transaction/query needs, packaging, migration and crash recovery; define repository/transaction ports; migrate the initial M008 Context registry adapter if the selected backend differs; record ADR.
- **Exit:** Evidence-backed choice; replaceable adapter; vendor-independent domain contracts; Context registry migration path safe.

### S011-02 — Repositories, Schema and Migrations
- **Work:** Context/profile revision repositories; Workspace/window assignments; launch records; migrations/indexes/integrity; transaction boundaries; backup/redaction.
- **Exit:** Only Node accesses storage; deterministic migrations; integrity enforced; no vendor types leak.

### S011-03 — Ordered Persistence, Journal and Outbox
- **Work:** Ordered queue/single writer where needed; coalescing by record class; journal/WAL/checkpoints; durable ack policy; outbox/retry/backpressure.
- **Exit:** Ack semantics explicit; acked writes survive crash; events recoverable; failures cannot reorder mutations; UI/compositor not blocked.

### S011-04 — Recovery, Reconciliation, Backup and Restore
- **Work:** Startup recovery; reconcile actual containers/processes/windows; ambiguous state remains unknown; backup/restore/retention/deletion; migration rollback; runbooks.
- **Exit:** No ApplicationInstance recreated without verified membership; Context desired/actual state reconciles; backup/restore verified; acknowledged changes never silently lost.

## M012 — Production Hardening and Release

**Objective:** Validate the complete system under realistic load/failure and make it reproducibly installable and supportable.

**Scope:** Performance budgets; fault injection; security/threat model; host compatibility; compositor/runtime resilience; GPU pressure; packaging; upgrade/rollback; diagnostics.

**Non-goals:** Unsupported sandbox/VM claims; release based solely on green unit tests; secret leakage.

### S012-01 — Observability and Performance Budgets
- **Work:** Workload/reference hardware; instrument frame/input/IPC/runtime/broker/container/storage/scene; p50/p95/p99 budgets; structured diagnostics/correlation; memory budgets.
- **Exit:** Reproducible reports; owned budgets; hot paths isolated; diagnostics redact secrets.

### S012-02 — Security Review and Supported-Host Matrix
- **Work:** Threat model; test rootless/user mapping/namespaces/filesystem/cgroups/capabilities/seccomp/LSM/network/GPU/devices/portal mediation; dependency/supply-chain review; support matrix.
- **Exit:** Claims backed by adversarial evidence; unsupported hosts fail explicitly; Context root cannot obtain gateway credentials; kernel residual risk explicit.

### S012-03 — Resilience, Fault Injection and Integrated Acceptance
- **Work:** Inject compositor/runtime/broker/gateway/container/storage/GPU/output failures; test restart/backpressure/exhaustion; two-Context isolation under load; full Workspace/terminal/launcher journey.
- **Exit:** Critical failures bounded; compositor usable through runtime/messaging failure; no cross-Context leakage/false attribution; persistence guarantees hold; first usable journey passes.

### S012-04 — Packaging, Upgrade and Release Readiness
- **Work:** Package Rust/Node/UI/runtime; install/uninstall/config migration; prerequisite/fail-closed checks; image/rootfs provenance; upgrade/rollback; diagnostics/support bundle; docs/release checklist.
- **Exit:** Install/upgrade/rollback/restore repeatable; artifacts reproducible; secrets redacted; unsupported isolation reported before launch; release evidence complete.

## 4. First usable ORRERY acceptance journey

1. Boot the compositor and display ordinary Wayland clients.
2. Start Node runtime and establish versioned asynchronous IPC.
3. Select a reusable Environment profile referencing standard Dev Container configuration.
4. Create two persistent Contexts adopting the same or different pinned profile revisions.
5. Resolve each immutable Dev Container execution plan.
6. Start two distinct container execution domains; prove filesystem/process isolation and fail-closed behaviour.
7. Launch applications and confirm process membership before creating ApplicationInstance records.
8. Assign each managed window to exactly one Workspace; move/switch without changing Context affinity or process lifecycle.
9. Inspect Contexts, Workspaces, windows and launch outcomes in the strategic interface.
10. Open a native terminal surface backed by an adopted emulator; prove the same PTY app works externally.
11. Prove Context-local Hyrx isolation and explicitly authorised gateway-mediated global traffic.
12. Restart runtime and reconcile without inventing process membership or losing declared persistent data.

## 5. Global definition of done

- Acceptance criteria are observable and automated where feasible.
- Integration/manual tests name host, GPU/driver, runtime and configuration.
- Domain ownership, ontology, ADR and package boundaries remain consistent.
- Failures are explicit; unknown state is never fabricated as success.
- Security and persistence claims are supported by tests at the actual enforcement boundary.
- Evidence, commit, CI run, defects and follow-up are recorded in tracking.


## DRM output-surface implementation update (2026-12-07)

The KMS discovery proposal is connected to the generation-owned output registry. Initial DRM preflight resolves each planner assignment to connector, encoder, CRTC and selected advertised mode. In the bounded probe this retains an unbuffered Smithay `DrmSurface`; in the persistent monitor, the generation-owned EGL/GLES renderer and a GBM allocator are used to construct a `GbmBufferedSurface` for each planned output. Smithay selects from the ordered 10-bit/8-bit baseline formats by intersecting renderer and primary-plane format/modifier support, allocates an initial scanout buffer and performs atomic test-only validation. Session resume repeats renderer and buffered-output reconstruction against the newly acquired generation before publication. Any unsupported format, allocation or test-only validation failure aborts setup/activation. No real KMS modeset, page flip, rendering, hotplug reconciliation or physical-hardware validation is claimed.

## DRM page-flip completion increment (2026-12-07)

The persistent DRM monitor now dispatches generation-fenced vblank events to the matching CRTC's retained output. For buffered outputs, the owner calls Smithay `GbmBufferedSurface::frame_submitted` so pending swapchain slots are retired only after their corresponding page-flip event. Vblank sequence numbers and completed-buffer counts are observable; a buffer-retirement error fails the generation closed. This is event/completion plumbing only: ORRERY does not yet acquire a next buffer, render into it or queue a frame, and no modeset/page flip is initiated by this increment. The next implementation task is a renderer-backed frame submission path, then physical-hardware validation.


## Diagnostic frame submission (2026-12-07)

The persistent DRM monitor now exercises the first renderer-backed buffer submission path. It acquires a GBM swapchain buffer per output, binds the exported DMA-BUF into the generation-owned GLES renderer, clears a deterministic diagnostic frame, obtains a renderer sync point, and queues the buffer through Smithay `GbmBufferedSurface`. The queued user data carries a monotonically increasing frame identifier. The existing CRTC-matched vblank path retires the pending buffer. The initial commit is issued only after the DRM notifier is registered; resumed generations queue only after replacement publication.

This is the first actual modeset/page-flip submission code path, but it is not hardware-validated. Automated CI cannot establish that a particular GPU/driver/connector combination supports the EGL import and KMS commit sequence. Physical-device validation, event correlation and error recovery remain required before this sprint can be considered hardware-complete.


## Exact frame-completion correlation (2026-12-07)

The DRM vblank path now returns the exact frame identifier attached to each queued GBM buffer. The output owner preserves Smithay's `frame_submitted() -> Option<u64>` result and returns completed identifiers for the event's CRTC. The monitor logs those identifiers alongside vblank sequence and resource generation; the completed-frame counter increments only for identifiers returned, not for arbitrary vblank events. Empty completion lists are valid ordinary vblanks. This closes the software correlation gap between queue and retirement; it does not prove physical scanout without device testing.


## Diagnostic geometry and visible frame counter (2026-12-07)

The diagnostic frame now includes a centred 3x5 bitmap numeral for the queued frame identifier, four corner orientation markers and a central reticle. These are drawn as bounded rectangles using the existing GLES frame clear operation, avoiding new font/texture/shader dependencies. The numeral uses the same identifier attached to the GBM queue and returned by the matching vblank retirement callback. This makes stale/repeated frames, gross clipping and orientation errors easier to inspect during first-light testing. The subsequent vblank-paced increment below supersedes the single-frame behaviour: the diagnostic pattern is now requeued after each matching output completion. A compositor scene graph remains outside this increment.


## Vblank-paced diagnostic page flips (2026-12-07)

After a matching CRTC vblank retires a submitted frame, the monitor now renders and queues the next diagnostic frame for that CRTC only. This exercises both the initial pending modeset commit and the steady-state page-flip path without a separate timer or cross-output scheduling. It queues no next frame when no ORRERY frame was retired. Submission and completion totals are reported separately. A failed follow-up render/queue fails the generation closed. This is an opt-in diagnostic loop, not the compositor's eventual damage-driven frame scheduler; sustained hardware behaviour remains unverified.


## Pending-frame invariant and watchdog (2026-12-07)

Each output now owns at most one pending frame record, consisting of the exact queued frame identifier and a monotonic timestamp. A subsequent frame cannot be queued until the matching identifier is returned by Smithay's completion callback. Unexpected/mismatched completion identifiers fail the generation closed. The persistent monitor polls the calloop loop at a 250 ms maximum interval and checks a three-second completion deadline. A queued frame with no matching completion by that deadline fails the backend and requests shutdown instead of leaving the monitor blocked indefinitely. The timeout is diagnostic policy, not the final compositor scheduler's presentation deadline.


## Pending-frame invariant test coverage (2026-12-07)

Completion reconciliation is extracted into a hardware-independent function and tested for matching completion, unrelated vblank, mismatched identifier, unexpected completion and empty-vblank no-op. Deadline tests cover just-before, exact-boundary and pre-queue monotonic instants. This validates the owner-side state machine without pretending to simulate the kernel DRM event source.


## Live Wayland client registry smoke (2026-12-07)

The Wayland bootstrap now has a client-level integration harness. CI starts `--wayland-smoke` inside an isolated runtime directory, connects the external `wayland-info` client to the generated socket, verifies that `wl_compositor`, `wl_subcompositor`, `wl_shm` and `xdg_wm_base` are discoverable, then terminates the server and checks orderly exit. The server does not retain cloned client handles in an unbounded collection. This proves socket acceptance and registry discovery only; SHM pool/buffer creation, XDG configure/ack, buffer attachment, surface lifecycle and disconnect cleanup remain outstanding.

## S001-03 — KMS-backed Wayland output publication

The shared Wayland server now supports Smithay `wl_output` globals. In `--compositor-smoke`, globals are published only after the active DRM generation has queued its initial diagnostic frame on every buffered output; connector discovery, retained surfaces, and atomic test-only validation alone are insufficient. Output identity is derived from the kernel connector handle (`ORRERY-<connector-id>`), the selected KMS mode is advertised as preferred/current, and outputs are arranged horizontally in deterministic registry order. Unknown physical dimensions and subpixel geometry remain explicitly unknown. The standalone `--wayland-smoke` remains independent of DRM and advertises no fabricated output. Hotplug/removal, mode/topology changes, output-global replacement across changed session-resume topology, and surface enter/leave are still out of scope. Hardware execution remains necessary to validate the complete publication path.


## S001-03 — Initial wl_seat and libinput device discovery

`WaylandServer` now publishes a real Smithay `wl_seat` global (`seat0`) with no capabilities until the input path can route events to scene focus. In `--compositor-smoke`, libinput is created through `LibinputSessionInterface<LibSeatSession>`, assigned to the same libseat seat as DRM, and registered on the compositor's shared calloop loop. Device add/remove events maintain a deterministic inventory of actual keyboard, pointer and touch devices; non-device events are observed/countable but are not dispatched to clients. Session pause suspends libinput before DRM access is paused; session activation resumes libinput before the DRM resource generation is reacquired. Failure to resume input fails the backend closed. No input capability is advertised until client event delivery exists. The standalone `--wayland-smoke` remains hardware-independent. Physical input devices, key/pointer delivery, seat capability changes, and real VT switching remain unverified/outstanding.


### S001-03 libinput/seat verification result

The initial libinput/seat increment is verified by [CI run 47757888876](https://github.com/zharia/orrery-window-manager/actions/runs/47757888876) on `421032cb9ec81d025e85399646e90f83564d2200`. Rust formatting, Clippy (`-D warnings`), all Rust workspace tests, compositor build, native Wayland client smoke, and TypeScript build/typecheck/tests passed. The native client binds `wl_seat` and confirms the initial capability event is empty. The input registry tests verify aggregation, removal, and live-ID replacement. The first compile attempt caught the Smithay-versus-libinput `DeviceCapability` type distinction; `421032c` fixed it by using the Smithay `Device` trait method explicitly. Hardware input, VT switching, input event forwarding, and focus remain outstanding.


## S001-03 — XDG toplevel scene lifecycle

A minimal compositor scene registry now tracks XDG toplevel root surfaces from creation through map/unmap to destruction. Mapping is based on the actual `SurfaceAttributes.buffer` transition: a non-null `NewBuffer` maps, `Removed` unmaps, and commits without a buffer transition leave mapping unchanged. The transition is read before Smithay's renderer helper consumes it. The native C client explicitly attaches and detaches a SHM buffer, and CI asserts all four lifecycle events. This does not yet assign windows to workspaces or contexts, set geometry/position, manage focus/popups, import client buffers into GLES, or present client content. Verification passed in [CI run 47758442328](https://github.com/zharia/orrery-window-manager/actions/runs/47758442328) on `3583d1b`, including Rust formatting, Clippy, all Rust tests, compositor build, live Wayland smoke, and TypeScript checks. Physical hardware and visible client presentation remain outstanding.


### S001-03 — First client surface rendering increment (2026-12-07)

Added a mapped-toplevel snapshot API to the Wayland server and a GLES/GBM render path that builds Smithay WaylandSurfaceRenderElements from mapped surface trees, composites them into the active CRTC's output buffer, and submits the result through the existing exact frame-ID/pending-vblank pipeline. The shared DRM notifier now uses client scene rendering when a Wayland server is present; standalone --monitor-drm retains diagnostic frames. The initial monitor frame remains diagnostic; after a client maps, the next matching output completion triggers client-content rendering.

Limitations are explicit: all roots are currently placed at (0, 0) and therefore overlap; workspace/context ownership, stacking, output membership, damage tracking, frame callbacks, keyboard/pointer routing and physical GPU validation remain open. The code CI run is pending at the time of this update; do not mark the increment complete until it passes.


S001-03 client render CI reconciliation: [run 47804091667](https://github.com/zharia/orrery-window-manager/actions/runs/47804091667) **passed** on `a94391b8f915068718111630cd5dda1a0a89c2db`—Rust formatting, Clippy (`-D warnings`), all workspace tests, compositor build, native Wayland client smoke, and TypeScript build/typecheck/tests. Run `47803849110` was formatting-only failure, corrected in `a94391b`. Physical GPU output and actual visible client presentation remain unverified.


### S001-03 — Frame callbacks tied to presentation

Frame callbacks are now collected from the surface trees included in a queued client frame, stored by that exact frame ID, and completed only when the DRM vblank retires that frame. Timestamp source is CLOCK_MONOTONIC. Standalone diagnostic frames do not consume Wayland callbacks. CI for this increment is pending; no hardware proof is claimed.


S001-03 initial scene placement verification: [CI run 47806812109](https://github.com/zharia/orrery-window-manager/actions/runs/47806812109) **passed** on `4b4a7d35a05da7bb954016a5479eb7d891d4330b`. The scene uses a monotonic toplevel sequence rather than current vector length, avoiding duplicate cascade positions after a window is destroyed. Overflow-safe deterministic placement tests pass, and the native Wayland smoke asserts the first toplevel location `(48, 48)`. Rust format, Clippy, tests, compositor build, live protocol smoke and TypeScript checks all passed. Physical GPU validation remains open.


## S004-01 — OpenUSD and renderer integration evaluation

The canonical scene-description decision is ADR-0017. The preferred rendering direction is now recorded in [ADR-0018 — Rust OpenUSD and wgpu Rendering Architecture](../docs/decisions/ADR-0018-rust-openusd-wgpu-rendering.md).

**Direction:** Rust OpenUSD as the candidate production scene adapter; wgpu as the GPU rendering API; GLES as the first backend/interoperability target against Smithay's existing EGL/GLES/GBM path. Bevy is not an ORRERY dependency or architectural runtime. Its `bevy_openusd` integration may be consulted only as an external reference.

**Work sequence:**
1. Establish Rust OpenUSD conformance fixtures and compare parsing, composition, value resolution, layers/edit targets, metadata/schema behaviour and serialization against reference OpenUSD outputs. Keep the Python stage service as the evaluation oracle until parity is demonstrated.
2. Implement a Rust scene-service adapter behind the existing versioned IPC contract; preserve stable IDs, revisions, transactional mutation and immutable snapshots.
3. Build a standalone wgpu GLES prototype rendering Workspace frames, Context groupings and window planes from revisioned scene snapshots.
4. Prove the actual GPU resource hand-off into Smithay's EGL/GLES output path. Investigate shared-context/device options, DMA-BUF import/export, synchronization/fences, format/modifier compatibility and lifetime. Do not assume that wgpu's GLES backend implies shared EGL resources.
5. Add picking, stale-revision rejection, surface-generation invalidation and 2D fallback.
6. Measure CPU/GPU frame time, latency, memory and copy/transfer costs at 100, 1,000 and 10,000 scene objects. Run representative physical-GPU tests before production promotion.

**Exit evidence:** Rust OpenUSD parity tests pass for the supported feature subset; the wgpu GLES prototype renders deterministic scenes; a real image reaches Smithay's output renderer with correct synchronization and teardown; software CI passes; target hardware validation is recorded separately. A headless CI pass is not evidence of physical DMA-BUF interoperability, visible output or driver reliability.

**Explicit non-goal:** Integrating Bevy ECS, Bevy window/input systems or Bevy scheduling into the compositor. The renderer and scene adapter must remain subordinate to ORRERY's existing ownership boundaries.

**Implementation evidence (S007-05, in progress):** OpenVDB round-trip and normalized metadata verification; bounded native C ABI with shared-lifetime handles and scalar/batch sampling; Rust dynamic-loader bridge with concurrent readers; CPU reference raymarch using per-pixel opaque depth and front-to-back integration. OpenVDB evaluation [48074234239](https://github.com/zharia/orrery-window-manager/actions/runs/48074234239) and full CI [48074234257](https://github.com/zharia/orrery-window-manager/actions/runs/48074234257) passed on `56fb51bae73890b05c035aaa7d01cf3813b59081`. Remaining exit criteria include actual OpenUSD volume plugin/asset interoperability, a wgpu volume shader with camera-motion/depth integration, NanoVDB versus texture/brick evaluation, streaming/eviction, and target-GPU memory/frame-time evidence. The CPU reference reports compositing metrics only; it does not yet produce a displayable frame or satisfy the renderer exit criterion.
**NanoVDB evaluation evidence:** OpenVDB evaluation [48075986502](https://github.com/zharia/orrery-window-manager/actions/runs/48075986502) passed a 10.0.1 OpenVDB-to-NanoVDB conversion and 65,536-point CPU sampling parity/benchmark. The NanoVDB buffer was 2,829,600 bytes versus 2,829,016 bytes for the OpenVDB tree; conversion took 2.775 ms; median sample cost was 61.377 ns versus 76.924 ns (1.253× CPU speedup). This is a read-only CPU comparison only. NanoVDB is a static-topology derived representation, and the pointerless PNanoVDB interface is not WGSL; a WGSL port, GPU upload/rendering, license review and physical GPU measurements remain required.
**Pointerless traversal evidence:** OpenVDB evaluation [48076840784](https://github.com/zharia/orrery-window-manager/actions/runs/48076840784) passed a 32-bit bounds-checked PNanoVDB C traversal over the NanoVDB buffer. It validates embedded map inversion, sparse-tree lookup, active masks and trilinear reconstruction against 65,536 OpenVDB/NanoVDB samples. Median CPU times were 48.117 ns/sample OpenVDB, 41.131 NanoVDB C++, and 43.175 PNanoVDB C. This is a CPU reference only. A WGSL port and GPU parity remain open, as does licensing review for the MPL-2.0 NanoVDB 10.0.1 headers.
**Linear brick-atlas evidence:** OpenVDB evaluation [48077607396](https://github.com/zharia/orrery-window-manager/actions/runs/48077607396) passed a CPU density-brick prototype using a dense `u32` brick map and contiguous `f32` voxel arrays. For 65,536 samples, 4³ bricks used 307,284 bytes, built in 2.224 ms and sampled at 40.385 ns/sample; 8³ and 16³ were larger and slightly slower. This is a compact-field CPU result only; widely separated active regions can inflate the dense map. A WGSL storage-buffer prototype, GPU parity and sparse-map stress tests remain open.
**WGSL kernel validation:** Added a compute-stage WGSL kernel for the linear brick map/value buffers, with bounds checks and trilinear interpolation. Naga CLI 27.0.0 validation passed in [OpenVDB evaluation run 48078326044](https://github.com/zharia/orrery-window-manager/actions/runs/48078326044); full CI [48078326093](https://github.com/zharia/orrery-window-manager/actions/runs/48078326093) passed. This validates shader syntax/semantics only; wgpu execution, GPU upload/readback, CPU/GPU parity and physical-device performance remain required.
**WGSL compute evidence:** Rust OpenUSD evaluation [48081599023](https://github.com/zharia/orrery-window-manager/actions/runs/48081599023) executed the linear density brick-atlas shader through wgpu 31 GLES on Mesa llvmpipe. It processed 65,536 world-space samples across 1,166 4³ bricks and matched the CPU reference exactly (max/mean absolute error 0.0). The uploaded map was 8,788 bytes and voxel values 298,496 bytes. The 239.193 ms dispatch/readback cycle is software-renderer diagnostic only. The next gate is a GPU raymarch/compositing pass and deterministic image readback; physical GPU performance and compositor integration remain open.
**Depth-aware raymarch evidence:** Rust OpenUSD evaluation [48086087862](https://github.com/zharia/orrery-window-manager/actions/runs/48086087862) passed the WGSL density raymarch on llvmpipe. It ran 36,864 rays over four 96×96 depth scenarios, with Beer–Lambert attenuation and a 96-step cap. Maximum GPU/CPU alpha error was 1.4305115e-6, mean error 1.2183510e-7, and sample-count delta zero. GPU alpha aggregates were within the recorded OpenVDB C++ reference tolerance. The 195.136 ms dispatch/readback cycle is software-only. Next is deterministic RGBA output and real opaque scene-depth composition; perspective cameras, compositor integration and physical GPU performance remain unverified.

**WGSL depth-aware raymarch evidence:** Rust OpenUSD evaluation [48086087862](https://github.com/zharia/orrery-window-manager/actions/runs/48086087862) executed the shared brick-atlas WGSL through wgpu 31 GLES on Mesa llvmpipe. The raymarch processed 36,864 rays (96×96 × four depth scenarios) over a 63-brick density atlas, with maximum GPU/CPU alpha error 1.4305e-6, mean error 1.2184e-7 and zero integrated-sample-count delta. Dispatch/readback/synchronization was 195.136 ms on the software adapter. Full CI [48086087732](https://github.com/zharia/orrery-window-manager/actions/runs/48086087732) passed. This proves compute-stage sparse volume traversal, transmittance accumulation and opaque-depth clipping, but not lighting/color accumulation, a displayable frame, compositor integration or physical-GPU performance. Next: produce premultiplied RGBA output and integrate it with compositor depth/frame scheduling.
