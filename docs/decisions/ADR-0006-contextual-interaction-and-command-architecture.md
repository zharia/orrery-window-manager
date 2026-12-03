# ADR-0006: Contextual Interaction and Command Architecture

- **Status:** Accepted as architectural direction; implementation and usability validation pending
- **Date:** 2026-12-02
- **Context:** Kando Menu repository research

## Context

ORRERY requires fast contextual actions without collapsing its persistent multidimensional information environment into a menu hierarchy. Kando demonstrates effective radial/marking-menu interaction, gesture handling, transient overlay lifecycle and typed action definitions. Its scope is a command menu, whereas ORRERY must preserve canonical entity identity, information-space semantics, spatial continuity and native compositor/runtime boundaries.

## Decision

1. Establish a Contextual Interaction Engine (CIE) as a logical subsystem within the Strategic Interface interaction boundary.
2. Treat radial/marking menus and contextual palettes as transient command surfaces over stable command IDs and canonical entity references.
3. Normalise pointer, keyboard, touch, gamepad and compositor events through input adapters into a common interaction lifecycle.
4. Separate preview from commit; require explicit commit and authoritative acknowledgement for execution.
5. Resolve command applicability from target, Context, view, runtime state and applicable runtime policy.
6. Keep semantic validation and domain mutation in the Node runtime; keep native protocol and privileged native operations in the compositor.
7. Keep command identity independent of menu position, gesture direction, renderer object identity and visual label.
8. Preserve stable directional placement for common marking-menu actions where practical; contextual relevance may change availability/emphasis but should not arbitrarily rearrange learned sectors.
9. Provide keyboard and accessibility alternatives for every essential command.
10. Specify overlay activation, focus capture/restoration, cancellation, multi-output behaviour and teardown explicitly.

## Consequences

### Positive

- Consistent commands across input devices and presentation surfaces.
- Lower interaction latency for frequent contextual operations.
- Safer handling of consequential commands through preview/commit/acknowledgement.
- Better testability of gesture, focus and command semantics.
- Future policy-restricted or remote sessions can expose a truthful subset of operations.

### Costs and risks

- Context resolution and stale-target handling add state-machine complexity.
- Stable sector placement can conflict with dynamic optimisation; stability is preferred for learned common actions.
- Overlay focus behaviour is platform- and compositor-sensitive and requires real-host testing.
- A radial menu may be unsuitable for dense command sets, accessibility needs or precise selection; it remains optional.

## Rejected alternatives

- **Use a menu tree as ORRERY's canonical navigation model:** rejected because a menu hierarchy is only one temporary traversal, not the ontology or full graph of information.
- **Make radial menus the primary persistent desktop:** rejected; ORRERY's persistent spatial and strategic environment remains primary.
- **Execute commands directly from UI callbacks or arbitrary shell strings:** rejected as the default because it bypasses runtime validation, runtime policy and acknowledgement.
- **Adopt Kando's implementation architecture wholesale:** rejected because ORRERY owns a native Wayland compositor and has different runtime, identity and persistence responsibilities.

## Validation required

M006 must demonstrate deterministic interaction state transitions, context/target revalidation, preview without mutation, cancellation, command acknowledgement/error handling, keyboard equivalence, focus restoration, policy/failure fallback and stable directional mapping. Usability testing may revise surface geometry without changing canonical command semantics.
