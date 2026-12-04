# ADR-0009: Dev Container as the Context Base Specification

- **Status:** Accepted
- **Date:** 2026-12-03
- **Supersedes:** Dev Container compatibility and native Environment-schema statements in ADR-0007 and related architecture documents where they treat Dev Containers as inspiration, optional mapping or a non-binding reference.
- **Related:** [Dev Container Architecture](../architecture/DEV_CONTAINER_ARCHITECTURE.md), [Context Execution Model](../architecture/CONTEXT_EXECUTION_MODEL.md), [Configuration Architecture](../architecture/CONFIGURATION_ARCHITECTURE.md).

## Context

The earlier architecture treated Dev Container concepts as foundational input but allowed ORRERY to define a separate native Environment schema and defer compatibility as an optional future promise. That is not the intended product model and would create two competing configuration ontologies while forfeiting the ecosystem the project intends to leverage.

## Decision

1. The Dev Container specification and `devcontainer.json` are the definitive base specification for an ORRERY Context.
2. An ORRERY Context is a superset of a Dev Container.
3. Standard Dev Container fields and semantics are authoritative for the base development environment.
4. ORRERY MUST NOT duplicate base Dev Container concepts in a parallel native Environment schema.
5. ORRERY-specific extensions are additive, namespaced and versioned; use the specification's `customizations` mechanism where suitable.
6. The upstream Dev Container CLI and ecosystem are preferred for standard configuration parsing, image/build behaviour, Features and lifecycle operations.
7. ORRERY retains authority over persistent Context identity, desired/actual lifecycle, data persistence, isolation policy, process attribution and mediated desktop integration.
8. Runtime and host policy may reject unsupported or unsafe requests, but MUST report them clearly and MUST NOT silently alter standard field semantics or weaken isolation.
9. Implementation may be staged against a documented compatibility matrix; staged delivery does not change the normative base specification.
10. Docker Engine is the initial compatibility-oriented runtime candidate, behind an ORRERY-owned adapter. Runtime choice does not alter the canonical Context model.
11. A reusable Environment profile is a named reference to a standard Dev Container configuration source (normally a directory containing `devcontainer.json` and its referenced files). It is not a parallel schema. Multiple Contexts may reference the same profile/source while retaining distinct Context identity, container lifecycle and persistent-data policy.
12. Each Context records the profile/source revision or resolved snapshot it has adopted. Publishing a new profile revision does not silently update referencing Contexts; adoption is explicit and produces a new resolved execution-plan revision.
13. Because profiles may be shared, per-Context identity, lifecycle, persistent-data, isolation and host-integration policy belongs in the ORRERY Context registry. `customizations.orrery` is reserved for source-scoped extensions that remain safe when the profile is reused.

## Consequences

### Positive
- One authoritative base configuration model.
- Direct leverage of Dev Container tooling, Features, images, templates and editor ecosystem.
- Less duplicated schema and fewer translation defects.
- ORRERY's distinctive semantics remain explicit extensions.

### Costs and risks
- Compatibility work must track the Dev Container specification and upstream CLI.
- Some standard configuration requests may conflict with ORRERY's isolation policy or host capabilities.
- ORRERY extensions need a stable namespace, versioning and validation.
- Runtime adapters require conformance tests rather than superficial Docker API compatibility.

## Rejected alternatives

- **Dev Containers as inspiration only:** rejected; it creates an unnecessary competing model.
- **ORRERY-native Environment schema for standard fields:** rejected; standard Dev Container semantics are authoritative.
- **Arbitrary unnamespaced additions to `devcontainer.json`:** rejected; extensions must be namespaced and additive.
- **Silent best-effort interpretation of unsupported required fields:** rejected; report and fail the operation.
