# Sprint Status

"Complete" means the bounded sprint scope exists and its defined tests/evidence pass; it does not mean the whole milestone or product journey is complete.

| Milestone | Sprint count | Status |
|---|---:|---|
| M001 | 5 | S001-01 In progress; S001-02–05 Planned |
| M002 | 4 | S002-01 In progress; S002-02–04 Planned |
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
- Verified from GitHub: CI run 62 on code commit `730d432` passed both TypeScript and Rust jobs, including frozen pnpm install, build, typecheck, tests, rustfmt, clippy and cargo tests. This run predates the new toolchain-check steps and is not evidence for them.
- Lockfile review: pnpm lockfile contains SHA-512 integrity hashes. No committed `flake.lock` exists; the Nixpkgs branch input is not revision-pinned.
- Outstanding: obtain CI result for the new checks; generate and review `flake.lock` on a Nix-capable host; evaluate `nix develop` from a clean checkout; record clean-checkout bootstrap evidence.
- Exit evidence: exact Node/pnpm/Rust checks pass; Nix flake is locked and evaluates; clean checkout bootstrap succeeds; CI passes on the resulting code commit.

### S002-01 — Runtime Shell and Typed Contracts
- Status: In progress.
- Existing: Node start/stop scaffold, workspace, base protocol envelope and ontology-derived types.
- Outstanding: service composition, configuration/logging/error boundaries, graceful lifecycle tests and public contract surface.
- Exit evidence: deterministic lifecycle tests and package build/typecheck/test; no undocumented public `any`.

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
