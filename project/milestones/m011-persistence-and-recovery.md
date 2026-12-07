# M011 — Persistence and Recovery

- Status: Planned
- Dependencies: M002, M003, M008
- Objective: Generalise the initial Context registry into durable, ordered, recoverable runtime state.
- Sprint count: 4

Detailed sprint goals, work items and exit criteria: [Canonical M011 plan](../DELIVERY_PLAN.md#m011--persistence-and-recovery).

Scope: backend selection; repository ports; migrations; journal/WAL; ordered queue/outbox; checkpoints; recovery/reconciliation; backup/restore.

Non-goals: database SDK in domain packages; DB access from Rust/UI; premature vendor coupling; cross-provider transactions.
