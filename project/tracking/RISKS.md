# Risk Register

| ID | Risk | Severity | Mitigation |
|---|---|---|---|
| R-001 | Over-engineering before usable desktop | High | Vertical slices; early end-to-end proof |
| R-002 | Rust/Node IPC becomes chatty/critical | High | Coarse commands, async events, bounded queues |
| R-003 | WebGPU unavailable in Linux host | High | M006 host spike and fallback |
| R-004 | Embedded DB packaging/recovery unsuitable | High | M011 spike and adapter boundary |
| R-005 | Ontology drift across agents | High | Canonical registry and review |
| R-006 | Transformation loses identity/provenance | Critical | Invariant tests and source-preserving views |
| R-007 | Organic layout disorients user | High | Anchors, bounded deformation, usability tests |
| R-008 | Mathematical labels exceed implementation | Medium | Formal definitions and review |
| R-009 | Persistence loses acknowledged changes | Critical | WAL semantics and crash tests |
| R-010 | Scope expands into general knowledge platform | High | Non-goals and milestone gates |

Add owner, likelihood, review date, mitigation status and trigger during active risk management.
