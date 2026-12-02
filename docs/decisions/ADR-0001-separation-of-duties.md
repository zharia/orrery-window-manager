# ADR-0001: Separate Native Compositor from Information Runtime

- Status: Accepted
- Date: 2026-12-02

## Context
Putting semantic and persistence responsibilities inside the compositor couples frame-critical native code to evolving domain complexity.

## Decision
Rust/Smithay owns Wayland, surfaces, input, outputs and presentation. TypeScript/Node owns ontology, entities, spaces, relationships, contexts, transformations, navigation policy and persistence orchestration. React owns presentation and interaction. Node is never in compositor frame/input critical path. Only Node accesses database.

## Consequences
Compositor remains responsive and independently operable; domain model evolves separately; UI/storage are replaceable. Costs include IPC, reconciliation and cross-process tests. A reduced fallback policy is required.

## Rejected
All-in-Rust couples domain evolution to compositor. All-in-Node is unsuitable for native Wayland execution. UI-owned domain state makes presentation authoritative.
