# M012 Sprint Definitions

All sprints begin Planned. Before starting, assign owner, timebox, branch/PR and dependencies. At completion record exact commands, commit references, evidence, defects, ontology/ADR/doc changes and follow-up.

## S012-01 Performance, Resilience and Security

**Goal:** Validate realistic load and failure behaviour.

### Work
- [ ] Profile frame/input, transformations/graph, rendering
- [ ] fault injection
- [ ] security/dependency review.

### Acceptance
- [ ] Workloads/percentiles documented
- [ ] critical failures pass
- [ ] no DB/Node frame dependency.

## S012-02 Packaging and Release Readiness

**Goal:** Make ORRERY reproducibly installable.

### Work
- [ ] Nix packaging
- [ ] config
- [ ] upgrade/rollback/recovery
- [ ] docs
- [ ] release checklist/provenance.

### Acceptance
- [ ] Install/upgrade/rollback tested
- [ ] diagnostics usable
- [ ] artefacts reproducible.


## Milestone integration review

Record delivered/not delivered, tests and exact commands, evidence/PR, defects/follow-up, ontology/ADR/docs updated.
