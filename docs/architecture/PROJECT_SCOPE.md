# Project Scope

## Product definition

ORRERY is a Linux desktop environment combining:
1. Development-environment management through persistent Contexts and reusable Environment configuration.
2. Spatial window management through independent Workspaces and presentation/navigation.

The product may later grow into a broader spatial information environment. That ambition must not force speculative ontology or infrastructure into the first usable desktop.

## In scope

### Desktop and execution
- Native Wayland compositor built on Rust/Smithay.
- Runtime-owned canonical domain state.
- Persistent Context definitions and shared Context execution domains.
- Application launch targeted at the active or explicitly selected Context.
- Context lifecycle orchestration and honest launch/process attribution.
- Reusable Environment profiles with environment variables and optional configuration directories.
- Versioned configuration snapshots.
- Basic Linux desktop integration required for usability.

### Spatial presentation
- Independent Workspaces.
- Window placement and layout state owned by the presentation/workspace layer.
- Navigation, overview and gesture-driven interaction.
- Renderer-neutral presentation model.
- Explicit distinction between canonical domain state and renderer state.

### Runtime and governance
- Versioned compositor/runtime and UI/runtime protocols.
- Persistence and recovery boundaries.
- Reproducible development, testing and project tracking.

## Explicitly out of scope for the current architecture

- General Resource ontology, provider model, reconciliation and cross-provider sharing.
- Application capability declarations, discovery, registry, grants or negotiation.
- Generic Host Capability Broker.
- Universal application compatibility/launch-contract framework.
- Per-application execution domains within a Context.
- Automatic process migration between Contexts.
- Docker/OCI dependency or Dev Container compatibility promise.
- General plugin/extension marketplace.
- Lifecycle hooks and reusable Context provisioning features until a concrete use case is approved.
- Advanced networking, port-forwarding and credential-forwarding abstractions as baseline features.
- Speculative mathematical structures without a validated information task.

## Architectural boundaries

- Context owns execution-domain policy, not window position.
- Workspace owns spatial presentation, not process isolation.
- Environment owns reusable configuration, not execution policy or secrets.
- ApplicationInstance records invocation identity and Context association.
- The application and selected Context integration define app-specific invocation semantics.
- Native compositor/session integration remains an implementation responsibility, not an application capability ontology.

## Scope admission

A proposed feature must identify:
1. User journey and problem.
2. Canonical owner and state lifecycle.
3. Why existing Linux/Wayland mechanisms are insufficient.
4. Failure and security implications.
5. Testable acceptance criteria.
6. Dependencies and cost to the first usable desktop.

If the feature does not improve a defined user journey or protect a necessary invariant, defer it.
