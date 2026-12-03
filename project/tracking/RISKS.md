# Risk Register

| ID | Risk | Severity | Mitigation |
|---|---|---|---|
| R-001 | Over-engineering before usable desktop | High | First end-to-end two-Context journey; strict scope admission |
| R-002 | Rust/Node IPC becomes chatty or critical | High | Coarse commands, async events, bounded queues and compositor fallback |
| R-003 | WebGPU unavailable or unsuitable on Linux host | High | M006 host spike and fallback |
| R-004 | Embedded DB packaging/recovery unsuitable | High | M011 spike and adapter boundary |
| R-005 | Ontology drift across agents | High | Canonical registry, Architecture Closure and review |
| R-006 | Transformation loses identity/provenance | Critical | Invariant tests and source-preserving views |
| R-007 | Spatial layout disorients users | High | Anchors, bounded deformation and usability tests |
| R-008 | Mathematical claims exceed implementation | Medium | Formal definitions and review |
| R-009 | Persistence loses acknowledged changes | Critical | WAL semantics and crash tests |
| R-010 | Scope expands into a general knowledge platform | High | Non-goals and milestone gates |
| R-011 | Context namespace topology is underspecified or falsely claimed secure | Critical | Explicit topology, fail-closed policy and native-boundary tests |
| R-012 | App launch hand-off misattributes single-instance/activated processes | High | Truthful confirmed/unknown outcomes; app-specific contracts remain out of scope |
| R-013 | Environment edits unexpectedly mutate running process configuration | High | Immutable resolved snapshots and lifecycle tests |
| R-014 | Workspace semantics imply duplicate/ambiguous native window placement | Medium | One native surface/placement invariant; validate multi-Workspace UX |

Add owner, likelihood, review date, mitigation status and trigger during active risk management.
