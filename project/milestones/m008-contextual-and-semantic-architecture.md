# M008 — Contextual and Semantic Architecture

- Status: Planned
- Objective: Deliver semantic graph foundations and the settled Context/Environment/Workspace model.
- Dependencies: M003, M005.

## Scope
- Typed semantic relationships, provenance and confidence.
- Analytical section/restriction/compatibility operations where formally defined.
- Persistent Context definitions and shared Context execution-domain contract.
- ApplicationInstance-to-Context immutable affinity.
- Environment profiles and resolved configuration snapshots.
- Workspace/Context independence and presentation relationships.
- Linux-native execution and desktop-integration architecture.

## Explicit exclusions
- General Resource ontology/provider/reconciliation.
- Application capability declarations, registry, grants or negotiation.
- Host Capability Broker.
- Universal application launch compatibility framework.
- Per-application execution domains inside a Context.
- Docker/OCI dependency.
- Lifecycle hooks and reusable provisioning features in initial scope.

## Acceptance criteria
- [ ] Shared identity and typed relationships are stable.
- [ ] Explicit/inferred edges remain distinct.
- [ ] Restriction and compatibility operations are deterministic and accurately defined.
- [ ] Every ApplicationInstance has exactly one immutable Context association.
- [ ] Applications launched into one Context share its execution domain.
- [ ] Workspace switching does not alter Context membership or execution policy.
- [ ] Environment configuration resolves to versioned snapshots.
- [ ] Running processes are not silently reconfigured by Environment edits.
- [ ] Linux execution topology and host integration assumptions are documented and tested.
- [ ] Mathematical claims match implemented definitions.
- [ ] Dropped Resource/capability/broker concepts do not re-enter under new terminology.

See [Context Execution Model](../../docs/architecture/CONTEXT_EXECUTION_MODEL.md), [Context Integration Model](../../docs/architecture/CONTEXT_INTEGRATION_MODEL.md) and [Architecture Closure](../../docs/architecture/ARCHITECTURE_CLOSURE.md).
