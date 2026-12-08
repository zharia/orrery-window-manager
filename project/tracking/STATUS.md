# Project Status

- Overall: architecture/specification and engineering scaffold; no complete interactive compositor, Context execution service or strategic desktop has been delivered.
- Current phase: P0 — Engineering foundation.
- Current milestone: M001 — Native Compositor Foundation.
- Active sprints: S001-01 — Repository and Toolchain Baseline; S001-02 — DRM/KMS Backend Bootstrap (persistent diagnostic output path; compositor integration remains outstanding); S001-03 — Wayland Globals and Surface Lifecycle (live SHM/XDG client lifecycle verified; Wayland and DRM sources share a calloop path; output/input and presentation outstanding).
- Secondary active work: S002-01 runtime shell/contracts scaffold; S002-02 compositor/runtime IPC and peer identity.
- M003 ontology foundation: S003-01 and S003-02 complete; registry-aware semantic validation remains planned.

## Verified repository state

- Rust/Smithay dependency and opt-in DRM/GBM/libseat hardware diagnostics exist. `--probe-drm` performs a bounded 100 ms dispatch without modesetting or presenting. `--monitor-drm` runs a persistent calloop event loop with SIGINT/SIGTERM shutdown; it initialises generation-owned EGL/GLES, plans KMS outputs, allocates GBM scanout/render buffers, queues an initial diagnostic modeset, and drives subsequent page flips from per-CRTC vblank events. It tracks exact pending-frame identifiers and fails closed on mismatched completion, rendering/submission errors, notifier failure, selected-device removal, session reacquisition failure or a three-second completion deadline. Pause/resume retires and reconstructs the DRM/GBM/EGL/output resource generation. This is a diagnostic presentation path, not an interactive compositor. The Wayland server exposes `wl_compositor`/`wl_subcompositor`, `wl_shm` and `xdg_wm_base`; a native `libwayland-client` integration test verifies registry discovery, XDG toplevel creation, initial configure/ack, SHM pool and buffer creation, attach/commit, protocol-object destruction and server-side client-disconnect observation. CI run [47754359046](https://github.com/zharia/orrery-window-manager/actions/runs/47754359046) passed this live client test and the complete Rust/TypeScript suite. `WaylandServer::register` now registers its socket and display sources on a caller-owned calloop event loop; `--compositor-smoke` combines those sources with libseat, udev and DRM sources in one dispatch domain. CI run [47754924824](https://github.com/zharia/orrery-window-manager/actions/runs/47754924824) passed formatting, Clippy, all Rust tests, compositor build, TypeScript checks and the live Wayland client harness on the shared-registration implementation. The combined hardware mode has not yet been executed on target hardware. KMS-derived `wl_output` globals and a capability-empty `wl_seat` are published; libinput devices are discovered in the shared calloop path, but event routing/focus are not implemented. XDG roots are tracked through map/unmap/destroy, given a deterministic initial cascade, imported and composited through GLES/GBM, and their frame callbacks are completed only against the exact retired page-flip ID. Initial XDG configure suggests 80% of the first output's logical extent after mode/scale/transform conversion; the client still chooses its actual buffer size. Initial cascade coordinates are now bounded against that output extent and suggested window size, with a no-output fallback retaining the deterministic cascade. CI run [47812731669](https://github.com/zharia/orrery-window-manager/actions/runs/47812731669) passed on `ce5e4234713276644379beb7319f62163b3849fb`, including formatting, Clippy, Rust tests, compositor build, live Wayland smoke and TypeScript checks. Output-derived size calculations are unit-tested; the standalone smoke has no KMS output and no physical GPU validation is claimed. This remains an early scene policy: workspace/context ownership, move/resize, stacking, output assignment, focus/input routing, damage scheduling and physical GPU validation remain outstanding. Normal execution still reports that full interactive Wayland operation is not wired.
- Node runtime has a tested lifecycle scaffold and bounded Unix IPC client with nonce-bound version negotiation. Rust has matching framing, Linux peer-identity primitives, bounded non-blocking transport and a per-connection JSON handshake gate; application frames cannot be dispatched before negotiation. The transport is not yet registered with calloop or connected to a supervised Node/Rust process pair. No complete domain service graph or container orchestration is delivered.
- Versioned TypeScript command/query/event/ack/error/snapshot envelopes exist, with structural validation.
- Canonical ontology registry, JSON Schema, validator, generated TypeScript declarations, governance and tests exist.
- Semantic object/relationship envelopes and a structural guard exist; registry-aware property, endpoint and graph validation remain outstanding.
- Context/Dev Container, hierarchical Hyrx, terminal hosting, spatial presentation and persistence are architecturally specified; integrated runtime implementations remain outstanding.

## Normative model and constraints

- **Context:** persistent owner of a containerised execution environment, lifecycle, isolation policy and explicitly persistent data.
- **Environment profile:** reusable reference to standard Dev Container configuration; it may be shared without sharing Context identity, lifecycle or data.
- **Workspace:** spatial presentation/navigation domain; each managed native top-level window has exactly one Workspace assignment.
- **ApplicationInstance:** confirmed invocation with immutable Context affinity, created only after process membership inside the selected Context container is verified.
- **LaunchAttempt:** invocation request and evidence-backed outcome; hand-off is not proof of process membership.
- The Dev Container specification and `devcontainer.json` are the definitive base configuration; ORRERY extensions are additive, namespaced and versioned.
- Smithay owns native Wayland surface lifecycle, focus, output/input and compositor presentation. React is optional UI technology, not the compositor component model.
- Hyrx is communication infrastructure, not canonical domain state. Context brokers are isolated and connect to global services only through host-controlled gateways.
- OpenUSD is the canonical scene-description/scene-graph technology for spatial presentation. Its hierarchy is presentational, never the canonical ontology or semantic graph; Node remains authoritative for domain identity and Workspace assignment, while Smithay remains authoritative for native Wayland resources and compositor presentation. The initial orrery-world-v1 convention is right-handed, Y-up, metre-based, using OpenUSD Gf row-major/row-vector matrices. See ADR-0017 and docs/architecture/OPENUSD_SCENE_SERVICE.md.
- Required container isolation fails closed; no direct-host-process fallback.
- Host integrations are explicit and mediated; no unrestricted host filesystem/session/device exposure by default.
- ORRERY adopts an existing terminal emulator; it does not implement terminal emulation.

## S001-01 findings

- Added `scripts/check-toolchain.sh`, which checks Node.js and pnpm against repository declarations and Rust/rustfmt/clippy against the pinned Rust toolchain.
- CI now runs the corresponding Node/pnpm and Rust toolchain checks before package and compositor validation.
- The pnpm lockfile already contains SHA-512 integrity hashes; the previous bootstrap note claiming otherwise was incorrect and has been corrected.
- **Open blocker:** `flake.lock` is absent. The Nixpkgs input currently follows the `nixos-25.11` branch, so the Nix development shell is not yet revision-pinned or fully reproducible.
- S001-01 remains in progress pending a committed Nix flake lock and Nix evaluation. CI run 64 passed the new Node/pnpm and Rust toolchain checks plus all existing build/test gates.

Update active sprint changes with date, commit, evidence, blockers and review notes. Never mark work complete without reproducible evidence.

## S001-02 implementation progress

- The initial event-source and lifecycle-callback smoke has since grown into a persistent diagnostic output path. The historical implementation notes below record earlier increments; the current behaviour and limits are summarised in the verified repository state above and the Smithay audit.
- The non-destructive DRM/GBM preflight creates a calloop event loop and registers the libseat session notifier, udev monitor and DRM device notifier.
- The initial preflight handled pause/activate notifications and selected-device removal but was not a persistent lifecycle implementation. That historical stage has been superseded by the generation-scoped persistent monitor described in the verified repository state above.
- Initial source-registration implementation: `bb006f98f2ec280d402863581af1b2665b4319e4`; formatting correction: `1f0f75a3e3e2878325a1434dc5e886f4c17ef580`. CI run [135](https://github.com/zharia/orrery-window-manager/actions/runs/47718542275) passed both Rust and TypeScript jobs, including Rust format, Clippy, tests, TypeScript build, typecheck and tests.
- Event callback implementation: `8aa2698298145ade5eed3a46354e10cad0e64261`. CI run [136](https://github.com/zharia/orrery-window-manager/actions/runs/47719006941) passed TypeScript build/typecheck/tests but failed Rust formatting only; formatting was corrected in `e4feee9a47de0dc1a0addb0c99de434f9fe8fda7`. CI run [137](https://github.com/zharia/orrery-window-manager/actions/runs/47719179083) passed TypeScript but Rust Clippy found callback ownership/observation-state errors; Rust tests were skipped. The callback state was refactored with explicit event-loop teardown in `8cedaff1a077ab61993d23335a62dcdabad8a680`, followed by removal of an obsolete mutable binding in `a72e8033379c65d32e49bae919f6cbdb5f315322`. CI run [139](https://github.com/zharia/orrery-window-manager/actions/runs/47719316477) passed both Rust and TypeScript jobs, including formatting, Clippy, Rust tests, build, typecheck and TypeScript tests.
- A persistent diagnostic mode now exists as `--monitor-drm`: unbounded calloop dispatch, SIGINT/SIGTERM handling via calloop signalfd, and shutdown on selected DRM device removal or session reactivation failure. `--probe-drm` remains bounded. CI run [145](https://github.com/zharia/orrery-window-manager/actions/runs/47719908272) passed Rust formatting, Clippy and tests plus TypeScript build/typecheck/tests. Final dispatch-error teardown hardening was added in `388f0418d225f0b98275d53a5861c858ab8154f2` and `170a578cd8fa771a01040fe058719f434460b79f`; CI run [147](https://github.com/zharia/orrery-window-manager/actions/runs/47720113208) passed. The persistent mode remains a diagnostic monitor, not the compositor event loop; no target-hardware test has been run.
- Remaining: compositor-owned backend abstraction; hotplug/device-selector re-resolution; libinput registration and dispatch; Wayland display/socket and protocol globals; XDG Shell surface lifecycle; client-buffer presentation and compositor frame scheduling; deeper acquisition fault injection; target-hardware modeset, page-flip and VT-resume validation. S001-02 remains in progress.

## S002-01 implementation progress

- Added an ordered runtime service lifecycle coordinator with serialized start/stop requests, reverse-order shutdown, startup rollback and retryable cleanup after partial failure.
- Added structured JSON logging with validated `ORRERY_LOG_LEVEL`; raw exception messages are not emitted by default.
- Expanded the protocol envelope union to command, query, event, error and snapshot variants, with a discriminant-aware structural guard.
- Added Node test coverage for lifecycle ordering, concurrent requests, startup rollback, cleanup retry, shutdown aggregation, service-name validation, log-level parsing and envelope validation.
- The composition root currently registers no domain services. Runtime IPC, health endpoints, persistence and domain service implementations remain future work in their scheduled sprints.
- CI run 81 passed on code commit `3d8f475dd8a9fcb4d157d4943c1722006748b4f6`: TypeScript build/typecheck/tests and Rust toolchain/format/Clippy/tests all succeeded.

## S002-02 implementation progress

- Added a shared IPC framing contract: 4-byte big-endian length prefix, UTF-8 JSON envelope, 1 MiB maximum payload.
- Added a TypeScript Unix-domain-socket client with correlated acknowledgements/errors, request deadlines, bounded outstanding requests and byte queues, stream backpressure, and explicit no-replay behaviour after disconnect.
- Added Rust framing primitives, private socket binding, Linux SO_PEERCRED extraction and exact PID/UID/GID verification against trusted supervisor evidence.
- Added tests for partial/coalesced frames, invalid and oversized frames, acknowledgement/error handling, timeout ambiguity, queue bounds and disconnect behaviour. Added a Rust per-connection handshake gate that rejects pre-negotiation application traffic, duplicate hello messages and mismatched negotiated versions.
- Documented the authority boundary, socket permissions, peer identity, limits and outstanding integration in [Compositor/Runtime IPC](../../docs/architecture/COMPOSITOR_RUNTIME_IPC.md).
- Implemented: nonce-bound TypeScript client hello/welcome exchange; Rust JSON decoder and per-connection session gate integrated into the non-blocking connection read path; shared JSONL handshake fixtures validated in Rust and TypeScript; tests for pre-handshake rejection, duplicate hello, invalid fields, version mismatch and framed transport exchange.
- Verification: CI run [132](https://github.com/zharia/orrery-window-manager/actions/runs/47718278894) passed Rust formatting, Clippy and tests plus TypeScript build, typecheck and tests.
- Still outstanding: calloop listener/connection integration into the compositor-owned event loop; runtime process supervision and peer identity refresh; snapshot reconciliation; real Rust/Node endpoint tests; command idempotency/deduplication. S002-02 remains in progress.
- CI run 103 passed the TypeScript build/typecheck/tests and Rust format/Clippy/tests, including the shared Rust/TypeScript wire fixtures. CI run 105 passed on the runtime logging-hardening changes; TypeScript build/typecheck/tests and Rust format/Clippy/tests all succeeded.


## S001-03 — Live Wayland client integration progress

Added an external `wayland-info` client smoke test driven by `scripts/test-wayland-smoke.sh`. The harness creates a private runtime directory, starts the protocol server, discovers its socket, verifies all four advertised globals, and requires clean SIGTERM shutdown. CI installs `wayland-utils` and builds/runs the compositor for this test. Server-side cloned client handles are no longer retained in a growing vector. This verifies registry discovery and basic client transport only; it does not yet exercise SHM or XDG request/event lifecycles, attach a buffer, or prove resource cleanup. Await the new CI run before claiming software verification.

2026-12-07: S001-03 now has a KMS-backed `wl_output` publication path in `--compositor-smoke`. Globals are emitted only after initial diagnostic frames are accepted by every buffered output. The standalone Wayland smoke server remains free of synthetic output claims. Hotplug, mode changes, physical monitor metadata, and surface enter/leave are not yet implemented; physical-device validation remains outstanding. CI verification for the implementation is pending.


2026-12-07: Added an initial capability-empty `wl_seat` global and libinput integration to `--compositor-smoke`. Libinput uses the libseat session interface and shares the DRM/Wayland calloop event loop. Connected device inventory records real keyboard, pointer and touch capabilities, and libinput suspend/resume follows libseat session transitions. Input events are not yet routed to clients; therefore the seat advertises no capabilities. Physical-device and VT-switch validation remains outstanding. CI pending.


2026-12-07 verification: [CI run 47757888876](https://github.com/zharia/orrery-window-manager/actions/runs/47757888876) passed on `421032c`, including Rust formatting, Clippy, Rust tests, compositor build, native Wayland seat/XDG/SHM smoke, and TypeScript checks. The native client confirms `wl_seat` advertises an empty capability set. Libinput device discovery is software-verified; real input devices, event delivery, and VT switching remain untested.


2026-12-07: Added XDG toplevel scene lifecycle tracking: create, map on non-null buffer commit, unmap on null-buffer removal, destroy. The live native Wayland client now exercises attach/detach and the CI script asserts all four transitions. [CI run 47758442328](https://github.com/zharia/orrery-window-manager/actions/runs/47758442328) passed Rust formatting, Clippy, Rust tests, compositor build, native Wayland smoke, and TypeScript checks on `3583d1b`. This is lifecycle bookkeeping only; workspace placement, focus, client buffer import, and presentation remain outstanding.


## Current implementation — client rendering

The compositor now has a first client-content render path: mapped XDG surface trees are snapshotted from the Wayland server, imported into GLES through Smithay's surface renderer helpers, composited into the generation-owned GBM output and queued on the matching CRTC's vblank. The initial startup frame remains diagnostic. This is not yet a usable window manager: toplevels currently overlap at the origin; workspace/context geometry, stacking, damage tracking, frame callbacks and input routing remain unimplemented. CI run https://github.com/zharia/orrery-window-manager/actions/runs/47803849110 is pending; physical GPU testing remains outstanding.


Client rendering software verification is complete: [CI run 47804091667](https://github.com/zharia/orrery-window-manager/actions/runs/47804091667) passed on `a94391b8f915068718111630cd5dda1a0a89c2db`, including Rust formatting, Clippy, Rust tests, compositor build, native Wayland protocol smoke and TypeScript checks. This is not physical GPU validation. The first client-render path is present, but window roots still overlap at the origin and no workspace/stacking/input policy is implemented.


## Current Wayland frame scheduling

Frame callbacks are associated with exact queued client frame IDs and are completed only when the matching DRM completion event is observed; callback timestamps come from CLOCK_MONOTONIC. The software change is in CI run [47804559187](https://github.com/zharia/orrery-window-manager/actions/runs/47804559187), currently pending. Actual hardware delivery is not verified.


Frame callback status: frame-ID uniqueness is now checked before callback objects are taken from Smithay surface state, preventing a duplicate-registration error from losing callbacks. Previous CI [47804559187](https://github.com/zharia/orrery-window-manager/actions/runs/47804559187) failed only formatting; corrections are committed. Current verification run [47805425967](https://github.com/zharia/orrery-window-manager/actions/runs/47805425967) is pending. No hardware validation has been performed.


Frame callback software verification is complete: [run 47805425967](https://github.com/zharia/orrery-window-manager/actions/runs/47805425967) passed all Rust and TypeScript CI, compositor build and live Wayland protocol smoke on `1a8665e02b11b9cab57de01c1f8a0f7f9df9be59`. The callback identity guard now precedes draining callbacks. Hardware delivery remains unverified.


## Initial window placement increment

New XDG toplevels receive deterministic cascade positions retained in the scene registry; mapped snapshots include those positions, and GLES surface elements are rendered there instead of all at `(0, 0)`. This is provisional placement only. Workspace/context integration, move/resize, configure sizing, stacking and output assignment remain open. Current CI is pending.


Initial cascade placement is software-verified by [CI run 47806282965](https://github.com/zharia/orrery-window-manager/actions/runs/47806282965) on `84a0e28b5e62e8f450ebc1200423b413e6291dd1`: format, Clippy, Rust tests, compositor build, Wayland smoke and TypeScript checks passed. A prior compile error in callback traversal was corrected. No physical GPU visual test has been performed.


Initial cascade placement is now fully software-verified: [CI run 47806812109](https://github.com/zharia/orrery-window-manager/actions/runs/47806812109) passed on `4b4a7d35a05da7bb954016a5479eb7d891d4330b`, including Rust formatting, Clippy, all workspace tests, compositor build, native Wayland client smoke and TypeScript build/typecheck/tests. The creation index remains monotonic after destruction, location arithmetic saturates, and tests cover cascade positions/overflow. The live protocol smoke asserts the first toplevel is at `(48, 48)`. This is not physical GPU verification.


## OpenUSD implementation status (2026-12-07)

S004-01 has begun with transport-neutral scene contracts in `packages/contracts/src/scene.ts`: revisioned snapshots, stable presentation IDs, layer descriptors, explicit coordinate conventions, opaque native-surface bindings and expected-revision mutations. Structural tests and the scene-service boundary specification are committed. See [OpenUSD Scene Service Boundary](../../docs/architecture/OPENUSD_SCENE_SERVICE.md).

This includes an evaluation-only Python `UsdStage` adapter, real layer composition, durable Workspace-layer round-trip, revisioned edit/rollback tests and a shared Python/TypeScript snapshot fixture. It is not a production runtime or service. Native binding/process selection, production asset resolver, supervised service, Node event integration and live Wayland projection remain open. Smithay and Node ownership boundaries remain unchanged.


## S004-01 — OpenUSD scene contract baseline (2026-12-07)

- `packages/contracts/src/scene.ts` defines transport-neutral scene snapshots, stable ORRERY IDs, coordinate-frame declarations, layer descriptors, opaque surface bindings and revision-checked mutation envelopes.
- Structural validation enforces unique layer/presentation/Workspace/window/surface-binding identities, valid Workspace references for projected windows, durable Workspace/user-override layers, non-persistent runtime/session layers, and mutation-result revision transitions.
- CI run [47822942808](https://github.com/zharia/orrery-window-manager/actions/runs/47822942808) passed TypeScript build/typecheck/tests and Rust formatting, Clippy, tests, compositor build and live Wayland SHM/XDG smoke.
- OpenUSD v26.11.1 is the candidate baseline for the integration spike only. The evaluation-only Python adapter creates real stages and persists the durable Workspace layer; no production binding/service or live surface projection is implemented. No claim of hardware validation is made.


## S004-01 — OpenUSD coordinate contract (2026-12-07)

- Fixed the scene coordinate contract to right-handed, Y-up, metre-based orrery-world-v1; matrix layout and vector convention explicitly match OpenUSD Gf (row-major, row-vector, translation in final row). The later `frameMappings` contract makes source-to-world calibration explicit per output/frame owner and validates the matrix scale.
- CI run [47823330332](https://github.com/zharia/orrery-window-manager/actions/runs/47823330332) passed TypeScript build/typecheck/tests and Rust format/Clippy/workspace tests/compositor build/live Wayland SHM/XDG client smoke.
- OpenUSD v26.11.1 remains the candidate baseline for the evaluation spike; the Python adapter is not a production dependency.


## S004-01 — OpenUSD stage evaluation (2026-12-07)

- Added an isolated Python binding spike under `spikes/openusd-python/`, pinned to `usd-core==26.11` (OpenUSD v26.11.1 release line). It is not a production runtime dependency.
- The adapter exercises stage creation, canonical metadata, Workspace/window prims, stable identity independent of SdfPath, layer composition/strength, runtime surface-projection non-persistence, durable Workspace round-trip, revision conflicts and rollback after invalid composition. Its JSON snapshot matches the shared `packages/contracts/test/fixtures/openusd-scene-v2.json` fixture, which the TypeScript contract validator also accepts.
- OpenUSD stage evaluation CI [47825458308](https://github.com/zharia/orrery-window-manager/actions/runs/47825458308) passed 13 tests and a 64-window benchmark smoke run. Core CI [47825466840](https://github.com/zharia/orrery-window-manager/actions/runs/47825466840) passed Rust format/Clippy/tests, compositor build/live Wayland smoke and TypeScript build/typecheck/tests. The original v1 snapshot evidence predates the Workspace camera addition; the shared v2 fixture and structural guard now include the Workspace-local default view. The earlier CI pass does not verify the v2 migration. The benchmark is not a performance claim.
- Python service, standalone C++ service and Rust FFI remain competing integration options. No production stage service, live Wayland projection or compositor hot-path dependency exists.


## S004-01 — Workspace move projection (2026-12-07)

The OpenUSD stage adapter now supports a revisioned projection of a Workspace move already authorised by Node. It updates the runtime prim hierarchy and explicit Workspace reference while preserving stable IDs, Context and opaque surface-binding identity. It also preserves world-space placement when moving between Workspaces with different transforms; the resulting parent-local matrix is recalculated. The Workspace durable layer is unchanged.

A typed `move-window-workspace` mutation variant has been added to the TypeScript scene contract. The Python adapter's bounded dispatcher accepts it only on the runtime layer and rejects unsupported variants or wrong-layer requests. OpenUSD CI [47826817842](https://github.com/zharia/orrery-window-manager/actions/runs/47826817842) passed 15 stage tests; core CI [47826817981](https://github.com/zharia/orrery-window-manager/actions/runs/47826817981) passed the full Rust/TypeScript gates and live Wayland smoke. The follow-up transform-preservation change passed OpenUSD CI [47827374669](https://github.com/zharia/orrery-window-manager/actions/runs/47827374669) and core CI [47827374886](https://github.com/zharia/orrery-window-manager/actions/runs/47827374886). Duplicate Window and surface-binding identity rollback tests then passed in OpenUSD CI [47829279242](https://github.com/zharia/orrery-window-manager/actions/runs/47829279242) and [47829335982](https://github.com/zharia/orrery-window-manager/actions/runs/47829335982), both with 18 tests.


## S004-01 — Explicit frame calibration (2026-12-07)

`SceneSnapshot` now includes `frameMappings`: per-owner source-to-world affine transforms with explicit source-units-per-metre calibration. The TypeScript validator rejects missing/invalid scale, non-affine matrices, X/Y basis lengths inconsistent with the declared calibration and duplicate mapping IDs. The Python stage spike emits an empty list because it has no authoritative output topology; it does not invent DPI.

Core CI [47828070750](https://github.com/zharia/orrery-window-manager/actions/runs/47828070750) passed the TypeScript and Rust gates. OpenUSD CI [47828430440](https://github.com/zharia/orrery-window-manager/actions/runs/47828430440) passed all 15 stage tests and the 64-window harness. Its latest hosted-runner observation was approximately 23.4 ms stage startup/initial composition and 124,592 KiB peak RSS; this is a Python evaluation baseline, not production performance evidence.


## S004-01 — Scene mutation boundary (2026-12-07)

The evaluation adapter now has a typed `apply_scene_mutation` entry point for Workspace upsert, Window upsert, Workspace-move projection and presentation removal. It enforces durable Workspace versus transient runtime layer ownership, rejects Workspace deletion while windows remain assigned or stronger layers own opinions, and applies each accepted operation through a revisioned transaction. Workspace deletion snapshots both durable and runtime layers so empty runtime parent-over cleanup and durable Workspace removal roll back together. Duplicate Window IDs and duplicate opaque surface-binding IDs reject composition and roll back without advancing the revision. This is still an evaluation adapter; the production Node-to-scene-service transport is not wired.

## S004-01 — Coordinate calibration contract (2026-12-07)

`SceneSnapshot.frameMappings` now carries per-frame source-to-world affine transforms and explicit source-units-per-metre calibration. The TypeScript validator checks finite positive calibration, reciprocal X/Y scale, orthogonality, affine form, non-singularity and unique mapping identity. The stage spike publishes an empty list because it has no Smithay output topology from which to derive authoritative calibration. OpenUSD CI [47829335982](https://github.com/zharia/orrery-window-manager/actions/runs/47829335982) passed 18 stage tests. Core CI for the final extreme/singular calibration guards is still pending.

The mutation dispatcher checks expected revision before layer/operation validation; OpenUSD CI [47829917617](https://github.com/zharia/orrery-window-manager/actions/runs/47829917617) passed all 18 stage tests after this ordering correction. Frame mappings now carry explicit stable owner IDs as well as mapping IDs. Core CI for that TypeScript contract refinement is pending in [run 47829999050](https://github.com/zharia/orrery-window-manager/actions/runs/47829999050). The expanded 21-test Python mutation suite exposed one stale negative-test expectation after `remove-presentation` became implemented; the assertion is corrected in commit `8c8ba54`, with verification pending.


The initial OpenUSD mutation set passed 21 tests in [run 47830819054](https://github.com/zharia/orrery-window-manager/actions/runs/47830819054). Multi-layer Workspace cleanup and injected rollback then passed 24 tests in [run 47831496795](https://github.com/zharia/orrery-window-manager/actions/runs/47831496795). Core CI [47831496885](https://github.com/zharia/orrery-window-manager/actions/runs/47831496885) passed both TypeScript and Rust jobs.


## S004-01 — Node Workspace domain registry (2026-12-07)

Added `apps/runtime/src/workspaces.ts`, a Node-owned in-memory registry for Workspace identity and Window assignment. It enforces one Workspace per Window, stable Context and surface-binding association across moves, unique identities, and Workspace deletion guards. Domain commands are expected-revision checked. `switchWorkspace` updates a separate navigation revision only; it does not change the domain revision, window assignments or Context membership. TypeScript build/typecheck/tests passed in [CI run 47832331342](https://github.com/zharia/orrery-window-manager/actions/runs/47832331342). This is not yet persistence or runtime service-graph integration.


## S004-01 — Node Workspace event journal (2026-12-07)

The in-memory Node `WorkspaceRegistry` now retains 4,096 domain events and exposes revision-ordered reads with explicit gap detection. A consumer whose cursor predates retained history is told to rebuild from the registry snapshot; navigation-only Workspace switches do not enter the domain event stream. The journal is not durable and is not yet connected to the OpenUSD adapter. Verification passed in [CI run 47833189982](https://github.com/zharia/orrery-window-manager/actions/runs/47833189982), including 27 runtime tests and the Rust compositor checks.

The Workspace registry now assigns a stable `presentationId` independently of Workspace and Window domain IDs. `createSceneProjectionMutation` maps only an accepted `window-moved` event to the OpenUSD `move-window-workspace` mutation and accepts the scene-service revision as a separate input; Node domain revision and USD scene revision are not conflated. The bounded journal and projection mapper remain in-memory and have no transport delivery or durable recovery yet.


The Node Workspace event mapper has been extended from move-only to the full initial lifecycle: Workspace create/remove and Window register/unregister/move. Each event maps to one typed scene mutation using a caller-supplied OpenUSD scene revision independent of the Node domain revision. Window registration requires Context identity and carries the opaque surface-binding ID. This is still a pure mapper; there is no scene-service transport, acknowledgement or replay coordinator. CI is pending.


Window Context attribution is now optional in the scene contract and OpenUSD prim schema. If process membership is not reliably known, the Window projection omits `contextId`; it does not invent a Context. The Python adapter and TypeScript validator agree. OpenUSD CI [47833884217](https://github.com/zharia/orrery-window-manager/actions/runs/47833884217) passed 25 tests.

The Node projection batch planner converts contiguous Workspace/Window domain events into ordered scene mutations, preserving the distinction between domain revision and scene revision. A journal retention gap or missing event requires a full snapshot rebuild. TypeScript tests in core CI [47834154049](https://github.com/zharia/orrery-window-manager/actions/runs/47834154049) have passed; the Rust job is pending.

The ordered projection batch planner now maps contiguous retained Workspace/Window events to sequential `SceneMutation` records, with scene revisions distinct from Node domain revisions. It rejects a history gap or missing event sequence by requiring full snapshot reconciliation. Core CI [47834154049](https://github.com/zharia/orrery-window-manager/actions/runs/47834154049) passed 30 runtime tests, 30 contract tests, 22 ontology tests, Rust format/Clippy/tests and compositor build.


## S004-01 — Acknowledged Node-to-scene projection (2026-12-07)

Implemented `SceneProjectionCoordinator` over the Workspace event journal and a transport-neutral `SceneMutationPort`. It applies the validated event batch in order, advances domain and scene revisions independently, and advances the domain cursor only after a valid scene acknowledgement. History gaps, scene rejections, invalid acknowledgements and ambiguous transport outcomes block further replay until authoritative Workspace/USD snapshots have been reconciled. The coordinator is now exercised against a real Python/OpenUSD evaluation process through `UnixSceneMutationPort`, using the shared framed Unix IPC protocol. The process test validates mutation delivery, snapshot reconciliation, preservation of USD transforms/visibility and Workspace movement/removal. Production binding selection, Runtime process supervision, durable outbox and crash recovery remain outstanding.

The snapshot-recovery boundary is explicitly domain-only: `createWorkspaceDomainProjection` carries Workspace/Window identity and assignment, but no transforms, visibility, frame mappings or layer opinions. This prevents a Node recovery snapshot from overwriting spatial state for which OpenUSD is canonical. The scene service must merge domain facts into its existing stage and retain its own presentation opinions.


The Python process boundary uses protocol-v1 handshake, 1 MiB frame limits, strict JSON parsing, Linux peer-credential verification and private socket permissions. OpenUSD CI [47840756847](https://github.com/zharia/orrery-window-manager/actions/runs/47840756847) passed 29 stage tests and 1 end-to-end Node process test; core CI [47840756437](https://github.com/zharia/orrery-window-manager/actions/runs/47840756437) passed TypeScript and Rust.


## S004-01 — Rust OpenUSD adapter smoke (2026-12-07)

Added an isolated Rust evaluation crate at `spikes/openusd-rust/`, pinned to the upstream `openusd 0.9.0` API and Rust 1.96.0. It is deliberately outside the Smithay compositor workspace, whose Rust 1.86 toolchain remains unchanged. The first executable slice creates an in-memory ORRERY stage, authors Workspace/Window Xform and Scope prims, stores stable IDs as namespaced custom attributes, traverses the composed stage, and verifies stable IDs survive USDA save/reopen. The initial test exposed USD's stricter prim identifier grammar (hyphens are not valid prim-name characters); the fixture was corrected to use `Window_1` while keeping the durable ORRERY ID independent of the prim path.

Rust OpenUSD CI [47845022990](https://github.com/zharia/orrery-window-manager/actions/runs/47845022990) **passed** formatting, Clippy with warnings denied and both stage smoke tests. Core CI [47845023104](https://github.com/zharia/orrery-window-manager/actions/runs/47845023104) **passed** TypeScript and compositor Rust jobs. This proves the narrow API/serialization slice only; composition parity, layer semantics, resolver policy, asset compatibility, snapshot parity and production process integration remain unverified.


## S004-01 — wgpu GLES backend smoke (2026-12-07)

Added wgpu 31 with only the native GLES backend, WGSL and standard-library features to the isolated Rust evaluation crate. CI installs Mesa EGL/GLES and forces software rendering. The probe explicitly creates a wgpu instance with `Backends::GL`, requests the fallback adapter, asserts `Backend::Gl`, creates a device and allocates an offscreen RGBA texture. OpenUSD/wgpu CI [47846820319](https://github.com/zharia/orrery-window-manager/actions/runs/47846820319) passed this adapter/device/resource test; the selected adapter was **llvmpipe (LLVM 20.1.2, 256 bits)**. The same run passed the OpenUSD smoke and composition tests, fmt, Clippy and all three Rust tests. Core CI [47846820149](https://github.com/zharia/orrery-window-manager/actions/runs/47846820149) passed TypeScript and compositor Rust.

This proves that wgpu's native GL/GLES backend can initialise and allocate resources in a headless Mesa software environment. It does **not** prove hardware-driver behaviour, actual Smithay EGL context/device sharing, DMA-BUF import/export, explicit synchronisation, visible presentation or performance. A subsequent increment adds an actual offscreen render pass and remains under CI verification.


### wgpu GLES offscreen rendering result

Extended the probe from resource allocation to a real render submission: it creates a 32×32 RGBA texture, begins a wgpu render pass, clears the attachment and submits the command buffer on the Mesa GLES backend. OpenUSD/wgpu CI [47847340303](https://github.com/zharia/orrery-window-manager/actions/runs/47847340303) passed formatting, Clippy, the explicit GLES backend probe and the complete Rust test suite. The adapter remained llvmpipe (LLVM 20.1.2). Core CI [47847340120](https://github.com/zharia/orrery-window-manager/actions/runs/47847340120) passed TypeScript and compositor Rust. This is a genuine headless render-pass execution, but still not a shader/geometry draw, GPU hardware validation or resource hand-off to Smithay.


### wgpu GLES shader draw and readback verification

The offscreen probe now compiles a WGSL vertex/fragment shader, creates a render pipeline, draws a triangle into a 64×64 RGBA texture, copies the texture to a MAP_READ buffer, waits for GPU completion and asserts the centre pixel contains the expected red output. OpenUSD/wgpu CI [47849138909](https://github.com/zharia/orrery-window-manager/actions/runs/47849138909) passed fmt, Clippy, the GLES draw/readback test and all Rust tests; the selected adapter was llvmpipe (LLVM 20.1.2). Core CI [47849138866](https://github.com/zharia/orrery-window-manager/actions/runs/47849138866) passed TypeScript and compositor Rust. This establishes deterministic offscreen shader execution and readback on Mesa software GLES. It still does not establish physical GPU execution or any sharing/import of resources into Smithay.


## S004-01 — Rust OpenUSD schemas and renderer smoke verified (2026-12-07)

Expanded the isolated Rust evaluation to include `openusd-schemas 0.9.0` with its `geom` feature. A schema-aware stage now authors a standard `UsdGeomXform` translate op and verifies the resulting local matrix; a nested Window Xform verifies parent-plus-child local-to-world composition through `UsdGeomXformCache`. This replaces reliance on custom transform attributes with the standard OpenUSD geometry schema.

The wgpu 31 GLES probe now compiles a WGSL vertex/fragment shader, creates a render pipeline, draws a triangle into a 64×64 RGBA texture, copies it into a mapped readback buffer, waits for completion and asserts the centre pixel's red/green channels. Adapter reported: **llvmpipe (LLVM 20.1.2, 256 bits), Backend::Gl**.

OpenUSD/wgpu CI [47850740230](https://github.com/zharia/orrery-window-manager/actions/runs/47850740230) **passed** formatting, Clippy, the explicit GLES shader draw/readback probe and all Rust tests. Core CI [47850740020](https://github.com/zharia/orrery-window-manager/actions/runs/47850740020) **passed** TypeScript and compositor Rust.

Evidence boundary: this proves Rust OpenUSD schema authoring/composition and deterministic wgpu GLES rendering on Mesa llvmpipe. It does not prove full OpenUSD conformance, asset-resolver safety, target-GPU behaviour, shared EGL context/device, DMA-BUF export/import, explicit sync or actual Smithay presentation.


## wgpu ↔ Smithay interop source audit (2026-12-07)

The wgpu 31 GLES source audit identified a concrete EGL DMA-BUF import path: `wgpu_hal::gles::Device::texture_from_dmabuf_fd`, with high-level wrapping available through `Device::create_texture_from_hal`. It imports a single-plane 2D allocation and requires exact fourcc/modifier/stride/offset metadata; synchronization remains the caller's responsibility. The main unresolved obstacle is device identity: wgpu's stock EGL initialisation selects a Wayland/X11 or surfaceless/default display and does not expose the selected GBM device used by ORRERY's Smithay renderer. The alternative external-current-context adapter path has no owned EGL display and cannot use the stock DMA-BUF import helper. Detailed constraints and the hardware acceptance test are recorded in `docs/architecture/WGPU_SMITHAY_INTEROP_AUDIT.md` and linked from ADR-0018.

Next: build a hardware-gated proof that imports a GBM BO allocated from the exact Smithay DRM generation, renders into that allocation with wgpu, then consumes the same BO through Smithay/KMS with verified fences and lifetime. Do not claim zero-copy or production readiness until that end-to-end path passes on representative GPUs. The current llvmpipe WGSL draw/readback test remains software-backend validation only.


### wgpu/Smithay interop API audit and DMA-BUF bridge compile check

The source audit is recorded in [WGPU_SMITHAY_INTEROP_AUDIT.md](../../docs/architecture/WGPU_SMITHAY_INTEROP_AUDIT.md). It identifies wgpu-hal's native single-plane EGL DMA-BUF import helper and the required exact BO metadata/lifetime/synchronization contract. A compile-time bridge in `spikes/openusd-rust/tests/wgpu_dmabuf_api.rs` now verifies that a native GLES `wgpu::Device` can expose its HAL device, import a DMA-BUF through `texture_from_dmabuf_fd`, and wrap the imported HAL texture through `create_texture_from_hal`. It deliberately does not fabricate an FD or claim driver import success.

An exploratory attempt to wrap Smithay's externally-current EGL context through `Adapter::new_external` was removed: the high-level `Instance::create_adapter_from_hal` safety contract requires an adapter created from that instance's internal handle, and the standalone external adapter does not establish that precondition. This prevents us from blessing an unsupported unsafe bridge. The preferred prototype remains wgpu-owned EGL plus import of an actual GBM allocation, gated on proving that wgpu's EGL display targets ORRERY's selected DRM device.

Rust OpenUSD CI [47853281937](https://github.com/zharia/orrery-window-manager/actions/runs/47853281937) **passed** formatting, Clippy, wgpu GLES shader/readback and the DMA-BUF API compile check. Core CI [47853282044](https://github.com/zharia/orrery-window-manager/actions/runs/47853282044) **passed** TypeScript and compositor Rust. No real GBM allocation, DMA-BUF import, device identity, explicit synchronization, or KMS presentation has yet been tested.


The candidate wgpu HAL-to-high-level bridge is now compile-checked in `spikes/openusd-rust/tests/wgpu_dmabuf_api.rs`: it uses `Device::as_hal::<Gles>()`, the HAL DMA-BUF import function and `Device::create_texture_from_hal::<Gles>()`. OpenUSD CI [47853281937](https://github.com/zharia/orrery-window-manager/actions/runs/47853281937) passed fmt, Clippy, bridge compilation, the llvmpipe WGSL draw/readback test and all Rust tests. Core CI [47853282044](https://github.com/zharia/orrery-window-manager/actions/runs/47853282044) passed Rust and TypeScript. The bridge remains unexecuted against a real GBM allocation; this does not close the hardware interop gate.


### wgpu-owned EGL display availability verified

The wgpu GLES offscreen probe now inspects its HAL adapter through `Adapter::as_hal::<Gles>()` and asserts that the normal wgpu-owned EGL adapter exposes both a raw EGLDisplay and EGL version via `adapter_context()`. This is the prerequisite needed by wgpu-hal's stock DMA-BUF import helper; it does not establish that the EGL display maps to ORRERY's selected DRM/GBM device. Rust OpenUSD CI [47854167259](https://github.com/zharia/orrery-window-manager/actions/runs/47854167259) passed fmt, Clippy, EGL-display assertions, shader draw/readback, DMA-BUF API compile coverage and all Rust tests. Core CI [47854167137](https://github.com/zharia/orrery-window-manager/actions/runs/47854167137) passed TypeScript and compositor Rust. Device identity and real BO import remain outstanding.


## 2026-12-08 — Volumetric asset contract refinement

- Tightened the versioned volume descriptor's resolver-relative URI validation against absolute paths, URL schemes, query/fragment syntax, backslashes, empty segments, control characters, malformed percent escapes and percent-encoded traversal/separators.
- Enforced the descriptor's stated isotropic voxel-size invariant against the affine grid-to-world basis; rotation and translation remain permitted, while shear and anisotropic scale are rejected.
- Expanded contract tests for URI/path attacks and transform invariants. Updated the spatial/volumetric architecture record.
- Implementation commits on development: `3156bdc` (initial validator hardening), `4e30110` (URI and transform guard correction), `a020163` (test coverage), `d0dcf22` (architecture documentation).
- CI has not yet been observed for this increment. Do not mark it verified until the TypeScript workspace checks pass. Resolver root enforcement, resource ceilings and actual VDB loading remain service responsibilities.


## 2026-12-08 — Persistence direction and SQLite CI

- Corrected ADR-0002 and README: SQLite via `better-sqlite3` is the preferred persistence core; its established WAL/transaction implementation is used rather than reimplementing one. SurrealKV remains an isolated comparison spike, not the runtime default.
- Added a dedicated SQLite persistence evaluation job to CI. It builds the shared repository contract, installs the pinned binding, and runs independent-connection conformance, backup and SIGKILL recovery tests.
- Updated the SQLite spike record to distinguish completed prototype gates from production integration requirements. Nix packaging, representative workload comparison, backup/migration policy and target-filesystem validation remain open.
- CI workflow now includes `development` in its push branch filter. The new job and volumetric contract tests require a green run before this increment is considered verified.


## CI verification — 2026-12-08

- Full CI run [48036154985](https://github.com/zharia/orrery-window-manager/actions/runs/48036154985) passed on code commit `a71d553aad6a8a258a2214ad7e3e91d1eeaa2d15`.
- Green jobs: TypeScript workspace (build, typecheck and tests), Rust compositor (format, Clippy, workspace tests, spatial diagnostic and live Wayland smoke), Lapin compatibility, SQLite persistence/recovery, SurrealKV standalone comparison and both x86_64/aarch64 Nix comparison jobs.
- SQLite's four repository tests passed, including independent-connection conformance, close/reopen, cold backup and SIGKILL recovery. The benchmark ran successfully after adding the missing package script.
- OpenVDB volume-contract validation is now TypeScript-tested; production VDB loading and wgpu volume rendering remain future integration work.


## Volume asset admission — 2026-12-08

- Added a two-stage TypeScript admission gate for the OpenVDB asset boundary: verified byte stream before native decode, then grid metadata before publication.
- Checks digest, asset byte limit, scene revision freshness, grid count/name/type/semantic/class, active-voxel ceiling, voxel size, grid-to-world transform and world bounds.
- Default limits: 512 MiB per file, 128 grids per file, 100 million active voxels in the selected grid. These are configurable safety defaults, not production performance limits.
- The gate performs no file I/O and owns no native grid. OpenVDB decoding, cancellation, immutable snapshot publication and wgpu integration remain future service/rendering work.


## 2026-12-08 — OpenVDB resolver staging

- Added @orrery/volume-resolver, a Node service package that resolves descriptor-relative asset URIs beneath an asset root, performs canonical path confinement checks and rejects non-regular/final-symlink files.
- The resolver streams into a private staging directory, hashes the exact staged bytes, enforces a configurable byte ceiling during streaming, checks the declared SHA-256 and supports AbortSignal cancellation.
- Returns a verified staging artifact with explicit dispose() ownership. Native decode must not begin before return and must dispose the artifact in a finally path.
- Added tests for normal staging/cleanup, encoded traversal, absolute paths, symlink escape, byte ceiling, digest mismatch and cancellation.
- The resolver package has been added to the pnpm workspace and lockfile. Native OpenVDB decoding, scene-revision scheduling, grid metadata extraction and immutable snapshot publication remain the next integration gates.


## 2026-12-08 — Revision-safe volume load orchestration

- Added `@orrery/volume-service` to compose staged asset resolution with byte/grid admission.
- Enforces scene-revision freshness before decode and after native decode; stale work cannot be returned as a snapshot.
- Adds an injected decoder contract, immutable descriptor/metadata snapshot, explicit idempotent native-resource disposal, cancellation checks and staging cleanup.
- Tests cover successful ownership transfer, stale-before-decode, revision change during decode and metadata rejection cleanup.
- Native OpenVDB decoding and GPU rendering remain unimplemented; this package establishes the lifecycle boundary without faking either.


## 2026-12-08 — Native OpenVDB metadata extraction

- Extended the OpenVDB round-trip evaluation to inspect metadata from grids reopened from disk, not merely the in-memory authoring grids.
- Extracts grid name, native value type, active voxel count and active index-space bounding box for cloud, smoke, fog and level-set FloatGrids.
- Rejects empty grids and non-finite sample values. This validates native metadata extraction against actual serialized assets.
- This is still an isolated C++ evaluation executable; no stable C ABI, Node/Rust binding, descriptor-to-grid semantic mapping or production resolver integration is claimed.


## 2026-12-08 — Normalized OpenVDB metadata extraction

- Extended the native round-trip probe to emit schema-versioned machine-readable JSON metadata for each reopened grid.
- Derives the ORRERY row-vector index-to-world matrix from OpenVDB transform basis samples; emits active index bounds and computes conservative world-space AABBs from all eight voxel-cell corners (active bounds expanded by half a voxel).
- Extracts native grid class, scalar field type, semantic mapping, grid count, active voxel count and isotropic voxel size; rejects empty grids, non-finite samples and transforms incompatible with the current isotropic affine descriptor.
- Asset bytes and SHA-256 remain resolver-owned; native metadata does not duplicate or override the verified staged-file identity.
- Added a Python standard-library CI verifier for the emitted records, including independent recomputation of world bounds from the matrix and index bounds. This remains an evaluation boundary, not a production C ABI, Node/Rust adapter or live volume-service decoder.


## OpenVDB metadata integration progress

- Added `adaptOpenVdbMetadata(stdout, verifiedAsset)` to `@orrery/volume-service`, mapping the evaluation probe's four supported grids into the existing `VolumeGridMetadata` admission contract.
- The adapter validates schema version, grid identity/completeness, semantic/class pairing, counts, finite affine row-vector transforms, isotropic orthogonal voxel basis, and independently recomputed world-space voxel-cell bounds.
- Resolver-verified byte count and SHA-256 are injected into adapted metadata; native stdout cannot supply or override content identity. Existing volume admission still compares the result with the scene descriptor.
- Tests cover successful density/level-set mapping, resolver identity ownership, malformed JSON, unknown schema, duplicate/incomplete grids, tampered bounds, non-finite, anisotropic and sheared transforms, and invalid resolver identity.
- The adapter does not decode voxel data, spawn the probe or own native handles. A production native binding/process protocol and actual decoder remain outstanding. GitHub Actions CI run [48046909685](https://github.com/zharia/orrery-window-manager/actions/runs/48046909685) passed the TypeScript workspace build, type-check and full test suite on commit `2e10543d2cbabe7d554c472832aa924fb8e7e9a6`. OpenVDB evaluation run [48046344456](https://github.com/zharia/orrery-window-manager/actions/runs/48046344456) passed the native build, 10k/100k point-index checks, sparse-volume round-trip and normalized metadata verifier. The complete CI workflow subsequently completed successfully: all seven jobs passed, including Rust formatting/Clippy/tests, compositor build and live Wayland client smoke, TypeScript build/type-check/tests, persistence evaluations and Lapin runtime compatibility.


## Hyrx stack and payload transport clarification — 2026-12-08

- ORRERY uses **HyrxCore/HyrxMQ only**. Hyrx++ is not part of this project and must not appear as a dependency or design assumption.
- HyrxCore is the core messaging foundation; HyrxMQ supplies the AMQP 0-9-1 broker interoperability path. Existing Node/amqplib and Rust/Lapin broker-level interop remains the foundation for the pending ORRERY-specific application contract.
- Hyrx MAY transport application payload data, including suitable bulk/asset payloads. There is no blanket out-of-band-only requirement and no references-only rule. Select HyrxMQ versus direct local file/shared-memory paths per workload, using measured throughput, latency, message/frame limits, backpressure, memory use, integrity, authorization and recovery semantics.
- OpenVDB's current resolver/staging pipeline remains a valid local-file implementation, not a restriction on future HyrxMQ asset delivery. If assets are transported over Hyrx, verify complete payload integrity before native decoding and keep decode work outside compositor frame/input paths.
- Updated the architecture, messaging architecture, ADR-0014 and spatial/volumetric architecture to make this distinction explicit. This is a correction to the project's architecture record; it does not add Hyrx++ or change the current implementation's transport.


## OpenVDB native ABI progress

- Added a versioned C ABI shared library to the isolated OpenVDB evaluation build. ABI v1 exposes caller-buffer-based metadata inspection for supported ORRERY FloatGrid profiles; no C++/OpenVDB object or allocation crosses the ABI.
- Added a native C ABI smoke test covering version, size query, metadata JSON, insufficient-buffer non-mutation, missing grid and invalid arguments. CI now runs this via CTest before the existing benchmark and metadata verifier.
- This is a metadata-only native ABI. Rust ownership wrapper, Node/Rust bridge, native decoded-grid handle lifecycle and actual sampling/renderer integration remain future gates. Resolver remains responsible for secure staging and digest verification.


## OpenVDB Rust bridge progress

- Added workspace crate `orrery-openvdb-bridge`, which dynamically loads the versioned C ABI using `libloading`; OpenVDB remains absent from the Rust compositor's link-time dependency graph.
- The wrapper checks ABI major version 1, retains the library for function-pointer lifetime, serializes native calls, bounds metadata output to 64 KiB, and validates buffer sizing, NUL termination and UTF-8.
- The wrapper accepts only trusted deployment-controlled library paths and resolver-staged file paths. Resolver digest identity and TypeScript scene admission remain authoritative; no OpenVDB pointer or decoded grid handle crosses the Rust interface.
- Rust unit tests cover ABI major handling, status-code distinction and output bounds. The OpenVDB C ABI smoke test and full CI evidence are tracked by the native evaluation workflow.
- OpenVDB evaluation workflow [48053441496](https://github.com/zharia/orrery-window-manager/actions/runs/48053441496) passed: native shared-library build, C ABI smoke test, Rust 1.89 dynamic-loader integration against the generated VDB fixture, 10k/100k point-query checks, sparse-volume round-trip and metadata verifier. Full repository CI [48053441377](https://github.com/zharia/orrery-window-manager/actions/runs/48053441377) also passed all seven jobs, including Rust format/Clippy/tests, compositor build and live Wayland smoke. A production-safe library deployment/loading policy remains outstanding; actual decoded-grid handles and sampling remain outside this metadata-only ABI.


## OpenVDB native grid sampling increment

- Extended ABI v1 with opaque grid loading, metadata retrieval from a live handle, world-space scalar sampling and deterministic release.
- The C++ library owns every OpenVDB grid pointer behind a registry of opaque handles. Registry lookup rejects stale/foreign handles; a registry mutex serializes sample/metadata/release operations.
- Rust `OpenVdbGrid` borrows `OpenVdbLibrary`, preventing the shared library from unloading while a handle exists. `Drop` releases the native handle. No C++ object or OpenVDB pointer crosses into Rust.
- Sampling accepts world metres, returns a box-filtered scalar sample and reports whether the nearest voxel is active. The current API is a CPU reference sampling path; GPU upload, renderer integration and time-varying volume playback remain outstanding.
- C ABI and Rust integration tests cover handle creation, metadata, active density sampling, background sampling, stale-handle rejection and RAII release. CI evidence will be recorded after the next run.


## OpenVDB native batch sampling — 2026-12-08

- Advanced the OpenVDB C ABI minor version to 1 (`0x00010001`) with a bounded batch world-space sampling symbol. Existing scalar sampling remains available.
- Added a single-lock native batch path that constructs one OpenVDB box sampler per batch, validates input coordinates before processing, and writes caller-owned value/active arrays. Batch size is bounded to 1–65,536 samples.
- Added Rust `OpenVdbGrid::sample_world_batch`, retaining the library/handle lifetime model and validating coordinate finiteness, batch size, native status and output values.
- Extended native C API and Rust integration fixtures to check active density, background and interpolated samples, plus invalid batch arguments.
- This reduces FFI crossings and sampler construction overhead; it does not yet establish throughput gains. GPU upload, renderer integration, async scheduling and representative CPU/GPU benchmarks remain open.
- OpenVDB evaluation run [48066134315](https://github.com/zharia/orrery-window-manager/actions/runs/48066134315) passed all steps: native C++ build, C ABI smoke, Rust dynamic-loader integration and batch sampling against a real VDB fixture, 10k/100k point-index checks, sparse-volume round-trip and normalized metadata verification.


## OpenVDB batch sampling verification — 2026-12-08

- Follow-up compatibility refinement makes the ABI 1.1 batch-sampling symbol optional at load time. The Rust bridge remains able to load ABI 1.0 libraries for scalar inspection/sampling; a batch request against such a library returns `BatchSamplingUnavailable`.
- OpenVDB evaluation [48067234532](https://github.com/zharia/orrery-window-manager/actions/runs/48067234532) passed on `c6b5f1b`, including native C++ build, C ABI smoke tests, Rust dynamic loading and batch sampling against the generated VDB fixture, point-query checks, sparse-volume round-trip and metadata verification.
- Full CI [48067234701](https://github.com/zharia/orrery-window-manager/actions/runs/48067234701) passed on `c6b5f1b`: TypeScript workspace, Rust formatting, Clippy, all Rust workspace tests, compositor build and live Wayland client smoke, Lapin compatibility and both persistence platform evaluations.
- Batch sampling is now integration-tested, but its throughput advantage has not yet been quantified. The next useful measurement is a controlled scalar-versus-batch benchmark across several batch sizes, separating FFI overhead from sampler/query cost.


## OpenVDB scalar/batch sampling benchmark

- Added a dedicated C ABI benchmark using a deterministic 65,536-position workload over active and background regions of a synthetic sparse density grid.
- Compares scalar sampling with bounded batch sizes 1, 16, 64, 256, 1,024, 4,096, 16,384 and 65,536. Each path receives two warm-up passes and seven measured passes; median nanoseconds/sample are reported.
- The benchmark verifies every sampled value and active flag against the scalar reference. Timing is diagnostic only; CI does not assert a speedup.
- GitHub Actions publishes the CSV in the job log and retains it in the workspace for the duration of the run. No benchmark artifact upload is configured yet.


## OpenVDB scalar/batch sampling benchmark results — 2026-12-08

- Benchmark commit: `9166c542a047ec9405ec15a1e70d3f65b1429bd6`.
- OpenVDB evaluation [48068648056](https://github.com/zharia/orrery-window-manager/actions/runs/48068648056) passed all steps: native build, C ABI smoke, Rust live-grid integration, point-index checks, normalized metadata verification and scalar/batch benchmark.
- Full repository CI [48068648160](https://github.com/zharia/orrery-window-manager/actions/runs/48068648160) passed all seven jobs: Rust compositor, TypeScript workspace, Lapin compatibility, SQLite persistence, SurrealKV comparison, x86_64/aarch64 Nix persistence evaluations.
- On the CI runner, scalar sampling measured 167.433 ns/sample. Batch sizes 16, 64, 256, 1,024, 4,096, 16,384 and 65,536 measured 91.005, 85.141, 83.355, 82.890, 82.827, 82.733 and 82.582 ns/sample respectively (1.84×–2.03× speedup). Batch size 1 was marginally slower than scalar (169.585 ns/sample).
- The curve flattens substantially by batch size 256. This is evidence for bounded batches, not a production tuning decision. The synthetic workload and shared runner do not represent target hardware or real scene distributions.
- Next gate: measure representative volume workloads on target hardware and assess lock contention/concurrent readers before introducing a persistent worker or asynchronous scheduling. No PR opened; this is an incremental development update.

## OpenVDB concurrent-reader diagnostic — 2026-12-08

- Added a C ABI concurrency benchmark for 1/2/4/8 readers sharing one immutable grid, with private output buffers, five trials per worker count, median end-to-end timing and per-worker scalar-reference checksum verification.
- OpenVDB evaluation [48070329415](https://github.com/zharia/orrery-window-manager/actions/runs/48070329415) passed. Throughput measured 17.24 M, 18.11 M, 18.74 M and 18.63 M samples/s at 1, 2, 4 and 8 workers respectively (1.00×, 1.05×, 1.09× and 1.08× scaling).
- The benchmark calls the C ABI directly; it does not include the Rust bridge's separate global call mutex. The native registry mutex currently spans sampling, so the observed weak scaling is consistent with native serialisation. Thread creation is excluded (the timer starts after workers are constructed); barrier release, worker execution and joins are included. CI hardware is shared; no production performance conclusion is drawn.
- Before narrowing the native lock, specify and test safe concurrent reads, grid lifetime during in-flight sampling/release, stale-handle rejection and non-reuse/ABA prevention. Do not simply remove the mutex: the registry currently also protects object lifetime.
- Full CI [48070329418](https://github.com/zharia/orrery-window-manager/actions/runs/48070329418) passed all seven jobs, including Rust formatting/Clippy/tests and compositor smoke, TypeScript, Lapin and persistence evaluations.
- Current development head at verification: 7ba3dccefb57a1a541ad731ed23f405ee79201de. No PR opened; no milestone boundary reached.

## OpenVDB concurrent handle lifetime and bridge readers — 2026-12-08

- Native C ABI handles now use monotonically allocated opaque IDs and a registry of shared grid ownership. The registry mutex is held only for lookup/reference acquisition; metadata extraction and sampling execute after releasing it.
- Release removes the token from the registry. Calls that already acquired a shared reference may finish; subsequent calls using that token receive stale-handle status. Tokens are not reused, preventing allocator-address ABA.
- Native C ABI smoke coverage includes eight concurrent readers, release racing with reader loops, stale-token rejection and token non-reuse after a subsequent load.
- Rust bridge-wide call serialization has been removed. `OpenVdbLibrary` and `OpenVdbGrid` are `Send + Sync` under the immutable-grid/native shared-ownership contract. The live native integration test exercises eight concurrent Rust batch readers.
- OpenVDB evaluation [48073216944](https://github.com/zharia/orrery-window-manager/actions/runs/48073216944) passed, including native build, concurrent C ABI smoke test, Rust live-library integration, concurrent Rust sampling, point-index tests, volume round-trip, metadata verification and scalar/batch/concurrent benchmark.
- Full CI [48073216887](https://github.com/zharia/orrery-window-manager/actions/runs/48073216887) passed all seven jobs, including Rust formatting, Clippy and workspace tests.
- Concurrent C ABI throughput on the shared Ubuntu 24.04 runner: 1 reader 11.79 M samples/s; 2 readers 23.65 M (2.01×); 4 readers 27.49 M (2.33×); 8 readers 23.30 M (1.98×). Thread creation excluded; barrier release, work and joins included. Diagnostic only, not production tuning evidence.
- Next gate: run the same workload on target hardware and with representative scene distributions; profile the eight-reader regression before selecting any scheduler/worker policy. No PR opened; this remains an incremental integration capability.

## S007-05 — Per-pixel depth-aware volume compositing reference — 2026-12-08

- Extended the OpenVDB CPU raymarch prototype to consume a bounded 96×96 per-pixel opaque-depth buffer. Every ray integrates front-to-back from camera Z=12 m and stops at its pixel's opaque depth; invalid/non-finite/out-of-range depth inputs reject.
- Added invariants for fully occluded volume (zero accumulated volume alpha), partial-depth integration, full-volume integration and horizontally varying opaque depth.
- OpenVDB evaluation [48074234239](https://github.com/zharia/orrery-window-manager/actions/runs/48074234239) passed. Accumulated alpha: fully occluded 0; front-half 3,403.10; full volume 4,036.66; varying-depth 2,868.89. The varying-depth workload integrated 443,182 samples.
- CPU diagnostic for a 96×96 image: cloud 14.68 ms, smoke 15.37 ms, fog 16.25 ms on the shared CI runner. This is an algorithmic reference only; no image is presented and no wgpu/Smithay renderer integration is claimed.
- OpenVDB evaluation [48074234239](https://github.com/zharia/orrery-window-manager/actions/runs/48074234239) and full CI [48074234257](https://github.com/zharia/orrery-window-manager/actions/runs/48074234257) passed on `56fb51bae73890b05c035aaa7d01cf3813b59081`.
- Remaining S007-05 gates: OpenUSD volume schema/plugin interoperability with real VDB asset references; NanoVDB/GPU texture-brick comparison; wgpu volume shader and compositing; actual depth-buffer hand-off during camera movement; bounded upload/streaming/eviction and target-GPU measurements.

## NanoVDB conversion and host sampling evaluation — 2026-12-08

- Added an isolated NanoVDB 10.0.1 evaluation using the distro `libnanovdb-dev` package and OpenVDB 10.0.1 `openToNanoVDB` converter. It compares a single sparse FloatGrid in OpenVDB and NanoVDB forms.
- The benchmark validates all 65,536 deterministic world-space interpolated values and nearest-voxel active flags before timing. Two warm-up and seven measured passes; median ns/sample; no timing threshold.
- OpenVDB evaluation [48075986502](https://github.com/zharia/orrery-window-manager/actions/runs/48075986502) passed. OpenVDB tree memory 2,829,016 bytes; NanoVDB buffer 2,829,600 bytes; conversion 2.775 ms. Sampling: OpenVDB 76.924 ns/sample (13.00 M/s), NanoVDB 61.377 ns/sample (16.29 M/s), 1.253× host-sampling speedup. Both report 16,258 active samples and identical checksum.
- For this 65,536-sample workload, the sampling delta is about 1.02 ms/pass; conversion cost is amortised after approximately three such passes. Synthetic CPU-only result; no GPU upload, WGSL traversal, renderer or target hardware claim.
- NanoVDB 10.0.1 is treated as a read-mostly/static-topology derived representation. It may be cached per source asset revision; topology changes require rebuilding/reconversion. The pointerless PNanoVDB surface is C99/GLSL/HLSL-oriented; a WGSL traversal implementation remains unbuilt.
- Full CI [48075986516](https://github.com/zharia/orrery-window-manager/actions/runs/48075986516) passed all seven jobs. OpenVDB workflow retains evaluation logs and CSVs as a 14-day artifact.
- Next gate: prototype a WGSL-compatible NanoVDB traversal from the 10.0.1 pointerless format, then compare GPU buffer size/upload and raymarch results against the CPU reference. Do not promote NanoVDB into production dependencies until shader parity, license and hardware gates are satisfied.

## PNanoVDB pointerless traversal parity — 2026-12-08

- Extended the NanoVDB evaluation to exercise the OpenVDB 10.0.1 `PNanoVDB.h` pointerless C API with 32-bit offsets and bounds checking. The test uses the contiguous NanoVDB buffer, its embedded inverse map, the pointerless read accessor and explicit eight-corner trilinear interpolation.
- All 65,536 deterministic world-space samples were checked against OpenVDB and the NanoVDB C++ sampler (1e-4 value tolerance; exact nearest-voxel active-flag parity). OpenVDB evaluation [48076840784](https://github.com/zharia/orrery-window-manager/actions/runs/48076840784) passed.
- Median host sampling: OpenVDB 48.117 ns/sample (20.78 M/s); NanoVDB C++ 41.131 ns/sample (24.31 M/s); PNanoVDB pointerless C 43.175 ns/sample (23.16 M/s). All report 16,258 active samples. Pointerless checksum differs by 0.0002 aggregate and remains within per-sample tolerance.
- This is a CPU C reference for a future WGSL port, not GPU validation. NanoVDB 10.0.1 headers used by the evaluation declare MPL-2.0; licensing review is a production gate. Official documented graphics languages include C99/GLSL/HLSL; WGSL traversal must be implemented and tested separately.
- Full CI [48076840693](https://github.com/zharia/orrery-window-manager/actions/runs/48076840693) passed all seven jobs. OpenVDB evaluation artifacts are retained for 14 days.
- Next: port the smallest required PNanoVDB read-only subset to WGSL (grid header, map inverse, root/upper/lower/leaf lookup, active mask, float read and trilinear sampling), then validate GPU compute output against the CPU C++/C references. Keep upload lifetime and device-memory budgeting separate from the CPU evaluation.

## Density brick-atlas representation evaluation — 2026-12-08

- Added a density-only linear brick atlas with a dense `u32` brick-index map and contiguous `f32` voxel values. It allocates only bricks containing active density voxels and compares 4³, 8³ and 16³ edge lengths.
- Every one of 65,536 deterministic world-space samples is checked against OpenVDB trilinear sampling to 1e-5 before measurement. OpenVDB evaluation [48077607396](https://github.com/zharia/orrery-window-manager/actions/runs/48077607396) passed.
- Results: 4³ = 1,166 bricks, 307,284 bytes, 2.224 ms build, 40.385 ns/sample (24.76 M/s); 8³ = 184 bricks, 378,204 bytes, 2.342 ms, 40.577 ns/sample; 16³ = 30 bricks, 491,776 bytes, 2.565 ms, 41.111 ns/sample.
- For this synthetic compact density field, 4³ bricks are about 9.2× smaller than NanoVDB and about 1.54× faster to sample. This is CPU-only and runner-specific.
- Limitations: dense brick map spans the active bounding box; widely separated sparse clusters may waste map memory. Prototype covers zero-background density voxels, not inactive non-zero tiles or generic OpenVDB semantics. It is not a GPU texture or WGSL renderer.
- Full CI [48077607622](https://github.com/zharia/orrery-window-manager/actions/runs/48077607622) passed all seven jobs. The 14-day workflow artifact includes `brick-atlas-benchmark.csv`.
- Next: use the same map/value arrays as wgpu storage buffers, implement WGSL world-to-index and trilinear sampling, and compare GPU output against the CPU reference. Add tests for far-separated sparse regions before considering a production brick-map layout.

## WGSL brick-atlas kernel validation — 2026-12-08

- Added a WGSL compute kernel for the linear density-brick layout: storage-buffer brick map and values, world-space sample input, output buffer, uniform index transform/bounds, bounds-checked brick fetch and eight-corner trilinear interpolation.
- OpenVDB evaluation [48078326044](https://github.com/zharia/orrery-window-manager/actions/runs/48078326044) passed Naga CLI 27.0.0 parsing and semantic validation. Full CI [48078326093](https://github.com/zharia/orrery-window-manager/actions/runs/48078326093) passed all seven jobs.
- No GPU execution is claimed. The kernel has not yet been dispatched through wgpu, nor have upload/readback, GPU-vs-CPU parity, device memory or target-hardware timing been measured.
- Next: add an isolated wgpu compute runner to upload the exact CPU brick atlas and sample fixture, dispatch the kernel, read back all results and compare against CPU reference. Then run on software Vulkan in CI if available and provide a hardware-backed local test for the target GPU.

## wgpu GLES density brick-atlas compute parity — 2026-12-08

- Added a standalone wgpu 31 GLES compute harness using the same `brick_atlas.wgsl` shader and the 4³ CPU brick atlas. It uploads the sparse `u32` brick map, contiguous `f32` values, world-space sample positions and matrix parameters; dispatches 65,536 samples; maps results back and compares each value with the CPU reference.
- Rust OpenUSD evaluation [48081599023](https://github.com/zharia/orrery-window-manager/actions/runs/48081599023) passed on Mesa llvmpipe (LLVM 20.1.2, software CPU adapter): 65,536 samples, 1,166 bricks, 8,788-byte map, 298,496-byte value buffer, max and mean absolute error both 0.0, checksum 6146.245449244976.
- Dispatch/readback/synchronization measured 239.193 ms on llvmpipe. This includes software execution and readback and is not a physical-GPU performance result.
- Verified: Naga shader validation, wgpu GLES compute pipeline, storage-buffer bindings, sparse brick lookup, world-to-index transform, trilinear interpolation and exact CPU/GPU parity on software rendering.
- Not verified: physical GPU execution, GPU performance, upload/streaming cost, resource residency, integration with the compositor's output lifecycle, volume raymarching or compositing.
- The standalone wgpu harness now has format, Clippy and execution gates in the Rust OpenUSD workflow. The workflow triggers for changes to `spikes/wgpu-brick-atlas/**` and `spikes/openvdb-cpp/brick_atlas.wgsl` on `development` and `main`.
- Next: add a GPU raymarch/compositing pass over the same density field, with opaque-depth clipping and deterministic image readback; then measure on a physical target GPU before deciding whether the atlas is a production upload format.

## Depth-aware WGSL volume raymarch — 2026-12-08

- Added `raymarch_main` to the shared brick-atlas WGSL module. It integrates density front-to-back with Beer–Lambert transmittance and terminates at per-pixel opaque depth. `counts.z` sets an explicit maximum of 96 steps.
- Four 96×96 orthographic depth scenarios: shallow clipping, mid-volume clipping, full traversal, and a horizontally varying depth surface. The harness compares GPU alpha and sample counts against CPU results and checks aggregate alpha against the OpenVDB C++ reference.
- Rust OpenUSD evaluation [48086087862](https://github.com/zharia/orrery-window-manager/actions/runs/48086087862) passed on Mesa llvmpipe: 36,864 rays; 63 occupied 4³ bricks; max GPU/CPU alpha error 1.4305115e-6; mean error 1.2183510e-7; sample-count delta 0; aggregate GPU alpha sums `[0.0, 3403.0997376441956, 4036.6619198322296, 2868.8842787742615]`.
- CPU aggregate alpha sums were `[0.0, 3403.101293683052, 4036.6632439494133, 2868.8854135870934]`; GPU sums remain within 0.5 of the recorded OpenVDB C++ reference values. Visible pixels per scenario: `[0, 5016, 5104, 4080]`.
- Dispatch/readback/synchronization took 195.136 ms on llvmpipe. This is a software-renderer diagnostic, not a physical GPU benchmark.
- Verified: bounded density raymarch, sparse brick traversal, Beer–Lambert transmittance, four opaque-depth scenarios, CPU parity, and aggregate parity against the OpenVDB C++ fixture.
- Not verified: perspective camera rays, production transfer functions/lighting, real compositor depth texture, scene compositing, temporal accumulation, streaming, compositor integration, or physical GPU performance.
- Full CI [48086087732](https://github.com/zharia/orrery-window-manager/actions/runs/48086087732) passed all seven jobs. Rust OpenUSD evaluation [48086087862](https://github.com/zharia/orrery-window-manager/actions/runs/48086087862) passed formatting, Clippy, GLES adapter, compute parity and Cargo tests.
- Next: convert this alpha/transmittance diagnostic into a deterministic RGBA volume render target and test opaque scene-depth composition. Then measure on physical GPU hardware before compositor integration.


## wgpu depth-aware density raymarch — 2026-12-08

- Extended the standalone wgpu 31 GLES harness to execute the raymarch entry point in `brick_atlas.wgsl`, in addition to the existing point-sampling kernel. It traverses the 4³ sparse atlas, applies Beer–Lambert transmittance accumulation and clips against supplied opaque depths.
- Rust OpenUSD evaluation [48086087862](https://github.com/zharia/orrery-window-manager/actions/runs/48086087862) passed on Mesa llvmpipe (LLVM 20.1.2, software CPU adapter); full CI [48086087732](https://github.com/zharia/orrery-window-manager/actions/runs/48086087732) passed.
- 36,864 rays (96×96 × four scenarios), 63 occupied bricks; maximum absolute alpha error 1.4305e-6, mean error 1.2184e-7, sample-count delta 0. GPU and CPU aggregate alpha values agree within 0.002.
- Dispatch/readback/synchronization took 195.136 ms on llvmpipe. Software-only diagnostic, not a physical GPU performance estimate.
- Verified: actual wgpu GLES compute execution, sparse brick lookup, trilinear density sampling, Beer–Lambert transmittance, supplied opaque-depth clipping, CPU/GPU alpha parity and integrated sample-count parity.
- Not yet implemented: premultiplied color/light accumulation, displayable image output, live compositor depth input, frame lifecycle integration, volume streaming/residency or physical GPU measurements.
- Next: turn the per-ray transmittance result into a deterministic premultiplied RGBA image, then connect the raymarch pass to compositor depth and frame scheduling. Keep this isolated until it produces a correct image and survives a physical-GPU evaluation.
