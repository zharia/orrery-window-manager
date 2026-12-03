# Project Scope

## Product definition

ORRERY is a Linux desktop environment combining development-environment management through persistent Contexts and reusable Environment configuration with spatial window management through independent Workspaces. A broader spatial information environment remains a strategic ambition, but must not force speculative ontology into the first usable desktop.

## In scope

- Native Wayland compositor using Rust/Smithay.
- Runtime-owned canonical domain state.
- Persistent Context definitions and shared Context execution/lifecycle domains.
- One Context Supervisor and process population per active Context.
- Context-aware application launch targeting and evidence-backed LaunchAttempt outcomes.
- Confirmed ApplicationInstance association only when process membership is verifiable.
- Reusable Environment profiles with variables and optional read-only configuration directories.
- Versioned configuration snapshots.
- Basic Linux desktop integration.
- Independent Workspaces; one Workspace assignment per native top-level window.
- Renderer-neutral presentation model.
- Versioned protocols, persistence/recovery, reproducible development and tests.

## Explicitly out of scope

- Contexts as hostile-code security sandboxes.
- Per-Context Linux namespace isolation in the initial implementation.
- General Resource ontology/provider/reconciliation.
- Application capability declarations, discovery, registry, grants or negotiation.
- Generic Host Capability Broker.
- Universal application compatibility/launch-contract framework.
- Per-application execution domains inside a Context.
- Automatic process migration between Contexts.
- Simultaneous multi-Workspace window cloning.
- Docker/OCI dependency or Dev Container compatibility promise.
- General plugin marketplace.
- Lifecycle hooks and reusable provisioning features until a concrete use case is approved.
- Advanced networking, port-forwarding and credential-forwarding abstractions as baseline features.
- Mathematical structures without a validated information task.

## Architectural boundaries

Context owns process supervision and execution lifecycle, not window position or security isolation. Workspace owns spatial presentation, not process isolation. Environment owns reusable configuration, not execution policy or secrets. LaunchAttempt records a request and evidence-backed outcome. ApplicationInstance records only a confirmed invocation with immutable Context association. App-specific invocation semantics remain outside ORRERY's generic contract.

## Scope admission

A proposed feature must identify the user journey, canonical owner, state lifecycle, reason existing Linux/Wayland mechanisms are insufficient, failure/security implications, testable acceptance criteria and cost to the first usable desktop. If it does not improve a defined journey or protect an invariant, defer it.
