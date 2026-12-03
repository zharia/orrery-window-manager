# M012 Sprint Definitions

All sprints begin Planned. Before starting, assign owner, timebox, branch/PR and dependencies. At completion record exact commands, commit references, evidence, defects, ontology/ADR/doc changes and follow-up.

## S012-01 Performance, Resilience and Security

**Goal:** Validate realistic load, failure behaviour and the declared Context process-supervision boundary.

### Work
- [ ] Profile frame/input, transformations/graph and rendering.
- [ ] Fault injection and mixed-output scale/refresh workloads.
- [ ] Security/dependency review.
- [ ] Validate stale-result and continuity invariants under concurrent load.
- [ ] Instrument scene build/layout/visibility/paging and resource residency.
- [ ] Benchmark dense scenes and multi-view workloads.
- [ ] Inject CPU/GPU allocation failures and device/resource loss where host permits.
- [ ] Verify deferred GPU retirement and safe lower-LOD fallback.
- [ ] Test Context Supervisor lifecycle, descendant tracking, cgroup membership and shutdown.
- [ ] Test optional resource limits separately from access-control mechanisms.
- [ ] Verify documented host namespace/session sharing and absence of unsupported sandbox claims.
- [ ] Validate Wayland, portal, D-Bus, PipeWire and clipboard integration on supported hosts.

### Acceptance
- [ ] Workloads and percentiles documented.
- [ ] Critical failures pass.
- [ ] No database/Node dependency in compositor frame paths.
- [ ] Output topology changes preserve identity and recoverable spatial context.
- [ ] Degraded modes and runtime failure boundaries demonstrated.
- [ ] Stale-result rejection and revision lag measured.
- [ ] Scene paging remains within declared memory budgets.
- [ ] Allocation pressure degrades gracefully without compositor failure.
- [ ] Context process ownership and shutdown are verified.
- [ ] cgroups are not misrepresented as security isolation.
- [ ] Host compatibility matrix and limitations documented.

## S012-02 Packaging and Release Readiness

**Goal:** Make ORRERY reproducibly installable.

### Work
- [ ] Nix packaging.
- [ ] Configuration schema/migration.
- [ ] Upgrade/rollback/recovery.
- [ ] Diagnostics and support bundle.
- [ ] Documentation and release checklist/provenance.
- [ ] Configuration validation, invalid-reload rollback and secret-redaction checks.
- [ ] Document renderer/backend fallback modes.
- [ ] Document scene paging and presentation resource lifecycle.

### Acceptance
- [ ] Install/upgrade/rollback tested.
- [ ] Diagnostics usable.
- [ ] Artefacts reproducible.
- [ ] Configuration migration and rollback evidence recorded.
- [ ] No secret values in logs or diagnostics.
- [ ] Rendering fallback and paging/resource lifecycle documented.

## Milestone integration review

Record delivered/not delivered, exact tests/commands, evidence/PR, defects/follow-up and ontology/ADR/docs updated.
