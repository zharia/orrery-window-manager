# ADR-0007: Context-Owned Container Execution

- **Status:** Accepted architectural decision
- **Date:** 2026-12-03
- **Supersedes:** The host-process-only execution boundary established in the prior Context architecture consolidation, including the corresponding sections of ADR-0006 only where they imply that Context execution is host-process grouping.
- **Related:** [Context Execution Model](../architecture/CONTEXT_EXECUTION_MODEL.md), [Dev Container Architecture](../architecture/DEV_CONTAINER_ARCHITECTURE.md), [Context Integration Model](../architecture/CONTEXT_INTEGRATION_MODEL.md).

## Context

The prior consolidation incorrectly narrowed Contexts to a host supervisor/process population and cgroup, explicitly excluding per-Context namespaces and treating Dev Containers as a non-binding reference. That contradicted the product intention: ORRERY is to provide the execution environment *inside* a container, with Contexts as first-class owners of those environments.

This ADR corrects the foundational model and prevents implementation simplification from silently removing the product's isolation boundary.

## Decision

1. A Context is a persistent owner of a containerised execution environment, its lifecycle, isolation policy and explicitly persistent data.
2. Applications launched into a Context execute inside that Context's container.
3. Different Contexts have distinct container execution domains by default.
4. The Context's base configuration is the standard Dev Container specification and `devcontainer.json`; ORRERY adds Context-specific extensions. This configuration decision is superseded and refined by ADR-0009.
5. The container runtime is accessed through an ORRERY-owned adapter. Docker/OCI are not mandatory domain dependencies; runtime selection is an implementation decision.
6. Required filesystem and namespace isolation, resource governance and security controls must be established before launch.
7. Missing required isolation fails closed. There is no direct-host-process fallback.
8. Host desktop integration is explicit and mediated. Unrestricted host filesystem, session sockets, D-Bus and devices are not exposed by default.
9. Context identity and explicitly persistent data survive container recreation according to declared policy. Container/process state is separately managed.
10. Workspace remains independent spatial presentation. Workspace switching/movement does not alter Context/container execution.
11. ApplicationInstance creation requires evidence of process membership inside the target Context container.

## Dev Container design influence (superseded by ADR-0009)

This ADR originally described Dev Container concepts as foundational input and deferred full specification compatibility. That configuration decision is superseded by [ADR-0009](ADR-0009-devcontainer-as-context-base-spec.md): `devcontainer.json` is the definitive base specification for a Context, and an ORRERY Context is a superset. This ADR remains authoritative for Context-owned container execution and isolation.

## Consequences

### Positive

- Context now represents the intended user-facing execution environment rather than a process-group label.
- Separate projects can have reproducible, isolated toolchains and filesystem views.
- Environment changes and rebuilds have explicit, testable lifecycle semantics.
- Host integration becomes a deliberate security/design boundary.

### Costs and risks

- Container runtime, rootfs/image construction and rootless operation require technical validation.
- Desktop integration is materially more complex than sharing host session sockets.
- GPU, audio, clipboard, file selection, D-Bus and Wayland require explicit mediation and compatibility testing.
- Container isolation is not VM isolation and cannot protect against kernel compromise.
- Persistent data and disposable container state need explicit lifecycle/deletion semantics.

## Rejected alternatives

- **Host process groups/cgroups as the Context boundary:** rejected; they provide supervision/resource accounting, not the intended isolated execution environment.
- **Optional future namespace isolation:** rejected; isolation is foundational, not an optional hardening feature.
- **Silent host execution when runtime is unavailable:** rejected; it would violate Context semantics and misrepresent execution.
- **Mandatory Docker/OCI domain dependency:** rejected; runtime choice remains behind an adapter.
- **Full Dev Container compatibility as an immediate promise:** this was the position at the time of ADR-0007; it is superseded by ADR-0009, which establishes the Dev Container specification as the definitive base contract and requires staged conformance.

## Required validation

- Runtime capability and rootless execution spike.
- Namespace/filesystem isolation tests between two Contexts.
- Process attribution and deterministic container lifecycle tests.
- Host integration threat model and tests for Wayland, portals, D-Bus, PipeWire, clipboard, GPU/devices and filesystem.
- Rebuild/persistence tests proving designated data survives container recreation.
- Negative tests proving unsupported isolation never falls back to host execution.
