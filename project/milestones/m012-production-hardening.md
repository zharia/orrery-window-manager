# M012 — Production Hardening

- Status: Planned
- Objective: Reliable daily use and reproducible distribution.
- Dependencies: M001-M011.

## Scope
Performance; resilience; security; packaging; configuration; diagnostics; docs; release process; scene paging, LOD, resource budgets and multi-view stress validation.

## Sprint breakdown
S012-01 hardening; S012-02 release readiness.

## Acceptance criteria
- [ ] Workloads documented
- [ ] critical failures pass
- [ ] security/dependency review
- [ ] install/upgrade/rollback tested
- [ ] scene construction, layout, culling, paging, resource residency, stale discards and frame/present timings instrumented
- [ ] realistic density workloads meet declared memory/latency budgets
- [ ] GPU allocation failure and memory pressure degrade gracefully
- [ ] resources are not retired while in-flight GPU work references them
- [ ] multi-view and output changes preserve canonical identity and spatial continuity
## Context security and integration hardening

Production readiness includes validation of the [Context Integration and Host Capability Model](../../docs/architecture/CONTEXT_INTEGRATION_MODEL.md) on declared supported host configurations.

- [ ] Kernel, namespace, Landlock ABI and systemd compatibility matrix
- [ ] Wayland protocol/global and request enforcement tests
- [ ] XDG Desktop Portal backend and document-grant tests
- [ ] PipeWire/session-manager policy tests
- [ ] Clipboard data-flow and cross-Context isolation tests
- [ ] Network forwarding, loopback defaults, collision and exposure tests
- [ ] Credential-agent and device/GPU access review
- [ ] Broker/backend restart, revocation, failure-closed and degraded-mode tests
- [ ] Security review of lifecycle hooks and reusable Feature provenance/privileges
- [ ] Evidence that no unsupported capability is advertised as enforced
