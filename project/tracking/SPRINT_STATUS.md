# Sprint Status

"Complete" means the bounded sprint scope exists and its defined tests/evidence pass; it does not mean the whole milestone or product journey is complete.

| Milestone | Sprint count | Status |
|---|---:|---|
| M001 | 5 | S001-01 In progress; S001-02–05 Planned |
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
- Outstanding: obtain CI result for the new checks; generate and review `flake.lock` on a Nix-capable host; evaluate `nix develop` from a clean checkout; record clean-checkout bootstrap evidence.
- Exit evidence: exact Node/pnpm/Rust checks pass; Nix flake is locked and evaluates; clean checkout bootstrap succeeds; CI passes on the resulting code commit.

### S002-01 — Runtime Shell and Typed Contracts
- Status: In progress.
- Existing: Node start/stop scaffold, workspace, base protocol envelope and ontology-derived types.
- Implemented: ordered service composition/lifecycle coordinator; serialised concurrent start/stop; reverse-order shutdown; rollback after partial startup; retryable cleanup; structured JSON logging and validated log-level configuration; command/query/event/error/snapshot protocol envelope variants with structural validation; runtime and protocol tests.
- Still outstanding: register real services; add health reporting and startup configuration boundaries; define stable command-specific payload schemas and Rust/TypeScript compatibility fixtures; verify no undocumented public `any` across the public contract surface.
- Verification: CI run 81 passed on code commit `3d8f475d`, and CI run 105 passed after logging hardening: TypeScript build/typecheck/tests and Rust toolchain/format/Clippy/tests. The runtime tests cover eight lifecycle/configuration cases; contract tests cover the five envelope variants and malformed inputs. This verifies the current scaffold, not a live compositor/runtime integration.
- Exit evidence: deterministic lifecycle tests and package build/typecheck/test; no undocumented public `any`.

### S002-02 — Compositor/Runtime IPC and Peer Identity
- Status: In progress — transport primitives implemented; end-to-end endpoint not yet wired.
- TypeScript: bounded 4-byte big-endian frame codec, strict UTF-8/JSON/envelope validation, persistent Unix-socket client, correlated acknowledgements/errors, deadlines, bounded outstanding requests/bytes, stream backpressure and no automatic command replay.
- Rust: matching incremental frame codec, 1 MiB frame bound, private socket binder (0700 parent/0600 socket), Linux SO_PEERCRED extraction and exact PID/UID/GID verification against trusted supervisor identity.
- Tests added: partial/coalesced frames, invalid/oversized frames, acknowledgement and remote error correlation, timeout execution ambiguity, bounded request queue and disconnect/no-replay behaviour; Rust codec/socket/credential tests.
- Architecture: [Compositor/Runtime IPC](../../docs/architecture/COMPOSITOR_RUNTIME_IPC.md).
- Completed in this slice: shared protocol-v1 JSONL fixtures are consumed by both Rust and TypeScript framing tests. CI run 103 passed the Rust formatting/Clippy/tests and TypeScript build/typecheck/tests on commit `f9aaab10`; CI run 105 also passed after runtime logging hardening.
- Outstanding: version handshake; non-blocking Rust listener/read/write integration with Smithay calloop; runtime process supervision; snapshot reconciliation and sequence-gap handling; real endpoint integration; command idempotency/deduplication.
- Verification: CI run 103 passed the current framing/client primitives and shared cross-language fixtures. A subsequent logging-hardening change is being verified in CI run 105. Do not treat S002-02 as complete until real Rust/Node endpoint integration and all exit evidence pass.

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
