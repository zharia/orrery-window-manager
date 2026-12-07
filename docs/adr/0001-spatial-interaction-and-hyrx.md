# ADR-0001: Spatial interaction and Hyrx as the internal communication fabric

- Status: Accepted
- Date: 2026-12-07
- Scope: ORRERY compositor, presentation runtime, Context/Workspace services and future spatial applications

## Context

ORRERY is a spatial Linux desktop whose primary application content is conventional 2D Wayland surfaces. Those surfaces must be placeable, transformable and interactable as objects in a shared 3D scene. Native 3D content and spatial interaction are foundational capabilities, not a later product mode.

ORRERY already selects OpenUSD as its canonical composed scene description and Hyrx as its application messaging and service-contract framework. The current repository also contains an earlier versioned Unix-domain-socket compositor/runtime transport implementation. Maintaining a second bespoke IPC substrate would duplicate framing, correlation, lifecycle, identity, validation and observability responsibilities.

The Wayland client protocol is not an internal IPC choice: ORRERY must continue speaking the standard Wayland protocols to desktop clients. This decision concerns communication between ORRERY-owned components and services.

## Decision

### 1. Spatial interaction is foundational

The presentation and input architecture MUST be spatial from its first production design.

- The scene is expressed in a shared 3D coordinate system with explicit coordinate frames and transform relationships.
- A conventional Wayland surface is represented in the scene by a presentation object referencing the surface. Its visible content is a 2D texture mapped onto a defined plane.
- A presentation object owns spatial placement and presentation properties; the Wayland surface retains protocol identity, buffer lifecycle and client-facing semantics.
- Native 3D objects and 2D surface planes participate in the same scene, hit-testing and interaction model.
- A 2D desktop arrangement is a constrained presentation policy over the spatial model, not a separate competing scene architecture.

### 2. Input is semantic and modality-independent

The input system MUST separate physical device events from spatial interaction and application-facing semantic actions.

The conceptual pipeline is:

1. **Device acquisition:** keyboard, pointer, touch, tablet, controller, tracked pose and future spatial devices.
2. **Normalization:** device-independent samples with timestamps, source identity, coordinate-frame information and capability metadata.
3. **Spatial interpretation:** rays, poses, points, gestures, intersections, hit candidates and interaction volumes.
4. **Target resolution:** deterministic ordering, eligibility, occlusion and interaction policy.
5. **Semantic dispatch:** actions such as point, hover, select, activate, grab, move, resize, scroll, context-action, keyboard focus and cancel.
6. **Protocol adaptation:** translate the resolved interaction into Wayland pointer/keyboard/touch/tablet events where the target is a Wayland client, or into the relevant native service contract for a spatial object.

Raw device events are not themselves the public interaction model. Semantic actions MUST retain source and target context and MUST not assume that every target is a 2D window.

A pointer is a spatial interaction source. In the 2D desktop policy it may be represented by a ray constrained to the display-facing interaction plane; in spatial modes it may originate from a tracked pose or other 3D input device. Both use the same target-resolution and semantic-dispatch concepts.

### 3. OpenUSD is the canonical scene description, not the input authority

OpenUSD describes composed spatial structure, transforms and presentation-relevant geometry. It does not own device state, focus policy, authorization, Wayland surface lifecycle or input delivery.

The runtime maintains the authoritative live interaction state and projects the appropriate scene representation into OpenUSD. Hit-testing may use purpose-built acceleration structures or renderer-specific facilities, provided results are traceable to stable scene-object identities and USD coordinate semantics. The USD stage must not be treated as a high-frequency mutable event queue.

### 4. Hyrx is the sole ORRERY-owned IPC and messaging substrate

All communication between separately executing ORRERY-owned components MUST use Hyrx interfaces and contracts. This includes compositor/runtime communication, service APIs, Context gateways and application-facing ORRERY services.

- Define versioned, typed, domain-specific Hyrx contracts; do not create a second ORRERY-specific socket protocol, message envelope or RPC framework.
- Use Hyrx namespaces and topology to express service boundaries, Context isolation and routing policy.
- Keep authorization and Context-boundary enforcement explicit; transport connectivity is not authorization.
- Use in-process calls only within a deliberately shared execution boundary where no IPC is involved. Where components communicate across a process or isolation boundary, use Hyrx.
- The global broker / per-Context broker topology remains the target architecture, subject to the existing HyrxMQ feasibility gate.
- Hyrx transport choices and broker implementation must be validated against real-time input and scene-control workloads before being frozen.

