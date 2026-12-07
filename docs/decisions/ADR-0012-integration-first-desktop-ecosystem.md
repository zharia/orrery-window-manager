# ADR-0012: Integration-First Desktop Ecosystem

- **Status:** Accepted architectural decision
- **Date:** 2026-12-04
- **Context:** Project-wide clarification of ORRERY's relationship with the existing Linux and Wayland ecosystem.

## Context

ORRERY is intended to combine containerised development Contexts with a distinctive spatial Wayland desktop. It is not intended to recreate a conventional Linux desktop stack or to replace mature applications merely to make them appear native to ORRERY.

The Linux/Wayland ecosystem already provides applications, desktop services, protocols, libraries and UI frameworks for many conventional facilities: launchers, panels, docks, notifications, status indicators, settings interfaces, terminals and more. Reimplementing these creates duplicated functionality, additional maintenance and compatibility obligations, and diverts effort from ORRERY's differentiating concerns: Context execution, spatial Workspaces, orchestration, isolation and coherent integration.

Smithay is the compositor foundation, not a complete desktop environment or a catalogue of ready-made components. ORRERY must implement its own compositor policy, but should not mistake that responsibility for a mandate to rebuild the applications and services that run on top of it.

## Decision

1. **Reuse is the default.** ORRERY MUST prefer adopting an existing application or service when it meets the user and integration requirements.
2. **Prefer established interoperability.** ORRERY SHOULD use existing Wayland protocols, Linux desktop APIs and stable application interfaces before defining ORRERY-specific protocols or APIs.
3. **Integrate libraries/frameworks where appropriate.** When an independent client is unsuitable, ORRERY SHOULD evaluate existing libraries and frameworks for direct integration behind a narrow adapter.
4. **Compose rather than duplicate.** Compatible applications and services SHOULD be composed into a coherent desktop through standard protocols and bounded integration contracts.
5. **Build only for a demonstrated gap.** A new ORRERY-specific implementation of conventional desktop functionality requires a documented explanation of why existing applications, services, protocols, APIs or libraries are inadequate.
6. **Preserve client autonomy.** Existing Wayland applications remain independent clients wherever possible. They are not required to be rewritten in React, converted into ORRERY plugins or coupled to ORRERY domain APIs for ordinary operation.
7. **React is optional, not universal.** React/TypeScript is an implementation choice for ORRERY-specific graphical interfaces and composition. It is not a mandatory renderer or component model for third-party desktop software.
8. **The compositor owns native integration and policy.** Rust/Smithay provides the compositor foundation. ORRERY owns native surface management and the spatial-desktop policy needed to host, position, focus and coordinate clients. Established protocols are preferred to bespoke component protocols.
9. **Validate protocol and client compatibility.** Smithay protocol support, protocol versions, client assumptions and required behaviours MUST be verified against the selected implementation. Toolkit identity or wlroots lineage alone does not prove compatibility. Do not assume wlroots-specific libraries or compositor internals can be reused by a Smithay compositor.
10. **Keep custom semantics proportionate.** Add ORRERY-specific component identity, roles, registries or protocols only where standard Wayland client roles and protocols cannot express a concrete requirement. Do not create a new process or canonical domain entity for each widget by default.

## Reuse and implementation order

For each proposed desktop facility, apply this order:

1. Adopt an existing application or service.
2. Use an established Wayland protocol or Linux desktop API to integrate it.
3. Integrate an existing library/framework behind a narrow adapter if process-level adoption is unsuitable.
4. Compose multiple compatible applications/services to satisfy the user journey.
5. Implement a new ORRERY-specific facility only when the above options fail a documented requirement.

This is a decision order, not an absolute rule that forbids custom software. A concrete security, reliability, accessibility, compatibility or product requirement may justify a different choice, but the reason must be recorded.

## Differentiated ORRERY interfaces

The reuse-first rule does not prohibit interfaces that express genuinely ORRERY-specific behaviour. The spatial Workspace overview and the semantic, Context-aware, multimodal gesture launcher are examples of differentiated product functionality rather than attempts to reproduce a conventional desktop shell. Even these interfaces MUST reuse existing application discovery/invocation providers, Wayland protocols, input/accessibility facilities, UI libraries and other suitable infrastructure wherever possible. Their custom scope is the ORRERY-specific semantic and interaction model, not a licence to rebuild generic application catalogues, notification systems, panels or settings utilities.

Before implementing such an interface, evaluate whether an existing application can be adopted or extended through supported interfaces. Record why integration alone cannot satisfy the differentiating requirement.

## Consequences

- ORRERY's engineering effort is concentrated on its differentiating orchestration, Context, Workspace and spatial integration model.
- Existing desktop applications can participate without being rewritten or rendered by React.
- The compositor must support and correctly implement the protocols required by chosen integration targets.
- Integration work includes compatibility testing, configuration, lifecycle, focus, input, output/Workspace behaviour and failure handling.
- Some existing components may be unsuitable because they assume a different compositor, protocol extension, desktop environment or global policy. Incompatibility must be established by testing, not assumed.
- ORRERY avoids maintaining duplicate implementations of mature desktop facilities.
- The project retains freedom to build genuinely differentiated interfaces and services where the existing ecosystem cannot satisfy its requirements.

## Scope and review rule

Use the normative [Integration and Reuse Review](../architecture/INTEGRATION_REUSE_REVIEW.md) for feature proposals and sprint admission. The review records existing candidates, protocol/client compatibility, integration path and reuse-gap justification.


A proposal to build a conventional desktop facility MUST document:

- the user journey and required behaviour;
- existing applications and services considered;
- relevant protocols, APIs, libraries and frameworks considered;
- compatibility and integration findings;
- the specific unmet requirement or unacceptable trade-off;
- the maintenance and security burden of a new implementation.

A feature that merely reproduces an existing facility without a demonstrated integration gap SHOULD be rejected during architecture review.

## References

- [Design Principles](../architecture/DESIGN_PRINCIPLES.md)
- [Project Scope](../architecture/PROJECT_SCOPE.md)
- [Architecture and Separation of Duties](../architecture/ARCHITECTURE.md)
- [Desktop Component Model](../architecture/DESKTOP_COMPONENT_MODEL.md)
- [Integration and Reuse Review](../architecture/INTEGRATION_REUSE_REVIEW.md)
- [ADR-0011: Compositor-Owned Desktop Component Model](ADR-0011-compositor-owned-desktop-component-model.md)
- [Smithay](https://github.com/Smithay/smithay)
