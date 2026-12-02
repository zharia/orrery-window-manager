# M012 Sprint Definitions

All sprints begin Planned. Before starting, assign owner, timebox, branch/PR and dependencies. At completion record exact commands, commit references, evidence, defects, ontology/ADR/doc changes and follow-up.

## S012-01 Performance, Resilience and Security

**Goal:** Validate realistic load and failure behaviour.

### Work
- [ ] Profile frame/input, transformations/graph, rendering
- [ ] fault injection
- [ ] security/dependency review
- [ ] mixed-output scale/refresh workload
- [ ] verify extension/provider isolation and capability enforcement if implemented
- [ ] validate stale-result and continuity invariants under concurrent load.

### Acceptance
- [ ] Workloads/percentiles documented
- [ ] critical failures pass
- [ ] no DB/Node frame dependency
- [ ] output topology changes preserve identity and recoverable spatial context
- [ ] degraded modes and extension/provider failure boundaries demonstrated.

## S012-02 Packaging and Release Readiness

**Goal:** Make ORRERY reproducibly installable.

### Work
- [ ] Nix packaging
- [ ] config schema/migration
- [ ] upgrade/rollback/recovery
- [ ] diagnostics
- [ ] docs
- [ ] release checklist/provenance
- [ ] configuration precedence, invalid-reload rollback and secret-redaction checks.

### Acceptance
- [ ] Install/upgrade/rollback tested
- [ ] diagnostics usable
- [ ] artefacts reproducible
- [ ] configuration migration and rollback evidence recorded
- [ ] no secret values in logs or diagnostics.

## Milestone integration review

Record delivered/not delivered, tests and exact commands, evidence/PR, defects/follow-up, ontology/ADR/docs updated.
