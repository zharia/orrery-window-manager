# Sprint Status

- Execution policy (2026-12-08): **Working Core MVP first. M001 is the only active milestone.**
- Do not advance M002–M012 until S001-05 has passed on target hardware.
- Sprint completion requires working behaviour and its acceptance evidence; tests and documentation alone are insufficient.

The execution directive below supersedes historical status notes later in this file that describe parallel feature work as active. Historical implementation evidence is retained for traceability, not as a mandate to continue that work.

| Milestone | Sprint count | Status |
|---|---:|---|
| M001 | 5 | **Only active** — S001-01/02 in progress; S001-03/04/05 gated sequentially |
| M002 | 4 | Parked until M001 Core MVP acceptance |
| M003 | 3 | Existing S003-01/02 groundwork retained; further work parked |
| M004 | 3 | Parked |
| M005 | 3 | Parked |
| M006 | 5 | Parked |
| M007 | 5 | Parked |
| M008 | 6 | Parked |
| M009 | 2 | Parked |
| M010 | 3 | Parked |
| M011 | 4 | Parked |
| M012 | 4 | Parked |

## Current acceptance gates

1. **S001-01 — Build and VT/DRM lifecycle:** repeatable target-machine launch and clean release.
2. **S001-02 — Client presentation:** ordinary XDG/SHM client pixels visible on the physical DRM/KMS output.
3. **S001-03 — Seat and input:** keyboard, pointer and focus delivered to clients.
4. **S001-04 — Basic window management:** map/unmap, stacking, focus, move/resize and close for two clients.
5. **S001-05 — Core acceptance:** complete target-hardware session, with limitations recorded.

Current code contains diagnostic DRM/GBM output, Wayland XDG/SHM client presentation, and a newly committed physical input path. The Wayland server now creates keyboard/pointer handles when libinput devices appear, forwards keyboard and pointer events, hit-tests mapped toplevels, and raises/focuses a window on primary-button press. This increment is **not yet verified**: the CI attempts for the new input code were cancelled before the Rust build stage completed, and no target-hardware run has been performed. Move/resize/close policy and end-to-end acceptance remain outstanding. Work only on the next unmet gate; do not add tests-only, documentation-only or feature-expansion sprints.

## Active and completed sprint evidence

### S001-01 — Repository and Toolchain Baseline
- Status: In progress.
- Existing: Rust/TypeScript scaffolding, CI, Nix development shell, Node/Rust version declarations and pnpm/Cargo lockfiles.
- Added: `scripts/check-toolchain.sh` verifies declared Node.js, pnpm and Rust versions plus rustfmt/clippy installation. CI invokes the Node/pnpm and Rust checks in their respective jobs.
- Verified from GitHub: CI run 64 on code commit `7bd29a64` passed both jobs with the new Node/pnpm and Rust toolchain checks, frozen pnpm install, build, typecheck, tests, rustfmt, clippy and cargo tests. CI run 81 also passed after the runtime/protocol changes.
- Lockfile review: pnpm lockfile contains SHA-512 integrity hashes. No committed `flake.lock` exists; the Nixpkgs branch input is not revision-pinned.
- Outstanding: generate and review `flake.lock` on a Nix-capable host; evaluate `nix develop` from a clean checkout; record clean-checkout bootstrap evidence.
- Exit evidence: exact Node/pnpm/Rust checks pass; Nix flake is locked and evaluates; clean checkout bootstrap succeeds; CI passes on the resulting code commit.

#### S001-02 — Current diagnostic-output increment (2026-12-07)

