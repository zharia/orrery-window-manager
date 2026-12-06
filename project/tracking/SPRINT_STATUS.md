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
- Existing: Rust/TypeScript scaffolding, CI, Nix development shell and lockfiles.
- Outstanding: clean-checkout bootstrap validation, exact locked Rust feature/dependency validation, full format/lint/typecheck/test evidence and onboarding consistency.
- Exit evidence: clean run and CI on commit containing final bootstrap changes.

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
