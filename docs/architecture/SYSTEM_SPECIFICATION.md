# ORRERY System Specification

**ID:** ORR-SPEC-001 | **Status:** Foundational baseline

## 1. Purpose

Deliver a Linux desktop combining Context-based development-environment management with independent spatial Workspaces.

## 2. Canonical domain concepts

**Workspace:** spatial presentation and navigation domain. Owns window placement/layout state; does not own execution policy.

**Context:** persistent shared Linux execution domain. Applications launched into the same Context share its execution environment. Applications in different Contexts belong to separate execution domains. Active Context selection changes the default destination for future launches only.

**Environment:** reusable configuration profile containing environment variables and optional shared configuration directories. It may be shared across Contexts. Applying it resolves a versioned snapshot; running processes retain launch-time configuration. Secrets are separate.

**ApplicationInstance:** one invocation, permanently associated with exactly one Context for its lifetime. Native process/surface association is tracked only to the extent it can be established reliably.

## 3. Core requirements

- Runtime is canonical owner of Context, Environment and ApplicationInstance domain state.
- Workspace presentation/window placement is independent of Context membership.
- Context execution is shared among applications launched into that Context.
- Context switching does not migrate running processes.
- Launcher resolves selected application and active/explicit Context.
- App-specific launch contracts are not generalised into an ORRERY compatibility framework.
- Environment configuration is validated and resolved before launch.
- Running processes are not silently reconfigured after Environment edits.
- Required isolation fails closed when unavailable.
- Basic compositor operation survives runtime failure.

## 4. Subsystem ownership

Rust/Smithay owns Wayland, surfaces, focus, outputs, input, DRM/KMS and frame scheduling. Node/TypeScript owns canonical domain, Context execution orchestration, Environment resolution, Workspace policy, persistence and protocol coordination. React/TypeScript owns UI composition, interaction, accessibility and presentation orchestration. Renderer adapter owns backend scene and GPU resources. Database is accessed exclusively by Node.

## 5. Context execution contract

The Context Execution Manager prepares the selected Context's shared execution domain and coordinates launch hand-off. It must document exact Linux namespace topology and host interfaces. Mechanism selection must distinguish filesystem access control, process isolation, network isolation and resource accounting.

No generic Resource ontology, application capability registry/grant system or Host Capability Broker is part of this specification.

## 6. Configuration contract

Environment profiles are reusable and versioned. Initial implementation supports one Environment reference per Context unless the first end-to-end journey demonstrates a need for multiple profiles. Inheritance is deferred. Shared configuration directories are read-only by default. Secret material is separate and redacted.

## 7. Workspace contract

A Workspace may present ApplicationInstances from multiple Contexts. A Context may be represented across Workspaces. Window positions are presentation state and never alter execution policy. A native surface has one current compositor placement unless a later explicit presentation model establishes otherwise.

## 8. Protocol and recovery

Compositor/runtime protocol is versioned, bounded and asynchronous outside latency-critical compositor paths. Runtime state is authoritative; compositor native facts are reconciled after restart. UI reconnect obtains a revisioned snapshot and resumes event processing.

## 9. Acceptance journey

Create/select a Context, apply an Environment snapshot, launch an application, establish a truthful outcome/Context association, change Workspaces without changing execution affinity, select a second Context and launch another application while the first remains in its original Context.

## 10. Non-goals

General Resource ontology; application capabilities; Host Capability Broker; universal app-launch compatibility; per-app execution domains inside a Context; automatic process migration; Docker/OCI dependency; lifecycle hooks/provisioning features in initial scope.
