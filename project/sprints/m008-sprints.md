# M008 Sprint Definitions

All sprints begin Planned. Before starting, assign owner, timebox, branch/PR and dependencies. At completion record exact commands, commit references, evidence, defects, ontology/ADR/doc changes and follow-up.

## S008-01 — Semantic Graph and Core Ontology

**Goal:** Implement typed semantic relationships and settled Workspace/Context/Environment/LaunchAttempt/ApplicationInstance distinctions.

### Work
- [ ] Graph/traversal and typed relationship contracts.
- [ ] Provenance/confidence model.
- [ ] Context schema, stable identity and persistent definition.
- [ ] LaunchAttempt record and outcome contract.
- [ ] Confirmed ApplicationInstance-to-Context association and immutable affinity.
- [ ] Active Context as default launch target, independent of focus and Workspace.
- [ ] Workspace presentation relationships independent of Context execution.
- [ ] Explicit/inferred edges and query tests.

### Acceptance
- [ ] Shared entities retain stable identity.
- [ ] Every confirmed ApplicationInstance has exactly one Context association.
- [ ] Active Context changes do not migrate running instances.
- [ ] Workspace changes do not alter execution policy or process lifecycle.
- [ ] Every managed top-level window has one Workspace assignment.
- [ ] Embedding similarity is not treated as a factual edge.

## S008-02 — Sections, Restriction and Compatibility

**Goal:** Implement analytical section operations, distinct from execution Contexts.

### Work
- [ ] Base regions/sections and explicit ViewScope/Section terminology.
- [ ] Restriction.
- [ ] Overlap compatibility.
- [ ] Conflict reporting.
- [ ] Gluing only where formal conditions are defined.

### Acceptance
- [ ] Definitions match implementation.
- [ ] Incompatible overlaps are never silently merged.
- [ ] Analytical sections/scopes are not conflated with execution Contexts.

## S008-03 — Context Supervisor and Launch Attribution

**Goal:** Implement one supervised process population per Context and truthful launch attribution.

### Work
- [ ] Versioned Context execution-policy schema limited to supported supervisor/resource settings.
- [ ] One Context Supervisor per active Context, managed by a systemd user service/scope.
- [ ] Context-owned cgroup v2 and process-descendant tracking.
- [ ] Launch application processes as supervisor descendants with the resolved Environment snapshot.
- [ ] Process-tree shutdown and supervisor recovery.
- [ ] LaunchAttempt state machine: requested, handed_off, confirmed, delegated_unattributed, failed, timed_out, unknown.
- [ ] Create ApplicationInstance only after process membership is confirmed.
- [ ] Surface/process association only where native evidence is reliable.
- [ ] Explicit unsupported-host failure if process ownership/shutdown guarantees cannot be met.
- [ ] Keep app-specific invocation semantics outside generic ORRERY contract.

### Acceptance
- [ ] Applications launched into one Context share its supervisor/process population.
- [ ] Different Contexts have distinct supervisors and cgroups.
- [ ] Active Context changes do not migrate running processes.
- [ ] Only confirmed process membership creates a Context-bound ApplicationInstance.
- [ ] Delegated/unattributed activation never receives false Context attribution.
- [ ] Supervisor shutdown terminates the Context process population deterministically.
- [ ] No per-Context namespace or sandbox claim is made.
- [ ] No universal application compatibility framework is introduced.

## S008-04 — Environment Configuration and Desktop Integration

**Goal:** Implement reusable Environment configuration and minimum ordinary Linux desktop integrations required for a usable Context.

### Work
- [ ] Versioned Environment profile schema.
- [ ] Environment-variable resolution and immutable launch snapshots.
- [ ] One Environment reference per Context; no composition or inheritance.
- [ ] Optional shared configuration directories, read-only by default.
- [ ] Secrets separate and redacted.
- [ ] Validate configuration and retain last-known-good state on invalid updates.
- [ ] Integrate minimum Wayland/session/portal/PipeWire/D-Bus behaviour for first end-to-end journey.
- [ ] Document intentionally shared host identity, namespaces, filesystem and desktop interfaces.
- [ ] Document Context as operational/lifecycle boundary, not security sandbox.

### Acceptance
- [ ] Environment may be reused across Contexts.
- [ ] Environment changes do not mutate running process environments.
- [ ] Configuration directory writes require explicit declaration.
- [ ] Secrets are not stored/displayed as ordinary plaintext configuration.
- [ ] Desktop integration uses existing Linux mechanisms where practical.
- [ ] No application capability registry, grant model or Host Capability Broker.
- [ ] UI/documentation makes the security boundary explicit.

## Milestone integration review

Record delivered/not delivered, exact tests/commands, evidence/PR, defects/follow-up and ontology/ADR/docs updated. M008 is not complete until the first two-Context end-to-end journey passes.
