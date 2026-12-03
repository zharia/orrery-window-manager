# M012 — Production Hardening

- Status: Planned
- Objective: Reliable daily use, secure Context execution, reproducible distribution and verified Dev Container compatibility.
- Dependencies: M001-M011.

## Scope

Performance; resilience; security review; packaging; configuration; diagnostics; release process; scene paging, LOD, presentation resource budgets and multi-view stress validation; container runtime compatibility; Context isolation and host-integration enforcement.

## Acceptance criteria

- [ ] Workloads documented and reproducible.
- [ ] Critical failure modes pass.
- [ ] Security/dependency review completed.
- [ ] Install/upgrade/rollback tested.
- [ ] Scene construction, layout, culling, paging and frame/present timings instrumented.
- [ ] Realistic density workloads meet declared memory/latency budgets.
- [ ] GPU allocation failure and memory pressure degrade gracefully.
- [ ] In-flight GPU resources are not retired prematurely.
- [ ] Multi-view/output changes preserve canonical identity and spatial continuity.

## Context container and security-boundary hardening

Validate the [Context Integration Model](../../docs/architecture/CONTEXT_INTEGRATION_MODEL.md) against declared supported host configurations.

- [ ] Container runtime and rootless execution compatibility documented.
- [ ] Namespace, filesystem/rootfs, user mapping and cgroup enforcement tested.
- [ ] Capability reduction, seccomp and available LSM policy validated.
- [ ] Container supervisor restart, process attribution and deterministic shutdown tested.
- [ ] Required isolation failure is fail-closed; negative tests prove no host-process fallback.
- [ ] Resource limits tested separately from access-control mechanisms.
- [ ] Context rebuild/recreate preserves designated persistent data.
- [ ] Wayland/portal integration tested without unrestricted host socket exposure.
- [ ] PipeWire playback/capture, clipboard, file selection and D-Bus mediation tested.
- [ ] GPU/device access policy and limitations documented.
- [ ] Network isolation, egress policy and port forwarding tested.
- [ ] Host compatibility matrix and threat model published.
- [ ] Any stronger security claim is backed by native-boundary evidence.

No VM-equivalence or kernel-compromise protection claim is made. A generic Host Capability Broker or application capability registry is not implied by this work.
