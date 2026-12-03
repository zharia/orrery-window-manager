# M012 — Production Hardening

- Status: Planned
- Objective: Reliable daily use and reproducible distribution.
- Dependencies: M001-M011.

## Scope

Performance; resilience; security; packaging; configuration; diagnostics; documentation; release process; scene paging, LOD, presentation resource budgets and multi-view stress validation; Linux Context isolation and ordinary desktop integration.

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

## Context security and integration hardening

Validate the [Context Integration Model](../../docs/architecture/CONTEXT_INTEGRATION_MODEL.md) against declared supported host configurations.

- [ ] Kernel and namespace topology compatibility matrix.
- [ ] Landlock ABI, seccomp and cgroups behaviour tested where used.
- [ ] Wayland and XDG Desktop Portal integration tested on supported hosts.
- [ ] PipeWire and session-manager integration tested.
- [ ] Clipboard, file selection, D-Bus activation and URI behaviour documented and tested.
- [ ] Filesystem and host-session exposure reviewed.
- [ ] Context separation verified at native enforcement boundaries.
- [ ] Required isolation fails closed; optional integration degrades without broadening access.
- [ ] No unsupported isolation property is advertised as enforced.
- [ ] Security limitations and supported-host matrix documented.

No generic Host Capability Broker or application capability registry is a production-hardening deliverable.
