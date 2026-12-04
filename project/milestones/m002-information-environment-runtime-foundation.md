# M002 — Information Environment Runtime Foundation

- Status: Planned
- Objective: Node/TypeScript runtime, package conventions, typed contracts and lifecycle.
- Dependencies: M001 protocol assumptions; contract work may proceed in parallel.

## Scope
Node LTS/pnpm; strict TS; runtime composition root; schemas; typed IDs; command/event envelopes; health/shutdown.

## Sprint breakdown
S002-01 runtime shell/contracts; S002-02 IPC/reconciliation.

## Hyrx messaging foundation and topology spike

The messaging architecture is governed by [Messaging Architecture](../../docs/architecture/MESSAGING_ARCHITECTURE.md), [ADR-0014](../../docs/decisions/ADR-0014-hyrx-standard-application-messaging.md) and [ADR-0015](../../docs/decisions/ADR-0015-hierarchical-context-messaging.md).

- [ ] Inspect Hyrx/HyrxMQ implementation and document actual broker, transport, delivery, routing, subscription and request/reply semantics; do not infer AMQP compatibility.
- [ ] Demonstrate one global broker and two independent Context broker instances.
- [ ] Demonstrate a host-controlled gateway for each Context, with explicit ingress/egress allowlists.
- [ ] Prove Context-local traffic isolation and deny unapproved Context-to-Context/global traffic.
- [ ] Prove trusted host-side Context binding; Context-supplied identity claims cannot select or impersonate another Context.
- [ ] Demonstrate correlation-safe request/reply, duplicate handling, loop prevention, quotas and backpressure across forwarding.
- [ ] Demonstrate independent broker/gateway restart and failure isolation.
- [ ] Measure per-Context broker resource overhead and document supported scale assumptions.
- [ ] Select physical broker placement and transport only after the above evidence; if Hyrx cannot satisfy the logical isolation model, stop and return for architectural review.

## Acceptance criteria
- [ ] Clean build
- [ ] deterministic lifecycle
- [ ] validated versioned contracts
- [ ] domain packages independent of app entrypoints and DB SDK.
- [ ] Hyrx topology spike accepted against the explicit isolation and forwarding criteria above before production messaging implementation.
