# M012 Sprint Definitions

All sprints begin Planned. Before starting, assign owner, timebox, branch/PR and dependencies. At completion record exact commands, commit references, evidence, defects, ontology/ADR/doc changes and follow-up.

## S012-01 Performance, Resilience and Container Security

**Goal:** Validate realistic load, failure behaviour and the declared Context container isolation boundary.

### Work
- [ ] Profile frame/input, transformations/graph and rendering.
- [ ] Fault injection and mixed-output scale/refresh workloads.
- [ ] Security/dependency review.
- [ ] Validate stale-result and continuity invariants under concurrent load.
- [ ] Instrument scene build/layout/visibility/paging and resource residency.
- [ ] Benchmark dense scenes and multi-view workloads.
- [ ] Inject CPU/GPU allocation failures and device/resource loss where host permits.
- [ ] Verify deferred GPU retirement and safe lower-LOD fallback.
- [ ] Test container runtime lifecycle, namespace and filesystem isolation.
- [ ] Test rootless execution, user mapping, capability reduction, seccomp and available LSM policy.
- [ ] Test cgroup resource limits separately from access-control mechanisms.
- [ ] Prove required isolation failure never falls back to host execution.
- [ ] Test container process attribution, restart, shutdown and rebuild persistence.
- [ ] Validate Wayland, portal, D-Bus, PipeWire, clipboard, GPU/device and network integration.
- [ ] Document residual risk: containers are not VMs and do not protect against kernel compromise.

### Acceptance
- [ ] Workloads and percentiles documented.
- [ ] Critical failures pass.
- [ ] No database/Node dependency in compositor frame paths.
- [ ] Output topology changes preserve identity and recoverable spatial context.
- [ ] Degraded modes and runtime failure boundaries demonstrated.
- [ ] Stale-result rejection and revision lag measured.
- [ ] Scene paging remains within declared memory budgets.
- [ ] Allocation pressure degrades gracefully without compositor failure.
- [ ] Context isolation and process ownership are verified on supported hosts.
- [ ] Host compatibility matrix and threat model published.
- [ ] Host integration does not silently widen authority on failure.
- [ ] No unsupported sandbox/VM-equivalence claim is made.

## S012-02 Packaging and Release Readiness

**Goal:** Make ORRERY reproducibly installable and maintain Context environments safely.

### Work
- [ ] Nix packaging.
- [ ] Configuration schema/migration.
- [ ] Container runtime dependency and capability checks.
- [ ] Image/rootfs provenance and update policy.
- [ ] Upgrade/rollback/recovery.
- [ ] Diagnostics and support bundle.
- [ ] Documentation and release checklist/provenance.
- [ ] Configuration validation, invalid-reload rollback and secret-redaction checks.
- [ ] Context persistent-data backup/restore and deletion semantics.
- [ ] Document renderer/backend fallback modes.
- [ ] Document scene paging and presentation resource lifecycle.

### Acceptance
- [ ] Install/upgrade/rollback tested.
- [ ] Diagnostics usable.
- [ ] Artefacts reproducible.
- [ ] Configuration migration and rollback evidence recorded.
- [ ] No secret values in logs or diagnostics.
- [ ] Context rebuild preserves declared persistent data.
- [ ] Unsupported container runtime/isolation is reported explicitly.
- [ ] Rendering fallback and paging/resource lifecycle documented.

## Milestone integration review

Record delivered/not delivered, exact tests/commands, evidence/PR, defects/follow-up and ontology/ADR/docs updated.
