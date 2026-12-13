# M002 — Runtime and Messaging Foundation

- Status: In progress — S002-01 scaffold
- Dependencies: M001 assumptions; contract work may proceed in parallel
- Objective: Deliver the Node/TypeScript runtime, an evidence-based Hyrx topology decision and the typed Hyrx compositor/runtime service boundary.
- Sprint count: 4

Detailed sprint goals, work items and exit criteria: [Canonical M002 plan](../DELIVERY_PLAN.md#m002--runtime-and-messaging-foundation).

## Scope
Runtime lifecycle and service composition; typed contracts; Hyrx capability/topology spike; Hyrx compositor/runtime integration and peer identity; global service contracts and supervision. Existing bespoke UDS code is migration evidence only, not the target transport.

## Acceptance
Deterministic runtime; validated versioned Hyrx contracts; measured reconnect/backpressure and broker/gateway isolation semantics; explicit failure behaviour; compositor remains independent of runtime/broker availability.

## References
[Messaging architecture](../../docs/architecture/MESSAGING_ARCHITECTURE.md) · [ADR-0014](../../docs/decisions/ADR-0014-hyrx-standard-application-messaging.md) · [ADR-0015](../../docs/decisions/ADR-0015-hierarchical-context-messaging.md)
