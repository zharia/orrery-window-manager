# M008 Sprint Definitions

All sprints begin Planned. Before starting, assign owner, timebox, branch/PR and dependencies. At completion record exact commands, commit references, evidence, defects, ontology/ADR/doc changes and follow-up.

## S008-01 — Semantic Graph and Core Ontology

**Goal:** Implement typed semantic relationships and settled Workspace/Context/Environment/ApplicationInstance distinctions.

### Work
- [ ] Graph/traversal and typed relationship contracts.
- [ ] Provenance/confidence model.
- [ ] Context schema, stable identity and persistent definition.
- [ ] ApplicationInstance-to-Context association and immutable affinity.
- [ ] Active Context as default launch target, independent of focus and Workspace.
- [ ] Workspace presentation relationships independent of Context execution.
- [ ] Explicit/inferred edges and query tests.

### Acceptance
- [ ] Shared entities retain stable identity.
- [ ] Every ApplicationInstance has exactly one Context association.
- [ ] Active Context changes do not migrate running instances.
- [ ] Workspace changes do not alter execution policy.
- [ ] A Workspace may present instances from multiple Contexts.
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

## S008-03 — Context Execution and Launch Boundary

**Goal:** Define and implement the shared Context execution domain and a narrow, truthful Context-aware launch hand-off.

### Work
- [ ] Versioned Context execution-policy schema.
- [ ] Specify Context-scoped Linux namespace topology and intentionally shared host interfaces.
- [ ] Context Execution Manager module boundary inside Node.
- [ ] Execution-domain preparation and failure states.
- [ ] ApplicationInstance identity and immutable Context association.
- [ ] Process/surface association and truthful confirmed/unknown outcomes.
- [ ] Required isolation failure and fail-closed behaviour.
- [ ] Linux mechanism mapping and security assumptions.
- [ ] Keep app-specific invocation semantics outside generic ORRERY contract.

### Acceptance
- [ ] Context policy is canonical runtime state, independent of kernel handles.
- [ ] Applications launched into one Context share its execution domain.
- [ ] Different Contexts remain distinct under documented topology.
- [ ] Existing processes are never migrated when active Context changes.
- [ ] Launch results do not claim unverified process association.
- [ ] Required isolation failures cannot silently degrade.
- [ ] No universal application compatibility framework is introduced.

## S008-04 — Environment Configuration and Desktop Integration

**Goal:** Implement reusable Environment configuration and minimum ordinary Linux desktop integrations required for a usable Context.

### Work
- [ ] Versioned Environment profile schema.
- [ ] Environment-variable resolution and immutable launch snapshots.
- [ ] Optional shared configuration directories, read-only by default.
- [ ] Secrets separate and redacted.
- [ ] Begin with one Environment reference per Context; no inheritance.
- [ ] Validate configuration and retain last-known-good state on invalid updates.
- [ ] Integrate minimum Wayland/session/portal/PipeWire/D-Bus behaviour for first end-to-end journey.
- [ ] Document host interfaces as shared, mediated, restricted or unavailable.
- [ ] Native-boundary integration tests for implemented restrictions.

### Acceptance
- [ ] Environment may be reused across Contexts.
- [ ] Environment changes do not mutate running process environments.
- [ ] Configuration directory writes require explicit declaration.
- [ ] Secrets are not stored/displayed as ordinary plaintext configuration.
- [ ] Desktop integration uses existing Linux mechanisms where practical.
- [ ] No application capability registry, grant model or Host Capability Broker.
- [ ] Failure never silently broadens host access.

## Milestone integration review

Record delivered/not delivered, exact tests/commands, evidence/PR, defects/follow-up and ontology/ADR/docs updated. M008 is not complete until the first two-Context end-to-end journey passes.
