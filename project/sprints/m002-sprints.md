# M002 Sprint Definitions

All sprints begin Planned. Before starting, assign owner, timebox, branch/PR and dependencies. At completion record exact commands, commit references, evidence, defects, ontology/ADR/doc changes and follow-up.

## S002-01 Runtime Shell and Typed Contracts

**Goal:** Create strict TS workspace and runtime composition root.

### Work
- [ ] Node/pnpm workspace
- [ ] strict TS
- [ ] runtime lifecycle
- [ ] opaque IDs
- [ ] typed command/event/error/snapshot envelopes
- [ ] validation/logging.

### Acceptance
- [ ] Runtime deterministic
- [ ] positive/negative contracts tested
- [ ] no undocumented any in public contracts.

## S002-02 IPC Transport and Reconciliation

**Goal:** Implement asynchronous versioned local protocol.

### Work
- [ ] UDS framing
- [ ] reconnect/backoff
- [ ] bounded queues
- [ ] acknowledgements/errors/sequences
- [ ] snapshots
- [ ] Rust/TS fixtures.

### Acceptance
- [ ] Unsupported versions rejected
- [ ] retry/idempotency defined
- [ ] reconnect deterministic
- [ ] frame/input path never blocked.


## Milestone integration review

Record delivered/not delivered, tests and exact commands, evidence/PR, defects/follow-up, ontology/ADR/docs updated.
