# Desktop Component Model

**Status:** Accepted architectural direction; implementation remains planned.

## Purpose

ORRERY's launcher, panels, dock, dashboards, status indicators and similar desktop facilities are compositor-managed desktop components. They are not a second window-manager plugin system implemented by React, nor are they merely ordinary application windows with informal conventions.

The native compositor is implemented with Rust and Smithay. **The ORRERY compositor owns the desktop component model and its integration with the Wayland desktop.** Smithay supplies the compositor foundation and protocol machinery; ORRERY defines the component semantics and policies on top of it.

## Ownership

| Responsibility | Owner |
|---|---|
| Desktop component identity and compositor-side lifecycle | ORRERY compositor (Rust/Smithay) |
| Native Wayland surfaces, layer surfaces and protocol state | ORRERY compositor (Rust/Smithay) |
| Component placement, geometry, visibility, stacking and presentation policy | ORRERY compositor (Rust/Smithay) |
| Native focus and input routing/arbitration | ORRERY compositor (Rust/Smithay) |
| Graphical component rendering and UI composition | React + TypeScript component/client implementation |
| Component-specific interaction logic and transient UI state | Individual component implementation |
| Canonical domain state and privileged/domain operations | Node/TypeScript semantic runtime |
| Typed coordination and event transport | Hyrx where justified; not mandatory for every interaction |

The compositor is authoritative for native desktop presentation. The semantic runtime remains authoritative for domain identity and business state. React is a rendering and interaction implementation, not an alternative compositor or desktop lifecycle authority.

## Component presentation contract

A desktop component is a compositor-recognised presentation participant with a stable compositor-side identity and an explicit presentation role. Examples include a launcher, dock, dash panel, dashboard, status area or status indicator.

The compositor is responsible for:
- recognising and tracking the component's native surface attachment;
- associating the surface with its component identity and declared presentation role;
- applying compositor-defined placement, geometry, visibility, stacking and output/workspace policy;
- arbitrating focus and input according to component role and current desktop state;
- handling surface removal, disconnection and compositor-side lifecycle transitions;
- maintaining coherent geometry and interaction regions with the same revisioned presentation model used for rendering and hit-testing.

The component implementation is responsible for drawing its content and implementing its component-specific interaction. It requests or reports state through the defined contracts; it does not independently dictate native placement, bypass focus policy or mutate compositor state.

A component may be rendered by a React/TypeScript client and presented through native Wayland surfaces/protocols. The exact surface and protocol arrangement is an implementation detail to be validated. Do not assume that a React component tree is itself a Wayland surface or that Smithay automatically supplies ORRERY's component registry and semantics.

## Relationship to applications and Workspaces

Desktop components are distinct from ordinary application windows in their compositor presentation role and policy. This does not require inventing a new canonical business-domain entity for every visible widget.

Workspace remains the spatial presentation/navigation domain for ordinary application windows. Desktop components participate in the compositor's desktop presentation model and may have compositor-defined scope/visibility rules (for example, output-wide or Workspace-associated presentation). The implementation must specify those rules explicitly rather than treating every component as an ordinary top-level window by default.

Components do not own Contexts, container lifecycle or application process attribution. Where a component needs domain data or an operation, it uses the semantic runtime's versioned contracts and applicable policy.

## Relationship to React and OpenTUI

React + TypeScript is the graphical implementation framework for component content, composition, accessibility and transient interaction. It does not own:
- desktop component identity or registration semantics;
- native surface lifecycle;
- placement, geometry, visibility or stacking;
- native focus and input arbitration;
- compositor policy or authority.

OpenTUI remains the framework for independent terminal applications. It is not the desktop component framework or compositor renderer. A terminal application embedded as a native terminal surface remains governed by the separate terminal-hosting architecture.

## Messaging

Hyrx is available for typed coordination between runtime subsystems and components where asynchronous events, decoupling or process boundaries justify it. It is not a compulsory hop for local UI state, every pointer event, every frame or every compositor operation. Latency-sensitive surface, focus and input handling remains within the compositor's native execution path. Components invoke domain operations through explicit runtime contracts; messaging does not become canonical state.

## Security and failure boundaries

- A component client does not receive arbitrary compositor authority merely because it is a desktop component.
- Native compositor operations are mediated by compositor-defined protocols and policy.
- Domain operations remain subject to runtime validation and authorization.
- Component failure or disconnection must not compromise compositor integrity or prevent unrelated desktop operation.
- The compositor must handle stale surfaces, invalid requests and disconnects without trusting component-provided geometry or lifecycle claims.
- Component rendering failure may remove or degrade that component; it must not require restarting the compositor or semantic runtime.

## Non-goals

- A competing React-owned desktop component registry or lifecycle manager.
- Treating React DOM nodes as native compositor objects.
- Granting arbitrary compositor internals to component clients.
- Routing all component communication through Hyrx.
- Making every desktop component a separate process or a separate canonical domain entity.
- Replacing Workspace or Context with component-specific variants.

## Implementation status

This document records architectural ownership and contracts. It does not claim that the compositor-side component model, React component clients, protocols or lifecycle implementation already exist. Their concrete representation and integration must be specified and tested in implementation milestones.

## Related decisions

- [Architecture and Separation of Duties](ARCHITECTURE.md)
- [System Specification](SYSTEM_SPECIFICATION.md)
- [Presentation Engine](PRESENTATION_ENGINE.md)
- [ADR-0008: Presentation, Input Routing and Rendering Lifecycle](../decisions/ADR-0008-presentation-input-and-rendering-clarifications.md)
- [ADR-0010: Existing Terminal Emulator and Native Terminal Surfaces](../decisions/ADR-0010-existing-terminal-emulator-and-native-terminal-surfaces.md)
- [ADR-0011: Compositor-Owned Desktop Component Model](../decisions/ADR-0011-compositor-owned-desktop-component-model.md)
