# M012 — Production Hardening

- Status: Planned
- Objective: Reliable daily use and reproducible distribution.
- Dependencies: M001-M011.

## Scope

Performance; resilience; security review; packaging; configuration; diagnostics; documentation; release process; scene paging, LOD, presentation resource budgets and multi-view stress validation; Context process supervision and ordinary desktop integration.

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

## Context supervision and security-boundary hardening

Validate the [Context Integration Model](../../docs/architecture/CONTEXT_INTEGRATION_MODEL.md) against declared supported host configurations.

- [ ] systemd user service/scope and cgroups v2 compatibility documented.
- [ ] Supervisor restart, process descendant tracking and deterministic shutdown tested.
- [ ] Optional CPU/memory/PID resource limits tested separately from access control.
- [ ] Host UID, namespaces, filesystem and desktop-session sharing documented accurately.
- [ ] Explicitly verify that Contexts are not advertised as security sandboxes.
- [ ] Wayland and XDG Desktop Portal integration tested on supported hosts.
- [ ] PipeWire and session-manager integration tested.
- [ ] Clipboard, file selection, D-Bus activation and URI behaviour documented and tested.
- [ ] Supervisor failure and unsupported-host behaviour tested.
- [ ] Any future security-isolation proposal receives a separate threat model, ADR and native-boundary tests.

No per-Context namespace sandbox, generic Host Capability Broker or application capability registry is a production-hardening deliverable.
