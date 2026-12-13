# Project Scope

## Product definition

ORRERY is a Linux desktop environment combining persistent Contexts and spatial Workspaces. The Dev Container specification and `devcontainer.json` are the definitive base specification for a Context; an ORRERY Context is a superset, with additive ORRERY-specific extensions. ORRERY is not merely a host process-grouping tool and does not maintain a parallel schema for standard Dev Container concepts.

## In scope

- Integration and composition of existing Linux/Wayland desktop applications, services, protocols, libraries and frameworks.
- Native Wayland compositor using Rust/Smithay, including the spatial presentation policy and protocol support required by selected integration targets.
- ORRERY-specific graphical interfaces rendered with React/TypeScript where existing applications/frameworks do not adequately meet a requirement; React is not mandatory for adopted components.
- Runtime-owned canonical domain state.
- Persistent Context definitions that own containerised execution environments.
- Distinct container execution domains for separate Contexts by default.
- Container lifecycle: prepare, create, start, stop, rebuild/recreate, reconcile and delete.
- Reusable Environment profiles that reference standard Dev Container configuration sources; profiles may be shared across Contexts.
- Standard `devcontainer.json` configuration as the definitive base for each Context.
- Additive, namespaced ORRERY Context metadata/policy for persistent identity, lifecycle/data policy, isolation and desktop integration.
- Upstream Dev Container CLI/ecosystem integration and explicit compatibility/conformance tracking.
- Explicit persistent Context data, workspace mounts and filesystem policy.
- Container isolation, resource governance and fail-closed host capability validation.
- Context-aware application launch and evidence-backed LaunchAttempt outcomes.
- Confirmed ApplicationInstance association only when process membership in the Context container is verifiable.
- Explicitly mediated desktop/host integration.
- Independent Workspaces; one Workspace assignment per native top-level window.
- Renderer-neutral presentation model.
- Terminal applications built with OpenTUI or other PTY-compatible frameworks.
- Adoption of an existing terminal emulator behind a replaceable integration boundary; no in-house terminal emulator.
- Native compositor-managed terminal surfaces for Workspace panels, configuration interfaces and other desktop components.
- External terminal-emulator compatibility for the same terminal applications.
- Versioned protocols, persistence/recovery, reproducible development and tests.

## Explicitly out of scope

- Recreating conventional desktop utilities (launchers, panels, docks, notification daemons, status utilities, settings applications and similar facilities) where suitable existing software can be integrated.
- Requiring existing Wayland clients to be rewritten as React components or ORRERY-specific plugins.
- A bespoke desktop-component framework or protocol that duplicates established Wayland mechanisms without a demonstrated gap.
- Virtual-machine equivalence or protection against kernel compromise.
- Mandatory Docker or OCI dependency.
- Replacing, shadowing or translating standard Dev Container fields into a competing ORRERY-native schema.
- Silent omission or semantic alteration of unsupported Dev Container settings.
- General Resource ontology/provider/reconciliation.
- Application capability declarations, registry or universal application compatibility.
- Per-application containers within a Context.
- Automatic process migration between Contexts.
- Simultaneous multi-Workspace window cloning.
- Unrestricted host filesystem, session D-Bus, Wayland socket or device exposure.
- Implicitly weakening isolation when host capabilities are unavailable.

## Architectural boundaries

Context owns container identity, execution lifecycle, persistent data policy and isolation configuration. The container runtime implements the execution boundary but does not own ORRERY domain identity. An Environment profile is a reusable reference to standard Dev Container configuration; it does not own Context identity, container lifecycle or persistent data. Workspace owns spatial presentation, not execution or container lifecycle. The Rust/Smithay compositor owns native client/surface management and the spatial presentation policy required for integration; it implements additional desktop-role semantics only where standard protocols are insufficient. Existing clients remain independent Wayland clients wherever possible. React is optional for ORRERY-specific graphical interfaces and does not own native desktop lifecycle or presentation. The semantic runtime owns canonical domain state and operations. LaunchAttempt records invocation and evidence-backed outcome. ApplicationInstance records only confirmed process membership with immutable Context association. Terminal emulation belongs to an adopted upstream emulator; ORRERY owns only the PTY/session integration and native desktop presentation boundary. Terminal applications remain independent of their host.

See [Desktop Component Model](DESKTOP_COMPONENT_MODEL.md), [Integration and Reuse Review](INTEGRATION_REUSE_REVIEW.md), [ADR-0011](../decisions/ADR-0011-compositor-owned-desktop-component-model.md) and [ADR-0012](../decisions/ADR-0012-integration-first-desktop-ecosystem.md) for the desktop integration and component ownership contracts.

## Visual identity and generative presentation

ORRERY's approved art direction is the [Living Computational Ecosystem](../design/ART_DIRECTION.md): an organic, forest-like, multi-scale visual language with a deterministic, user-adjustable palette. This is a presentation direction, not a change to domain ontology, compositor authority or project sequencing. M001 remains the only active milestone. M004 owns spatial Workspace semantics; M006 owns the Chromatic Engine and first visual identity; M007 owns optional advanced geometry and volumetric capabilities. The terminal remains an adopted emulator integration, never a home-grown rendering subsystem.

The design direction explicitly excludes game-engine scope, forced 3D, literal always-running forest simulation, React-owned native window management, a custom terminal emulator, and expensive effects as desktop prerequisites. Advanced environmental effects must be optional, hardware accelerated on the production path, bounded and dispensable without loss of core functionality.

## Scope admission

A proposed feature must identify the user journey, canonical owner, state lifecycle, existing applications/services/protocols/libraries/frameworks evaluated, why they are insufficient or unsuitable, failure/security implications, testable acceptance criteria and cost to the first usable desktop. A new implementation of conventional desktop functionality requires an explicit reuse-gap justification. Any proposal that changes Context isolation, persistence or host integration requires explicit security review and ADR.
