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
- [ ] validate stale-result and continuity invariants under concurrent load
- [ ] scene build/layout/visibility/paging/resource residency instrumentation
- [ ] dense-scene and multi-view benchmarks
- [ ] inject CPU/GPU allocation failures and device/resource loss where host permits
- [ ] verify deferred GPU retirement and safe lower-LOD fallback.

### Acceptance
- [ ] Workloads/percentiles documented
- [ ] critical failures pass
- [ ] no DB/Node frame dependency
- [ ] output topology changes preserve identity and recoverable spatial context
- [ ] degraded modes and extension/provider failure boundaries demonstrated
- [ ] stale-result rejection and revision lag measured
- [ ] scene paging remains within declared memory budgets
- [ ] allocation pressure degrades gracefully without compositor failure
- [ ] in-flight resources are never destroyed prematurely
- [ ] semantic/structural/visual LOD and culling correctness tested.

## S012-02 Packaging and Release Readiness

**Goal:** Make ORRERY reproducibly installable.

### Work
- [ ] Nix packaging
- [ ] config schema/migration
- [ ] upgrade/rollback/recovery
- [ ] diagnostics
- [ ] docs
- [ ] release checklist/provenance
- [ ] configuration precedence, invalid-reload rollback and secret-redaction checks
- [ ] document renderer/backend capabilities and fallback modes
- [ ] include scene and resource diagnostics in support bundle.

### Acceptance
- [ ] Install/upgrade/rollback tested
- [ ] diagnostics usable
- [ ] artefacts reproducible
- [ ] configuration migration and rollback evidence recorded
- [ ] no secret values in logs or diagnostics
- [ ] rendering fallback and paging/resource lifecycle documented.


## Milestone integration review

Record delivered/not delivered, tests and exact commands, evidence/PR, defects/follow-up, ontology/ADR/docs updated.
