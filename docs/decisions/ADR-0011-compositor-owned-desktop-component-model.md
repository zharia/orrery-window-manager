# ADR-0011: Compositor-Owned Native Presentation and Desktop Integration

- **Status:** Accepted architectural decision
- **Date:** 2026-12-04
- **Context:** Clarification of ownership for launchers, dock/panel surfaces, dashboards and status components.

## Context

This decision establishes native compositor ownership, not a requirement to create a bespoke ORRERY component ontology or registry. Protocol-defined client roles and ordinary Wayland clients are the default integration model.

ORRERY needs to host and coordinate desktop facilities such as launchers, panels, dashboards and status indicators. The project intends to reuse existing Linux/Wayland applications and services wherever possible. React/TypeScript is available for ORRERY-specific graphical interfaces; the native Wayland compositor is implemented in Rust with Smithay.

Treating React as the owner of a graphical desktop component framework would create a competing authority for native surface lifecycle, placement, focus, visibility and input routing. Treating every desktop facility as an ordinary application window would likewise fail to express compositor-specific presentation policy.

## Decision

1. **The compositor owns native presentation policy.** Rust/Smithay provides the compositor foundation. ORRERY implements the additional spatial-desktop policy it needs, but prefers established Wayland protocols and client roles over a bespoke component framework. Existing clients remain independent Wayland clients wherever possible.
2. **The compositor owns native presentation.** Component surface attachment, placement, geometry, visibility, stacking, output/Workspace scope, focus and native input arbitration are compositor responsibilities.
3. **Client toolkits remain independent.** Adopted applications render themselves using their existing toolkit. React/TypeScript is available for ORRERY-specific graphical interfaces and composition; it does not own native surface lifecycle or presentation policy.
4. **The semantic runtime owns domain authority.** Canonical domain state and privileged/domain operations remain in the Node/TypeScript runtime. Components use explicit, versioned contracts rather than direct database access or compositor-internal access.
5. **Hyrx is optional coordination infrastructure, not a mandatory UI transport.** Use it where asynchronous events, decoupling or process boundaries justify it. Keep frame, surface, focus and latency-sensitive input paths in the compositor.
6. **Do not recreate conventional desktop facilities by default.** Adopt existing launchers, panels, notification services, status utilities, settings applications and other compatible clients. A desktop-specific presentation role does not automatically require a new process, registry entry or canonical domain entity.
7. **Component failure is isolated.** A component disconnect or rendering failure must not compromise the compositor or unrelated desktop operation.

## Consequences

- There is one authority for native desktop presentation: the compositor.
- React does not grow a parallel component registry, placement engine or lifecycle manager.
- The compositor must implement the protocol and presentation policies required by selected integration targets; standard protocols are preferred to bespoke roles.
- The exact client-to-native-surface arrangement and any additional ORRERY-specific registration semantics remain implementation details to be justified and validated.
- Smithay must not be described as automatically providing ORRERY's complete desktop component semantics.
- Existing Workspace, Context, Presentation Engine and terminal-hosting boundaries remain intact.

## Rejected alternatives

- **Build ORRERY-specific replacements for conventional desktop utilities by default:** rejected because it duplicates mature ecosystem functionality and diverts effort from ORRERY's differentiating orchestration and spatial integration.
- **React-owned desktop component model:** rejected because it duplicates compositor authority over native surfaces and presentation.
- **All surfaces treated identically:** rejected because some clients require protocol-defined desktop roles and compositor policy (for example, layer placement or exclusive zones). Ordinary application clients nevertheless remain ordinary Wayland clients.
- **Mandatory Hyrx transport for all UI communication:** rejected because local rendering/input and latency-sensitive compositor operations do not benefit from a brokered messaging hop.
- **A separate universal component process/ontology for every widget:** rejected as unnecessary complexity without a demonstrated lifecycle or isolation requirement.

## References

- [Desktop Component Model](../architecture/DESKTOP_COMPONENT_MODEL.md)
- [Architecture and Separation of Duties](../architecture/ARCHITECTURE.md)
- [System Specification](../architecture/SYSTEM_SPECIFICATION.md)
- [Project Scope](../architecture/PROJECT_SCOPE.md)
- [ADR-0008: Presentation, Input Routing and Rendering Lifecycle](ADR-0008-presentation-input-and-rendering-clarifications.md)
- [ADR-0012: Integration-First Desktop Ecosystem](ADR-0012-integration-first-desktop-ecosystem.md)
