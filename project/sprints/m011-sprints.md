# M011 Sprint Definitions

All sprints begin Planned. Before starting, assign owner, timebox, branch/PR and dependencies. At completion record exact commands, commit references, evidence, defects, ontology/ADR/doc changes and follow-up.

## S011-01 Persistence Adapter and Schema

**Goal:** Validate embedded DB and implement repository ports.

### Work
- [ ] SurrealDB/SurrealKV spike
- [ ] contracts/migrations
- [ ] entity/relationship/context/session persistence
- [ ] indexes/backup.

### Acceptance
- [ ] Only Node accesses DB
- [ ] domain packages vendor-independent
- [ ] clean close/reopen.

## S011-02 Coordinator, Journal and Recovery

**Goal:** Deliver ordered async persistence and recovery.

### Work
- [ ] Typed queue/coalescing
- [ ] single writer
- [ ] critical ack
- [ ] WAL/checkpoints
- [ ] retry/backpressure/crash tests.

### Acceptance
- [ ] No overlapping batches
- [ ] failed batch not overtaken
- [ ] durable ack and crash replay verified.


## Milestone integration review

Record delivered/not delivered, tests and exact commands, evidence/PR, defects/follow-up, ontology/ADR/docs updated.
