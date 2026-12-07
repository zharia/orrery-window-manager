# Sprint Status

"Complete" means the bounded sprint scope exists and its defined tests/evidence pass; it does not mean the whole milestone or product journey is complete.

| Milestone | Sprint count | Status |
|---|---:|---|
| M001 | 5 | S001-01 In progress; S001-02 In progress; S001-03–05 Planned |
| M002 | 4 | S002-01 In progress; S002-02 In progress; S002-03/04 Planned |
| M003 | 3 | S003-01 Complete; S003-02 Complete; S003-03 Planned |
| M004 | 3 | Planned |
| M005 | 3 | Planned |
| M006 | 5 | Planned |
| M007 | 3 | Planned |
| M008 | 6 | Planned |
| M009 | 2 | Planned |
| M010 | 3 | Planned |
| M011 | 4 | Planned |
| M012 | 4 | Planned |

## Active and completed sprint evidence

### S001-01 — Repository and Toolchain Baseline
- Status: In progress.
- Existing: Rust/TypeScript scaffolding, CI, Nix development shell, Node/Rust version declarations and pnpm/Cargo lockfiles.
- Added: `scripts/check-toolchain.sh` verifies declared Node.js, pnpm and Rust versions plus rustfmt/clippy installation. CI invokes the Node/pnpm and Rust checks in their respective jobs.
- Verified from GitHub: CI run 64 on code commit `7bd29a64` passed both jobs with the new Node/pnpm and Rust toolchain checks, frozen pnpm install, build, typecheck, tests, rustfmt, clippy and cargo tests. CI run 81 also passed after the runtime/protocol changes.
- Lockfile review: pnpm lockfile contains SHA-512 integrity hashes. No committed `flake.lock` exists; the Nixpkgs branch input is not revision-pinned.
- Outstanding: generate and review `flake.lock` on a Nix-capable host; evaluate `nix develop` from a clean checkout; record clean-checkout bootstrap evidence.
- Exit evidence: exact Node/pnpm/Rust checks pass; Nix flake is locked and evaluates; clean checkout bootstrap succeeds; CI passes on the resulting code commit.

### S002-01 — Runtime Shell and Typed Contracts
- Status: In progress.
- Existing: Node start/stop scaffold, workspace, base protocol envelope and ontology-derived types.
- Implemented: ordered service composition/lifecycle coordinator; serialised concurrent start/stop; reverse-order shutdown; rollback after partial startup; retryable cleanup; structured JSON logging and validated log-level configuration; command/query/event/error/snapshot protocol envelope variants with structural validation; runtime and protocol tests.
- Still outstanding: register real services; add health reporting and startup configuration boundaries; define stable command-specific payload schemas and Rust/TypeScript compatibility fixtures; verify no undocumented public `any` across the public contract surface.
- Verification: CI run 81 passed on code commit `3d8f475d`, and CI run 105 passed after logging hardening: TypeScript build/typecheck/tests and Rust toolchain/format/Clippy/tests. The runtime tests cover eight lifecycle/configuration cases; contract tests cover the five envelope variants and malformed inputs. This verifies the current scaffold, not a live compositor/runtime integration.
- Exit evidence: deterministic lifecycle tests and package build/typecheck/test; no undocumented public `any`.

### S002-02 — Compositor/Runtime IPC and Peer Identity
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
- **Resource-owner increment:** introduced `rust/compositor/src/drm_resources.rs` with `DrmResourceOwner`, which owns the libseat session, DRM device, GBM device and selected-device identity as one resource generation. Its field order makes GBM drop before DRM and DRM before the libseat session. The selected identity keeps the configured selector path, resolved node path and transient udev `dev_t` separate; generation is explicit. The monitor now routes pause handling through this owner. This is an ownership boundary only: resource reacquisition, notifier replacement and renderer/output reconstruction remain unimplemented. The current CI workflow for this increment is running: [latest workflow](https://github.com/zharia/orrery-window-manager/actions/runs/47723036637).

### S003-01 — Canonical Ontology Registry
- Status: Complete.
- Evidence: canonical registry, schema, validator, deterministic ID/cardinality generation, governance/changelog and positive/negative tests.

### S003-02 — Semantic Record Envelopes and Identity Contracts
- Status: Complete.
- Evidence: object/relationship types, separate record/ontology identities, endpoint references, envelope guard, ADR-0016 and tests. Structural validation only.

### S003-03 — Registry-Aware Semantic and Graph Validation
- Status: Planned.
- Exit: ontology-version resolution; property/type/controlled-value validation; endpoint resolution; partial/complete graph-scope semantics; directional cardinality checks; provenance distinctions; negative/property-based tests.

## Completion protocol

For each sprint record commit, exact verification commands, CI run, integration/manual evidence, unresolved defects, ADR/ontology/documentation changes and reviewer decision. Update this file, sprint definition, index and milestone status together. Do not infer completion from an unrelated green workflow.
