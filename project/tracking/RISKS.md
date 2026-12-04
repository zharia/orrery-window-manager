# Risk Register

| ID | Risk | Severity | Mitigation |
|---|---|---|---|
| R-001 | Over-engineering before usable desktop | High | First end-to-end two-Context journey; strict scope admission |
| R-002 | Rust/Node IPC becomes chatty or critical | High | Coarse commands, async events, bounded queues and compositor fallback |
| R-003 | WebGPU unavailable or unsuitable on Linux host | High | M006 host spike and fallback |
| R-004 | Embedded DB packaging/recovery unsuitable | High | M011 spike and adapter boundary |
| R-005 | Ontology drift across agents | Critical | Normative ontology, ADR-0007, Architecture Closure, contradiction review and acceptance tests |
| R-006 | Transformation loses identity/provenance | Critical | Invariant tests and source-preserving views |
| R-007 | Spatial layout disorients users | High | Anchors, bounded deformation and usability tests |
| R-008 | Mathematical claims exceed implementation | Medium | Formal definitions and review |
| R-009 | Persistence loses acknowledged changes | Critical | WAL semantics and crash tests |
| R-010 | Scope expands into a general knowledge platform | High | Non-goals and milestone gates |
| R-011 | Context isolation is weakened into host process grouping | Critical | Context-owned container invariant; fail-closed requirement; ADR review; CI/documentation contradiction checks |
| R-012 | Container runtime or rootless features vary across hosts | Critical | Runtime capability probe, supported-host matrix and explicit unsupported-host failure |
| R-013 | Desktop integration exposes excessive host authority | Critical | Narrow mediation, no unrestricted host sockets/home mounts by default, threat model and native-boundary tests |
| R-014 | Container rebuild destroys user data | High | Explicit persistent/disposable storage classes and rebuild/recovery tests |
| R-015 | App launch hand-off misattributes single-instance/activated processes | High | LaunchAttempt state machine; only verified process membership creates ApplicationInstance |
| R-016 | Environment profile/source edits unexpectedly mutate running containers/processes | High | Immutable resolved specs; explicit rebuild/restart and lifecycle tests |
| R-017 | Workspace semantics imply duplicate/ambiguous native window placement | Medium | Exactly one Workspace per top-level window; explicit move; no cloning |
| R-018 | GPU/device exposure weakens isolation or breaks compatibility | High | Explicit policy, host capability validation and documented residual risk |

Add owner, likelihood, review date, mitigation status and trigger during active risk management.