- The persistent `--monitor-drm` path now constructs generation-owned EGL/GLES and GBM buffered output surfaces, queues an initial diagnostic modeset, and continuously submits one successor frame per output only after that output's vblank retires the exact pending frame identifier.
- Pending-frame ownership is explicit. A mismatched completion, unexpected completion, rendering/queue error or three-second monotonic deadline fails the backend closed. The event loop polls at 250 ms so a missing page-flip event cannot block the watchdog indefinitely.
- Session resume rebuilds the DRM/GBM/EGL/output graph and initial diagnostic frame in a fresh generation. Old resources are retired before reacquisition; the replacement is published only after master verification, renderer/output reconstruction and notifier registration.
- Software verification: CI run [47737184899](https://github.com/zharia/orrery-window-manager/actions/runs/47737184899) passed Rust formatting, Clippy with warnings denied, all Rust workspace tests, TypeScript build, typecheck and tests on code commit `b946381f89af4b7b377f8793202d3d45291b6156`.
- Documentation reconciled in commits `f8e7312` (project status), `8585da5` (delivery plan) and `4a1f15f` (Smithay API audit).
- **Not verified:** no physical GPU/driver run has yet confirmed modeset, visible output, sustained page flips, VT pause/resume or failure behaviour. CI is not hardware evidence.
- **Still outstanding:** Wayland `Display`/socket and core globals, XDG Shell lifecycle, libinput dispatch, client-buffer import/presentation, compositor scene/focus/frame scheduling, hotplug re-resolution and hardware validation. S001-02 remains in progress; diagnostic monitor completion does not satisfy its interactive-compositor exit criterion.

#### S001-02a — Visible diagnostic pointer (2026-12-07)

- The persistent DRM monitor now consumes relative and absolute pointer-motion events from the same libseat-managed libinput backend used for VT keyboard shutdown.
- Relative deltas are normalised against the selected output mode; absolute device coordinates are transformed into that output's coordinate space. Cursor state is clamped to the output bounds.
- Every diagnostic GBM frame now includes the ORRERY cursor treatment: a swept arrow silhouette with a porcelain-white face, graphite keyline, offset shadow and restrained cyan inlay. It is scanline-composited after the frame counter and orientation markers, and scales with output resolution. The cursor begins at the output centre.
- Hardware acceptance: run `bash show.sh`, move the physical mouse across the display, and confirm that the arrow follows it without disturbing frame completion. This is a software cursor in the diagnostic monitor, not yet the production Smithay seat pointer path.
- **Not yet verified:** CI for the refined cursor renderer is pending; physical pointer motion and visible cursor tracking on the target machine remain to be confirmed. Pointer buttons, focus, grabs, hit-testing and Wayland client delivery remain out of scope.


### S001-03 — Initial Wayland core server scaffold (2026-12-07)

- Added `rust/compositor/src/wayland_server.rs` using the pinned Smithay 0.4.4 APIs: `Display`, `ListeningSocketSource`, `CompositorState`, `XdgShellState`, `ShmState` and the compositor/XDG/SHM delegates.
- Added a `Generic<Display<_>>` calloop source which dispatches client requests on display-fd readiness and flushes client replies. A separate listening-socket source inserts Wayland clients into the display; this is protocol transport bootstrap, not the ORRERY compositor/runtime IPC channel.
- `--wayland-smoke` now exposes `wl_compositor`, `wl_subcompositor`, `wl_shm` and `xdg_wm_base`. SHM commits pass through Smithay's buffer-attachment handler; XDG toplevels receive initial configure and popups are tracked. A minimal `SeatHandler`/`SeatState` satisfies the Smithay XDG delegate bound, but no `wl_seat` global is advertised. Output globals, scene placement, input, renderer import and client presentation remain absent.
- Initial CI run [47738419306](https://github.com/zharia/orrery-window-manager/actions/runs/47738419306) passed the complete TypeScript job and failed Rust formatting; formatting was corrected in `a5bd7ea`. The next run [47738517567](https://github.com/zharia/orrery-window-manager/actions/runs/47738517567) passed formatting but exposed the calloop `Generic` callback return contract and the `NoIoDrop` safety boundary. The callback now returns explicit `PostAction` values and uses the documented unsafe accessor with a safety argument that the registered display is neither moved nor dropped; this is in `20f3a6a`. CI run [47738611323](https://github.com/zharia/orrery-window-manager/actions/runs/47738611323) then found that `DisplayHandle::insert_client` requires a mutable handle clone; corrected in `46a4111`. CI run [47738848413](https://github.com/zharia/orrery-window-manager/actions/runs/47738848413) on the core-server scaffold passed Rust formatting, Clippy with warnings denied, all Rust workspace tests, TypeScript build, typecheck and tests. The first XDG/SHM attempt failed because Smithay's XDG delegate requires `SeatHandler`; the minimal non-advertised seat state was added in `2c90f74`. CI run [47739669305](https://github.com/zharia/orrery-window-manager/actions/runs/47739669305) passed Rust formatting, Clippy with warnings denied, all Rust workspace tests, TypeScript build, typecheck and tests on code commit `2c90f74`. This verifies the protocol bootstrap compiles and existing tests pass; it is not a live Wayland client/socket integration test. No live client has yet exercised SHM pool creation, XDG configure/ack, buffer attach or disconnect. The subsequent help-text-only change (`b732b59`) had a formatting-only CI failure in run [47739876284](https://github.com/zharia/orrery-window-manager/actions/runs/47739876284); rustfmt was applied in `490faa1`, with verification pending in run [47739982941](https://github.com/zharia/orrery-window-manager/actions/runs/47739982941).
- **Exit remains unmet:** no client surface lifecycle, configure/ack, shell roles, output/seat announcement, input or client presentation. This scaffold does not make S001-03 complete.

## S002-01 — Runtime Shell and Typed Contracts
- Status: In progress.
- Existing: Node start/stop scaffold, workspace, base protocol envelope and ontology-derived types.
- Implemented: ordered service composition/lifecycle coordinator; serialised concurrent start/stop; reverse-order shutdown; rollback after partial startup; retryable cleanup; structured JSON logging and validated log-level configuration; command/query/event/error/snapshot protocol envelope variants with structural validation; runtime and protocol tests.
- Still outstanding: register real services; add health reporting and startup configuration boundaries; define stable command-specific payload schemas and Rust/TypeScript compatibility fixtures; verify no undocumented public `any` across the public contract surface.
- Verification: CI run 81 passed on code commit `3d8f475d`, and CI run 105 passed after logging hardening: TypeScript build/typecheck/tests and Rust toolchain/format/Clippy/tests. The runtime tests cover eight lifecycle/configuration cases; contract tests cover the five envelope variants and malformed inputs. This verifies the current scaffold, not a live compositor/runtime integration.
- Exit evidence: deterministic lifecycle tests and package build/typecheck/test; no undocumented public `any`.

### S002-02 — Compositor/Runtime IPC and Peer Identity
- **Architecture decision (ADR-0001, 2026-12-07):** Hyrx is the sole ORRERY-owned IPC/messaging substrate, including compositor/runtime communication. The previously implemented bespoke UDS framing/client/server primitives are migration material only; do not extend them. Migrate to typed Hyrx contracts, prove equivalent identity, authorization, bounds, backpressure and recovery, then remove the UDS implementation and fixtures. Wayland remains the standard client-facing protocol.
- **Spatial interaction decision:** 3D input semantics are foundational. Device samples are normalized into spatial rays/poses, resolved against shared scene targets, then dispatched as modality-independent semantic actions. 2D Wayland surfaces are textured planes in the same 3D scene as native objects.
- Status: In progress — client and bounded peer-transport primitives implemented; end-to-end endpoint not yet wired.
- TypeScript: bounded 4-byte big-endian frame codec, strict UTF-8/JSON/envelope validation, persistent Unix-socket client, correlated acknowledgements/errors, deadlines, bounded outstanding requests/bytes, stream backpressure and no automatic command replay. Added version-independent hello/welcome validation and highest-common-version negotiation.
- Rust: matching incremental frame codec, 1 MiB frame bound, private socket binder (0700 parent/0600 socket), Linux SO_PEERCRED extraction and exact PID/UID/GID verification against trusted supervisor identity. Added non-blocking per-peer reads/writes with a 256 KiB per-dispatch I/O budget and 4 MiB bounded output queue.
- Tests added: partial/coalesced frames, invalid/oversized frames, negotiation ranges, acknowledgement and remote error correlation, timeout execution ambiguity, bounded request queue, disconnect/no-replay behaviour, non-blocking framed exchange and output queue saturation.
- Architecture: [Compositor/Runtime IPC](../../docs/architecture/COMPOSITOR_RUNTIME_IPC.md).
- Verification: CI run [111](https://github.com/zharia/orrery-window-manager/actions/runs/47714942929) on the pre-formatting transport commit passed TypeScript build/typecheck/tests but failed Rust formatting; Clippy/tests were consequently skipped. Formatting was corrected, and constructor authentication was tightened in commit `b2791019`. CI run [113](https://github.com/zharia/orrery-window-manager/actions/runs/47715207868) passed TypeScript build/typecheck/tests but found one remaining rustfmt-only line-wrap difference; Clippy/tests were skipped. That final formatting correction is in `e8de5ff8`. CI run [114](https://github.com/zharia/orrery-window-manager/actions/runs/47715292792) passed both Rust and TypeScript jobs, including rustfmt, Clippy, Rust tests, build, typecheck and TypeScript tests.
- Added `HandshakeState` in Rust: first-message hello gate, negotiated-version enforcement, duplicate-hello rejection and terminal rejection state, with positive/negative tests. Commit: `55737e2c9c67265601388fdb62c896d59239537e`. CI run [115](https://github.com/zharia/orrery-window-manager/actions/runs/47715641776) exposed rustfmt-only differences; these were corrected in `de445070200fa8171cafa55938a1887048819dcf`. Run [116](https://github.com/zharia/orrery-window-manager/actions/runs/47715955923) was cancelled during toolchain setup after subsequent pushes.
- Implemented the Node client's nonce-bound hello/welcome exchange; queued application messages remain blocked until a matching welcome selects protocol v1. Added a shared handshake JSONL fixture and tests for the wire shape and pre-welcome send gate. CI run [121](https://github.com/zharia/orrery-window-manager/actions/runs/47716114278) on test commit `adb9247e7696f8bde0a45f8081817eceaa16f4d8` passed both Rust and TypeScript jobs: rustfmt, Clippy, Rust tests, TypeScript build, typecheck and tests. This includes the nonce-bound client handshake, pre-welcome send-gate test and shared handshake fixture test.
- Implemented Rust wire-level handshake decoder/session and integrated the gate into `IpcConnection::read_ready`: first-frame hello negotiation, nonce-echoing welcome response, duplicate/extra field rejection, malformed JSON rejection, version gate and shared JSONL fixture tests. The non-blocking transport now returns application payloads only after handshake establishment. Final implementation commit `2177ae582d63077fbb243f6ccdecba5ef741e6a9`. CI run [132](https://github.com/zharia/orrery-window-manager/actions/runs/47718278894) passed both jobs: Rust formatting, Clippy and tests; TypeScript build, typecheck and tests. Earlier run 128 exposed only formatting differences; those were corrected before run 132.
- Outstanding: calloop listener/connection registration once S001-02 creates the actual compositor loop; runtime process supervision and peer identity refresh; snapshot reconciliation and sequence-gap handling; real Rust/Node endpoint integration; command idempotency/deduplication.
- Do not treat S002-02 as complete until real Rust/Node endpoint integration and all exit evidence pass.

### S001-02 — DRM/KMS Backend Bootstrap
- Status: In progress — persistent diagnostic event monitor; compositor backend and session-resume recovery are not implemented.
- Implemented in the preflight: create a calloop event loop; register the libseat notifier, udev monitor and DRM device notifier; dispatch for a bounded 100 ms; release event-loop sources before the libseat session.
- Added callback behaviour: libseat pause events pause the Smithay DRM device; activation events now fail closed and request shutdown; no stale DRM/GBM resource graph is reused after session resume. Udev add/change/remove events are observed, removal of the selected node is detected, and DRM vblank/error notifications are distinguished.
- The probe still does not modeset, submit a page flip, configure a renderer, or demonstrate actual VT switching/device hotplug on hardware. It is not the persistent compositor event loop.
- Initial source-registration code commit: `bb006f98f2ec280d402863581af1b2665b4319e4`; formatting correction: `1f0f75a3e3e2878325a1434dc5e886f4c17ef580`. CI run [135](https://github.com/zharia/orrery-window-manager/actions/runs/47718542275) passed both Rust and TypeScript jobs: Rust format, Clippy and tests; TypeScript build, typecheck and tests.
- Event callback implementation commit: `8aa2698298145ade5eed3a46354e10cad0e64261`. CI run [136](https://github.com/zharia/orrery-window-manager/actions/runs/47719006941) passed TypeScript build/typecheck/tests but failed Rust formatting only; corrected in `e4feee9a47de0dc1a0addb0c99de434f9fe8fda7`. CI run [137](https://github.com/zharia/orrery-window-manager/actions/runs/47719179083) passed TypeScript but Rust Clippy found callback ownership/observation-state errors; Rust tests were skipped. Refactored the probe callbacks to use narrowly scoped shared state and explicit event-loop teardown in `8cedaff1a077ab61993d23335a62dcdabad8a680`, then removed an obsolete mutable binding in `a72e8033379c65d32e49bae919f6cbdb5f315322`. CI run [139](https://github.com/zharia/orrery-window-manager/actions/runs/47719316477) passed both jobs: Rust format, Clippy and tests; TypeScript build, typecheck and tests.
- Added an opt-in persistent DRM event monitor: `--monitor-drm` dispatches calloop without a timeout, handles SIGINT/SIGTERM through calloop's signalfd source, and stops on selected-device removal, DRM notifier failure, or session reactivation pending full resource reacquisition. `--probe-drm` remains the bounded 100 ms smoke. The monitor still does not modeset, configure EGL/GLES, register libinput, create Wayland globals or present frames. Implementation commits: `61a88151b072fcf6b909e93360b39b3d2eb42c62`, `7449820d97a89dd9999495f78be6c8b07781fbfe`, `873c088e381e030eb4b2740aad454541a0cc0044`, `df0e0f59cb54873907e2969c4870e9313c312c89`, `380157bb437a7a0fb64c62c422532d5660df63a4`. CI run [143](https://github.com/zharia/orrery-window-manager/actions/runs/47719703418) failed at Rust formatting; run [144](https://github.com/zharia/orrery-window-manager/actions/runs/47719785106) passed formatting but exposed the private calloop module import; the import was corrected to the public `calloop::signals` API. CI run [145](https://github.com/zharia/orrery-window-manager/actions/runs/47719908272) passed Rust formatting, Clippy and tests plus all TypeScript checks. A final teardown-hardening change ensures calloop dispatch errors are captured and resources are explicitly released in dependency order; commits `388f0418d225f0b98275d53a5861c858ab8154f2` and `170a578cd8fa771a01040fe058719f434460b79f`. CI run [147](https://github.com/zharia/orrery-window-manager/actions/runs/47720113208) passed both Rust and TypeScript jobs. Added an explicit backend lifecycle state machine (`Acquiring`, `Active`, `Paused`, `Stopping`, `Failed`) with terminal failure semantics and transition tests in commits `580ec97b29bfe04568dd99a76fc95ec808baa47c` and `1b7ae4df14c02b7658af5c23c4905b6b8a59cfd4`; CI run [150](https://github.com/zharia/orrery-window-manager/actions/runs/47720514091) exposed a formatting-only failure before Clippy/tests; corrected in commit `40bfc297961bcf9f69ff2025b7d15c6d31139405`. The corrected head's CI run [152](https://github.com/zharia/orrery-window-manager/actions/runs/47721072091) passed. Follow-up review found that the probe reported session activity but did not enforce it before opening the DRM node; it now fails closed when libseat grants an inactive session, and the lifecycle model no longer permits an activation event to bypass device acquisition. Added a regression test for that invalid transition in `acfa6f2a33dd23349c890aff128d170f8bda4e25`; CI run [153](https://github.com/zharia/orrery-window-manager/actions/runs/47721449680) passed. A further source audit of Smithay 0.4.4 showed that DRM notifier read errors are delivered as `DrmEvent::Error` while the event source itself continues; the monitor now treats this as fatal, captures the error, and requests orderly shutdown rather than repeatedly dispatching against a broken event stream. Implementation commit `3023b352924da246b7a8a476be9cd2cc1f523e8b`; CI run [154](https://github.com/zharia/orrery-window-manager/actions/runs/47721725085) passed Rust formatting, Clippy and tests plus TypeScript build, typecheck and tests.
- Smithay 0.4.4 source audit found that `DrmDevice::activate(false)` suppresses DRM-master reacquisition errors and can still return `Ok()`; `DrmDeviceFd`'s privilege classification is private. ORRERY therefore fails closed on session resume. A resumed libseat session is not proof that the old DRM FD/GBM state is ready. See `docs/architecture/SMITHAY_0_4_API_FEATURE_AUDIT.md` §4.2. This correction is covered by CI run [155](https://github.com/zharia/orrery-window-manager/actions/runs/47722207120), which passed.
- **Resource-owner increment:** introduced `rust/compositor/src/drm_resources.rs` with `DrmResourceOwner`, which owns the libseat session handle, DRM device, GBM device and selected-device identity as one resource generation. Field order releases GBM before DRM; the libseat session implementation remains alive through the registered `LibSeatSessionNotifier`. The selected identity keeps the configured selector path, resolved node path and transient udev `dev_t` separate. The monitor now routes pause handling through this owner and reports both configured and resolved paths. The libseat callback captures only a weak reference to the owner. Teardown releases the owner before dropping calloop notifier sources, retaining the strong libseat implementation through device teardown. **Generation fencing:** session, udev and DRM callbacks capture the generation they belong to and reject stale-generation events before mutating monitor state. A regression test verifies the fence. Implementation commits: `35444799c4302ea3eecc4e43780b6261e848d207`, `1e7bdc58a2879d0f03887939da8de9528c5aace9`, `73353f5984747ebb5ec54e73f0301192f0db0d89`, `ca410ee07637aabd41d217c03609c3194f177faf`, `f033f1cf91cc1c2afa2a776586b07102122cf3dd`, `91e4ea227128a6c6aa9b5ac53e14cc48f0db727e`, `0f7df5963f7165f1b189cc01d56307a8a8e19235`, `48b6d6e4259b7f9c21a8e2748efb48c32a78e77a`, `ee83111e549e0e5b66e6f05c0b5e56004b77b60b` and `f9e34cc1705ac3020b3942f193c8fc591089d31d`. CI runs [47723139314](https://github.com/zharia/orrery-window-manager/actions/runs/47723139314), [47723751813](https://github.com/zharia/orrery-window-manager/actions/runs/47723751813) and [47723838657](https://github.com/zharia/orrery-window-manager/actions/runs/47723838657) exposed formatting and Clippy issues during iteration; the fixes include exact rustfmt layout and using the resolved-path accessor in diagnostics. **CI run [47724107841](https://github.com/zharia/orrery-window-manager/actions/runs/47724107841) passed** Rust formatting, Clippy and tests, plus TypeScript build, typecheck and tests. The Smithay API audit now records the owner, weak/strong libseat lifetime, event-generation fencing and the required future replacement order in §4.3 of `docs/architecture/SMITHAY_0_4_API_FEATURE_AUDIT.md`. This remains an ownership/fencing boundary only: resource reacquisition, notifier replacement and renderer/output reconstruction remain unimplemented.

- **KMS connector discovery and output planning:** `rust/compositor/src/kms_discovery.rs` enumerates connector handles and reports interface/ID, state, mode count, encoder count and current encoder using non-forced queries. It now also proposes deterministic independent-output encoder/CRTC assignments, selects a baseline mode, and reports primary/cursor/overlay plane inventory. Discovery uses cached/non-forced connector metadata; hotplug reconciliation remains absent. Implementation commits: `e54eab923bbc4c397b1ef871c2fee8f040402cee`, `19440feee09dca3d322518fe246bf4e0bae00c56`, `eae225591885800110552ef8cb1ede18f0f7d2be`. CI verification is pending for the final code commit. The module now exposes a deterministic, hardware-independent independent-output planner and mode-selection heuristic, with eleven unit tests. It sorts connector/encoder handles, reserves compatible current encoder/CRTC assignments across connectors before fallback, then selects the lowest unreserved compatible free CRTC, and never double-assigns a CRTC. Mode selection prefers an explicitly preferred mode, otherwise maximum pixel area then refresh rate, with deterministic tie-breaks. The diagnostic additionally queries primary/cursor/overlay plane availability for each proposed CRTC and reports primary-plane format counts; this read-only query does not claim planes or validate format/mode compatibility. The planner now feeds a separate construction phase that resolves the selected tuple and creates generation-owned Smithay `DrmSurface` objects. This claims primary planes in Smithay but does not modeset, allocate scanout buffers or present. No clone/mirror groups, primary-output policy, bandwidth validation or renderer format validation yet. Planner commits: `8414186c1051311b9231885d0ac184d218b19af4`, `7a28ecedcdc8d35a58ad0810a582d2a471de0451`, `9bc6043e6294ac9bff6ba111ebd148e92b5dbdd4`, `9eac073b081f3e92c9de0d1848a910308b63396f` (rustfmt), `bb30b8e1aa750c98658b80cc5e6a2f0b5ca34840` (Clippy); mode-selection commits: `c5628dd051d49ffc872b723118823b517ef7b4f9`, `49b5af19ccb76d277a4695b59b7b5292117d7a94`; plane-probe commits: `73129f991a50525dda077b0661b986cfc3048582`, `542b25ec46a821b4d6f5ea09e3a8fb0489031993`. CI [run 47729332788](https://github.com/zharia/orrery-window-manager/actions/runs/47729332788) passed formatting, Clippy with warnings denied, all Rust tests (24 passed), TypeScript build, typecheck and tests. The global current-CRTC reservation refinement is in commit `9bc6043e6294ac9bff6ba111ebd148e92b5dbdd4`; CI [run 47729830672](https://github.com/zharia/orrery-window-manager/actions/runs/47729830672) passed Rust formatting, Clippy with warnings denied, all Rust workspace tests (25 passed), TypeScript build, typecheck and tests. Smithay surface lifecycle audit: `create_surface` claims a primary plane without applying the modeset; `use_mode` changes pending state; `commit` applies modeset; `page_flip` is steady-state scanout. Event source must be registered before event-producing operations; surfaces must be dropped before GBM/DRM.

### S003-01 — Canonical Ontology Registry
- Status: Complete.
- Evidence: canonical registry, schema, validator, deterministic ID/cardinality generation, governance/changelog and positive/negative tests.

### S003-02 — Semantic Record Envelopes and Identity Contracts
- Status: Complete.
- Evidence: object/relationship types, separate record/ontology identities, endpoint references, envelope guard, ADR-0016 and tests. Structural validation only.

### S003-03 — Registry-Aware Semantic and Graph Validation
- Status: Planned.
- Exit: ontology-version resolution; property/type/controlled-value validation; endpoint resolution; partial/complete graph-scope semantics; directional cardinality checks; provenance distinctions; negative/property-based tests.

- **DRM-master probe investigation:** confirmed that libdrm's `drmIsMaster` probes `DRM_IOCTL_AUTH_MAGIC` with a zero token and treats every result except `EACCES` as master. Linux applies the `DRM_MASTER` permission check before dispatching that ioctl, making a strict tri-state classifier (`EACCES` = NotMaster, the expected zero-token `EINVAL` = Master, all other errors = Indeterminate) a plausible Linux-specific approach. The libdrm boolean wrapper is not safe enough because it collapses unexpected errors into “master”; hard-coded ioctl request values are also rejected because request encoding is architecture-sensitive. `authenticated()` and Smithay's `is_active()` are not substitutes for current-master proof. No readiness implementation or recovery promotion was added. The candidate probe still needs exact ABI/error validation and a real-device test. See §4.4 of `docs/architecture/SMITHAY_0_4_API_FEATURE_AUDIT.md`. Investigation/documentation commit: `56406562878a1f47d096282df10d808c09ca8dea`.

- **DRM-master readiness gate implemented:** source inspection of pinned Smithay 0.4.4 confirmed that `DrmDeviceFd::new` attempts `acquire_master_lock()` but suppresses failure and keeps its privilege flag private. Since `DrmDevice` implements the public re-exported `drm::Device` trait, `DrmResourceOwner::acquire` now explicitly calls `drm.acquire_master_lock()` after device construction and before GBM initialisation. A successful kernel SET_MASTER call is the affirmative result; failure aborts acquisition. The kernel treats SET_MASTER on the current master as success, so this verifies the actual descriptor without hard-coded ioctl ABI or libdrm FFI. This is an acquisition-time gate only; later VT/session loss still requires lifecycle handling. Implementation commit: `64bc143041c7c4395a91d5b415290d6d010804de`; audit update: `6f361ee9c4c3be5316f3a892a81cb10ecf62c515`. The earlier tri-state AUTH_MAGIC investigation remains documented as a rejected, unnecessary approach.

- **Same-device DRM/GBM session-resume replacement implemented:** the resource owner exposes a cloned weak libseat session handle while the registered notifier retains the strong session. On `ActivateSession`, the monitor enters Acquiring, removes the old DRM notifier by its calloop registration token, drops the old GBM/DRM owner before opening another FD, creates a new `DrmResourceOwner` through libseat (including explicit `acquire_master_lock()` verification), registers the new DRM notifier, and only then publishes the incremented generation and returns to Active. DRM callbacks are generation-fenced; session and udev callbacks remain session/device-wide. Partial replacement fails closed and requests shutdown. This covers only the same selected device's diagnostic DRM/GBM graph; hotplug re-resolution and KMS output reconstruction remain outstanding. EGL/GLES renderer reconstruction is now implemented for the persistent monitor, as recorded in the later renderer ownership entry. Implementation commits: `528597379de038794892aa1365c8933ceedd7046` and `e27db86386954dcf6358b7a3b9e5a33fd68adcb1`; CI run [47725700732](https://github.com/zharia/orrery-window-manager/actions/runs/47725700732) passed Rust formatting, Clippy, all Rust workspace tests, TypeScript build, typecheck and tests on commit `7b5f1360f0e7c1f3f8d24b7ac2cfd2c59d10bc8e`. Audit commit: `cfc96f68a8d8a0edf1468f6c186f48eb0a6ea3f3`; delivery-plan commit: `a42d0f6095a3531c1e07523bc69d8172c17ba856`.

- **DRM generation invariant hardening:** replacement now verifies that the generation held by the resource owner equals the monitor's published generation before it will remove the current notifier or release the current owner. Generation advancement is checked (`u64::checked_add`) and fails closed rather than wrapping. Tests cover monotonic increments, overflow, owner/monitor divergence, reacquisition only from Paused, and activation only from Acquiring. Implementation commits: `dcc34f4582b22b1f75cd7d1b17266baeba165a10` and `f11ad02974d33750216aa30b88176291912734a9`. CI run [47726085922](https://github.com/zharia/orrery-window-manager/actions/runs/47726085922) passed Rust formatting, Clippy, all Rust workspace tests, TypeScript build, typecheck and tests on code commit `f11ad02974d33750216aa30b88176291912734a9`. The audit documentation update passed its Pages workflow in [47726115664](https://github.com/zharia/orrery-window-manager/actions/runs/47726115664).

- **DRM replacement transaction failure injection:** extracted `execute_replacement_transaction` to sequence notifier retirement, old-owner release, fresh DRM/GBM acquisition, notifier registration and publication. Unit tests inject failure at each of the five stages and assert that no subsequent stage runs; a success-path test verifies exact ordering. Pending resources are not published until notifier registration succeeds, and publication validates both owner and registration before transitioning lifecycle state. Resource acquisition remains one stage internally (descriptor open, DRM-master verification and GBM initialisation); injection into those lower-level native operations remains outstanding. Implementation commits: `359a4e9529c7de3e413817ce3f97d16bece61704` and `a70fd3368e9d76448d6d9c52378dbdc5440c47f5`; rustfmt correction: `00ee0cc87a90b8e4ed62ffe578096ee02c92ba4c`. CI run [47727380571](https://github.com/zharia/orrery-window-manager/actions/runs/47727380571) passed Rust formatting, Clippy, all Rust workspace tests, TypeScript build, typecheck and tests on `00ee0cc87a90b8e4ed62ffe578096ee02c92ba4c`. Audit update: `7ccffcac6d585c179e72d5f2d771b4090cb89684`; delivery-plan update: `6e57ea1a3c1b118a44fe3c71ead473d30af04d02`.

## DRM output surface ownership slice (S001-02)

- Added `ManagedDrmOutput` and a `DrmResourceOwner.outputs` registry. The output surfaces are declared before GBM/DRM fields so teardown drops surfaces first.
- `create_output_surface` requires an active DRM device; verifies CRTC presence, connector connected state, connector-advertised encoder and mode, and encoder/CRTC compatibility; rejects duplicate connector or CRTC ownership; then calls Smithay `DrmDevice::create_surface` and retains the resulting `DrmSurface`.
- This operation claims a primary plane in Smithay but does not commit a KMS modeset. The planner now invokes it during initial preflight and same-device DRM generation reconstruction. No output is presented; no physical GPU or VT-resume test has been performed.
- Three hardware-independent registry tests cover duplicate connector, duplicate CRTC and independent allocation. CI run [47730303563](https://github.com/zharia/orrery-window-manager/actions/runs/47730303563) passed formatting but failed because the DRM control `Device` trait was not imported in the owner module; the import has been corrected in commit `9d97a6aea1a2afc7d724c635f0a86d5a13821078`. CI run [47730649805](https://github.com/zharia/orrery-window-manager/actions/runs/47730649805) passed formatting but failed Clippy compilation because the root DRM `Device` trait (which supplies `acquire_master_lock`) was not in scope; the control-device trait alone is insufficient. Root trait import added in `ff2b7624d033bad4db0d8e83932b6763073ce8e2`; CI run [47730760129](https://github.com/zharia/orrery-window-manager/actions/runs/47730760129) then failed formatting only on the combined trait-import layout. Rustfmt correction: `33f039cf39f7d3714c4a5fa79dc185f7ce82b7d0`; new CI is pending. The initial surface-owner attempt also failed formatting, corrected in `5dd7dc8f186bb05bf73967e46e48de39e1e0ea1b`.

## Completion protocol

For each sprint record commit, exact verification commands, CI run, integration/manual evidence, unresolved defects, ADR/ontology/documentation changes and reviewer decision. Update this file, sprint definition, index and milestone status together. Do not infer completion from an unrelated green workflow.


## Output registry integration (2026-12-07)

The previous CI failure on commit `33f039cf` was Clippy dead-code detection: the newly added output registry was not yet consumed. Commit `23ad698` connects KMS planner assignments to retained output surfaces, and `45e4d8c` invokes the same reconstruction path during DRM generation replacement. Surfaces are rebuilt before replacement publication; failure is fail-closed. The first integration CI attempt exposed a Rust borrow-checker error in the planner-to-owner mutation path; commit `05bd9f8` resolves it by collecting owned connector/encoder/CRTC/mode selections before mutably borrowing the owner. Rustfmt then required a tuple-layout correction. Clippy identified unused registry accessors/fields; commit `8cf5b10` now emits diagnostics from the retained output registry, reporting connector/encoder/CRTC/mode, legacy-vs-atomic path and claimed primary-plane handle. **CI run [47732238982](https://github.com/zharia/orrery-window-manager/actions/runs/47732238982) passed** Rust formatting, Clippy with warnings denied, all Rust workspace tests, TypeScript build, typecheck and tests. Documentation reconciliation is in commits `77cee68`, `50be125` and `b24936c`; the audit Pages workflow [47732045894](https://github.com/zharia/orrery-window-manager/actions/runs/47732045894) passed. The deeper Smithay 0.4.4 renderer boundary is documented in audit commit `1ae6664` and delivery-plan commit `31434c2`: `GbmBufferedSurface::new` performs GBM/renderer/primary-plane format intersection, allocates an initial buffer and performs atomic test-only validation before returning. ORRERY must initialise EGL/GLES and a GBM allocator before this path can be used. No modeset, rendering, buffer allocation or physical-hardware test is claimed.

## EGL/GLES renderer ownership (2026-12-07)

The persistent monitor now initialises an EGL display from the generation's GBM device, creates a configless EGL context and constructs a Smithay GlesRenderer. The renderer is owned by DrmResourceOwner and is dropped before the underlying GBM/DRM resources. Session-resume replacement reconstructs EGL/GLES before rebuilding KMS output surfaces and publishing the new generation. The bounded --probe-drm remains DRM/GBM-only. Implementation commits: `0fdabd8`, `9f247f0`, `a4513b8`; compile correction `286e054` replaces an unsupported FormatSet.len() call with iterator counting. CI run [47733008723](https://github.com/zharia/orrery-window-manager/actions/runs/47733008723) reached Clippy and failed on that API mismatch; formatting and TypeScript passed. Follow-up CI [47733278412](https://github.com/zharia/orrery-window-manager/actions/runs/47733278412) is running after the correction. No hardware EGL success, GBM allocator, buffer allocation, atomic test-only validation, modeset or presentation is claimed.


## GBM buffered-output construction (2026-12-07)

The persistent DRM monitor now uses its generation-owned GLES renderer to construct a `GbmBufferedSurface` for each independently planned output. Each output receives a `GbmAllocator` configured for `RENDERING | SCANOUT`. Smithay 0.4.4 tests the ordered baseline candidates (ABGR2101010, ARGB2101010, ABGR8888, ARGB8888), intersects renderer and primary-plane format/modifier support, allocates the initial GBM buffer/framebuffer, and performs atomic test-only state validation before the buffered surface is accepted. A failure aborts initial monitor setup or session-resume generation replacement. The bounded `--probe-drm` remains an unbuffered DRM/GBM diagnostic. Retained output diagnostics now distinguish buffered from unbuffered surfaces.

Implementation commits: `a792ece` (buffered surface construction), `8493f95` (allocator Fourcc import), `e26a41c` (buffer readiness diagnostics), `ad2ce4a` (rustfmt), and `0b41dc7` (owned renderer format values). CI [run 47733813020](https://github.com/zharia/orrery-window-manager/actions/runs/47733813020) first failed on rustfmt, then [run 47734004384](https://github.com/zharia/orrery-window-manager/actions/runs/47734004384) passed formatting but exposed a borrowed-versus-owned `Format` iterator mismatch. Commit `0b41dc7` corrects this by copying the renderer format values. CI [run 47734120377](https://github.com/zharia/orrery-window-manager/actions/runs/47734120377) passed formatting and TypeScript but Clippy flagged the now-obsolete renderer accessor after buffered-output construction began consuming the renderer internally. Commit `4d86a69` removes that accessor rather than suppressing dead-code detection. CI [run 47734208703](https://github.com/zharia/orrery-window-manager/actions/runs/47734208703) passed Rust formatting, Clippy with warnings denied, all Rust workspace tests, TypeScript build, typecheck and tests on commit `4d86a69`. This verifies compilation and automated tests only; no physical GPU/DRM runtime validation is implied. The documentation updates are in audit commit `c5bea1d` and delivery-plan commit `cb5de4e`.

No physical GPU, DRM modeset, page flip, frame rendering, hotplug, or VT-resume test has been performed. Atomic test-only validation is part of the Smithay constructor path but remains hardware-dependent at runtime.


## DRM vblank / GBM swapchain completion (2026-12-07)

The retained output registry now handles DRM vblank events by CRTC and calls `GbmBufferedSurface::frame_submitted` for buffered outputs. This retires the previous pending GBM slot only after its matching page-flip event, preventing swapchain exhaustion once frame queueing is introduced. Notifier callbacks remain fenced by resource generation; stale callbacks are ignored. Vblank sequence numbers and completed-buffer counts are recorded. A retirement error marks the generation Failed and requests shutdown.

Implementation commits: `27fe674` (output-owner completion handler), `95d6320` (generation-fenced notifier routing and counters), and `f953d82` (rustfmt correction). CI [run 47734733584](https://github.com/zharia/orrery-window-manager/actions/runs/47734733584) failed only at rustfmt; the formatting correction is in `f953d82`. CI [run 47734837840](https://github.com/zharia/orrery-window-manager/actions/runs/47734837840) passed Rust formatting, Clippy with warnings denied, all Rust workspace tests, TypeScript build, typecheck and tests on commit `f953d82`. This verifies the implementation in CI, not actual DRM presentation on hardware. The audit and delivery-plan documentation updates are in `99c5fb5` and `c11c83d`.

This is the completion half of the presentation lifecycle, not a frame submission implementation. No call to `next_buffer`, rendering into the returned dmabuf, or `queue_buffer` exists yet. Thus the callback is ready to retire queued frames but the current code does not queue any. No real KMS modeset, page flip, rendered frame or physical GPU validation is claimed.


## Renderer-backed diagnostic frame submission (2026-12-07)

The persistent monitor now submits a deterministic GLES diagnostic frame for every buffered output. The owner acquires a GBM swapchain buffer with `next_buffer`, binds its exported DMA-BUF through Smithay's GLES renderer, clears the full target to a deterministic dark-blue colour, finishes the frame to obtain a `SyncPoint`, unbinds the renderer, and queues the buffer through `GbmBufferedSurface::queue_buffer`. A monotonically increasing frame identifier is attached as queue user data and logged. The registered DRM notifier is installed before the initial queue, so the first commit's vblank event has a live event source. Session resume reconstructs the generation, registers the replacement notifier, publishes the new generation, then queues a diagnostic frame. Smithay's buffered-surface path performs the initial pending modeset commit and subsequent page flips; there is no parallel raw KMS submission path.

Implementation commits: `bcea47c` (GLES/GBM frame acquisition, render, sync and queue), `0ca5189` (initial and resumed generation submission), and `1dd2ac6` (rustfmt correction). CI [run 47735404651](https://github.com/zharia/orrery-window-manager/actions/runs/47735404651) failed at rustfmt only; TypeScript passed. Rustfmt correction is in `1dd2ac6`. CI [run 47735522300](https://github.com/zharia/orrery-window-manager/actions/runs/47735522300) passed Rust formatting but failed Clippy compilation because the GLES frame handle must be mutable for `Frame::clear`; the correction is in `02db99d`. CI [run 47735661532](https://github.com/zharia/orrery-window-manager/actions/runs/47735661532) has passed both jobs: Rust formatting, Clippy with warnings denied, all Rust workspace tests, TypeScript build, typecheck and tests. Both jobs are complete and successful; the workflow run is still finalising its overall status. This establishes compile/test verification, not physical display validation.

No physical GPU test has yet confirmed DMA-BUF import, GLES rendering, initial KMS commit, page-flip event delivery or session-resume presentation. CI success, if achieved, establishes compilation and automated tests only. The current visual is a solid diagnostic field; on-screen geometric overlays and a visible frame counter remain follow-up work. Audit and delivery-plan updates are in `cffbd1f` and `ade711e`.


## Exact frame-completion correlation (2026-12-07)

The previous completion callback discarded the `u64` user data attached by `queue_buffer`, reducing completion to a boolean. That discarded information is now preserved end-to-end: each buffered surface returns `Option<u64>` from `frame_submitted`; the resource owner returns the exact completed frame identifiers for the matching CRTC; the notifier logs those IDs alongside the DRM vblank sequence and generation. The cumulative completed-frame count increments only by the number of returned IDs. A vblank without a pending queued frame reports an empty list and does not increment completed-frame count.

Implementation commits: `98a3089` (preserve frame identifiers through the resource owner) and `ce73f3a` (correlate identifiers in the notifier). The documentation/audit updates follow this implementation. CI for these changes has not yet been verified at the time of this status entry. No physical GPU validation is claimed.


## Visible diagnostic pattern (2026-12-07)

The first diagnostic image is no longer a uniform colour. Commit `712d5f0` adds a centred 3x5 bitmap frame identifier, four corner markers and a central reticle using GLES rectangle clears. The displayed identifier matches the `u64` attached to `queue_buffer` and later logged when Smithay returns it from `frame_submitted`. This supports visual comparison with event logs and exposes orientation/clipping defects without introducing a font or texture subsystem. The later vblank-paced increment supersedes the initial static-frame behaviour: after each matching output completion, the diagnostic pattern is redrawn and queued with the next frame identifier. CI is pending for this code at the time of this entry. Physical-device testing remains outstanding.


## Vblank-paced diagnostic page-flip loop (2026-12-07)

The monitor now continues the diagnostic pattern only after the corresponding output's vblank retires its prior frame. The callback renders and queues one next frame for that same CRTC; unrelated outputs are not touched. This drives Smithay's steady-state page-flip path after the initial modeset commit and does not use a free-running timer. A vblank without a completed ORRERY frame does not trigger another submission. Follow-up render/queue failure marks the generation Failed and requests shutdown. Final monitor diagnostics distinguish submitted from completed frame totals.

Implementation commits: `0454ddb` (per-CRTC rendering), `37e0969` (vblank-paced submission), and `65f804a` (submitted-frame shutdown accounting). CI remains pending for this code. The prior geometry implementation had a formatting-only failure in run [47736044679](https://github.com/zharia/orrery-window-manager/actions/runs/47736044679); the rustfmt correction is `d71c515`. This status will be reconciled after the latest workflow completes. No physical GPU validation is claimed.


The follow-up session-resume accounting correction is in `9caadd6`: initial frames queued after a successful DRM generation replacement now increment the same submitted-frame total as startup and vblank-driven frames. The latest code verification run is [47736389756](https://github.com/zharia/orrery-window-manager/actions/runs/47736389756); it is pending. Earlier overlapping runs were cancelled by subsequent pushes and are not evidence of code verification. Await the latest run before marking this increment green.


## Pending-frame watchdog and identity invariant (2026-12-07)

The output owner now retains one pending frame identifier and monotonic submission instant per buffered output. It refuses a second queue before completion, verifies the exact identifier returned by Smithay on vblank, and clears the pending record only on a match. An unexpected or mismatched completion is fatal. The persistent monitor now wakes at most every 250 ms and fails closed if a queued frame has not completed within three seconds. This prevents a missing page-flip event from leaving the diagnostic monitor blocked indefinitely. Unit coverage tests the monotonic deadline boundary and pre-queue timestamps.

Implementation commits: `817d8fd` (pending-frame ownership/deadline), `a6cae8a` (deadline tests), and `ee2dd1f` (monitor timeout enforcement). CI is running at [47736679997](https://github.com/zharia/orrery-window-manager/actions/runs/47736679997); earlier overlapping runs were cancelled by subsequent pushes and do not establish verification. Hardware fault injection remains outstanding.


## Diagnostic command documentation correction (2026-12-07)

Corrected the module-level descriptions to distinguish the bounded `--probe-drm` source-registration smoke test from the persistent `--monitor-drm` diagnostic renderer. The former does not modeset or present; the latter now performs the initial diagnostic modeset and a vblank-paced page-flip sequence. The resource-owner module documentation now describes one generation-local resource graph and places cross-generation replacement orchestration in `hardware_probe`. The Smithay audit documents this side-effect boundary. Documentation/source-comment commits: `0b66b68`, `9c20525`, `54e62de`. CI run [47736793511](https://github.com/zharia/orrery-window-manager/actions/runs/47736793511) is currently running for the Rust source-comment update; the Pages run [47736808595](https://github.com/zharia/orrery-window-manager/actions/runs/47736808595) is queued.


The first watchdog CI attempt, [47736793511](https://github.com/zharia/orrery-window-manager/actions/runs/47736793511), passed the TypeScript job but failed Rust formatting only in the timeout error assignment. Commit `997b714` applies the exact rustfmt correction. Current full CI run: [47736885749](https://github.com/zharia/orrery-window-manager/actions/runs/47736885749). Do not treat the watchdog increment as verified until its Rust formatting, Clippy and workspace tests complete successfully.


Watchdog verification reconciliation: [CI run 47736885749](https://github.com/zharia/orrery-window-manager/actions/runs/47736885749) **passed** on code commit `997b714`: Rust formatting, Clippy with warnings denied, all Rust workspace tests, TypeScript build, typecheck and tests. The preceding run [47736793511](https://github.com/zharia/orrery-window-manager/actions/runs/47736793511) failed only because rustfmt wanted the timeout assignment on one line; `997b714` corrected that exact formatting difference. The Pages deployment for the bounded-probe/persistent-monitor distinction passed in [47736808595](https://github.com/zharia/orrery-window-manager/actions/runs/47736808595). This closes CI verification for the current software increment; physical DRM fault injection and sustained presentation remain unverified.


## Pending-frame identity test coverage (2026-12-07)

Commit `2c1d31a` extracts completion reconciliation into a deterministic helper and adds five tests: matching ID clears pending; unrelated vblank preserves pending; mismatched ID is rejected; completion without an owned pending frame is rejected; and empty vblank with no pending frame is a no-op. These complement the monotonic deadline tests. CI for this new test increment is pending. It validates software invariants only, not actual kernel event delivery.


The first CI run for pending-frame identity tests, [47737021317](https://github.com/zharia/orrery-window-manager/actions/runs/47737021317), failed only at `cargo fmt --check`; the Rust and TypeScript implementation had not yet reached Clippy/tests. Commit `2268ad8` applies the formatter's two exact layout corrections. The replacement CI run will determine compilation, lint and test status.


Pending-frame identity verification reconciliation: [CI run 47737184899](https://github.com/zharia/orrery-window-manager/actions/runs/47737184899) **passed** on code commit `2268ad8`. Rust formatting, Clippy with warnings denied, all Rust workspace tests, TypeScript build, typecheck and tests all passed. The previous run `47737021317` failed only at rustfmt and did not reach compile/tests; `2268ad8` corrected those formatter differences. The five completion-state tests and three monotonic deadline assertions are now CI-verified.


## S001-03 — Live Wayland client and initial surface lifecycle (2026-12-07)

- Added `scripts/test-wayland-smoke.sh`: launches `--wayland-smoke` under an isolated mode-0700 runtime directory, discovers the generated socket, and first uses the external `wayland-info` client to assert the four intended globals (`wl_compositor`, `wl_subcompositor`, `wl_shm`, `xdg_wm_base`).
- Added `scripts/wayland-client-smoke.c`, a native `libwayland-client` test client. It binds compositor, SHM and XDG globals; creates a wl_surface and xdg_toplevel; commits the initial empty surface; receives and acknowledges the initial xdg_surface configure; creates a 64×64 XRGB8888 SHM pool/buffer; attaches and commits the buffer; destroys protocol objects and disconnects.
- CI installs `libwayland-dev`, `wayland-protocols` and `wayland-utils`; generates the stable xdg-shell client bindings with `wayland-scanner`; compiles the native test client; builds ORRERY; and runs both registry discovery and the XDG/SHM lifecycle against a real local Wayland socket.
- Removed the server's unbounded retained `Vec<Client>`; accepted handles are not retained unnecessarily. Disconnect observation remains in `ClientData::disconnected`.
- `WaylandServer::register` now accepts the DRM backend's caller-owned `EventLoop<()>`; the new `--compositor-smoke` command registers the Wayland socket/display sources alongside libseat, udev and DRM on one calloop loop. It continues to present only the DRM diagnostic frame pattern and advertises no output/seat globals or client presentation. CI run [47754924824](https://github.com/zharia/orrery-window-manager/actions/runs/47754924824) passed Rust formatting, Clippy, all Rust tests, compositor build, TypeScript checks and the live Wayland client harness on the shared-loop implementation. Physical execution of this combined mode remains outstanding.
- The harness exercises protocol request handling and orderly server shutdown, but it does not prove renderer import, scene mapping, visible presentation, frame callbacks, resize/configure policy, input, or output/seat interoperability. S001-03 remains in progress.
- Verification: CI run [47753751503](https://github.com/zharia/orrery-window-manager/actions/runs/47753751503) stopped at rustfmt; `2456765` corrected it. Run [47753875859](https://github.com/zharia/orrery-window-manager/actions/runs/47753875859) passed rustfmt but Clippy found an unused socket-callback parameter; `0c22195` corrected it. Run [47754054352](https://github.com/zharia/orrery-window-manager/actions/runs/47754054352) passed rustfmt, Clippy, all 49 Rust tests, compositor build and TypeScript build/typecheck/tests, but the first live-client attempt aborted because its listener omitted the newer `configure_bounds`/`wm_capabilities` events. Commit `b4c1037` added both callbacks. CI run [47754170198](https://github.com/zharia/orrery-window-manager/actions/runs/47754170198) then **passed** the full suite and live client: registry discovery, XDG configure/ack, SHM pool/buffer, attach/commit, protocol teardown and orderly server shutdown. The harness was then strengthened to wait for and require the server's `ClientData::disconnected` callback after the native client closes its connection. CI run [47754359046](https://github.com/zharia/orrery-window-manager/actions/runs/47754359046) **passed** on `18f3941`, including this disconnect-observation assertion.

## S001-03 — wl_output publication from KMS outputs (2026-12-07)

Implemented Smithay output-global support in the reusable Wayland server. The DRM/Wayland integration now derives output names and modes from the current generation's retained buffered outputs and publishes `wl_output` only after the initial diagnostic frame submissions have succeeded for every such output. A mismatch between submitted frames and buffered outputs fails the compositor closed rather than advertising a partially initialised display. The selected KMS mode is the only mode currently advertised and is marked preferred/current; output positions are deterministic horizontal placements. Physical dimensions and subpixel layout are reported as unknown. The hardware-independent `--wayland-smoke` does not publish synthetic outputs. Hotplug, output removal, mode changes, topology reconciliation on resume, and scene/surface output membership remain unimplemented. Code CI is pending; no physical DRM hardware validation is claimed.


## S001-03 — libinput and initial seat global (2026-12-07)

Implemented an initial Smithay `wl_seat` global (`seat0`) with an empty capability set. The integrated compositor smoke path now creates libinput through the same libseat session interface used by DRM, assigns the libseat seat, and registers `LibinputInputBackend` on the shared calloop event loop. Added `InputDeviceRegistry`, which tracks connected devices by live libinput ID and aggregates actual keyboard/pointer/touch capability counts; unit tests cover multi-device aggregation, removal and ID replacement. Device events update the inventory; other input events are observed and counted, not forwarded to clients. Libinput is suspended on session pause and resumed on activation before DRM reacquisition; resume failure is terminal. No keyboard/pointer/touch capability is advertised yet because there is no scene focus or client event-routing implementation. No physical input hardware or VT switching has been tested. CI pending for implementation commits `6d0f280`, `9185742`, `a306ac0`, `8737d5f`.


### S001-03 libinput/seat CI verification reconciliation

CI [run 47757888876](https://github.com/zharia/orrery-window-manager/actions/runs/47757888876) **passed** on commit `421032cb9ec81d025e85399646e90f83564d2200`: Rust formatting, Clippy with warnings denied, all Rust workspace tests, compositor build, native Wayland client smoke, TypeScript build/typecheck/tests. The C client binds `wl_seat` and asserts the initial capabilities event is present and empty. Input registry tests cover multiple-device aggregation, removal, and ID replacement. The earlier run `47757741905` failed compilation because the inherent libinput capability query and Smithay's backend capability enum are distinct types; commit `421032c` resolves this via explicit Smithay trait dispatch. The seat remains intentionally capability-empty; input events are not forwarded to clients. No physical input or VT-switch testing is claimed.


## S001-03 — XDG toplevel scene lifecycle verification

Implemented a minimal scene registry in the Wayland server. New XDG toplevel roots are retained as unmapped; a committed non-null buffer maps them; a null-buffer removal commit unmaps them; `toplevel_destroyed` removes them. The commit handler captures the buffer transition before `on_commit_buffer_handler` consumes it. The native C harness now exercises attach, explicit detach, and toplevel destruction; `scripts/test-wayland-smoke.sh` requires the corresponding created/mapped/unmapped/destroyed log events. CI [run 47758442328](https://github.com/zharia/orrery-window-manager/actions/runs/47758442328) **passed** on `3583d1baa4c232a69b392792de8d85a2b7504a70`: formatting, Clippy (`-D warnings`), all Rust workspace tests, compositor build, native Wayland lifecycle smoke, and TypeScript build/typecheck/tests. The prior run `47758300614` failed only because `Resource` was not imported for `WlSurface::id`; commit `3583d1b` fixed it. Scene geometry, workspace/context assignment, focus, popup policy, client buffer import and presentation remain unimplemented.


## S001-03 — First client-content render path (2026-12-07)

Commits abd5052 (mapped surface snapshot), a5c9ed2 (client surface-tree rendering through GLES/GBM), 11e8dae (vblank routing), and 0b0bc1e (import surfaces before creating the renderer frame). The compositor now obtains mapped XDG roots from the Wayland server, imports their current buffers using Smithay's surface-tree render elements, composites them into the output frame and queues the buffer against the matching CRTC. Standalone DRM monitoring retains the diagnostic pattern. This first slice places every toplevel at (0, 0); stacking/layout/workspace semantics and damage scheduling are not implemented. CI run https://github.com/zharia/orrery-window-manager/actions/runs/47803849110 is pending. No hardware validation is claimed.


Client-render CI reconciliation: run [47803849110](https://github.com/zharia/orrery-window-manager/actions/runs/47803849110) failed at rustfmt only; it identified two import/line-wrap corrections in drm_resources.rs, applied in `a94391b`. The replacement full CI run is [47804091667](https://github.com/zharia/orrery-window-manager/actions/runs/47804091667) and is pending. Do not treat the render path as verified until Rust formatting, Clippy, workspace tests, compositor build and the live Wayland harness pass.


Client render CI verification: [run 47804091667](https://github.com/zharia/orrery-window-manager/actions/runs/47804091667) **passed** on `a94391b8f915068718111630cd5dda1a0a89c2db`: Rust format, Clippy (`-D warnings`), all Rust workspace tests, compositor build, native Wayland smoke, and TypeScript build/typecheck/tests. The earlier run `47803849110` failed only at rustfmt and was corrected by `a94391b`. Hardware validation remains outstanding.


## S001-03 — Wayland frame callback scheduling (2026-12-07)

Added a frame-ID keyed callback queue to WaylandServer. The compositor extracts callback objects from mapped surface trees when a client scene frame is queued and sends done events only after the matching page-flip completion. The timestamp is sourced from CLOCK_MONOTONIC. This avoids completing callbacks merely because a client committed, or because an unrelated output produced a vblank. CI run [47804559187](https://github.com/zharia/orrery-window-manager/actions/runs/47804559187) is pending. Actual callback delivery on a physical GPU remains unverified.


Frame callback correction: the initial CI run [47804559187](https://github.com/zharia/orrery-window-manager/actions/runs/47804559187) failed only rustfmt. Formatting corrections were applied in `abd0ff9` and `84b3fa8`. A further correctness guard in `1a8665e` checks frame-ID uniqueness before draining callback objects from Smithay surface state, preventing callbacks being consumed on duplicate registration. Latest CI [47805425967](https://github.com/zharia/orrery-window-manager/actions/runs/47805425967) is pending; do not mark callback work verified yet.


Frame callback increment verified: [CI run 47805425967](https://github.com/zharia/orrery-window-manager/actions/runs/47805425967) passed on `1a8665e02b11b9cab57de01c1f8a0f7f9df9be59`—formatting, Clippy, Rust workspace tests, compositor build, live Wayland smoke and TypeScript build/typecheck/tests. Frame-ID uniqueness is checked before callbacks are taken from surface state. No physical GPU validation.


### S001-03 — Initial toplevel placement

Added a compositor-owned location to each scene toplevel and a deterministic cascade for newly created roots. The renderer now receives `{surface, location}` and builds surface-tree elements at that position rather than forcing all roots to `(0, 0)`. This prevents exact origin overlap but is not final window management: no move/resize, workspace placement, configure-size negotiation, output membership or stacking policy. CI for the current code is pending; hardware validation remains outstanding.


Placement CI correction: run [47806100014](https://github.com/zharia/orrery-window-manager/actions/runs/47806100014) failed during compilation after Rust formatting passed. The error was in the frame-callback collector, which had not been updated to dereference the new `MappedToplevel` wrapper. Corrected in `84a0e28`; current CI [47806282965](https://github.com/zharia/orrery-window-manager/actions/runs/47806282965) is in progress. The placement increment is not verified until this run passes.


Initial cascade placement verified: [CI run 47806282965](https://github.com/zharia/orrery-window-manager/actions/runs/47806282965) passed Rust formatting, Clippy, all Rust workspace tests, compositor build, live Wayland smoke and TypeScript build/typecheck/tests on `84a0e28b5e62e8f450ebc1200423b413e6291dd1`. Run `47806100014` failed compilation because callback traversal still passed the wrapper type; fixed in `84a0e28`. Hardware visual validation remains outstanding.


Initial scene placement is verified by [CI run 47806812109](https://github.com/zharia/orrery-window-manager/actions/runs/47806812109) on `4b4a7d35a05da7bb954016a5479eb7d891d4330b`: Rust format, Clippy, workspace tests, compositor build, native Wayland smoke and TypeScript checks passed. The cascade uses a monotonic creation index and saturating arithmetic; unit tests cover wrapping and overflow, and the live client smoke checks `(48, 48)`. Hardware rendering remains untested.


## S001-03 — Output-derived XDG configure size (2026-12-07)

The initial XDG configure now suggests a client size derived from the first published output's current mode, advertised scale and transform. Physical mode dimensions are converted to logical dimensions, 90°/270° rotations (including flipped variants) swap the axes, and the initial client suggestion is 80% of the logical output extent. Invalid/non-finite scales and dimensions are rejected by the pure sizing helper; unit tests cover integer and fractional scale, rotation and invalid scales. The client remains authoritative for its committed buffer dimensions. The native standalone Wayland smoke has no KMS output, so it exercises the no-output fallback; output-derived sizing is covered by unit tests. CI run [47812078828](https://github.com/zharia/orrery-window-manager/actions/runs/47812078828) failed at rustfmt only; formatting was corrected in `15671f1`. The next run [47812310726](https://github.com/zharia/orrery-window-manager/actions/runs/47812310726) passed formatting but exposed compile errors in the Smithay transform variant names and test-module imports. The remaining test reference to `Transform::Rot90` was corrected to Smithay's `_90` variant in `ce5e423`; CI [47812545042](https://github.com/zharia/orrery-window-manager/actions/runs/47812545042) failed compilation on that single stale test variant. CI [47812731669](https://github.com/zharia/orrery-window-manager/actions/runs/47812731669) **passed** on `ce5e4234713276644379beb7319f62163b3849fb`: Rust formatting, Clippy (`-D warnings`), all Rust workspace tests, compositor build, live Wayland client smoke, and TypeScript build/typecheck/tests. The standalone Wayland smoke has no KMS output, so the output-size policy is verified by unit tests rather than live output negotiation; physical GPU validation remains outstanding. No physical GPU or visual validation is claimed.


## S001-03 — Output-bounded initial scene placement (2026-12-07)

Initial XDG roots now derive an output logical extent from the active output mode, scale and transform, then bound their provisional cascade position against that extent and the suggested 80%-size client window. The cascade remains the preferred location when it fits; otherwise each axis is clamped to preserve the 48 logical-pixel inset where the output/window geometry permits. With no published output, the existing deterministic cascade remains the fallback. Added unit coverage for bounded placement, scaled/rotated logical output geometry, and small outputs. Implementation commits: `105a164` and `bfd6f8d`; the test import correction is `a58e742`. CI [47817681898](https://github.com/zharia/orrery-window-manager/actions/runs/47817681898) passed formatting and Clippy but one bounded-cascade test expected `(48, 48)` where the available vertical space correctly clamps to `(48, 72)`. The assertion is corrected in `cffeba4`; the updated source is undergoing CI. Physical GPU placement remains unverified.


## Architecture decision — OpenUSD scene graph (2026-12-07)

- **Decision:** ADR-0017 accepted OpenUSD as ORRERY's canonical scene-description and spatial scene-graph technology.
- **Authority boundaries:** Node remains canonical for domain identity, Workspace assignment, Context/ApplicationInstance lifecycle and authorisation. OpenUSD owns composed spatial presentation description and layer composition. Smithay remains authoritative for native Wayland surfaces, input/focus, outputs, buffers and frame scheduling.
- **Identity:** USD prim paths are scene addresses, not durable ORRERY identifiers. Stable ORRERY IDs and revisioned correspondence are required. Scene hierarchy does not imply semantic containment or ontology facts.
- **Layer policy:** The initial design separates Workspace scene, generated runtime projection, user override and transient session layers. Layer strength, edit targets and persistence ownership require implementation tests.
- **Renderer boundary:** Three.js, Hydra and native rendering remain backend candidates. None is a competing canonical scene graph. USD composition, asset resolution and mutation must stay outside compositor frame/input paths.
- **Implementation status:** The Node runtime now has an in-memory Workspace registry enforcing one-Workspace-per-window assignment, explicit move versus switch, and separate domain/navigation revisions. The evaluation-only Python adapter creates real OpenUSD stages, exercises four-layer composition and persistence, and publishes a shared TypeScript snapshot contract. Revisioned Workspace-move projection preserves world-space placement. Explicit per-frame pixel-to-world calibration is part of the typed snapshot contract. Neither the registry nor stage adapter is yet wired into the production runtime service graph.
- **Next gate:** Complete S004-01 with validated per-output frame mappings, Node-to-scene event integration and the production service/process decision. S004-02 will implement deterministic layout, regions/anchors, reusable references/variants, bounded payloads, layer/session isolation and asset sandboxing. M006 will compare renderer adapters and repeat the scene benchmark on target Linux hardware.
- **Evidence:** ADR-0017; docs/architecture/ARCHITECTURE.md; project/DELIVERY_PLAN.md. This is an accepted architecture decision, not a completed implementation sprint.


### S004-01 — Workspace and OpenUSD coordinate contracts (2026-12-07)

- Status: In progress; first transport-neutral contract slice committed.
- Added `packages/contracts/src/scene.ts`, exported through `@orrery/contracts`. It defines stable scene/presentation/Workspace/window IDs, revisioned snapshots, four layer kinds, explicit coordinate-frame conventions, opaque surface-binding IDs and expected-revision mutation envelopes.
- Structural guards reject malformed transforms, invalid revisions, duplicate layer/presentation/Workspace/window/surface-binding IDs, windows that reference absent Workspaces, and invalid layer persistence policy. Mutation-result validation requires exactly one revision advance on acceptance and an unchanged revision plus machine-readable reason on rejection. Window projections carry a non-authoritative Context ID reference. Transforms are fixed-size 4x4 matrices explicitly marked parent-local. The coordinate contract is right-handed, Y-up, metre-based orrery-world-v1 and OpenUSD Gf row-major/row-vector with translation in the final row.
- Added `docs/architecture/OPENUSD_SCENE_SERVICE.md` specifying service responsibilities, transactional mutation protocol, layer policy, coordinate boundary, native binding invalidation, resolver/resource security and binding/deployment gate.
- This is deliberately a TypeScript contract baseline, not an OpenUSD runtime. No `UsdStage`, native adapter, resolver, persistence or live surface projection has been implemented.
- Commits: `e2c5070` scene contract types/guards; `b110d18` public exports; `e8e323d` contract tests; `ffedbc6` scene-service boundary specification.
- CI run [47822703050](https://github.com/zharia/orrery-window-manager/actions/runs/47822703050) passed both jobs: TypeScript install/build/typecheck/tests and Rust format/Clippy/workspace tests/compositor build/live Wayland SHM/XDG client smoke. This validates the contract package and guards; it does not validate an OpenUSD runtime.
- CI run [47822942808](https://github.com/zharia/orrery-window-manager/actions/runs/47822942808) passed both jobs on `367c57e`: TypeScript build/typecheck/tests and Rust format/Clippy/workspace tests/compositor build/live Wayland client smoke. The added scene invariants and mutation-result tests are therefore verified; no OpenUSD runtime or hardware rendering is implied.
- CI run [47823330332](https://github.com/zharia/orrery-window-manager/actions/runs/47823330332) passed both jobs on the Y-up/Gf convention code: TypeScript build/typecheck/tests and Rust format/Clippy/workspace tests/compositor build/live Wayland client smoke.
- The isolated Python binding spike uses `usd-core==26.11` (OpenUSD v26.11.1 release line), not as a production dependency. It verifies stage metadata, durable Workspace layer round-trip, runtime projection non-persistence, user/session layer strength, stable ID correspondence after prim reparenting, revision conflict rejection, transactional rollback and JSON snapshot serialization. The Python snapshot matches the shared fixture in `packages/contracts/test/fixtures/openusd-scene-v1.json`, which is also validated by the TypeScript guard. OpenUSD CI run [47825458308](https://github.com/zharia/orrery-window-manager/actions/runs/47825458308) passed all 13 tests and a 64-window benchmark smoke run; core CI [47825466840](https://github.com/zharia/orrery-window-manager/actions/runs/47825466840) passed all Rust and TypeScript gates.
- Core CI run [47824674066](https://github.com/zharia/orrery-window-manager/actions/runs/47824674066) also passed on the transaction-adapter source commit `ea5f51e`: Rust formatting, Clippy, all workspace tests, compositor build/live Wayland client smoke, and TypeScript build/typecheck/tests.
- Core CI run [47825466840](https://github.com/zharia/orrery-window-manager/actions/runs/47825466840) passed TypeScript build/typecheck/tests and Rust format/Clippy/workspace tests/compositor build/live Wayland client smoke.
- The native integration choice remains open: compare a standalone C++ service process, Rust FFI and the Python binding process on target hardware. The Python adapter is single-owner and evaluation-only; no production service or compositor integration exists. See `docs/architecture/OPENUSD_SCENE_SERVICE.md` and `docs/architecture/OPENUSD_PRIM_SCHEMA.md`.


### S004-01 — OpenUSD stage, identity and Workspace-move projection

- The evaluation-only Python adapter creates a real OpenUSD stage with `/ORRERY` default prim, Y-up/metre metadata, Workspace and Window Xforms, explicit stable custom-data IDs and the four-layer composition policy.
- The adapter verifies user/session layer strength, durable Workspace round-trip, runtime/session non-persistence, stable identity after path changes, stale-revision rejection, rollback, duplicate Window/surface-binding identity rejection and JSON snapshot parity with the shared TypeScript fixture.
- The scene mutation contract includes Workspace/Window upsert, Workspace-move projection and presentation removal. The Python adapter enforces Workspace versus runtime layer ownership, checks revision before layer/operation validation, and rejects Workspace removal while windows remain assigned. Moves reparent the prim, update the explicit Workspace reference and preserve Window, Context, presentation and native-binding identities.
- The move preserves composed world-space placement across differently transformed Workspaces by recalculating the parent-local matrix. The durable Workspace layer is not modified. Stale revisions and unknown target Workspaces reject without publishing partial state. Workspace deletion can touch both runtime and durable layers; both are snapshotted and restored together if composition fails.
- OpenUSD CI [47826817842](https://github.com/zharia/orrery-window-manager/actions/runs/47826817842) passed 15 Python stage tests and the 64-window harness. Core CI [47826817981](https://github.com/zharia/orrery-window-manager/actions/runs/47826817981) passed TypeScript build/typecheck/tests, Rust format/Clippy/workspace tests, compositor build and live Wayland client smoke.
- The hosted-runner 64-window harness recorded approximately 19.7 ms stage startup/initial composition and 124,480 KiB peak RSS in one observation. This is a Python-spike baseline only, not a performance claim or production sizing figure.
- Follow-up world-transform preservation and typed Workspace-move mutation passed OpenUSD CI [47827374669](https://github.com/zharia/orrery-window-manager/actions/runs/47827374669) and core CI [47827374886](https://github.com/zharia/orrery-window-manager/actions/runs/47827374886). Explicit per-frame calibration mappings and affine-scale validation passed core CI [47828070750](https://github.com/zharia/orrery-window-manager/actions/runs/47828070750) and OpenUSD CI [47828430440](https://github.com/zharia/orrery-window-manager/actions/runs/47828430440), including 15 Python stage tests and the benchmark harness.


### S004-01 — Explicit coordinate-frame calibration

- `SceneSnapshot` now carries `frameMappings`, each with a stable mapping ID, source frame, canonical world target, source-units-per-metre calibration and OpenUSD Gf row-vector affine matrix.
- The TypeScript structural guard checks finite positive calibration, affine last-column convention, X/Y basis scale consistency and unique mapping IDs. The OpenUSD evaluation snapshot emits an empty mapping list because the isolated spike has no authoritative Smithay output topology; it must not invent a DPI.
- A deliberately incomplete CI run on commit `7a19eba` failed because the Python adapter had gained `frameMappings` before the shared fixture was updated. The fixture was aligned, and the subsequent OpenUSD run [47828430440](https://github.com/zharia/orrery-window-manager/actions/runs/47828430440) passed all 15 tests. This was a commit-ordering failure, not a remaining product-code failure.

- The latest 64-window hosted-runner observation recorded approximately 23.4 ms for stage startup/initial composition and 124,592 KiB peak process RSS. Treat this only as a repeatable Python-spike baseline; it is neither a production target nor a comparative C++/Rust result.

- The adapter dispatcher and duplicate-identity rollback tests passed OpenUSD CI [47829279242](https://github.com/zharia/orrery-window-manager/actions/runs/47829279242) with 18 tests; the follow-up run [47829335982](https://github.com/zharia/orrery-window-manager/actions/runs/47829335982) also passed 18 tests. The expanded Workspace/Window upsert and removal suite initially exposed a stale negative-test expectation after `remove-presentation` became implemented; corrected in `8c8ba54` and subsequently verified in [run 47830819054](https://github.com/zharia/orrery-window-manager/actions/runs/47830819054).

- The mutation dispatcher now checks expected revision before operation/layer validation, matching the documented conflict-before-layer decision order. OpenUSD CI [47829917617](https://github.com/zharia/orrery-window-manager/actions/runs/47829917617) passed all 18 Python tests. The TypeScript owner-ID and extreme-calibration guard changes were included in subsequent passing core CI.


### S004-01 — Node Workspace registry

- Added `apps/runtime/src/workspaces.ts` as the Node-owned canonical in-memory Workspace/window assignment service. It enforces unique Workspace, Window and surface-binding identities; one Workspace per Window; stable Context association across moves; and refusal to delete a Workspace while windows remain assigned.
- `moveWindow` changes only Workspace assignment and emits a typed domain event. `switchWorkspace` changes only the active navigation target and navigation revision; domain revision, assignments, Context membership and process lifecycle remain unchanged.
- Expected domain revisions reject stale commands. Snapshot projections are immutable. Stable presentation IDs are unique across Workspace and Window records and remain independent of their domain IDs.
- A bounded 4,096-event journal records accepted domain mutations in revision order. Navigation-only switches do not enter the journal; stale cursors receive an explicit gap and must rebuild from a snapshot.
- `createSceneProjectionMutation` converts all accepted Workspace/Window lifecycle events into typed OpenUSD mutations while requiring the scene revision separately from the Node domain revision. Window registration events carry the stable Context and opaque surface-binding identities needed for a complete projection. Transport delivery remains unwired.
- CI [47833189982](https://github.com/zharia/orrery-window-manager/actions/runs/47833189982) passed Rust and TypeScript; 27 runtime tests passed, including journal retention, ordering and cursor-gap behaviour.


### S004-01 — Node Workspace event journal

The in-memory `WorkspaceRegistry` now retains the latest 4,096 domain events and exposes `readEvents(afterRevision)`. Reads preserve revision order, reject invalid/future cursors, and signal `gap: true` when the requested cursor predates retained history; consumers must rebuild from `snapshot()` rather than silently applying an incomplete event stream. Workspace navigation changes remain outside the domain event journal. CI [47833189982](https://github.com/zharia/orrery-window-manager/actions/runs/47833189982) passed the journal and retention tests (27 runtime tests).


### S004-01 — Ordered event projection and acknowledgement coordinator

`createSceneProjectionBatch` validates that retained Workspace events are contiguous and maps Workspace creation/removal plus Window registration/unregistration/movement into ordered scene mutations using an independent USD revision. `SceneProjectionCoordinator` delivers through a `SceneMutationPort`, advances the domain cursor only after a valid acknowledgement, and stops on history gaps, scene rejection, invalid acknowledgements or ambiguous transport outcomes. It requires explicit authoritative snapshot reconciliation before resuming. The port remains abstract and fake-tested; production IPC and Runtime composition-root registration are not implemented. The coordinator tests are in the current CI run.


### S004-01 — Context attribution remains optional

- Window scene projections now omit `contextId` when process membership is not reliably attributed. The TypeScript contract and Python stage adapter both accept this; no sentinel/fabricated Context identity is introduced.
- OpenUSD CI [47833884217](https://github.com/zharia/orrery-window-manager/actions/runs/47833884217) passed 25 stage tests, including the unattributed Window case.
- The Node event journal now records full Window registration projection data (presentation ID, surface binding and optional Context). `createSceneProjectionBatch` maps contiguous Workspace/Window domain events to ordered scene mutations using an independent scene revision; history gaps require full snapshot reconciliation. Core CI [47834154049](https://github.com/zharia/orrery-window-manager/actions/runs/47834154049) has TypeScript success; Rust is still running.

- The ordered scene projection batch planner passed core CI [47834154049](https://github.com/zharia/orrery-window-manager/actions/runs/47834154049): 30 runtime tests, 30 contract tests, 22 ontology tests, Rust format/Clippy/tests and compositor build. It maps contiguous Workspace/Window event batches to sequential scene mutations and requires snapshot reconciliation on gaps.

- CI [47834154049](https://github.com/zharia/orrery-window-manager/actions/runs/47834154049) passed TypeScript and Rust for the ordered event-batch planner and Context ownership change. The new coordinator implementation is under subsequent CI.

- Coordinator CI [47835216493](https://github.com/zharia/orrery-window-manager/actions/runs/47835216493) passed TypeScript and Rust, including ordered projection, partial acknowledgement, ambiguous-outcome blocking and history-gap recovery tests. Full-snapshot projection validation has been added in the next CI run.


### S004-01 — OpenUSD domain snapshot reconciliation

The Python stage adapter now merges a Node domain projection into the existing `UsdStage`: creates missing Workspace/Window prims, removes stale managed projections, updates Context/surface-binding/Workspace identity, and preserves existing USD-owned transforms and visibility. Reparenting preserves world-space placement. Workspace and runtime layer edits are atomic; stronger user/session opinions reject with rollback. The operation returns the authoritative scene snapshot for coordinator validation. The Python service now exposes it over the shared framed Unix IPC protocol with peer-credential and private-socket checks. OpenUSD CI [47840756847](https://github.com/zharia/orrery-window-manager/actions/runs/47840756847) passed 29 Python tests plus the Node-to-OpenUSD process integration test; core CI [47840756437](https://github.com/zharia/orrery-window-manager/actions/runs/47840756437) passed Rust and TypeScript.


### S004-01 — End-to-end process boundary

`UnixSceneMutationPort` now implements the Node scene port over ORRERY's existing framed Unix IPC. `spikes/openusd-python/service.py` verifies the launching peer with `SO_PEERCRED`, enforces private socket permissions, handles protocol-v1 handshake and exposes mutation, domain reconciliation and snapshot operations. The end-to-end test confirms independent revision clocks, transform/visibility preservation through reconciliation, world placement preservation during Workspace movement and stale Window/Workspace cleanup. OpenUSD CI [47840756847](https://github.com/zharia/orrery-window-manager/actions/runs/47840756847) passed 29 Python tests and 1 Node process integration test; core CI [47840756437](https://github.com/zharia/orrery-window-manager/actions/runs/47840756437) passed Rust and TypeScript. This remains evaluation-only; production binding selection, runtime supervision, durable outbox and crash recovery are not complete.


### S004-01 — Rust OpenUSD API and serialization smoke

- Added `spikes/openusd-rust/` as a separate Cargo package using `openusd 0.9.0` and Rust 1.96.0. It is not joined to the Smithay workspace because the compositor remains on Rust 1.86.
- The initial tests cover in-memory stage creation, ORRERY prim authoring, namespaced stable-ID attributes, composed traversal and USDA save/reopen identity persistence.
- The first test run caught an invalid USD prim identifier: hyphens are not permitted in prim names. The test fixture now uses `Window_1`; the stable ORRERY identity remains a separate custom attribute.
- Rust OpenUSD workflow [47845022990](https://github.com/zharia/orrery-window-manager/actions/runs/47845022990) passed fmt, Clippy (`-D warnings`) and both tests. Core CI [47845023104](https://github.com/zharia/orrery-window-manager/actions/runs/47845023104) passed TypeScript and compositor Rust jobs.
- This is an API/serialization smoke test, not Rust/OpenUSD conformance. Next: snapshot fixture parity, composition/layer/edit-target/reparenting cases and reference-asset compatibility.


### S004-01 — wgpu native GLES backend evaluation

- Added wgpu 31 with the native `gles` backend only (plus `std` and `wgsl`) to the isolated Rust evaluation crate; Bevy is not introduced.
- CI installs Mesa EGL/GLES and runs with `LIBGL_ALWAYS_SOFTWARE=1` and `EGL_PLATFORM=surfaceless`. The probe selects `Backends::GL`, requests a fallback adapter, asserts `Backend::Gl`, creates a device and allocates a 32×32 RGBA render-target texture.
- OpenUSD/wgpu CI [47846820319](https://github.com/zharia/orrery-window-manager/actions/runs/47846820319) passed. Adapter reported: **llvmpipe (LLVM 20.1.2, 256 bits)**. The run also passed fmt, Clippy, and all three OpenUSD stage tests. Core CI [47846820149](https://github.com/zharia/orrery-window-manager/actions/runs/47846820149) passed TypeScript and compositor Rust.
- This is headless Mesa software-backend evidence only. It does not establish target-GPU behaviour, Smithay EGL context/device sharing, DMA-BUF interoperability, synchronisation, visible presentation or performance. An offscreen render-pass submission is the next test increment.


- The wgpu probe now submits an actual offscreen render pass: clear a 32×32 RGBA render target and submit the command buffer through the native GLES backend. OpenUSD/wgpu CI [47847340303](https://github.com/zharia/orrery-window-manager/actions/runs/47847340303) passed fmt, Clippy, the backend probe and all Rust tests; core CI [47847340120](https://github.com/zharia/orrery-window-manager/actions/runs/47847340120) passed TypeScript and compositor Rust. Adapter: llvmpipe (LLVM 20.1.2). No physical GPU or Smithay resource interop is claimed.


- The wgpu GLES probe now compiles WGSL, creates a render pipeline, draws a triangle into a 64×64 RGBA target, copies the image to a mapped buffer and asserts the centre pixel's red/green channels. Rust OpenUSD CI [47849138909](https://github.com/zharia/orrery-window-manager/actions/runs/47849138909) passed fmt, Clippy and all tests on llvmpipe; core CI [47849138866](https://github.com/zharia/orrery-window-manager/actions/runs/47849138866) passed TypeScript and compositor Rust. This is software-renderer evidence only; target GPU and Smithay EGL/GBM interop remain untested.


### S004-01 — typed UsdGeom and shader/readback proof

- Added `openusd-schemas 0.9.0` with `geom`; schema-aware Rust tests author standard `UsdGeomXform` translate ops, resolve the local transform and verify nested Workspace/Window local-to-world composition through `XformCache`.
- The wgpu GLES test now compiles WGSL, builds a render pipeline, draws a triangle to a 64×64 RGBA texture, maps a readback buffer and checks the centre pixel output. Mesa adapter: llvmpipe (LLVM 20.1.2), backend `Gl`.
- Rust OpenUSD CI [47850740230](https://github.com/zharia/orrery-window-manager/actions/runs/47850740230) passed fmt, Clippy, GLES draw/readback and all tests. Core CI [47850740020](https://github.com/zharia/orrery-window-manager/actions/runs/47850740020) passed TypeScript and compositor Rust.
- Hardware execution, OpenUSD reference-suite parity, DMA-BUF/EGL interoperability, explicit synchronization and Smithay presentation remain unverified.


### S004-01 — wgpu/Smithay native interop audit

- Audited wgpu 31 GLES HAL source. It exposes single-plane DMA-BUF import through `texture_from_dmabuf_fd`; the imported HAL texture can be wrapped by the high-level wgpu device. The helper requires EGL DMA-BUF import support and exact DRM allocation metadata; producer/consumer synchronization is external.
- Audited the external-current-context path. `Adapter::new_external` can wrap a current GLES context, but its adapter has no owned EGL display, while the stock DMA-BUF import helper requires one. This is not a drop-in shared-context solution.
- Identified device-selection as the key integration risk: stock wgpu EGL initialisation uses Wayland/X11 or surfaceless/default display selection, not ORRERY's selected GBM device. Same-device identity must be established before importing Smithay buffers.
- Added `docs/architecture/WGPU_SMITHAY_INTEROP_AUDIT.md`; ADR-0018 and architecture docs now link to it and reflect Rust OpenUSD + wgpu as the selected direction, with Bevy excluded from the production architecture.
- Next acceptance test: allocate one GBM BO from the Smithay-owned DRM generation, import and render to that exact allocation via wgpu, then consume/queue it through Smithay with explicit synchronization and lifetime verification. Hardware-only; current llvmpipe tests do not satisfy it.


### S004-01 — DMA-BUF API contract check and external-context safety

- Added a Linux compile-time bridge for wgpu-hal's native GLES `texture_from_dmabuf_fd` and high-level `create_texture_from_hal` wrapping path. It checks the API shape only and does not invent a DMA-BUF FD.
- Removed the exploratory `Adapter::new_external` → `Instance::create_adapter_from_hal` test because the latter's safety contract requires an adapter created from the instance's internal handle. The standalone external adapter does not establish that precondition; no unsafe integration claim is made.
- The source audit selects wgpu-owned EGL + import of the exact Smithay GBM BO as the first prototype route, conditional on proving EGL/DRM device identity. Producer/consumer synchronization and GBM BO lifetime remain explicit gates.
- Rust OpenUSD CI [47853281937](https://github.com/zharia/orrery-window-manager/actions/runs/47853281937) passed fmt, Clippy, GLES shader/readback and DMA-BUF API compile coverage. Core CI [47853282044](https://github.com/zharia/orrery-window-manager/actions/runs/47853282044) passed TypeScript and compositor Rust.
- Hardware import, target-device identity, fence hand-off and KMS presentation remain unverified.


- Added a compile-time bridge check for the native wgpu GLES HAL DMA-BUF import and high-level `Texture` wrapper. OpenUSD CI [47853281937](https://github.com/zharia/orrery-window-manager/actions/runs/47853281937) passed fmt, Clippy, the bridge API compilation, llvmpipe shader draw/readback and all Rust tests. Core CI [47853282044](https://github.com/zharia/orrery-window-manager/actions/runs/47853282044) passed compositor Rust and TypeScript. The helper deliberately does not fabricate a DMA-BUF; actual import, device matching and synchronization remain hardware-gated.


- The Mesa wgpu GLES test now asserts the normal wgpu-owned HAL adapter exposes its EGLDisplay and EGL version through `adapter_context()`. Rust CI [47854167259](https://github.com/zharia/orrery-window-manager/actions/runs/47854167259) passed all OpenUSD, UsdGeom, WGSL/readback, EGL-display and DMA-BUF API compile checks. Core CI [47854167137](https://github.com/zharia/orrery-window-manager/actions/runs/47854167137) passed TypeScript and compositor Rust. This proves EGL object availability only; it does not prove that wgpu's display selects ORRERY's DRM device.


## S004-01 renderer interop subgate — 2026-12-07

- **Status: Protocol documented; hardware implementation and run outstanding.**
- The wgpu 31 GLES source audit and compile-time DMA-BUF bridge check are complete. The software WGSL render/readback and EGL-display availability checks pass in CI.
- Added [wgpu → GBM → Smithay hardware experiment](../../docs/testing/WGPU_GBM_HARDWARE_EXPERIMENT.md), defining device identity, actual BO metadata, exact allocation import, completion/fence handling, same-BO Smithay consumption, generation/lifetime tests and evidence reporting.
- This is not a zero-copy success. No real BO import or same-allocation Smithay hand-off has been demonstrated. The next implementation must reuse the existing generation-owned `DrmResourceOwner`, reject device mismatch and fail closed if synchronization cannot be proven.


### S004-01 wgpu / GBM interop — first implementation increment (2026-12-07)

- Added `--probe-gbm-export` using the existing `ORRERY_DRM_DEVICE` selection, libseat session and generation-owned `DrmResourceOwner`.
- The owner allocates a 64×64 renderable single-plane GBM BO with conservative linear/implicit modifier candidates, exports it through Smithay `AsDmabuf`, and reports actual dimensions, fourcc, modifier, plane count, stride, offset, FD validity and node hint.
- The BO and exported DMA-BUF remain alive through reporting. The probe is opt-in and does not modeset or queue KMS presentation.
- **Software verification:** CI run [47860538208](https://github.com/zharia/orrery-window-manager/actions/runs/47860538208) passed both jobs on code commit `77b65b4f2e11a0b6d7e3b77ee727ade60155a654`: Rust formatting, Clippy with warnings denied, workspace tests and live Wayland protocol smoke checks; TypeScript build, typecheck and tests. The code path compiles and repository gates pass.
- **Hardware evidence boundary:** the physical-device command has not yet been run. No target GBM allocation/export success, wgpu import, render, synchronization, Smithay hand-off or zero-copy result is established. Next: execute the probe on the selected DRM device; then retain that exact BO, prove EGL device identity, import it into wgpu, render, establish completion, and consume it through Smithay.

### S001-02 — Local DRM acquisition diagnostics (2026-12-07)

- Added `scripts/diagnostics/drm-acquisition.sh` to collect device ownership/ACL, udev metadata, all logind sessions for the current user, seat/VT information, foreground VT, processes using the selected DRM node and optional `drm_info` output.
- The runner executes `--probe-drm` and `--probe-gbm-export` sequentially as the logged-in user, with libseat debug logging and Rust backtraces. It writes a timestamped report directory with unedited raw command logs for return and comparison.
- Added stage markers and contextual errors for libseat `session.open`, Smithay `DrmDevice::new`, DRM master acquisition and GBM device initialisation. This distinguishes device-open denial from a DRM-master conflict and later GBM failure.
- Procedure: [DRM/libseat acquisition diagnostics](../../docs/testing/DRM_ACQUISITION_DIAGNOSTICS.md).
- **Not yet verified:** these diagnostics have been committed but not run against the target workstation after this change. Physical acquisition and GBM export remain unverified until the generated report is reviewed.

### S001-02 — Simp1e Nord cursor integration (2026-12-07)

- Added the `xcursor 0.3.11` parser and theme resolver to the Rust compositor.
- The compositor now resolves the installed `Simp1e Nord` Xcursor theme (overridable with `ORRERY_CURSOR_THEME`), reads the original `left_ptr` artwork, chooses the closest nominal image size at or above 48 px, imports the RGBA pixels into the generation-owned GLES renderer, and preserves the upstream hotspot.
- The imported texture is retained by the DRM resource generation and composited by both diagnostic and mapped-client frame paths.
- If the theme is absent, a warning is logged and the procedural pointer remains as a temporary fallback. A successful theme load must be explicit in the runtime log.
- Procedure and licensing boundary: [Simp1e Nord cursor integration](../../docs/testing/SIMP1E_NORD_CURSOR.md).
- Added `scripts/install-simp1e-nord-cursor.sh`: downloads the compiled theme artifacts from the upstream GitLab `build-tag` job (not the source-code archive), unpacks nested theme archives, identifies the Nord Xcursor payload, and installs it user-locally under `~/.local/share/icons/Simp1e Nord/` without sudo. Existing installations are preserved as timestamped backups.
- The live GitLab artifact download and installation succeeded on the workstation (theme asset load confirmed in report `20261207T181505Z`). The attempted visibility workaround in commit `e3c7b4c` was incorrect: it drew the procedural diagnostic arrow unconditionally over the loaded Simp1e Nord texture, explaining why the old arrow remained visible. Commit `4cdf7b1` restores strict selection: loaded theme texture only; procedural pointer only when the theme is unavailable. Physical visibility and pointer tracking still require workstation confirmation. No passing CI run is claimed. Animated frames, semantic cursor roles, client cursor-surface requests and pointer focus/button delivery remain out of scope.


### S001-03 — Spatial input geometry foundation (2026-12-07)

- Added the compositor support-library spatial module, exported as `orrery_compositor::spatial`.
- Implemented finite world-space vectors, normalized spatial rays, validated rectangular Wayland surface planes and ray/plane intersection. A hit carries world position, ray distance, normalized UV and surface-local Wayland logical coordinates.
- Coordinate convention is explicit: right-handed Y-up world frame in metres; plane origin at the top-left; U points right and V points down; output-logical and surface-local coordinates remain distinct. Device adapters must supply calibrated world-space rays; no global DPI assumption is introduced.
- Geometry rejects non-finite/degenerate inputs, parallel rays, intersections behind the ray origin and out-of-bounds hits. Surface edges are inclusive.
- Added tests for centre mapping, inclusive edges, rotated planes, parallel/behind/out-of-bounds misses and invalid geometry.
- Architecture: [Spatial Input Model](../../docs/architecture/SPATIAL_INPUT_MODEL.md). Roadmap updated to reflect the spatial-input foundation.
- Code commits: `41cd987` (geometry), `265b97e` (support-library export). CI run [47894921469](https://github.com/zharia/orrery-window-manager/actions/runs/47894921469) failed at the Rust formatting gate; Clippy and tests were skipped. Rustfmt corrections were committed in `665fac3` and `f287c82`, including existing cursor-renderer formatting drift. Replacement CI run [47895583382](https://github.com/zharia/orrery-window-manager/actions/runs/47895583382) also failed at Rust formatting; TypeScript build, typecheck and tests passed, but Rust Clippy/tests were skipped. The remaining rustfmt differences were corrected in the follow-up spatial-module commit. Run [47896420374](https://github.com/zharia/orrery-window-manager/actions/runs/47896420374) also failed at Rust formatting; TypeScript build, typecheck and tests passed. Rustfmt output was applied to the spatial tests and Wayland generation expression. Current run [47896929565](https://github.com/zharia/orrery-window-manager/actions/runs/47896929565) checks the corrected geometry, binding registry and explicit frame-mapping conversion; do not treat them as verified until Rust formatting, Clippy and workspace tests complete.
- **Not implemented:** deriving plane geometry from OpenUSD transforms and SceneFrameMapping calibration; stable surface-to-presentation identity binding; multi-target ordering/occlusion; semantic action dispatch; hover/focus/capture state; Wayland pointer/keyboard delivery; native 3D target; physical input validation.


### S001-03 — Native surface binding identity (2026-12-07)

- Added `SurfaceBindingId` and `SurfaceBindingRegistry<T>` to the compositor support library. IDs are opaque, generation-scoped tokens with monotonically increasing per-generation sequences; removed IDs are not reused, and tokens from another generation cannot resolve.
- Each Smithay XDG toplevel receives a binding at creation. The ID is carried in `MappedToplevel` snapshots alongside the native `WlSurface` reference. Unmapping retains the binding; `toplevel_destroyed` removes it.
- Native Wayland objects remain local to the compositor. The binding token is an identity/routing value, not a durable Window/Presentation ID or authorization credential.
- The Node runtime's domain `SurfaceBindingId` is not assumed to equal this native binding token. A future Hyrx registration/acknowledgement contract must explicitly join them and reconcile disconnects.
- Added registry tests for lookup, removal, non-reuse and generation isolation.
- Architecture and roadmap updated: [Spatial Input Model](../../docs/architecture/SPATIAL_INPUT_MODEL.md).
- Code commits: `76535e7` (registry), `4c83017` (Wayland lifecycle integration). CI [47896420374](https://github.com/zharia/orrery-window-manager/actions/runs/47896420374) is in progress. Rust format, Clippy, tests and compositor smoke remain unverified.
- **Not implemented:** Hyrx registration bridge; USD snapshot ingestion; frame-mapping composition; world-plane derivation; multi-target arbitration; semantic input state; Wayland pointer/keyboard delivery.


- Added `SurfacePlane::from_frame_mapping`: consumes an explicit owner-scoped, OpenUSD Gf row-vector affine mapping from Wayland logical pixels to ORRERY world coordinates. It validates owner identity, affine form, finite values, declared units-per-metre, equal X/Y basis scale and orthogonality; derives world origin, surface axes and physical dimensions. It refuses implicit DPI and sheared/non-uniform surface calibration. The caller must supply the already-composed source-to-world mapping; this function does not query or compose USD transforms.
- Added tests for explicit physical calibration, owner mismatch, shear and scale mismatch. CI run [47896929565](https://github.com/zharia/orrery-window-manager/actions/runs/47896929565) has TypeScript build/typecheck/tests passed; Rust job is in progress.


### S001-03 — Spatial target arbitration foundation (2026-12-07)

- Added a modality-neutral `SpatialIntersection` and generic `SpatialTargetCandidate<T>` so surface hits and future native 3D intersections can enter one resolver.
- `resolve_spatial_target` deterministically selects the nearest visible candidate, breaks equal-distance ties by descending stacking order and stable target identity, ignores invalid/negative distances and non-occluding non-interactive geometry, and stops input at a visible non-interactive occluder.
- `SurfaceHit::intersection` adapts a Wayland surface-plane hit into the common intersection representation.
- Tests cover nearest-hit selection, invisible candidates, occlusion blocking, tie-breaking and invalid distances.
- Architecture and roadmap updated. This remains a pure geometry/arbitration layer: no production USD snapshot feeds it yet, and no Smithay pointer/keyboard events are emitted.
- CI run [47897125920](https://github.com/zharia/orrery-window-manager/actions/runs/47897125920) passed Rust formatting but failed Clippy because the Wayland binary imported the support library module through the wrong crate path. Corrected to `orrery_compositor::spatial` in `a37614b`; subsequent run [47897343383](https://github.com/zharia/orrery-window-manager/actions/runs/47897343383) was cancelled by a newer push during dependency installation. Run [47897529822](https://github.com/zharia/orrery-window-manager/actions/runs/47897529822) passed formatting but Clippy found the newly exposed binding ID was not yet consumed; the TypeScript suite passed. The resolver target ID now has total ordering, and frame-callback capture validates each snapshot binding against the live registry before consuming callbacks. This makes stale-snapshot rejection an actual lifecycle invariant rather than leaving the field unused. Corrected code is in [47897957219](https://github.com/zharia/orrery-window-manager/actions/runs/47897957219), currently queued; Rust verification remains outstanding.

- Additional lifecycle hardening: frame-callback capture now rejects stale/mismatched mapped-toplevel snapshots by resolving the generation-scoped binding ID and verifying that it refers to the same native `WlSurface`. This prevents retained snapshots from acting on a destroyed/replaced toplevel.


### Workspace model clarification — ADR-0019 (2026-12-07)

- Accepted Workspaces as spatial work areas in one persistent shared 3D world, not virtual desktops or visibility buckets.
- Each Workspace has a local spatial frame and a durable default camera view. Window placements are relative to the Workspace frame; optional bounds are descriptive and do not determine membership.
- Switching Workspaces means continuous camera navigation to the destination default view. All Workspaces remain in the composed scene; out-of-frustum Windows are not semantically hidden. Navigation does not change Window assignment, Context membership or process/container lifecycle.
- Durable Workspace views/arrangements belong to the Workspace scene layer; active navigation target and in-flight camera pose belong to transient session state. Interrupted transitions start from the current interpolated camera pose.
- Updated ADR-0017, ADR-0001, OpenUSD prim schema, architecture, system specification, spatial-input model, ontology, README, M004 delivery plan and testing strategy. Ontology version advanced to 1.0.1 without changing Workspace/Window identity or relationship cardinality.
- **Implementation boundary at decision time:** the Node registry tracked active Workspace and a separate navigation revision; camera views and interpolation were not yet implemented. The subsequent S004-02 increment below now adds the v2 default-view contract and Python evaluation camera prim. Continuous, interruptible navigation and production renderer integration remain outstanding.


### S004-02 foundation — Workspace default camera contract (2026-12-07)

- Added `SceneWorkspaceView` to the scene contract: Workspace-local camera transform, perspective/orthographic projection, focal length, horizontal/vertical aperture and near/far clipping range.
- Added the explicit `workspace-local` coordinate frame to the scene convention. The default initial view is a perspective camera at Workspace-local Z=5m, looking down local -Z, with 50mm focal length, 36×24mm aperture and 0.1–10,000m clipping range. These are baseline defaults, not a locked user-facing camera policy.
- Workspace creation projection now includes this default view. The OpenUSD Python evaluation adapter authors a durable `UsdGeomCamera` under `Workspace/Views/Default`, records the current camera scene address in Workspace custom data, validates camera properties and emits the composed view in snapshots. Domain snapshot reconciliation preserves existing USD camera opinions.
- Scene snapshot schema advanced from v1 to v2 because `workspaceFrame` and required `defaultView` are breaking additions. `SceneDomainProjection` remains v1 because its identity/assignment contract did not change. The shared fixture was renamed to `openusd-scene-v2.json`; the evaluation IPC snapshot envelope now declares version 2.
- Camera pose validation now additionally requires a rigid affine transform: finite values, affine final column, orthonormal basis and positive determinant. Scale, shear and reflection are rejected in both TypeScript and the Python adapter. The Python adapter revalidates the composed camera snapshot before publishing it and rejects persisted stage metadata with an unsupported scene contract version.
- Tests added for camera optics, transform, durable Workspace-layer ownership, Workspace projection defaults and non-rigid camera rejection. Earlier camera CI runs encountered GitHub Actions `startup_failure` before jobs were created. Follow-up runs [47900794351](https://github.com/zharia/orrery-window-manager/actions/runs/47900794351) and [47900902194](https://github.com/zharia/orrery-window-manager/actions/runs/47900902194) remain queued; the latest persisted-version guard commit has not yet acquired a workflow run. No test pass is claimed.
- **Still outstanding:** production OpenUSD adapter parity, actual Workspace placement/layout, region bounds, camera pose authoring/editing APIs, session-layer active camera and in-flight navigation state, continuous/interruptible camera interpolation, reduced-motion behaviour, renderer integration and live hardware validation.
- Architecture: [ADR-0019](../../docs/decisions/ADR-0019-spatial-workspaces-and-continuous-navigation.md), [OpenUSD Scene Service](../../docs/architecture/OPENUSD_SCENE_SERVICE.md), [OpenUSD Prim Schema](../../docs/architecture/OPENUSD_PRIM_SCHEMA.md).


### S004-03 foundation — deterministic camera transition primitive (2026-12-07)

- Added `rust/compositor/src/navigation.rs` and exported it from the compositor support library.
- `UnitQuaternion` normalises orientation, composes rotations, rotates vectors and performs shortest-arc slerp. OpenUSD Gf row-vector matrices are transposed correctly for quaternion extraction; non-finite, non-affine, scaled, sheared and reflected camera transforms are rejected.
- `CameraPose` represents a rigid world-space camera pose and composes a Workspace-local camera view with its Workspace parent pose.
- `CameraTransition` is clock-agnostic and deterministic: position follows smoothstep easing, orientation follows quaternion slerp, frame deltas advance it, and retargeting starts from the current interpolated pose. Invalid durations and frame deltas reject.
- Unit tests cover endpoints, midpoint interpolation, retarget positional continuity, antipodal quaternion equivalence, OpenUSD row-vector decoding, Workspace-local composition, invalid transforms/durations and revalidation of publicly constructible quaternion values.
- Added `WorkspaceNavigationController`: it accepts a syntactically validated destination Workspace ID, strictly increasing Node navigation revision and already-composed world camera pose; it tracks active destination and transient camera movement, rejects malformed or oversized IDs, non-safe/stale revisions and invalid durations, supports immediate zero-duration reduced-motion navigation and retargets from the current interpolated pose.
- Controller tests cover initial movement, completion, interruption continuity, stale revision rejection, malformed IDs, invalid frame deltas, and immediate reduced-motion supersession.
- **Not yet integrated:** connection to the live `WorkspaceRegistry` switch command, Hyrx delivery, persisted/recoverable active and in-flight camera session state, renderer frame loop, camera use in hit testing, user-configurable transition policy and hardware validation. Retargeting preserves pose but currently restarts the smoothstep velocity profile; velocity continuity remains open.
- CI verification is pending. Recent Actions runs have repeatedly failed to start before job creation or remain queued; no Rust/TypeScript/Python test pass is claimed for this increment.


## Spatial index and volumetric environment direction — ADR-0020 (2026-12-07)

- Added [ADR-0020 — Spatial Indexing and Volumetric Fields](../../docs/decisions/ADR-0020-spatial-indexing-and-volumetric-fields.md) and [Spatial Index and Volumetric Fields architecture](../../docs/architecture/SPATIAL_INDEX_AND_VOLUMETRIC_FIELDS.md).
- Reaffirmed OpenUSD as canonical composed scene description. Spatial indexes and OpenVDB grids are derived, revisioned, rebuildable representations; stable ORRERY IDs remain authoritative, never USD paths or voxel coordinates.
- Separated query workloads: BVH/R-tree candidates for discrete object bounds and broad phase; OpenVDB PointIndexGrid/PointDataGrid candidates for point/landmark queries; OpenVDB sparse grids for volumetric density, occupancy and level-set fields. Selection remains benchmark-gated.
- Added explicit support direction for clouds, smoke, fog, dust and mist as optional scene content. OpenUSD describes placement/assets/material parameters; OpenVDB stores sparse sampled fields; Presentation Engine performs sampling, compositing and rendering. NanoVDB remains an optional GPU evaluation candidate.
- Initial volumetric target is bounded precomputed asset playback, not real-time simulation. Asset limits, coordinate transforms, scene/index revisions, asynchronous loading, LOD/streaming and 2D fallback are required.
- Expanded M007 from three to five sprints: S007-04 Spatial Indexing and Scene-Derived Queries; S007-05 Sparse Volumes and Volumetric Presentation. No OpenVDB production dependency or runtime integration has been added. M007 remains planned; benchmark, plugin interoperability, wgpu rendering and hardware gates are outstanding.
- Documentation-only change; no code or tests changed in this increment.


## S007-04 spatial-index contract baseline (2026-12-07)

- Added technology-neutral CPU reference primitives in `rust/compositor/src/spatial.rs`: validated finite AABBs, stable-ID bounds records, immutable scene-revision/index-generation snapshots, deterministic AABB range lookup, bounded ray/AABB queries, six-plane frustum broad-phase queries and a separate stable-ID nearest-point snapshot.
- Snapshot construction rejects empty, padded, oversized and duplicate entity IDs. Query calls require the expected scene revision; stale requests fail closed. Ray hits are ordered by distance and stable entity ID.
- This is a linear-scan correctness baseline, not a BVH/R-tree and not evidence that OpenVDB is faster. It deliberately introduces no OpenVDB, OpenUSD or C++ dependency.
- Added unit tests for inclusive AABB overlap, malformed bounds, snapshot validation, deterministic lookup/order, stale-revision rejection, ray distance ordering, parallel ray axes, rays originating inside bounds, frustum rejection, invalid frustum planes, nearest-point distance ordering, deterministic ties and invalid point/query inputs.
- Outstanding: execute Rust formatting/Clippy/tests in CI; measure update/build/query costs against BVH/R-tree/OpenVDB candidates; implement off-thread build and atomic snapshot publication; connect the extractor to composed OpenUSD snapshots. No native OpenVDB integration.

- Added dependency-free Rust benchmark executable at `rust/compositor/benches/spatial_baseline.rs`; run with `cargo bench --manifest-path rust/Cargo.toml -p orrery-compositor --bench spatial_baseline`. It reports average nanoseconds/query and observed result counts for AABB, ray, frustum and nearest-point workloads at 100/1,000/10,000 records. It is a local diagnostic baseline, not yet a CI performance gate.


## S007-04 transport-neutral spatial contracts (2026-12-07)

- Added `packages/contracts/src/spatial.ts` and exported its types/validators from `@orrery/contracts`.
- Snapshot descriptors carry scene ID/revision, index generation, canonical world frame and units, completeness, and entity/point/volume counts.
- Query envelopes are revision/generation-bound and support AABB range, ray, frustum and nearest-point operations. Responses expose stable entity IDs and bounded metre distances only; stale responses cannot carry matches.
- Added contract tests for snapshot completeness, coordinate-frame constraints, AABB ordering, unit ray/frustum planes, bounded limits, expected revision/generation and stale/duplicate result rejection.
- These are transport-neutral contracts only. Hyrx transport wiring, OpenUSD extraction and asynchronous index-service publication remain outstanding.


## OpenUSD stage v2 parity correction (2026-12-07)

- The OpenUSD evaluation workflow exposed stale Python stage output (contractVersion 1) and v2 Workspace mutation fixtures that omitted the now-required default camera view.
- Updated the isolated Python stage snapshot to emit contractVersion 2 and the existing `frameMappings` collection, updated valid mutation fixtures with the canonical Workspace default view, and normalised single-precision USD clipping values to six decimal places for deterministic JSON parity.
- The OpenUSD stage unit suite then passed in run 80 through the scene snapshot test; the subsequent Node build in that run exposed a TypeScript narrowing error in the new spatial AABB contract validator. That validator has been corrected; run 81 is the current verification attempt.


- The OpenUSD evaluation's Node/Python IPC test then exposed a stale `snapshotVersion: 1` on `scene.get-snapshot`; the Node adapter correctly requires v2. The Python service now advertises snapshotVersion 2 for both snapshot query paths. Verification run 83 had passed Python stage tests, stage benchmark and Node build before this final envelope correction; run 84 is pending.


## S007-04 verification notes

- CI run 657: TypeScript build, typecheck and tests passed. Rust formatting and Clippy passed; the Rust unit suite exposed an existing rotated-surface fixture whose ray direction was parallel to the plane normal. Corrected the test ray to point along the rotated plane normal; run 659 is the current full verification.
- The CI workflow now executes the diagnostic spatial benchmark after Rust tests, so successful runs emit the CPU baseline measurements directly in the Rust job log. No performance threshold is imposed yet.

## S007-04 verification and extraction gate update (2026-12-07)

- Corrected the spatial benchmark's rustfmt indentation after CI run 660 caught the formatting drift. The correction is in commit `33b8dbd`; the benchmark dataset refinement remains intact.
- CI run [47912776005](https://github.com/zharia/orrery-window-manager/actions/runs/47912776005) passed both jobs: Rust formatting, Clippy (`-D warnings`), all Rust workspace tests, the spatial benchmark, compositor build, and live Wayland globals/XDG/SHM lifecycle smoke; TypeScript build, typecheck and tests also passed.
- Rust test suites reported 55 and 46 passing tests respectively, with no failures.
- Diagnostic linear-scan baseline from the CI runner (500 iterations/query; nanoseconds/query):

| Query | 100 records | 1,000 records | 10,000 records |
|---|---:|---:|---:|
| AABB range | 110 | 1,030 | 8,884 |
| Ray | 975 | 9,946 | 97,359 |
| Frustum | 613 | 5,183 | 45,979 |
| Nearest points | 2,300 | 25,436 | 430,735 |

- These figures are an initial runner-specific reference, not a performance claim or acceptance threshold. The implementation is a linear scan; nearest-point selection is notably more expensive at 10,000 records. A spatial acceleration candidate must be compared using identical distributions, query selectivity, build/update cost and memory accounting.
- A further inspection of the OpenUSD v2 snapshot contract found that it does not yet provide sufficient geometry inputs for a correct scene extractor: nodes contain transforms and visibility, not bounds or surface dimensions; the stage spike emits no frame mappings; Window prims are Xforms, not boundable geometry. Documented the required source-specific extraction rules and the gate against guessed extents in [Spatial Index and Volumetric Fields](../../docs/architecture/SPATIAL_INDEX_AND_VOLUMETRIC_FIELDS.md) (commit `24d4386`).
- Next implementation increment: establish a versioned geometry/calibration input contract and extract composed USD boundable geometry plus calibrated Wayland surface planes. Do not connect this index to input/culling/render hot paths until stable identity, world-space bounds and revision pairing are demonstrated.

## S007-04 implementation continuation

- Added an evaluation-only OpenUSD composed-bound extractor using `UsdGeom.BBoxCache`. It returns stable-ID bounds, scene revision, time code, canonical frame/units and explicit omissions; duplicate IDs fail closed. Added tests for composed transforms, rotated geometry, visibility, duplicate identity and invalid time codes. OpenUSD workflow run 85 passed the adapter/Node process boundary, but the subsequent test-import correction is included in the later commit and must be verified by the next OpenUSD workflow.
- Smithay mapped-surface snapshots now expose the root surface's committed logical size via `RendererSurfaceState::surface_size()` and a root commit revision. Root revision advances on every root commit, including commits that do not attach a new buffer. This captures viewporter destination size; no output-DPI inference is used.
- Added the TypeScript `SpatialSurfaceGeometrySnapshot` validation contract, paired with scene revision, surface binding/revision, mapping ID and positive logical dimensions.
- Added calibrated `SurfacePlane::bounds()` using all four corners, and tests for rotated planes.
- Added a thread-safe immutable snapshot publisher, now generic over linear and BVH snapshot representations. It publishes complete `Arc` generations under a short lock, rejects stale/non-increasing publication and allows readers to retain a previous generation.
- Added a median-split BVH candidate with AABB, ray and frustum queries. Tests compare its results against the linear reference on a deterministic 257-object workload. Benchmark now records build cost and compares linear/BVH query time at 100, 1,000 and 10,000 objects; query hit counts are asserted equal during the benchmark.
- Geometry caveat retained: the live snapshot currently describes the XDG root surface extent, not all subsurface descendants. Complete Window visual bounds require surface-tree aggregation or an explicit root-geometry-only policy. Do not connect the index to input/culling/render hot paths until this is resolved.
- OpenVDB remains an evaluated candidate for sparse point/volume workloads, not a dependency. S007-04 still requires R-tree and OpenVDB workload comparison, scene-delta invalidation/build cost and complete asynchronous publication integration. S007-05 volume interoperability and wgpu playback remain unimplemented; M007 is not complete.

- Follow-up: the Wayland adapter now computes a conservative root+subsurface logical rectangle from each committed `SurfaceView` destination and offset, retaining root dimensions separately. A pure aggregation test covers negative child offsets. **Known blocker:** descendant commits do not yet advance the root geometry revision; root/child revision propagation must be implemented before treating this aggregate as publication-ready.
- CI run 95 (OpenUSD stage evaluation) is running against the extractor test import correction and current adapter; CI run 682 is queued for the latest Rust/TypeScript changes. No success is claimed for the BVH/publisher/tree aggregation code until the corresponding full CI finishes.

## S007-04 and S007-05 verification update (2026-12-08)

- OpenUSD workflow run 101 passed after the stable-ID composed-bound extractor tests and the `UsdVol.Volume`/`UsdVol.OpenVDBAsset` schema round-trip test.
- TypeScript build/typecheck/tests passed on run 695 before the BVH declaration was restored; run 702 exposed that the BVH implementation had been accidentally deleted when the publisher was generalized. Restored the complete `SpatialBvhSnapshot` implementation in commit `1453b45`, preserving its tests, and removed the temporary formatter workflow after formatting. The final Rust verification must come from the current run 707 or a later run; earlier Rust run 702 is not a valid pass.
- OpenVDB evaluation run 8 passed (10k points, density/level-set round trip, CPU depth-clipped raymarch). It reported 2.10 ms build, 8.63 µs linear query and 9.35 µs OpenVDB query; 109/109 hit parity. The 10k point index is not faster than linear for this workload. Workflow runs 9/10 are measuring 100k and current latest.
- Added volume asset descriptor validation (resolver URI, content hash, field metadata, world bounds, affine index-to-world transform, voxel scale) and an OpenUSD volume-field relationship fixture. Production asset resolver, memory budgets, async loading/streaming and wgpu volume renderer remain outstanding.
- BVH/Rust current verification is pending; do not mark M007 complete. M007 remains in progress with S007-04/S007-05 renderer and integration gates open.

- CI run 714 passed after the BVH implementation was restored, Clippy's `len_without_is_empty` gate was fixed, and the 100k benchmark was added: Rust fmt, Clippy, tests (59 + 47), benchmark, compositor build, and live Wayland/XDG/SHM smoke; TypeScript build/typecheck/tests also passed.
- 100k median-BVH benchmark: build 123.56 ms vs linear snapshot 8.90 ms; AABB 357.38 µs vs 148.82 µs linear; ray 0.793 µs vs 1.319 ms linear; frustum 2.821 ms vs 643.65 µs linear. Query hit parity passed. Keep linear for AABB/frustum, consider BVH only for ray queries; next test an R-tree or SAH/packed hierarchy.
- OpenVDB evaluation run 10 passed at 10k and 100k. At 100k: build 2.32 ms, linear radial query 171.42 µs, OpenVDB 10.24 µs, exact 112/112 hits. At 10k, OpenVDB query is slower than linear. The point-index crossover is workload-specific and does not replace the AABB structure.
- Volume prototype run: sparse density/level-set file round-trip and 96×96 depth-clipped CPU raymarch passed. This is not the production wgpu volume renderer; asset resolver, budgets, async loading/streaming, renderer integration and physical GPU tests remain open.


## S007-04 / S007-05 final evaluation slice

- CI run 721 passed after the bounded background BVH builder was added: Rust fmt, Clippy, 61 Rust tests, benchmark, compositor build and live Wayland/XDG/SHM lifecycle; TypeScript build/typecheck/tests also passed.
- The builder accepts a bounded queue with non-blocking submission, performs BVH construction off-thread and atomically publishes complete generations. It is not yet connected to live scene deltas or a compositor query service.
- Final BVH benchmark at 100k: build 76.21 ms vs linear 6.71 ms; AABB 182.30 µs vs linear 250.24 µs; ray 0.548 µs vs linear 939.59 µs; frustum 1.829 ms vs linear 500.37 µs. Results are runner-specific. AABB savings need ~1,020 repeated queries to amortise build cost; ray savings need ~74. Keep BVH ray-focused and benchmark a packed R-tree/SAH candidate for AABB/frustum.
- OpenVDB workflow run 12 passed: point-index parity at 10k/100k; sparse cloud, smoke, fog and level-set grids persisted/reloaded; three depth-clipped CPU raymarch profiles produced nonzero output. Latest 100k OpenVDB query 10.06 µs vs linear 107.65 µs; build 3.88 ms; 112/112 hits.
- **M007 remains in progress.** Production scene-delta feed, live geometry-to-index join, query service integration, OpenVDB asset resolver/budgets/streaming, wgpu volume rendering and physical GPU verification are not complete.


### M007 — revision-coherent scene-feed increment (2026-12-08)

- Added `packages/contracts/src/spatial-scene-feed.ts`: complete replacement snapshots carry scene identity/revision, monotonic feed sequence, stable entity IDs, canonical metre-space AABBs, visibility and optional generation-scoped Wayland binding/surface revision/calibration mapping references.
- Added Node contract tests for valid feeds, incomplete snapshots, unsafe sequence/revision values, duplicate entity IDs, duplicate surface bindings, malformed bounds and invalid surface revisions.
- Exported the contract from `@orrery/contracts` and documented the adapter join requirements in `docs/architecture/SPATIAL_INDEX_AND_VOLUMETRIC_FIELDS.md`.
- Important boundary: the structural validator does not itself prove that a surface geometry snapshot and calibration mapping belong to the same scene revision/binding. The future adapter must perform that cross-document join before enqueueing a spatial rebuild.
- **Verification pending:** GitHub Actions did not return a workflow run associated with the documentation commit at the time of this update. Do not treat this increment as CI-verified yet.
- **Still outstanding:** implement and test the cross-document join/scene-delta adapter, connect OpenUSD and Smithay feeds, enqueue immutable records into the bounded background builder, and publish queryable generations to a service.


- Follow-on adapter gate: `isSpatialSceneFeedConsistent` now joins the feed to the exact `SceneSnapshot`, confirms each live surface binding belongs to a composed Window node, verifies mapping ownership/source frame, and pairs committed geometry by scene revision, mapping ID and surface revision. Tests cover stale scene, wrong mapping owner, stale surface commit and missing Window binding.
- CI remains unverified for this new contract increment; the GitHub Actions connector returned no workflow run/status for the new commits. Run the normal repository CI before merging or relying on the contract.


### M007 — immutable native build hand-off (2026-12-08)

- Added `createSpatialSceneIndexBuildInput` to convert only a cross-document-consistent feed into native builder input.
- Uses the feed sequence as the index generation; carries the exact scene ID/revision; copies stable IDs and canonical metre-space AABBs; excludes invisible entities from the active presentation broad phase while leaving them in OpenUSD.
- Deep-freezes the hand-off object, record list, records and coordinate tuples. A failed revision/mapping/surface join returns `undefined`, so callers cannot accidentally enqueue partial or stale input.
- Added tests for deterministic conversion, visibility filtering, stale-feed rejection and frozen ownership.
- **Verification pending:** no GitHub Actions run/status is exposed for the commits made through the GitHub connector. The TypeScript contract suite must run in repository CI before treating this increment as verified.
- **Still outstanding:** implement the concrete Node-to-Rust hand-off and lifecycle/generation scope; wire the OpenUSD and Smithay producers; enqueue into the bounded worker; expose the published BVH through a production query service.


### M007 — versioned native spatial-build request (2026-12-08)

- Added a deterministic JSON envelope for spatial.index.build protocol version 1. It preserves scene identity/revision and feed-derived index generation alongside the complete visible AABB record set.
- Added boundary validation for protocol version, stable IDs, unique records, finite ordered bounds, positive safe-integer generation and a 1,000,000-record request ceiling; tests cover round-trip serialization and malformed/duplicate/oversized requests.
- Not a transport integration: no Rust JSON decoder or IPC/Hyrx endpoint has been connected. The Rust publisher still lacks sceneId metadata and its generation ordering is only valid within one publisher/session lifetime. Cross-scene multiplexing and restart semantics remain explicit blockers.
- Verification is pending; no CI pass is claimed for this increment.


### M007 — scene-scoped BVH publication (2026-12-08)

- Rust SpatialBvhSnapshot now carries optional stable scene identity; scene-scoped construction validates identity and the publisher rejects cross-scene generation replacement.
- The bounded worker carries scene identity through its owned request; tests cover direct publisher rejection and worker-level cross-scene rejection while preserving the previously published snapshot.
- Legacy unscoped APIs remain for compatibility; production callers must use the scene-scoped path. Session restart/epoch semantics and the Node-to-Rust transport remain outstanding.
- CI was triggered for the preceding Rust change; the subsequent worker test commit is awaiting its own verification. No pass is claimed yet.


### M007 — scene-aware BVH query gates (2026-12-08)

- Added scene-and-revision checked AABB, frustum and ray query entry points to scene-scoped BVH snapshots. A query against another scene fails closed even when its numeric scene revision is identical.
- Added regression coverage for same-revision cross-scene rejection. Revision-only query APIs remain for legacy single-scene callers; production multi-scene query routing must use the scene-aware methods.
- Verification remains in CI; no pass claimed at this commit.


### M007 — Rust formatting correction (2026-12-08)

- The first Rust CI attempt reached the formatting gate and failed only because rustfmt required layout/import ordering changes in the new code and tests; Clippy and Rust tests were skipped by the workflow after that gate.
- Applied the exact formatting changes reported by the runner. A fresh CI run is required to verify formatting, Clippy and the full Rust test suite. The TypeScript workspace passed build, typecheck and tests in run 736.


### M007 — typed native spatial build admission (2026-12-08)

- Added Rust `SpatialSceneIndexBuildRequest` and wire-record types matching the versioned Node envelope. Admission validates scene/entity IDs, generation, record ceiling, finite ordered bounds and duplicate IDs before work reaches the bounded BVH builder.
- Added `SpatialBvhBuildWorker::submit_request`, a non-blocking admission path returning an asynchronous build/publication result, plus tests for conversion, invalid bounds, duplicate IDs, invalid generation and successful scene-scoped publication.
- Architecture audit confirms ADR-0001 selects Hyrx as the sole ORRERY-owned IPC substrate. The current Hyrx embedded API is Mojo; no supported Rust/Node Hyrx binding for this ORRERY boundary has yet been demonstrated. No parallel bespoke socket protocol will be introduced. JSON decoding and live Hyrx integration remain outstanding.
- Rust CI run 738 is in progress after the formatting correction; verification of the new native admission increment is pending.


### M007 — CI verification update (2026-12-08)

- CI run [738](https://github.com/zharia/orrery-window-manager/actions/runs/47996255838) passed after the worker-formatting correction: Rust formatting, Clippy and the Rust compositor test suite all completed successfully; the TypeScript workspace also passed build, typecheck and tests. This run covered the scene-scoped publisher/query implementation before the typed native admission model.
- CI run [739](https://github.com/zharia/orrery-window-manager/actions/runs/47996437448) is validating the typed native admission model. Its TypeScript job has passed build, typecheck and tests; the Rust job is still running, so the new Rust admission tests are not yet verified.


### M007 — native admission CI correction (2026-12-08)

- CI run 739 passed TypeScript but failed at Rust formatting; the first formatting correction missed one long return-type signature. CI run 741 confirmed the remaining diff was limited to that signature; Rust tests and Clippy were skipped by the format gate.
- Applied the exact rustfmt layout from the runner in commit `9ecaee0`. Run 742 is the next verification attempt. The typed admission Rust tests have not yet passed CI; do not treat the increment as verified until that run completes.


### M007 — native identifier parity (2026-12-08)

- Aligned Rust scene/entity ID validation with the TypeScript stable-ID grammar (ASCII alphanumeric initial character; subsequent ASCII alphanumeric, `.`, `_`, `:`, `-`; maximum 256 bytes).
- Applied validation to native request admission, scene-scoped BVH construction and the shared bounds snapshot. Added invalid-scene and invalid-entity regression tests.
- CI runs 739 and 741 failed at formatting only; run 742 was cancelled by a subsequent push before reaching the Rust gate. Run 744 is queued for the current source revision. TypeScript checks passed in those runs; Rust tests and Clippy remain unverified for the new admission code.


### M007 — native admission CI passed and HyrxMQ transport audit (2026-12-08)

- CI run [744](https://github.com/zharia/orrery-window-manager/actions/runs/47997138759) passed both jobs on commit d134f00: TypeScript build/typecheck/tests; Rust fmt, Clippy with warnings denied, all workspace tests, spatial diagnostic benchmark, compositor build and live Wayland globals/SHM/XDG lifecycle smoke. This verifies the typed native spatial admission and stable-ID parity changes.
- Corrected the prior Hyrx feasibility assessment after auditing the current HyrxMQ repository. HyrxMQ v0.0.4 has a passing external AMQP interop gate for Node amqplib, Python pika, Java and Go; the Node harness verifies publish, push delivery, acknowledgement and publisher confirms. The older interop report's initial failures are explicitly superseded by the corrected run and release sign-off.
- This makes HyrxMQ's AMQP 0-9-1 adapter a credible Node/Rust bridge candidate without introducing another ORRERY-specific socket protocol. Node amqplib interoperability is demonstrated by HyrxMQ; Rust AMQP client interoperability is not. lapin remains a candidate only.
- Recorded the proposed spatial request/reply semantics and the remaining proof gates in docs/architecture/SPATIAL_INDEX_AND_VOLUMETRIC_FIELDS.md: AMQP properties, publisher confirms, bounded prefetch, explicit application outcomes, producer epoch/idempotency, session-scoped reply queue, reconnect snapshot reconciliation and dedicated Rust I/O thread/runtime.
- HyrxMQ constraints carried into the design: single-instance/no clustering and no multiple consumers on one connection. Each consumer role requires a dedicated connection; no clustering semantics may be assumed.
- **Next:** build a minimal Rust AMQP client spike against the actual HyrxMQ broker and prove handshake, topology, publish/consume/ack, correlationId/replyTo, publisher confirms, QoS, cancellation and reconnect. Only after that gate should the Rust dependency, JSON decoder or production transport adapter be introduced. M007 remains open; no end-to-end ORRERY transport or live spatial publication is claimed.




### M007 — Rust toolchain upgrade for Lapin 4.13 (2026-12-08)

- Corrected the version/MSRV assessment against the Lapin release tags and changelog: Lapin 4.12.0 declares Rust 1.88.0; Lapin 4.13.0 declares Rust 1.89.0 (not 1.88 as previously recorded).
- Selected Lapin 4.13.0 for the forthcoming Rust AMQP spike. Its release notes include transport-relevant fixes for frame-size/buffer handling, publisher-confirm ordering and concurrent confirm waiters, reconnect limit renegotiation, and cancellation/connection-shutdown hangs. These are materially relevant to bounded delivery and reliable completion reporting.
- Upgraded `rust/rust-toolchain.toml` and the CI toolchain to Rust 1.89.0. Declared `rust-version = "1.89"` in the Rust workspace package metadata and inherited it in the compositor crate, making the MSRV explicit and Cargo-enforced.
- The dependency has deliberately **not** yet been added. Cargo.lock remains unchanged. This isolates the toolchain upgrade from AMQP implementation and ensures the existing compositor baseline is tested first.
- **Verification pending:** the complete Rust and TypeScript CI must pass on the new toolchain. Only then proceed to the isolated Lapin 4.13.0/HyrxMQ interoperability spike. No transport interoperability is claimed.

### M007 — Rust toolchain/MSRV parity guard (2026-12-08)

- Extended `scripts/check-toolchain.sh rust` to verify that the exact installed compiler matches `rust/rust-toolchain.toml`, the workspace `rust-version` matches the toolchain's major/minor version, the compositor inherits the workspace MSRV, and CI installs the same exact toolchain.
- This is a fail-fast configuration invariant for the Lapin 4.13.0 decision; it does not add Lapin, alter Cargo.lock or claim broker interoperability.
- Source commit: `b225fa9`; architecture note: `25064fe`.
- CI is triggered by the script change. The previous toolchain-upgrade CI attempt (run 745) was cancelled by subsequent pushes before verification; no Rust 1.89 baseline pass is claimed until the new run completes.

### M007 — Lapin async-runtime isolation review (2026-12-08)

- Lapin 4.13.0 defaults to Tokio but supports `smol` and `async-global-executor` as alternative, mutually exclusive runtime integrations. Consumers are async streams; deliveries require explicit acknowledgement and publisher confirms are futures enabled by confirm-select.
- ORRERY's current Rust lockfile contains none of Tokio, smol or async-global-executor. The compositor's calloop/Smithay event loop must not become the AMQP executor.
- Added an explicit spike gate to compare Tokio on a dedicated broker-I/O thread with Lapin's smol integration on a dedicated thread, including idle/loaded overhead, cancellation and orderly shutdown. No runtime selection or Lapin dependency is committed.
- References: [Lapin 4.13.0 crate documentation](https://docs.rs/lapin/4.13.0/lapin/); [4.13.0 changelog](https://docs.rs/crate/lapin/4.13.0/source/CHANGELOG.md).

- Guard correction: CI run 749 reached the Rust toolchain guard on Rust 1.89.0 but exposed an incorrect matcher for Cargo's `rust-version.workspace = true` syntax. Corrected the matcher in commit `76f915d`; the failed run did not reach fmt, Clippy or Rust tests. The corrected guard still requires a fresh full CI pass before the toolchain baseline is accepted.

### M007 — Rust 1.89 baseline verified; isolated Lapin spike added (2026-12-08)

- CI run [750](https://github.com/zharia/orrery-window-manager/actions/runs/47999549594) passed both TypeScript and Rust jobs. Rust 1.89.0 guard, rustfmt, Clippy with warnings denied, all workspace tests, spatial benchmark, compositor build and live Wayland smoke all passed. This closes the toolchain-upgrade verification gate.
- Added `spikes/lapin-interop` outside the compositor Cargo workspace. It pins Lapin 4.13.0 and async-rs 0.8.14 and provides mutually exclusive Tokio and smol compile profiles.
- Added a live broker probe for queue declaration, QoS/prefetch=1, publisher confirms, publish/consume, correlation_id/reply_to validation, explicit ack and orderly close. The probe is opt-in via `AMQP_ADDR`; no broker credentials or endpoint are committed.
- Added a separate CI job to compile both runtime profiles on Rust 1.89.0. This is compile-time API/feature validation only; it does not prove live HyrxMQ interoperability.
- The compositor dependency graph and `rust/Cargo.lock` remain unchanged. No async runtime or Lapin code enters the Smithay/calloop process yet.
- Next: resolve compile issues from the new spike CI job, then execute both profiles against HyrxMQ. After that, add a Node `amqplib` peer test using the same message properties and payload. Runtime choice must follow measurements, not preference.

- First spike CI attempt [755](https://github.com/zharia/orrery-window-manager/actions/runs/48000087422) failed before compilation because Cargo selected `amq-protocol` 10.9.0 under Lapin 4.13.0's compatible version range; 10.9.0 and its subcrates require Rust 1.91. This is transitive dependency drift, not a Lapin 4.13.0 MSRV declaration change.
- Added an exact `amq-protocol = 10.7.0` resolver constraint, matching the protocol family Lapin 4.13.0 was released against. The spike remains isolated; do not raise the compositor MSRV to 1.91 merely to accommodate an unpinned transitive upgrade. Re-run both runtime profiles and inspect the complete resolved graph.


### M007 — Lapin compile compatibility verified; broker round trip still outstanding (2026-12-08)

- CI run [758](https://github.com/zharia/orrery-window-manager/actions/runs/48000964914) passed all three jobs: TypeScript workspace, Rust compositor crate, and Lapin runtime compatibility spike.
- Both Lapin 4.13.0 runtime profiles (`runtime-tokio` and `runtime-smol`) compile successfully under Rust 1.89.0. The exact `amq-protocol = 10.7.0` constraint prevented the resolver from selecting the Rust-1.91-only 10.9 protocol family.
- The first source-level compile issue was corrected by converting the connection-close reason to `ShortString`. A second was corrected by retaining the owned correlation ID and borrowing it for comparison rather than moving from a shared properties reference.
- The probe's live path covers exclusive auto-delete queue declaration, prefetch=1, publisher confirms, publish, consume, body/correlation validation, explicit ack and connection close. These behaviours are implemented in the probe but **not yet executed against HyrxMQ**.
- Next: run both runtime profiles against a real HyrxMQ listener, then add a Node `amqplib` peer test using the same versioned request/reply envelope. Measure QoS, confirms, reconnect, cancellation, queue saturation and restart behaviour before selecting a runtime or adding a production adapter.
- The spike remains outside the compositor workspace; no Lapin dependency or async runtime has entered Smithay/calloop. The spike lockfile is still outstanding, so the resolved transitive graph is not yet fully reproducible.


### M007 — Live Lapin/HyrxMQ round trip passed (2026-12-08)

- [Live interop run 6](https://github.com/zharia/orrery-window-manager/actions/runs/48002163181) succeeded against HyrxMQ commit `1bceeaaddbcfead1af130266b3783dc3ff01691e`.
- Lapin 4.13.0 `runtime-tokio` and `runtime-smol` both completed the same real broker round trip: exclusive auto-delete queue, QoS/prefetch 1, confirm-select, publish, broker publisher confirmation `Ack(None)`, consume, body validation, `correlation_id` and `reply_to` preservation, explicit ack and connection close.
- The standalone Tokio probe now owns a Tokio runtime using `async_rs::Runtime::tokio()`. Lapin's `default_runtime()` under the Tokio feature resolves to `tokio_current()` and is not an owned runtime; calling it without an ambient Tokio context caused the first live attempt to panic. The smol profile continues to use Lapin's global smol executor.
- The live test harness stages `libflare_tls.so` into HyrxMQ's `build/` directory and starts the listener from the HyrxMQ repository root, matching the binary's runtime expectations.
- The ordinary CI run [763](https://github.com/zharia/orrery-window-manager/actions/runs/48002151852) also passed Rust compositor, TypeScript workspace and both Lapin compile profiles.
- Next: run HyrxMQ's Node `amqplib` interop script against the same broker (now added to the live workflow); then implement a contract-level Node-to-Rust spatial-index request and correlated response. Add restart recovery, queue saturation and throughput tests before selecting a production runtime or adding Lapin to the compositor.
- This closes basic Lapin/HyrxMQ compatibility only. It does not justify adding Lapin to Smithay/calloop, nor does it prove production runtime selection. The spike remains isolated outside the compositor workspace.


### M007 — Node and Rust AMQP client matrix passed (2026-12-08)

- [Live interop run 8](https://github.com/zharia/orrery-window-manager/actions/runs/48002504770) passed against HyrxMQ commit `1bceeaaddbcfead1af130266b3783dc3ff01691e`.
- Lapin 4.13.0 passed under both Tokio and smol against the live broker, including publisher confirms (`Ack(None)`), consume, exact body, `correlation_id`, `reply_to`, ack and close.
- Node `amqplib` passed HyrxMQ's existing client interop gate against that same broker process: ten published messages, publisher confirms, ten verified deliveries/acks, and mandatory unroutable publish returned with reply code 312.
- This establishes independent Node and Rust client interoperability with HyrxMQ. It does **not** yet prove the ORRERY-specific versioned spatial request/response envelope across the language boundary.
- Next: implement the application-level contract test. Node publishes `spatial.index.build` with the existing TypeScript schema; Rust deserializes into a transport DTO, validates by constructing the existing typed `SpatialSceneIndexBuildRequest`, submits it to the background BVH worker, and publishes a correlated result using AMQP `correlation_id`/`reply_to`. Then test invalid payloads, duplicate IDs, stale revisions/generations, bounded admission, broker restart and queue saturation.

### M007 — live Node/Rust spatial request/reply and bounded scene workers (2026-12-08)

- Live HyrxMQ interop run [23](https://github.com/zharia/orrery-window-manager/actions/runs/48004863466) passed against the pinned HyrxMQ listener commit `1bceeaaddbcfead1af130266b3783dc3ff01691e`.
- The run passed the dedicated spatial worker registry unit suite (38 tests total in the server binary, including per-scene publisher isolation, registry capacity rejection and invalid registry limits), Lapin Tokio and smol broker round trips, Node-to-Rust spatial request/reply, and HyrxMQ's Node `amqplib` interop harness.
- The application-level contract now proves a Node request with two entities is validated by Rust's typed `SpatialSceneIndexBuildRequest`, built by the background BVH worker and returned with matching scene/revision/generation and AMQP correlation ID. A duplicate entity ID receives a correlated `duplicate_entity_id` rejection.
- Added a bounded `SceneWorkerRegistry`: one worker/publisher per scene, eight resident scenes maximum, four queued builds per scene. Cross-scene publication remains prohibited by the existing publisher invariant. New scenes beyond capacity and saturated workers return explicit rejection codes.
- AMQP deliveries missing `reply_to` or `correlation_id` are rejected without requeue. Valid deliveries are acknowledged only after the response publish receives broker confirmation.
- Ordinary CI run [778](https://github.com/zharia/orrery-window-manager/actions/runs/48004863310) passed TypeScript build/typecheck/tests, Rust formatting, Clippy with warnings denied, all Rust workspace tests, spatial benchmark, compositor build/live Wayland smoke, and both Lapin runtime compile profiles.
- Architecture and lifecycle constraints are documented in [Spatial Index Service](../../docs/architecture/SPATIAL_INDEX_SERVICE.md). The registry has no scene eviction/close operation and is not a production daemon; the eight-scene bound is a safety limit, not a complete lifecycle policy.
- **Still outstanding:** explicit scene close/drain, session epochs, deterministic queue saturation and poison-message tests, broker restart/reconciliation, authentication/authorization and runtime metrics, full wire validation parity (malformed JSON, unknown fields, oversized payloads, invalid bounds and generation zero), persistent service operation, and production compositor query integration. M007 remains open.
- The first registry compile attempt exposed an async worker completion result-shape mismatch; corrected in commit `aa3e4fc` and verified by run 23. Do not treat the earlier failed run 22 as a current failure.

### M007 — expanded live spatial wire validation (2026-12-08)

- Live HyrxMQ interop run [25](https://github.com/zharia/orrery-window-manager/actions/runs/48005291181) passed. The server binary's 38 unit tests passed, as did the live Node-to-Rust contract and Node `amqplib` broker interop.
- The live spatial contract now verifies six cases: valid two-entity BVH build; duplicate entity rejection; inverted bounds rejection; generation-zero rejection; unsupported protocol rejection; and unknown-field rejection.
- Ordinary CI run [780](https://github.com/zharia/orrery-window-manager/actions/runs/48005291233) passed all three jobs: TypeScript workspace, Rust compositor and Lapin runtime compatibility.
- Remaining wire/lifecycle gaps: malformed raw JSON, missing AMQP properties, oversized payloads, stale-generation and regressed-revision publication outcomes, deterministic queue saturation, broker restart/reconciliation, scene close/drain, session epochs, authentication/authorization and production compositor query integration.
- The live executable remains a six-request sequential probe with prefetch=1. The registry tests prove independent per-scene workers/publishers and bounded scene admission; they do not yet prove concurrent multi-scene service throughput or a persistent daemon.

### M007 — live stale-generation and revision rejection (2026-12-08)

- Live HyrxMQ interop run [28](https://github.com/zharia/orrery-window-manager/actions/runs/48005762271) passed against the pinned broker. The server binary passed 39 unit tests; all eight Node-to-Rust spatial contract cases passed, followed by the Node `amqplib` interoperability harness.
- The live contract now confirms that an already-published generation is rejected as `non_increasing_generation`, and a higher generation with a lower scene revision is rejected as `regressed_scene_revision`. Native publisher failures are translated into stable wire error codes.
- Ordinary CI run [783](https://github.com/zharia/orrery-window-manager/actions/runs/48005762235) passed TypeScript build/typecheck/tests, Rust formatting, Clippy with warnings denied, all Rust workspace tests, spatial benchmark, compositor build/live Wayland smoke, and both Lapin runtime compile profiles.
- Remaining: malformed raw JSON, missing AMQP properties, oversized messages, deterministic queue saturation, broker restart/reconciliation, explicit scene close/drain, session epochs, authentication/authorization, metrics, persistent service operation and production compositor query integration.

### M007 — poison-message and malformed-payload handling verified (2026-12-08)

- Live HyrxMQ interop run [30](https://github.com/zharia/orrery-window-manager/actions/runs/48006304305) passed. The server binary passed 40 unit tests; the live Node/Rust contract and Node `amqplib` interoperability checks also passed.
- Malformed JSON receives a correlated `invalid_payload` response. Deliveries missing `reply_to` or `correlation_id` are rejected with `requeue=false`; the test then sends a valid sentinel request and verifies it is processed, demonstrating that the poison messages were not redelivered ahead of it.
- Added a unit test for the inclusive 64 MiB request-size boundary. This avoids allocating an oversized message through the broker; a true oversized transport test remains outstanding.
- Ordinary CI run [785](https://github.com/zharia/orrery-window-manager/actions/runs/48006304137) passed TypeScript build/typecheck/tests, Rust formatting, Clippy with warnings denied, all Rust workspace tests, spatial benchmark, compositor build/live Wayland smoke, and both Lapin runtime compile profiles.
- Remaining: deterministic worker-queue saturation, oversized-message transport behaviour, broker restart/reconciliation, explicit scene close/drain, session epochs, authentication/authorization, metrics, persistent service operation and production compositor query integration.

### M007 — scene lifecycle and protocol v2 (2026-12-08)

- The bounded registry now tracks one active `sessionEpoch` per scene. Opening the same active epoch is idempotent; a competing epoch is rejected. Every build must carry the active epoch.
- Added versioned AMQP control messages `spatial.scene.open` and `spatial.scene.close`. Close must match the active epoch, removes it from admission, retires that epoch and drains accepted worker builds before another epoch can open for the same scene.
- A scene ID may be reused only with a different epoch. Reopening with a retired epoch is rejected as `stale_session_epoch`; builds without an open session are rejected as `scene_not_open`.
- Bumped the spatial build protocol from v1 to v2. TypeScript contracts now require a valid session epoch on build envelopes and define validators for open/close control messages.
- The epoch is a positive monotonic integer. The authoritative scene owner must persist its counter; the spike remembers the latest epoch for each scene in memory, caps active scenes at eight and distinct remembered scene identities at 1,024, and refuses further new scene identities rather than growing history unboundedly. It does not yet protect against stale epochs after process restart.
- Rust unit tests cover idempotent open, conflicting active epochs, invalid IDs, close/drain, stale epoch rejection, and reopening with a new epoch while rejecting the old epoch.
- The Node live-broker probe now opens a session, builds within it, verifies stale-epoch rejection, and closes the session. The first live attempt [50](https://github.com/zharia/orrery-window-manager/actions/runs/48010232087) exposed an obsolete protocol-v1 response assertion in the Node probe; the assertion was corrected to v2 and the epoch is now checked in both success and rejection responses.
- Live HyrxMQ interop run [51](https://github.com/zharia/orrery-window-manager/actions/runs/48010608273) passed the protocol-v2 scene open/build/stale-epoch/close path, all existing malformed/invalid request cases, Lapin Tokio/smol round trips and Node `amqplib` interoperability.
- Ordinary CI run [817](https://github.com/zharia/orrery-window-manager/actions/runs/48010608247) passed all three jobs: TypeScript build/typecheck/tests, Rust formatting/Clippy/full workspace tests/compositor Wayland smoke, both Lapin runtime profiles and all 47 server/spatial tests.
- The deterministic worker backpressure test holds one build active, fills the bounded queue, and verifies the next submission receives `QueueFull`. Ordinary CI [794](https://github.com/zharia/orrery-window-manager/actions/runs/48008240795) passed the worker tests, Clippy, full Rust workspace, TypeScript and Wayland smoke.
- The broker probe now uses prefetch eight and bounded batches of at most eight spawned delivery tasks. The live Node client submits four independent scene sessions concurrently for open/build/close. Ordinary CI [820](https://github.com/zharia/orrery-window-manager/actions/runs/48011159311) passed the updated handler, all 47 server/spatial tests, Rust formatting/Clippy/full workspace, TypeScript and Wayland smoke.
- Live HyrxMQ interop [54](https://github.com/zharia/orrery-window-manager/actions/runs/48011159250) passed that eight-delivery implementation, including four independent scenes with concurrent open/build/close, all Rust runtime profiles and Node AMQP interop.
- The next refinement groups each consumed batch by scene ID in first-seen order. Deliveries for one scene execute sequentially, preserving broker order for open/build/close and generation updates; independent scene groups still run concurrently. A deterministic grouping unit test and a live same-scene open/build/close burst test have been added. CI [822](https://github.com/zharia/orrery-window-manager/actions/runs/48012514381) passed all jobs, including 48 Lapin server/spatial tests. Live run [56](https://github.com/zharia/orrery-window-manager/actions/runs/48012514423) exposed a request/reply deadlock because the first batch implementation waited for eight deliveries while the client awaited each response. The consumer was corrected to poll only immediately-ready deliveries after the first, so it flushes partial batches instead of waiting for a full batch. The correction passed CI [823](https://github.com/zharia/orrery-window-manager/actions/runs/48012894902) and live HyrxMQ [57](https://github.com/zharia/orrery-window-manager/actions/runs/48012895041). Live logs confirm `SPATIAL_SAME_SCENE_FIFO=PASS`, four-scene concurrent open/build/close, the complete spatial contract, and `NODE_INTEROP=PASS`.
- The consumer's partial-batch correction avoids waiting for a full prefetch window; this is essential for request/reply clients that publish the next request only after receiving the previous response. Same-scene messages are sequenced in delivery order within and across batches, while independent scenes remain concurrent.
- Same-scene builds are now admitted synchronously in broker order and retained in a bounded pending deque (one active plus four queued). Completion responses are flushed in admission order. `close` is a strict barrier: all earlier build responses are broker-confirmed before the worker is closed and the close response is published. Requests beyond the pending allowance receive correlated `worker_busy` rejections. Live HyrxMQ [62](https://github.com/zharia/orrery-window-manager/actions/runs/48015722354) passed the eight-build burst; strengthened live run [63](https://github.com/zharia/orrery-window-manager/actions/runs/48016200943) passed the explicit response-arrival-order assertion (`SPATIAL_SAME_SCENE_CLOSE_BARRIER=PASS`) and Node interoperability. Ordinary CI [829](https://github.com/zharia/orrery-window-manager/actions/runs/48016200997) passed all three jobs. The pending-admission boundary test was strengthened and verified by CI [830](https://github.com/zharia/orrery-window-manager/actions/runs/48016826448); live run [64](https://github.com/zharia/orrery-window-manager/actions/runs/48016826788) again passed bounded overload, strict close response ordering and Node interoperability. The worker saturation test was then expanded to hold one build active, fill all four queue slots, reject the sixth request, and verify FIFO completion. CI [831](https://github.com/zharia/orrery-window-manager/actions/runs/48017870765) passed all jobs; live run [65](https://github.com/zharia/orrery-window-manager/actions/runs/48017870707) passed the full spatial contract, same-scene bounded admission, strict close barrier and Node interoperability. A second deterministic test now drives the server's broker-admission function with synthetic Lapin deliveries and the same completion gate: it verifies one active plus four queued builds, a sixth correlated worker_busy rejection, and FIFO completion of all accepted builds. This closes the broker-adapter admission test gap without pretending to control the external broker scheduler. CI [834](https://github.com/zharia/orrery-window-manager/actions/runs/48018453998) passed all jobs with 50 spatial-server/spatial tests; live HyrxMQ [68](https://github.com/zharia/orrery-window-manager/actions/runs/48018453861) passed the full contract and Node interoperability.


- Live HyrxMQ interop run [33](https://github.com/zharia/orrery-window-manager/actions/runs/48007704724) passed the prior protocol-v1 transport and 43 server/spatial tests. It does not verify protocol v2 lifecycle.
- Remaining: confirm v2 CI and live broker tests; persist/reconcile epochs across restarts; add authorization and metrics; implement bounded concurrent broker delivery; test transport-level oversized messages and broker restart; define reader leases; integrate a production query service without blocking compositor hot paths.


### M007 — durable session recovery contract and typed fencing model (2026-12-08)

- Added ADR-0021 defining monotonic epoch reservation, stable openRequestId idempotency, restart-as-reconciliation, fail-closed store errors, and the separation between durable fencing metadata and rebuildable spatial indexes.
- Added packages/contracts/src/scene-session.ts with structural guards for open requests and persisted epoch records, plus a pure decision function for first reservation, monotonic advancement, duplicate retry, same-epoch conflict and stale epoch rejection.
- Added six contract tests. These validate the decision model only; they do not claim that persistence is atomic or durable.
- No storage engine has been selected and the current Lapin spike remains process-memory-only. The next implementation step is to integrate openRequestId into a versioned wire contract, then define and test the storage adapter interface before choosing an engine.


### M007 — session store and control protocol v3 integration (2026-12-08)

- Added the `orrery-session-store` Rust workspace crate with a storage-neutral `SceneSessionEpochStore` trait, typed record/outcome/error contracts, and a mutex-serialized in-memory adapter for tests and ephemeral development only. Rust tests cover monotonic reservation, retry idempotency, conflicts, stale epochs, invalid input, and concurrent conflicting reservations.
- Injected the store contract into the Lapin scene worker registry. Session open now reserves before activation; stale epoch, same-epoch identity conflict, and store unavailability are distinct failures. The spike still constructs the in-memory adapter by default and therefore remains restart-unsafe.
- Kept spatial-index build protocol v2 unchanged and advanced scene open/close controls to protocol v3. Open requires a stable `openRequestId`, independent of AMQP correlation ID; the response echoes it. Close does not accept an open request ID.
- Extended the live Node AMQP probe to retry the same open under a different correlation ID and to verify that a different request ID at the same epoch is rejected. Live workflow path filters now include the session-store crate.
- Verification is pending for the latest commits. Production durable storage, cross-process linearizability, startup watermark validation, and scene-feed reconciliation remain unimplemented.

### M007 — session-control v3 fencing correction and verification (2026-12-08)

- The first run after store integration exposed three registry test failures caused by checking active-session state before classifying an older epoch, and by allowing a same-epoch duplicate reservation to reopen a scene after close within the same process.
- Corrected the registry decision order: lower epochs are classified as stale even while another epoch is active; higher competing epochs remain rejected as `scene_already_open`; and an inactive scene cannot reopen an epoch already retired in that registry lifetime.
- Ordinary CI [853](https://github.com/zharia/orrery-window-manager/actions/runs/48023260948) passed all three jobs. The Lapin registry suite passed all 52 tests; Rust compositor formatting, Clippy, workspace tests and Wayland smoke passed; TypeScript build/typecheck/tests passed.
- The live Node probe was then found to contain one stale protocol-v2 close message in its ordered open/build/close burst. Corrected that message to session-control protocol v3 in commit `e15bdb7`; the live HyrxMQ run for that code and its result remain the acceptance gate.
- **Important limitation:** closed-epoch state is still volatile registry state. The session-store record currently persists the reservation watermark and request identity, not a closed/retired marker. Therefore the system does not yet prove correct recovery after a process restart that occurs *after close*. Next: extend the store state machine with atomic epoch retirement, then add store conformance and crash-boundary tests before implementing a durable adapter.

- Live HyrxMQ interop [run 48024367013](https://github.com/zharia/orrery-window-manager/actions/runs/48024367013) passed on code commit `abe59b394b1a244600316055ea5cecf219baa3d5`. All 52 server/spatial tests passed, followed by the live Node/Rust open, idempotent retry, conflicting-open, validation, malformed/poison delivery, four-scene concurrency, stale-epoch, close, same-scene FIFO, bounded-admission and strict close-barrier probes. HyrxMQ's Node client interoperability gate also passed.
- Ordinary CI [run 48024366918](https://github.com/zharia/orrery-window-manager/actions/runs/48024366918) passed all three jobs on the same commit: Rust compositor, Lapin compatibility/registry tests and TypeScript workspace.
- The live server probe now consumes all 39 request deliveries issued by the Node contract client; the previous finite count stopped before the complete expanded probe. The server remains a finite test harness, not a persistent production daemon.

### M007 — durable close/retirement semantics (2026-12-08)

- Extended `SceneSessionEpochRecord` with explicit `Reserved` and `Retired` lifecycle states and added the atomic `retire(sceneId, sessionEpoch)` store operation.
- Retirement is exact-epoch fenced: older closes cannot mutate a newer watermark; repeated retirement is idempotent; an epoch marked retired cannot be reopened with the same request token; a strictly higher epoch may supersede it.
- The registry commits retirement before removing local admission and draining the worker. Store errors fail the close operation closed rather than acknowledging an unrecorded retirement.
- Added store-level retirement tests and a registry-restart test proving that a closed epoch remains rejected when a new registry is constructed over the same store instance. This is contract-level restart simulation, not process-crash durability; the in-memory adapter remains ephemeral.
- Ordinary CI [run 48025422548](https://github.com/zharia/orrery-window-manager/actions/runs/48025422548) passed all three jobs on code commit `4e0e4e8cdb1a15328da21bff07732d206dcebe57`, including Rust formatting/Clippy/workspace tests, the TypeScript workspace, and all 53 Lapin server/spatial tests.
- Live HyrxMQ [run 48025422568](https://github.com/zharia/orrery-window-manager/actions/runs/48025422568) passed on the same commit. The live contract confirmed open retry/conflict, scene close, and FIFO/close-barrier behaviour; the eight-build burst completed with seven built and one correlated `worker_busy` response in this run. Node `amqplib` interoperability also passed. Deterministic saturation remains covered by the gated Rust tests; the live burst deliberately permits either built or worker_busy outcomes.
- A production durable adapter, reusable conformance suite, startup watermark validation and canonical scene-feed reconciliation remain outstanding.

### M007 — reusable session-store adapter contract (2026-12-08)

- Added the optional `test-support` feature and public `test_support::run_store_contract` harness. Adapter authors can run the same semantic suite against their own factory without coupling the core store crate to a backend.
- The harness verifies reserve/duplicate/conflict/stale outcomes, retirement and no-resurrection, higher-epoch advancement, record enumeration, conflicting concurrent reservations, and the race between retiring epoch N and reserving epoch N+1.
- The in-memory adapter passes the harness. The complete CI run [48026292066](https://github.com/zharia/orrery-window-manager/actions/runs/48026292066) passed Rust formatting, Clippy, workspace tests (including the conformance suite), Lapin compatibility/registry tests, and TypeScript build/typecheck/tests on commit `567b3079b82bf13f579ecc64a9f3b7310fba0f4e`.
- Live HyrxMQ run [48026292027](https://github.com/zharia/orrery-window-manager/actions/runs/48026292027) also passed on that commit, including the 53-test spatial server suite and Node/Rust contract probe.
- The next implementation increment is the durable local adapter. The core contract and reusable suite are now ready; the in-memory implementation remains explicitly non-production.

### M007 — Node-owned epoch authority contract and service logic (2026-12-08)

- Reconciled the initial Rust store spike with the governing ownership ADRs: **Node alone owns database access**. Rust must not embed SQLite/SurrealDB or open a persistence file. The production Rust spatial service will call the Node authority over Hyrx and await reserve/retire outcomes.
- Added ADR-0022 defining the Node-owned authority, Hyrx reserve/retire commands, failure semantics and deferred async Rust client. ADR-0021 and `SCENE_SESSION_STORE.md` now state that the synchronous Rust store is a test seam only.
- Added versioned transport-neutral Hyrx reserve/retire payloads and validators to `@orrery/contracts`.
- Created `@orrery/persistence` as the Node-owned repository/service package: `SceneSessionEpochRepository`, `SceneSessionEpochService`, and a single-process in-memory test adapter. Added tests for idempotency, conflict, stale epochs, retirement/no-resurrection, concurrent conflicting opens, retire-versus-advance race, and Hyrx command validation.
- The first CI run caught a stale pnpm lockfile after package creation; the workspace importer is now updated. CI [run 48027603191](https://github.com/zharia/orrery-window-manager/actions/runs/48027603191) **passed all three jobs** on commit `c7e3a29e512d15145ff0bdb6974a6ff793927086`: Rust compositor, TypeScript workspace (including the new persistence package tests), and Lapin runtime compatibility. No database backend or Hyrx transport binding is claimed yet.

- Added `runSceneSessionEpochRepositoryContract` to the Node persistence package's test support. Adapter tests can supply two independent repository connections to the same backend, exercising concurrent conflicting opens and retire-versus-advance races across connections. The in-memory adapter passes this suite.
- CI [run 48028080843](https://github.com/zharia/orrery-window-manager/actions/runs/48028080843) passed all three jobs, including the new persistence repository conformance test. The subsequent package entrypoint/export change is awaiting its own CI run.

### M007 — Hyrx service binding lifecycle seam (2026-12-08)

- Added `SceneSessionEpochHyrxBinding`, a lifecycle-managed adapter around the Node-owned `SceneSessionEpochService`. It registers the reserve/retire request handlers through a narrow `HyrxRequestReplyEndpoint` port.
- Added tests for both route registrations, typed command validation, duplicate start, partial-start rollback, rollback cleanup failure, stop attempting both routes, and subsequent cleanup retry.
- The endpoint is deliberately a port, not a fabricated Hyrx implementation. HyrxMQ documents and tests independent Node `amqplib` interoperability over AMQP 0-9-1 ([HyrxMQ README](https://github.com/zharia/HyrxMQ#hyrx--hyrxmq--semantic-messaging-substrate-and-amqp-0-9-1-broker)); Hyrx Core also has a UDS transport. What remains unproven here is an ORRERY-specific Node UDS service client and, critically, a concrete transport adapter that derives authenticated principal/Context identity from trusted peer credentials. The abstract binding is not wired into the runtime.
- Updated ADR-0022 and persistence documentation to distinguish the tested lifecycle seam from the missing concrete transport. Production service registration remains gated on actual Hyrx peer identity, request/reply correlation, deadlines, reconnect semantics and durable repository implementation.
- CI [run 48029155280](https://github.com/zharia/orrery-window-manager/actions/runs/48029155280) passed all three jobs on commit `3c793d9a9caf60601fe110fb8ac33604c5c5f180`, including the authorization tests. Subsequent commits in this increment are documentation-only.
- HyrxMQ security review: the v0.0.4 M2 plan records SASL PLAIN and per-user configure/write/read ACLs as implemented, but also records that dedicated ACL deny-path tests remain missing. The AMQP conformance surface preserves the `user_id` content property; no evidence yet proves it is checked against the authenticated publisher. Do not use that property as caller identity. The endpoint must establish a trusted principal through a verified broker/peer mechanism or a separately authenticated envelope before it accepts epoch mutations.

### M007 — SurrealKV embedded Node persistence spike (2026-12-08)

- Updated ADR-0002 with a current comparison: SurrealDB 4.x embeds in the Node process with SurrealKV; the datastore is single-process and therefore fits the Node-only persistence ownership rule. SQLite remains the narrow transactional fallback. Node 22.16's built-in `node:sqlite` remains experimental, so it is not the production default.
- Added an isolated `spikes/surrealdb-node` evaluation package pinned to `surrealdb@2.2.2`, `@surrealdb/node@3.2.0`, and `@surrealdb/node-native@4.0.2`. The prototype uses database-defined transactional functions for reserve/retire and retries transaction conflicts.
- Added a CI job on the pinned Node 22.16.0 runtime to test the file-backed SurrealKV implementation with `sync=every`, concurrent conflicting opens, retire-versus-advance, and close/reopen persistence.
- The same spike also passed inside the actual ORRERY Nix development shell on Ubuntu 24.04, using Nixpkgs Node 22.22.2. The ordinary CI gate passed on Node 22.16.0. The native addon therefore loads and executes in both environments. Full CI run [48030748508](https://github.com/zharia/orrery-window-manager/actions/runs/48030748508) passed all five jobs on commit `90fb2badd4b0797e94aa31ddab8f67fc8988b8c6`, including Rust compositor, TypeScript, Lapin, standalone SurrealKV, and SurrealKV inside the Nix devShell. The same Nix devShell gate has since passed on both x86_64 and aarch64. Native NixOS system deployment, process-kill recovery, backup/restore, cross-process lock behaviour, resource use and target-filesystem durability remain gated.
- The SurrealKV spike job **passed** in CI run [48030235009](https://github.com/zharia/orrery-window-manager/actions/runs/48030235009) on commit `1a31668e9e7d9ca624cb96b3e0f405cb6686cec4`. It verified the full listed state-machine/race/reopen test on Ubuntu 24.04 / Node 22.16.0. At the time of this update, the Rust compositor job in that same full workflow was still running; the SurrealKV job itself is complete and green.

### M007 — SurrealKV Nix devShell compatibility (2026-12-08)

- Added a dedicated CI job which installs Nix and runs the SurrealKV persistence spike inside the repository's locked flake development shell.
- The Nix gate passed on x86_64 Ubuntu using Nixpkgs Node 22.22.2; the regular spike gate passed on Node 22.16.0. The native addon successfully loaded and exercised reserve/retire concurrency and reopen persistence in both environments.
- Corrected the Nix shell status line to report its actual Node patch version and relaxed the isolated spike's Node engine constraint to the tested Node 22 LTS range (`>=22.16.0 <23`).
- The Nix development-shell gate has since passed on both x86_64 and aarch64. Native NixOS system deployment remains a separate gate.
- A follow-up multi-client test opened two independent SurrealKV engine clients against the same directory and failed during the second engine initialization with `UnexpectedConnectionError`. The spike now uses one shared Surreal client per datastore and retains concurrent-query race tests through that client. Multi-client and cross-process access are not established; the Node runtime must enforce a single shared repository instance until this limitation is resolved.

### M007 — SurrealKV Nix architecture matrix (2026-12-08)

- Extended the Nix devShell CI job to a matrix over `x86_64-linux` and `aarch64-linux`, using Ubuntu 24.04 x64 and ARM64 runners.
- Both Nix jobs passed the SurrealKV embedded engine concurrency/reopen test. This verifies native package resolution and runtime operation for both architectures declared by the project flake.
- The standalone SurrealKV job also passed on Node 22.16.0. Full workflow [48031394868](https://github.com/zharia/orrery-window-manager/actions/runs/48031394868) was still completing the Rust compositor job at the time of this log update; all SurrealKV and TypeScript/Lapin jobs were green.
- NixOS system deployment, backup/restore, resource use and power-loss/target-filesystem durability remain to be tested. Process-kill recovery has since passed.
- Added a real unclean-process recovery probe: a child Node process commits a reserved epoch and a retired epoch using `sync=every`, emits its acknowledgement, then receives `SIGKILL` without closing the datastore. A fresh process reopens the same path and verifies both acknowledged records and the no-resurrection fence. Both SurrealKV tests passed in the Ubuntu 24.04 / Node 22.16.0 job of CI run [48032438566](https://github.com/zharia/orrery-window-manager/actions/runs/48032438566). This proves recovery after process termination following acknowledgement, not power-loss durability.
- The SurrealKV evaluation job now runs the shared `@orrery/persistence` repository conformance harness. The Nix x86_64/aarch64 jobs initially failed because Corepack tried to create shims in the immutable Nix store; the workflow now invokes `corepack pnpm` directly without mutating the store. The corrected Nix x86_64 and aarch64 jobs passed in CI run [48032927549](https://github.com/zharia/orrery-window-manager/actions/runs/48032927549); the standalone Node job, shared conformance suite, SIGKILL recovery test, and TypeScript/Lapin jobs also passed. The Rust job was cancelled by a subsequent main push, so this was not a complete all-jobs green run.

### M007 — SurrealKV process-kill recovery (2026-12-08)

- Added a dedicated child-process writer that commits one reservation and one retirement, emits an acknowledgement after both commits return, then remains alive with the datastore open.
- The parent terminates it with `SIGKILL`, opens the same SurrealKV path in a fresh process, and verifies both acknowledged records, including the retired state and no-resurrection behaviour.
- The standalone Node test, shared repository conformance suite, and the same test inside both Nix architecture jobs passed in CI run [48032927549](https://github.com/zharia/orrery-window-manager/actions/runs/48032927549). The workflow's Rust job was cancelled by a later main push; the persistence-specific jobs are green.
- This demonstrates recovery after abrupt process termination after acknowledged commits. It is not a power-loss or storage-controller-cache-loss test.

### M007 — Full CI green with SurrealKV crash recovery and Nix matrix (2026-12-08)

- Full CI run [48033076706](https://github.com/zharia/orrery-window-manager/actions/runs/48033076706) completed successfully on commit `00663620cf6e563fc33c4f3abd22d7599bb14141`.
- All six jobs passed: Rust compositor (including Wayland smoke), TypeScript workspace (including the shared persistence conformance helper), Lapin compatibility, standalone SurrealKV, SurrealKV in the x86_64 Nix devShell, and SurrealKV in the aarch64 Nix devShell.
- The SurrealKV test now includes concurrent reservation/retirement races, the shared repository conformance suite, clean close/reopen, and unclean SIGKILL recovery of acknowledged reserve and retire commits.
- The embedded database remains an evaluation candidate, not yet the production adapter. Cold backup/restore has since passed; online backup consistency, NixOS system integration, power-loss behaviour, target-filesystem guarantees and resource footprint remain open gates.

### M007 — SurrealKV cold backup/restore and full CI (2026-12-08)

- Added a cold backup/restore test: close SurrealKV, copy the complete datastore directory, open the copy independently, verify reservation/retirement state, mutate the copy, then reopen the source and prove it remains unchanged.
- The standalone Node job and both x86_64/aarch64 Nix devShell jobs passed the backup/restore test, shared repository conformance suite, concurrent epoch races and SIGKILL recovery.
- Full CI run [48033348318](https://github.com/zharia/orrery-window-manager/actions/runs/48033348318) passed all six jobs on commit `cbc6882c59255cd0dd463ad387f117f6a9eae26c`: Rust compositor/Wayland smoke, TypeScript workspace, Lapin, standalone SurrealKV, Nix x86_64 SurrealKV, and Nix aarch64 SurrealKV.
- This proves clean-close filesystem copy/restore, not online backup consistency or power-loss recovery. The next persistence gates are target NixOS deployment, resource/latency measurements under representative load, online backup semantics, and filesystem-level crash/power-loss testing.

### M007 — SurrealKV diagnostic resource benchmark (2026-12-08)

- Added a repeatable benchmark for 200 scene IDs and 600 reserve/retire transactions. It records p50/p95/p99/max latency, Node process RSS before/after engine open and writes, and a per-file datastore size breakdown before/after clean close.
- Full CI run [48033886449](https://github.com/zharia/orrery-window-manager/actions/runs/48033886449) passed all six jobs on commit `6d9afbc7b4d934da965fb384645dcc6516cf0d96`, including benchmark execution on Node 22.16.0 x64 and Nix Node 22.22.2 on x86_64/aarch64.
- Initial observed p50 latency was 1.86–2.69 ms and process RSS growth about 50–52 MB. The x86_64 Nix p99 was a noisy 55.84 ms outlier. These are CI diagnostics, not target-hardware performance claims or SLOs.
- The benchmark exposed a 33,587,200-byte active WAL before close, which was flushed to a 51,111-byte SSTable after clean shutdown; reopen and record checks passed. This explains the pre/post-close directory-size change.
- The workload is only the epoch table. The unified ORRERY domain/scene workload, long-running compaction, target filesystem and whole-application RSS remain unmeasured.


### M007 — Volumetric asset contract validation (2026-12-08)

- Hardened VolumeAssetDescriptor validation: resolver-relative asset URI only; reject host paths, schemes, query/fragment, backslashes, empty segments, control characters, malformed encoding and encoded traversal/separators.
- Validated that the declared isotropic voxel size agrees with the affine grid-to-world basis and that the basis is orthogonal; rotation/translation are accepted, shear and anisotropic scale are rejected.
- Added negative and positive tests, including a rotated isotropic grid, and documented the contract/loader boundary in SPATIAL_INDEX_AND_VOLUMETRIC_FIELDS.md.
- Commits: `3156bdc`, `4e30110`, `a020163`, `d0dcf22`. CI verification pending at log entry. This does not implement a VDB loader or production volume renderer.


### M007 — SQLite-first persistence correction and CI coverage (2026-12-08)

- Updated ADR-0002, README and SQLite spike documentation to make SQLite via `better-sqlite3` the preferred persistence core. SQLite supplies its own WAL and transaction machinery; ORRERY will not implement a WAL. SurrealKV remains comparative evidence only.
- Added a dedicated CI job for the SQLite spike, including shared repository conformance across independent connections, backup API and acknowledged-commit SIGKILL recovery.
- Enabled CI pushes on `development` as well as `main`; no feature branch or PR was created.
- Remaining gates: native binding/Nix packaging, representative workload comparison, migration/backup policy, target filesystem and production adapter review. CI result pending.


### M007 / M004 — Full CI verification (2026-12-08)

- Full CI [run 48036154985](https://github.com/zharia/orrery-window-manager/actions/runs/48036154985) passed on `a71d553aad6a8a258a2214ad7e3e91d1eeaa2d15`.
- All seven jobs passed: TypeScript workspace, Rust compositor/live Wayland smoke, Lapin compatibility, SQLite persistence/recovery, SurrealKV standalone evaluation, and SurrealKV Nix x86_64/aarch64 comparison.
- SQLite prototype: independent-connection conformance, close/reopen, cold backup and SIGKILL recovery all passed. Diagnostic 200-scene/600-transaction run: p50 0.417 ms, p95 0.563 ms, p99 0.748 ms, max 2.782 ms; process RSS delta 3.70 MB. The active WAL was 2.55 MB before close and the closed database was 20 KB. Shared runner and /tmp results are not target SLOs.
- The volume descriptor build/typecheck/tests passed. No production OpenVDB loader or wgpu volume renderer is claimed.

### S007-05 — OpenVDB native bridge and CPU depth reference (2026-12-08)

- Native OpenVDB metadata inspection, opaque grid handles, scalar/batch sampling and the Rust dynamic-loader bridge are implemented as evaluation components. Handle lookup now acquires shared ownership under a short registry lock; immutable grid sampling proceeds outside it. Released tokens are not reused, and in-flight operations retain their grid.
- Native C ABI tests exercise eight concurrent readers, release races, stale-token rejection and token non-reuse. Rust integration tests exercise eight concurrent batch readers. Full CI and OpenVDB evaluation passed on `1c8415327d294d588d09d063d6d694a5c7e27cf1`.
- The CPU volume reference now consumes per-pixel opaque depth and validates full occlusion, partial integration, full-volume integration and varying depth. OpenVDB evaluation [48074234239](https://github.com/zharia/orrery-window-manager/actions/runs/48074234239) and full CI [48074234257](https://github.com/zharia/orrery-window-manager/actions/runs/48074234257) passed on `56fb51bae73890b05c035aaa7d01cf3813b59081`.
- This is not a completed sprint: actual OpenUSD/OpenVDB plugin composition, wgpu volume presentation, camera-motion integration, streaming/eviction, hardware validation and production packaging remain open.

### S007-05 — NanoVDB host representation comparison (2026-12-08)

- Added OpenVDB 10.0.1 → NanoVDB 10.0.1 conversion evaluation. 65,536 deterministic world-space samples compare trilinear values and active flags before timing; 2 warm-up + 7 measured passes, median reported.
- OpenVDB evaluation [48075986502](https://github.com/zharia/orrery-window-manager/actions/runs/48075986502) passed: 2,829,016-byte OpenVDB tree, 2,829,600-byte NanoVDB buffer, 2.775 ms conversion; 76.924 ns/sample OpenVDB vs 61.377 ns/sample NanoVDB (1.253× CPU speedup), exact active-count/checksum parity.
- This is CPU-only evidence. NanoVDB static topology, the need for a WGSL traversal port, GPU upload/memory and target hardware remain open. Full CI [48075986516](https://github.com/zharia/orrery-window-manager/actions/runs/48075986516) passed all seven jobs.

### S007-05 — PNanoVDB pointerless C reference (2026-12-08)

- Added 32-bit, bounds-checked PNanoVDB C-mode traversal over the NanoVDB buffer. The test covers embedded map inversion, root/tree lookup, accessor cache, active-mask lookup and explicit trilinear interpolation.
- OpenVDB evaluation [48076840784](https://github.com/zharia/orrery-window-manager/actions/runs/48076840784) passed 65,536-sample parity against both OpenVDB and NanoVDB C++ (1e-4 value tolerance, exact active flags). Median results: OpenVDB 48.117 ns/sample, NanoVDB 41.131, PNanoVDB pointerless C 43.175.
- This gives a portable CPU reference for WGSL translation, not a WGSL implementation. Licensing review for MPL-2.0 NanoVDB 10.0.1 headers and GPU shader parity remain open.

### S007-05 — Linear density brick atlas comparison (2026-12-08)

- Added a CPU linear-brick representation (dense brick map + contiguous float bricks), comparing 4³, 8³ and 16³ bricks. All 65,536 world-space trilinear samples are checked against OpenVDB before timing.
- OpenVDB evaluation [48077607396](https://github.com/zharia/orrery-window-manager/actions/runs/48077607396) passed. 4³: 307,284 bytes / 2.224 ms build / 40.385 ns per sample; 8³: 378,204 bytes / 2.342 ms / 40.577 ns; 16³: 491,776 bytes / 2.565 ms / 41.111 ns.
- This compact synthetic field favours 4³ bricks (about 9.2× less memory than NanoVDB, 1.54× its CPU sample throughput). Dense map spans the active bbox and may be poor for disconnected distant clusters. No GPU/WGSL result yet.

### S007-05 — WGSL brick-atlas kernel syntax gate (2026-12-08)

- Added a WGSL compute kernel for storage-buffer brick lookup and trilinear density sampling. Naga CLI 27.0.0 parses and validates the module in the OpenVDB evaluation workflow [48078326044](https://github.com/zharia/orrery-window-manager/actions/runs/48078326044).
- This is not GPU execution. wgpu device creation, buffer upload, dispatch, readback, CPU/GPU parity and target-GPU profiling remain open. Full CI [48078326093](https://github.com/zharia/orrery-window-manager/actions/runs/48078326093) passed all seven jobs.

### S007-05 — WGSL brick-atlas compute execution (2026-12-08)

- Added standalone wgpu 31 GLES compute harness using `brick_atlas.wgsl`, uploaded sparse brick-map/value storage buffers, deterministic world-space positions and CPU reference comparison.
- Rust OpenUSD evaluation [48081599023](https://github.com/zharia/orrery-window-manager/actions/runs/48081599023) passed on llvmpipe: 65,536 samples, 1,166 bricks, 8,788-byte map, 298,496-byte values, exact CPU/GPU parity (max/mean error 0.0), checksum 6146.245449244976.
- 239.193 ms dispatch/readback on llvmpipe is software-only and includes synchronization; it is not a hardware performance metric. Physical GPU and compositor integration remain unverified.
- Next: GPU raymarch and opaque-depth compositing test with deterministic image readback, followed by a physical-GPU measurement.

### S007-05 — Depth-aware WGSL volume raymarch (2026-12-08)

- Added bounded `raymarch_main` entry point to the brick-atlas shader. Front-to-back Beer–Lambert attenuation is clipped by per-pixel opaque depth and capped at 96 steps.
- Rust OpenUSD evaluation [48086087862](https://github.com/zharia/orrery-window-manager/actions/runs/48086087862) passed 36,864 rays across four 96×96 depth scenarios on llvmpipe. Maximum alpha error 1.4305115e-6; mean error 1.2183510e-7; sample-count delta 0; GPU alpha aggregates agree with CPU and recorded OpenVDB C++ reference.
- This remains a software GLES correctness fixture, not physical GPU performance or compositor integration. Perspective rays, production transfer function, RGBA target and real opaque-depth composition remain open.


### S007-06 — WGSL depth-aware volume raymarch (2026-12-08)

- Added a depth-aware raymarch entry point to the shared brick-atlas WGSL shader and executed it through wgpu 31 GLES. The shader performs sparse-brick traversal, trilinear density sampling, Beer–Lambert transmittance accumulation and opaque-depth clipping.
- Rust OpenUSD evaluation [48086087862](https://github.com/zharia/orrery-window-manager/actions/runs/48086087862) passed on Mesa llvmpipe: 36,864 rays across a 96×96 field and four depth scenarios, 63 occupied bricks, maximum GPU/CPU alpha error 1.4305e-6, mean error 1.2184e-7, and zero sample-count delta. Full CI [48086087732](https://github.com/zharia/orrery-window-manager/actions/runs/48086087732) passed.
- 195.136 ms dispatch/readback on llvmpipe includes software execution and synchronization; it is not a hardware performance metric.
- This is per-ray alpha/transmittance, not final color compositing or compositor integration.
- Next: implement premultiplied color accumulation and deterministic RGBA output, then connect live opaque depth and frame scheduling. Physical-GPU performance remains a separate gate.
