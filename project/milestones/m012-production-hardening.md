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
