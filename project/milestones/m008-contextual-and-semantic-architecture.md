# M008 — Contextual and Semantic Architecture

- Status: Planned
- Objective: Typed semantic relationships and coherent overlapping contexts.
- Dependencies: M003, M005.

## Scope
Semantic graph; provenance; contexts; topological regions; sections; restrictions; compatibility; gluing where defined.

## Sprint breakdown
S008-01 context/graph; S008-02 contextual consistency.

## Acceptance criteria
- [ ] Shared identity
- [ ] explicit/inferred edges distinct
- [ ] deterministic restriction
- [ ] conflicts visible
- [ ] mathematical claims accurate.
## Context execution and host integration

M008 includes the declarative Context execution and host-integration contracts. See [Context and Execution Model](../../docs/architecture/CONTEXT_EXECUTION_MODEL.md) and [Context Integration and Host Capability Model](../../docs/architecture/CONTEXT_INTEGRATION_MODEL.md).

Additional scope:
- Versioned, validated Context execution policy and immutable policy revisions.
- ApplicationInstance Context affinity and explicit launch targeting.
- Linux execution-domain preparation contract.
- Declarative host capability requests, scoped grants and native enforcement boundaries.
- Desktop integration for Wayland/display, clipboard, file/document portals, PipeWire, notifications, URI handling, network forwarding, credentials and devices.
- Lifecycle hooks and reusable Features with bounded privileges and deterministic behaviour.
- Failure/degraded-mode semantics and enforcement-boundary verification.

M008 defines the architecture and runtime contracts. It does not claim production-grade kernel sandboxing or universal portal/backend support; those require the M012 security and compatibility gates.
