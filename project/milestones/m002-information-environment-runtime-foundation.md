# M002 — Runtime and Messaging Foundation

- Status: In progress — S002-01 scaffold
- Dependencies: M001 assumptions; contract work may proceed in parallel
- Objective: Deliver Node/TypeScript runtime, bounded versioned compositor/runtime IPC and evidence-based Hyrx topology decision.
- Sprint count: 4

Detailed sprint goals, work items and exit criteria: [Canonical M002 plan](../DELIVERY_PLAN.md#m002--runtime-and-messaging-foundation).

## Scope
Runtime lifecycle and service composition; typed contracts; Unix-domain-socket IPC; OS peer identity; Hyrx capability/topology spike; global service contracts and supervision.

## Acceptance
Deterministic runtime; validated versioned IPC; reconnect/backpressure; proven broker/gateway isolation semantics; explicit failure behaviour; compositor remains independent of runtime/broker availability.

## References
[Messaging architecture](../../docs/architecture/MESSAGING_ARCHITECTURE.md) · [ADR-0014](../../docs/decisions/ADR-0014-hyrx-standard-application-messaging.md) · [ADR-0015](../../docs/decisions/ADR-0015-hierarchical-context-messaging.md)
