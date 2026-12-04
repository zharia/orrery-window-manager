# ADR-0011: Compositor-Owned Desktop Component Model

- **Status:** Accepted architectural decision
- **Date:** 2026-12-04
- **Context:** Clarification of ownership for launchers, dock/panel surfaces, dashboards and status components.

## Context

ORRERY intends to provide optional desktop facilities such as launchers, dashboards, dock or dash panels and status indicators. React/TypeScript is the graphical Strategic Interface framework, while the native Wayland compositor is implemented in Rust with Smithay.

Treating React as the owner of a graphical desktop component framework would create a competing authority for native surface lifecycle, placement, focus, visibility and input routing. Treating every desktop facility as an ordinary application window would likewise fail to express compositor-specific presentation policy.

## Decision

1. **The ORRERY compositor owns the desktop component model.** The compositor is implemented using Rust/Smithay. Smithay provides the compositor foundation; ORRERY implements its own component identity, roles, lifecycle and desktop policy on top of that foundation.
2. **The compositor owns native presentation.** Component surface attachment, placement, geometry, visibility, stacking, output/Workspace scope, focus and native input arbitration are compositor responsibilities.
3. **React renders and composes component content.** React/TypeScript implements graphical content, accessibility, component-specific interaction and transient UI state. It does not own desktop component identity, native surface lifecycle or presentation policy.
4. **The semantic runtime owns domain authority.** Canonical domain state and privileged/domain operations remain in the Node/TypeScript runtime. Components use explicit, versioned contracts rather than direct database access or compositor-internal access.
5. **Hyrx is optional coordination infrastructure, not a mandatory UI transport.** Use it where asynchronous events, decoupling or process boundaries justify it. Keep frame, surface, focus and latency-sensitive input paths in the compositor.
6. **Desktop components are distinct by presentation role, not automatically by process or ontology.** A launcher, dock, panel, dashboard or status indicator need not each become a separate process or canonical domain entity.
7. **Component failure is isolated.** A component disconnect or rendering failure must not compromise the compositor or unrelated desktop operation.

## Consequences

- There is one authority for native desktop presentation: the compositor.
- React does not grow a parallel component registry, placement engine or lifecycle manager.
- The compositor must define explicit component roles and their presentation/focus/input policies.
- The exact React-client-to-native-surface arrangement and component registration protocol remain implementation details to be validated.
- Smithay must not be described as automatically providing ORRERY's complete desktop component semantics.
- Existing Workspace, Context, Presentation Engine and terminal-hosting boundaries remain intact.

## Rejected alternatives

- **React-owned desktop component model:** rejected because it duplicates compositor authority over native surfaces and presentation.
- **All components as ordinary top-level application windows:** rejected as the universal model because desktop components require compositor-defined presentation roles and policy.
- **Mandatory Hyrx transport for all UI communication:** rejected because local rendering/input and latency-sensitive compositor operations do not benefit from a brokered messaging hop.
- **A separate universal component process/ontology for every widget:** rejected as unnecessary complexity without a demonstrated lifecycle or isolation requirement.

## References

- [Desktop Component Model](../architecture/DESKTOP_COMPONENT_MODEL.md)
- [Architecture and Separation of Duties](../architecture/ARCHITECTURE.md)
- [System Specification](../architecture/SYSTEM_SPECIFICATION.md)
- [Project Scope](../architecture/PROJECT_SCOPE.md)
- [ADR-0008: Presentation, Input Routing and Rendering Lifecycle](ADR-0008-presentation-input-and-rendering-clarifications.md)
