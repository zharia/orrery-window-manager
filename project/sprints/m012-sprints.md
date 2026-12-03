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
## Context capability production verification

The production-security gate MUST verify the normative [Context Integration and Host Capability Model](../../docs/architecture/CONTEXT_INTEGRATION_MODEL.md) against the supported host matrix.

### Work
- [ ] Test kernel namespaces, Landlock ABI, cgroups v2, seccomp/capability policy and systemd integration on supported distributions
- [ ] Verify Wayland client attribution and enforcement for privileged protocol extensions
- [ ] Verify portal backend operations and scoped document grants; test absence/failure without unsafe fallback
- [ ] Verify PipeWire playback/capture/camera permissions
- [ ] Exercise clipboard cross-Context transfer, MIME negotiation, lazy transfer and owner lifecycle
- [ ] Verify port forwarding loopback defaults, collision handling, LAN/public denial and cleanup
- [ ] Review credential-agent, session D-Bus, GPU/render and device exposure
- [ ] Inject broker/portal/PipeWire/network adapter failures and test restart/revocation behaviour
- [ ] Review lifecycle hook privilege, timeout, secret handling and Feature supply-chain assumptions

### Acceptance
- [ ] Native enforcement evidence recorded per capability and supported host configuration
- [ ] No silent privilege widening on component failure or restart
- [ ] Unsupported capability is reported accurately and required capability fails closed
- [ ] No unrestricted host-session socket, home-directory, credential or device exposure by default
- [ ] Host compatibility matrix and security limitations documented
