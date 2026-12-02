# M011 — Persistence and Recovery

- Status: Planned
- Objective: Durable state, bounded asynchronous writes and deterministic recovery.
- Dependencies: M002, M003, M008, M009; DB spike may start earlier.

## Scope
Database adapter; schema/indexes; repositories; persistence coordinator; typed queue; coalescing; journal; checkpoints; recovery.

## Sprint breakdown
S011-01 adapter/schema; S011-02 coordinator/recovery.

## Acceptance criteria
- [ ] Only Node accesses storage
- [ ] adapter replaceable
- [ ] ordinary writes non-blocking
- [ ] critical ack explicit
- [ ] crash/replay tests.
