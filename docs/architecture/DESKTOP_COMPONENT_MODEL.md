# Desktop Component Model

**Status:** Accepted architectural direction; implementation remains planned.

## Purpose

ORRERY's desktop may include launchers, panels, docks, dashboards, status indicators and similar facilities. The default strategy is to adopt existing applications/services and integrate them through established Wayland protocols and APIs. ORRERY does not intend to recreate these facilities or require them to be rewritten as ORRERY components. The compositor applies desktop-specific policy where required; an ordinary compatible Wayland client remains an ordinary client.

The native compositor is implemented with Rust and Smithay. **Smithay supplies the compositor foundation; ORRERY implements only the additional spatial-desktop policy and integration it needs.** Prefer established Wayland protocols (including applicable shell and layer-surface protocols) over bespoke component protocols. Smithay's support for any particular protocol must be checked against the selected version and implementation; the framework does not automatically provide every protocol or desktop policy.

## Ownership

| Responsibility | Owner |
|---|---|
| Native client/surface tracking and compositor lifecycle | ORRERY compositor (Rust/Smithay) |
| Additional desktop-role policy where required | ORRERY compositor (Rust/Smithay), using standard protocols where possible |
| Native Wayland surfaces, layer surfaces and protocol state | ORRERY compositor (Rust/Smithay) |
| Component placement, geometry, visibility, stacking and presentation policy | ORRERY compositor (Rust/Smithay) |
| Native focus and input routing/arbitration | ORRERY compositor (Rust/Smithay) |
| Client-side rendering and UI composition | The adopted client's own toolkit/framework; React only for ORRERY-specific interfaces where appropriate |
| Component-specific interaction logic and transient UI state | Individual component implementation |
| Canonical domain state and privileged/domain operations | Node/TypeScript semantic runtime |
| Typed coordination and event transport | Hyrx where justified; not mandatory for every interaction |

The compositor is authoritative for native desktop presentation. The semantic runtime remains authoritative for domain identity and business state. Each adopted client retains its own rendering and interaction implementation; React is optional and is not an alternative compositor or desktop lifecycle authority.

## Component presentation contract

A desktop-integrated surface is normally an existing Wayland client using a standard protocol understood by the compositor. The compositor may apply additional presentation policy when the protocol or a concrete integration requirement calls for it. Do not create a separate ORRERY component identity/registry for every application or widget unless a demonstrated lifecycle or policy requirement makes it necessary.

The compositor is responsible for:
- tracking native client surfaces and protocol-defined roles;
- applying native placement, geometry, visibility, stacking and output/Workspace policy;
- arbitrating focus and input according to protocol semantics and ORRERY desktop policy;
- handling surface removal, disconnection and compositor-side lifecycle transitions;
- maintaining coherent geometry and interaction regions with the same revisioned presentation model used for rendering and hit-testing.

Additional ORRERY-specific component identity or policy is introduced only when standard client roles and protocols cannot express a required behaviour.

The component implementation is responsible for drawing its content and implementing its component-specific interaction. It requests or reports state through the defined contracts; it does not independently dictate native placement, bypass focus policy or mutate compositor state.

An adopted component may use GTK, Qt, wlroots-oriented client libraries, a toolkit-specific renderer, React or another implementation technology. It participates through the Wayland protocols and APIs it actually supports; ORRERY does not impose React. The exact surface arrangement is validated per integration target. A React component tree is not itself a Wayland surface, and Smithay does not automatically supply ORRERY-specific policy.

## Relationship to applications and Workspaces

Where desktop-specific policy is required, a surface may have a compositor-recognised role distinct from an ordinary application window. That role should normally come from an established Wayland protocol. This does not require a bespoke ORRERY component entity, registry or process for every visible widget.

Workspace remains the spatial presentation/navigation domain for ordinary application windows. Desktop components participate in the compositor's desktop presentation model and may have compositor-defined scope/visibility rules (for example, output-wide or Workspace-associated presentation). The implementation must specify those rules explicitly rather than treating every component as an ordinary top-level window by default.

Components do not own Contexts, container lifecycle or application process attribution. Where a component needs domain data or an operation, it uses the semantic runtime's versioned contracts and applicable policy.

## Relationship to React and OpenTUI

React + TypeScript is one available implementation framework for ORRERY-authored graphical content, composition, accessibility and transient interaction. It is not the universal desktop component framework and is not required for adopted clients. It does not own:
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

## Integration-first rules

1. Adopt an existing application or service when it meets the user and integration requirements.
2. Prefer an established Wayland protocol or Linux desktop API over a new ORRERY protocol.
3. Integrate an existing library/framework when embedding is materially better than running an independent client.
4. Compose compatible components through standard protocols and narrow adapters.
5. Build an ORRERY-specific replacement only when a documented requirement cannot be met adequately by the existing ecosystem.

Every proposed replacement must document the candidates considered, the specific incompatibility or unmet requirement, the cost of integration versus implementation, and the maintenance burden introduced. Protocol support and client compatibility must be tested; neither is inferred from toolkit or compositor lineage.

## Non-goals

- A competing React-owned desktop component registry or lifecycle manager.
- A bespoke replacement for an existing launcher, panel, notification daemon, status utility, settings application or other conventional desktop facility without a demonstrated gap.
- Treating React DOM nodes as native compositor objects.
- Granting arbitrary compositor internals to component clients.
- Routing all component communication through Hyrx.
- Making every desktop component a separate process or a separate canonical domain entity.
- Replacing Workspace or Context with component-specific variants.

## Implementation status

This document records architectural ownership and integration contracts. It does not claim that protocol support, client compatibility or compositor policy is already implemented or tested. Their concrete representation and integration must be specified and tested in implementation milestones.

## Related decisions

- [Architecture and Separation of Duties](ARCHITECTURE.md)
- [Integration and Reuse Review](INTEGRATION_REUSE_REVIEW.md)
- [System Specification](SYSTEM_SPECIFICATION.md)
- [Presentation Engine](PRESENTATION_ENGINE.md)
- [ADR-0008: Presentation, Input Routing and Rendering Lifecycle](../decisions/ADR-0008-presentation-input-and-rendering-clarifications.md)
- [ADR-0010: Existing Terminal Emulator and Native Terminal Surfaces](../decisions/ADR-0010-existing-terminal-emulator-and-native-terminal-surfaces.md)
- [ADR-0011: Compositor-Owned Native Presentation and Desktop Integration](../decisions/ADR-0011-compositor-owned-desktop-component-model.md)
- [ADR-0012: Integration-First Desktop Ecosystem](../decisions/ADR-0012-integration-first-desktop-ecosystem.md)