The standard Wayland protocol remains the client-facing protocol for Wayland applications. Hyrx does not replace Wayland.

### 5. Real-time input and control traffic require explicit performance classes

The semantic model is shared, but not every sample should be treated as a durable event.

Contracts must distinguish at least:

- **Continuous state samples:** pointer pose, ray, hover position and controller pose; latest-value semantics may supersede stale samples.
- **Discrete actions:** button transitions, activation, grab begin/end, key transitions and cancellation; ordered delivery and loss detection are required.
- **State snapshots:** authoritative focus, capture and interaction state used for recovery and reconciliation.
- **Commands and outcomes:** requests to move, resize, activate or manipulate objects, with correlation, deadlines and explicit results.

High-frequency samples must be bounded and coalescible where semantics permit. Discrete transitions must not be silently coalesced or reordered. Backpressure, disconnect and broker restart behaviour must be specified and tested. No claim of real-time suitability is accepted without measurement on the intended Hyrx implementation.

## Consequences

### Positive

- 2D surfaces and native 3D objects share one spatial and interaction model.
- Input semantics can evolve across mouse, touch, pen, controller and tracked devices without rewriting target policy.
- Wayland remains the compatibility boundary for conventional applications.
- ORRERY avoids maintaining a parallel IPC protocol alongside Hyrx.
- Context isolation and service routing can be expressed through the same communication substrate.

### Costs and constraints

- Spatial coordinate frames, hit testing, interaction arbitration and semantic actions must be designed early.
- The compositor needs a stable bridge between Smithay surface identities and presentation-object identities.
- Hyrx must prove it can support the required latency, throughput, ordering, backpressure and failure semantics.
- Existing bespoke compositor/runtime UDS transport code must be migrated to Hyrx and retired; it must not become a permanent second protocol.
- The exact Hyrx Rust integration and broker topology remain subject to implementation feasibility evidence.

## Initial domain concepts

The initial semantic vocabulary should include:

- `InteractionSource`: a device or logical source capable of interaction.
- `InteractionSample`: timestamped normalized state, including coordinate frame.
- `SpatialRay` and `SpatialPose`: spatial query primitives.
- `HitCandidate`: a candidate scene target with intersection data and policy metadata.
- `InteractionTarget`: a stable scene-object identity and target capabilities.
- `Focus`: current keyboard or pointer/hover target, with distinct ownership rules.
- `Capture`: an explicit temporary routing relationship between a source and target.
- `SemanticAction`: a modality-independent intent such as select, activate, grab, move, resize or cancel.
- `InteractionOutcome`: accepted, rejected, cancelled or failed result with reason.

These are domain concepts, not a mandate to create one Hyrx message per type. Contract boundaries and wire representations must follow measured usage and ownership.

## Required validation

1. Define and test a coordinate-frame convention, including surface, Window, Workspace-local, world, camera/view, viewport and output frames.
2. Map a Smithay-managed Wayland surface to a stable presentation object and render it on a transformed plane within a spatial Workspace work area.
3. Define a durable default camera view for each Workspace and navigate continuously between Workspace views without swapping scene contents.
4. Ray-intersect that plane and map the hit coordinate into the correct surface-local coordinate space after composing Workspace and Window transforms.
5. Demonstrate pointer hover, button activation, keyboard focus and pointer capture for a 2D surface through the spatial interaction pipeline.
6. Demonstrate the same semantic action vocabulary against a native 3D test object.
7. Exercise two distinct input modalities against the same target without target-specific semantic duplication.
8. Measure Hyrx latency, throughput, ordering, coalescing, backpressure and recovery for continuous samples and discrete actions.
9. Migrate compositor/runtime communication to Hyrx and remove the bespoke UDS protocol only after equivalent integration tests pass.

## Explicit non-goals

- Replacing the Wayland protocol with Hyrx.
- Requiring every conventional desktop interaction to behave as full 3D manipulation.
- Making OpenUSD the authority for live device state or focus.
- Introducing Bevy, OpenXR or another IPC framework merely to reproduce StardustXR's implementation.
- Claiming hard real-time guarantees before measurement.
