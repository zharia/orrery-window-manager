# Project Scope

## Product definition

ORRERY is a Linux desktop environment combining development-environment management through persistent Contexts and declarative, containerised Environments with spatial window management through independent Workspaces. Dev Container architecture is a foundational design reference for Context setup and lifecycle. ORRERY is not merely a host process-grouping tool.

## In scope

- Native Wayland compositor using Rust/Smithay.
- Runtime-owned canonical domain state.
- Persistent Context definitions that own containerised execution environments.
- Distinct container execution domains for separate Contexts by default.
- Container lifecycle: prepare, create, start, stop, rebuild/recreate, reconcile and delete.
- Declarative Environment profiles informed by Dev Container concepts.
- Explicit persistent Context data, workspace mounts and filesystem policy.
- Container isolation, resource governance and fail-closed host capability validation.
- Context-aware application launch and evidence-backed LaunchAttempt outcomes.
- Confirmed ApplicationInstance association only when process membership in the Context container is verifiable.
- Explicitly mediated desktop/host integration.
- Independent Workspaces; one Workspace assignment per native top-level window.
- Renderer-neutral presentation model.
- Versioned protocols, persistence/recovery, reproducible development and tests.

## Explicitly out of scope

- Virtual-machine equivalence or protection against kernel compromise.
- Mandatory Docker or OCI dependency.
- Full Dev Container specification compatibility unless separately approved.
- General Resource ontology/provider/reconciliation.
- Application capability declarations, registry or universal application compatibility.
- Per-application containers within a Context.
- Automatic process migration between Contexts.
- Simultaneous multi-Workspace window cloning.
- Unrestricted host filesystem, session D-Bus, Wayland socket or device exposure.
- Implicitly weakening isolation when host capabilities are unavailable.

## Architectural boundaries

Context owns container identity, execution lifecycle, persistent data policy and isolation configuration. The container runtime implements the execution boundary but does not own ORRERY domain identity. Environment owns declarative build/runtime configuration, not container identity. Workspace owns spatial presentation, not execution or container lifecycle. LaunchAttempt records invocation and evidence-backed outcome. ApplicationInstance records only confirmed process membership with immutable Context association.

## Scope admission

A proposed feature must identify the user journey, canonical owner, state lifecycle, reason existing Linux/Wayland mechanisms are insufficient, failure/security implications, testable acceptance criteria and cost to the first usable desktop. Any proposal that changes Context isolation, persistence or host integration requires explicit security review and ADR.
