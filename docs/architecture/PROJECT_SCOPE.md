# Project Scope

## Product definition

ORRERY is a Linux desktop environment combining:
1. Development-environment management through persistent Contexts and reusable Environment configuration.
2. Spatial window management through independent Workspaces and presentation/navigation.

A broader spatial information environment remains a strategic ambition, but must not force speculative ontology into the first usable desktop.

## In scope

- Native Wayland compositor using Rust/Smithay.
- Runtime-owned canonical domain state.
- Persistent Context definitions and shared Context execution domains.
- Context-aware application launch targeting.
- Context lifecycle orchestration and honest launch/process attribution.
- Reusable Environment profiles with variables and optional configuration directories.
- Versioned configuration snapshots.
- Basic Linux desktop integration.
- Independent Workspaces, window placement, layout, navigation and interaction.
- Renderer-neutral presentation model.
- Versioned protocols, persistence/recovery, reproducible development and tests.

## Explicitly out of scope

- General Resource ontology/provider/reconciliation.
- Application capability declarations, discovery, registry, grants or negotiation.
- Generic Host Capability Broker.
- Universal application compatibility/launch-contract framework.
- Per-application execution domains inside a Context.
- Automatic process migration between Contexts.
- Docker/OCI dependency or Dev Container compatibility promise.
- General plugin marketplace.
- Lifecycle hooks and reusable provisioning features until a concrete use case is approved.
- Advanced networking, port-forwarding and credential-forwarding abstractions as baseline features.
- Mathematical structures without a validated information task.

## Architectural boundaries

- Context owns execution-domain policy, not window position.
- Workspace owns spatial presentation, not process isolation.
- Environment owns reusable configuration, not execution policy or secrets.
- ApplicationInstance records invocation identity and Context association.
- Application and selected Context integration define app-specific invocation semantics.
- Native compositor/session integration is an implementation responsibility, not an application capability ontology.

## Scope admission

A proposed feature must identify the user journey, canonical owner, state lifecycle, reason existing Linux/Wayland mechanisms are insufficient, failure/security implications, testable acceptance criteria and cost to the first usable desktop. If it does not improve a defined journey or protect an invariant, defer it.
