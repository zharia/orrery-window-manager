# ADR-0008: Presentation, Input Routing and Rendering Lifecycle Clarifications

- **Status:** Accepted architectural clarification
- **Date:** 2026-12-03
- **Context:** Review of OpenTUI and the existing ORRERY presentation/interaction architecture

## Context

OpenTUI is a terminal UI framework with a native rendering core and TypeScript-facing APIs. Its terminal-specific renderer, buffers, Yoga layout and output model are not appropriate dependencies for ORRERY's native Wayland compositor and spatial presentation engine. Its useful lessons are architectural: persistent scene objects with explicit ownership, one geometry model for presentation and interaction, demand-driven frame scheduling, host-agnostic focus-aware key routing, deterministic cleanup and testable rendering seams.

The existing ORRERY architecture already separates canonical information state, renderer-neutral presentation snapshots and backend render resources; it also defines the CIE, typed commands, preview/commit, revision checks and frame invalidation. The review found that some cross-cutting invariants were implicit, and that the CIE lacked a precise focus-aware routing contract. Desktop integration and compositor ownership are clarified by [ADR-0011](ADR-0011-compositor-owned-desktop-component-model.md) and [ADR-0012](ADR-0012-integration-first-desktop-ecosystem.md): the compositor owns native presentation policy, existing clients retain their own toolkits, and React is optional for ORRERY-specific graphical interfaces.

## Decisions

1. **Compositor-owned native presentation.** The Rust/Smithay ORRERY compositor owns native surface attachment, placement, geometry, visibility, stacking, focus and input arbitration. Existing clients use established Wayland protocols and retain their own rendering/toolkit choices. React is optional for ORRERY-specific graphical interfaces, not a universal desktop component renderer. See [ADR-0011](ADR-0011-compositor-owned-desktop-component-model.md) and [ADR-0012](ADR-0012-integration-first-desktop-ecosystem.md).
2. **No OpenTUI dependency in the compositor or Strategic Interface renderer.** OpenTUI is not the rendering framework for ORRERY's graphical desktop, spatial Presentation Engine or native Wayland compositor. This does not prohibit OpenTUI for standalone terminal applications; that use is defined by [ADR-0010](ADR-0010-existing-terminal-emulator-and-native-terminal-surfaces.md). ORRERY adopts selected design principles here, not OpenTUI's terminal renderer, Zig/C ABI, Yoga layout, Bun integration or terminal-specific resource model.
3. **One resolved presentation geometry contract.** Each scene generation publishes resolved geometry, including coordinate frame, transform, bounds, effective clip, visibility/occlusion, paint order and interaction region. Layout, culling, clipping, rendering, hit-testing and accessibility bounds use this same result or deterministic backend projections.
4. **Generation-bound picking.** Hit/pick results carry the scene generation and presentation-node identity. Results from superseded generations are rejected or re-resolved before command dispatch.
5. **Explicit node/resource lifecycle.** Detachment/reparenting is reversible and distinct from final destruction. Destruction is idempotent. Recursive destruction follows declared ownership. Shared resources have explicit shared ownership/reference counts, and GPU resources remain alive until submitted work completes.
6. **Demand-driven Strategic Interface rendering.** Dirty reasons are coalesced; the latest compatible prepared state is rendered; the renderer returns to idle when no visual work remains. Continuous rendering exists only for an owned, bounded animation/transition/live-update reason. This does not alter native compositor frame scheduling.
7. **One focus-aware CIE router.** The existing CIE owns disposable global and target-scoped binding layers, deterministic priority/registration precedence, bounded multi-stroke sequences, focus-path invalidation and queryable active commands/continuations. It does not introduce a second command registry.
8. **Commands remain input-independent.** Keyboard shortcuts, gestures, marking menus, palettes and accessibility actions resolve to stable typed command IDs. Raw input remains available to controls that own it. Focus, native keyboard focus, selected target, Workspace and default launch Context remain distinct.
9. **Headless verification precedes host-specific verification.** Pure geometry, scene snapshot, lifecycle, scheduling and command-routing behaviour is tested through renderer/input fakes before GPU/Wayland adapter integration. Golden visual tests use structural checks and tolerances rather than assuming identical pixels across drivers.
10. **No Yoga or terminal-layout import.** Ordinary panels and controls may use an appropriate UI layout engine, but spatial Workspace geometry remains governed by ORRERY's own presentation policies.

## Consequences

- Rendering and interaction cannot silently disagree about where a node is or whether it can be selected.
- Input modalities share command identity and validation rather than growing parallel command systems.
- Scene/resource teardown is predictable under reparenting, cancellation, renderer loss and partial construction.
- Idle views need not continuously render, while the compositor remains independently deadline-driven.
- More contract and adapter tests are required, but most can run without a GPU or live compositor.

## Rejected alternatives

- **Adopt OpenTUI as the graphical Strategic Interface or compositor UI framework:** rejected because terminal rendering and terminal input are the wrong host model. OpenTUI remains suitable for independent terminal applications under ADR-0010.
- **Import OpenTUI keymap as a dependency:** rejected for now; its concepts are small enough to specify within the existing CIE, avoiding a new dependency and adapter/lifecycle coupling.
- **Create a separate universal input/command subsystem:** rejected because the CIE already owns this responsibility.
- **Let each renderer compute independent hit-test geometry:** rejected because visual and interactive truth would diverge.
- **Keep rendering continuously active by default:** rejected because idle cost is unjustified and obscures scheduling ownership.
- **Treat scene-node removal as destruction:** rejected because reparenting, caching and shared ownership require distinct lifecycle operations.

## Validation

M006 must verify the acceptance criteria in its milestone specification, including deterministic geometry, stale-pick rejection, command routing, sequence invalidation, demand-driven scheduling, idempotent resource lifecycle and headless tests. GPU/Wayland integration then validates adapter-specific behaviour on declared hardware and compositor configurations.

## References

- [OpenTUI repository](https://github.com/anomalyco/opentui)
- [OpenTUI renderer](https://opentui.com/docs/core-concepts/renderer/)
- [OpenTUI renderables](https://opentui.com/docs/core-concepts/renderables/)
- [OpenTUI custom renderables](https://opentui.com/docs/extend/custom-renderables/)
- [OpenTUI lifecycle and cleanup](https://opentui.com/docs/core-concepts/lifecycle/)
- [OpenTUI keymap](https://opentui.com/docs/keymap/overview/)
- [ORRERY Presentation Engine](../architecture/PRESENTATION_ENGINE.md)
- [ORRERY Contextual Interaction Engine](../architecture/CONTEXTUAL_INTERACTION_ENGINE.md)
