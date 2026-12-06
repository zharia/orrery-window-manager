# Risk Register

| ID | Risk | Severity | Mitigation / gate |
|---|---|---|---|
| R-001 | Over-engineering before usable desktop | High | Protect M001→M002→M003→M008→M004→M006 vertical slice |
| R-002 | Rust/Node IPC becomes chatty or critical | High | Coarse commands, async events, bounded queues and compositor fallback |
| R-003 | WebGPU unavailable/unsuitable on Linux | High | M006 host spike, WebGL/2D fallback; no mandatory WebGPU |
| R-004 | Embedded DB packaging/recovery unsuitable | High | M011 comparison and adapter boundary |
| R-005 | Ontology drift | Critical | Canonical ontology, ADR governance, generated IDs and semantic validator |
| R-006 | Transformation loses identity/provenance | Critical | Invariant/property tests and source-preserving views |
| R-007 | Spatial layout disorients users | High | Stable anchors, bounded deformation and usability tests |
| R-008 | Mathematical claims exceed implementation | Medium | Formal definitions, numerical tolerances and review |
| R-009 | Persistence loses acknowledged changes | Critical | Explicit durability ack, journal/outbox and crash/replay tests |
| R-010 | Scope expands into general knowledge platform | High | First-product journey and scope admission |
| R-011 | Context isolation weakened to host process grouping | Critical | Container-owned Context invariant, fail-closed negative tests and security review |
| R-012 | Runtime/rootless support varies by host | Critical | Capability probe, support matrix and explicit unsupported-host failure |
| R-013 | Desktop integration exposes excessive host authority | Critical | Narrow mediation, no unrestricted host sockets/home mounts, threat model |
| R-014 | Container rebuild destroys user data | High | Persistent/disposable data classes and rebuild/recovery tests |
| R-015 | Launch hand-off misattributes delegated processes | High | LaunchAttempt state machine; only verified membership creates ApplicationInstance |
| R-016 | Profile edits mutate running Contexts | High | Immutable resolved plans, source pinning and explicit adoption |
| R-017 | Window has ambiguous Workspace assignment | Medium | Exactly one Workspace per managed top-level window |
| R-018 | GPU/device exposure weakens isolation | High | Explicit device policy, capability validation and residual-risk docs |
| R-019 | Hyrx assumptions differ from implementation | Critical | M002 capability spike proves broker isolation, transport, forwarding, ack, quotas and failure |
| R-020 | Context broker compromise crosses host boundary | Critical | Host gateway derives identity from trusted provisioning; adversarial tests |
| R-021 | Terminal embedding assumed trivial | High | M006 libghostty feasibility gate; external terminal fallback |
| R-022 | Renderer identity becomes semantic identity | Critical | Stable canonical references, renderer-neutral snapshots and cross-view tests |
| R-023 | Plan/status drift implies false completion | High | Single sprint inventory, count consistency and evidence protocol |
| R-024 | Runtime restart leaves stale attribution | High | Reconcile from trusted evidence; ambiguous state remains unknown |
