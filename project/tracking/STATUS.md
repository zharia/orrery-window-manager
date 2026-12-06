# Project Status

- Overall: architecture/specification and engineering scaffold; no complete interactive compositor, Context execution service or strategic desktop has been delivered.
- Current phase: P0 — Engineering foundation.
- Current milestone: M001 — Native Compositor Foundation.
- Active sprints: S001-01 — Repository and Toolchain Baseline; S001-02 — DRM/KMS Backend Bootstrap (initial calloop source-registration smoke).
- Secondary active work: S002-01 runtime shell/contracts scaffold; S002-02 compositor/runtime IPC and peer identity.
- M003 ontology foundation: S003-01 and S003-02 complete; registry-aware semantic validation remains planned.

## Verified repository state

- Rust/Smithay dependency and opt-in DRM/GBM/libseat hardware preflight exist. The preflight now registers libseat, udev and DRM event sources with a Smithay-reexported calloop event loop and dispatches a short smoke cycle. This is not a long-running compositor; normal execution still reports that interactive Wayland operation is not wired.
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
- Scene graph is a derived presentation projection, never the canonical ontology or semantic graph.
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

- Extended the non-destructive DRM/GBM preflight to create a calloop event loop and register the libseat session notifier, udev monitor and DRM device notifier.
- The preflight performs a bounded 100 ms dispatch smoke cycle, then releases GBM/DRM resources, event-loop sources and the libseat session in dependency order. It does not modeset, page-flip or claim interactive compositor operation.
- Code commit: `bb006f98f2ec280d402863581af1b2665b4319e4`; formatting correction: `1f0f75a3e3e2878325a1434dc5e886f4c17ef580`. CI run [135](https://github.com/zharia/orrery-window-manager/actions/runs/47718542275) is pending.
- Remaining: long-lived event loop, DRM device lifecycle/hotplug, output/connector discovery and configuration, renderer initialisation, session pause/resume handling, safe shutdown and actual frame presentation. S001-02 remains in progress.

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
- Still outstanding: calloop listener/connection integration after the compositor event loop exists; runtime process supervision and peer identity refresh; snapshot reconciliation; real Rust/Node endpoint tests; command idempotency/deduplication. S002-02 remains in progress.
- CI run 103 passed the TypeScript build/typecheck/tests and Rust format/Clippy/tests, including the shared Rust/TypeScript wire fixtures. CI run 105 passed on the runtime logging-hardening changes; TypeScript build/typecheck/tests and Rust format/Clippy/tests all succeeded.
