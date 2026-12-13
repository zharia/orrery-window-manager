# Presentation Engine

- Status: Architectural direction; implementation deferred to M006+
- Normative terms MUST, MUST NOT and SHOULD are requirements.

## 1. Purpose and boundary

The Presentation Engine converts authoritative, revisioned information-environment state into prepared visual representations. It is the boundary between the Information Environment Runtime's domain model and the Strategic Interface's rendering implementation.

It is not a second ontology, general-purpose scene editor, GPU API or replacement for the compositor. It MUST NOT become authoritative for entity identity, semantic relationships, provenance, transformation truth or durable session state.

It may initially be implemented as packages within the Node runtime, with expensive preparation in bounded workers. A separate process/native worker is an evidence-led future decision.

## 2. Three distinct models

1. **Canonical information model:** entities, relationships, spaces, contexts, evidence, provenance and transformations. Runtime-owned.
2. **Presentation scene graph:** revisioned, contextual, derived nodes describing hierarchy, anchors, bounds, visual encodings, LOD alternatives and references to canonical entities/representations.
3. **Render graph:** renderer-owned passes, pipelines, textures, buffers, synchronization and concrete draw/dispatch work.

These models MUST NOT be conflated. A scene node is not an entity; a render resource is not a representation identity; scene hierarchy does not imply semantic containment. Scene nodes carry stable presentation IDs and explicit canonical references. Many nodes may represent one entity in different contexts or views.

## 3. Responsibilities

- Scene Graph Builder: constructs immutable scene snapshots from canonical projections.
- LOD Manager: selects visual, semantic, structural, data and interaction detail.
- Visibility Engine: applies contextual, spatial, viewport and screen-space visibility constraints.
- Layout Coordinator: calculates deterministic placement and bounded transitions.
- Scene Pager: loads/unloads scene fragments and large contextual data asynchronously.
- Resource Manager: tracks CPU/GPU preparation, residency, budgets and safe retirement.
- Transition Coordinator: coordinates revision changes and continuity-preserving transitions.
- Presentation Cache: caches derived work keyed by explicit inputs and revisions.

These are logical responsibilities, not a mandate for one package/process per component.

## 4.1 Resolved geometry and interaction consistency

For each published scene generation, the Presentation Engine MUST provide a resolved geometry result consumed consistently by rendering and interaction. At minimum, the result identifies the presentation node, coordinate frame, resolved transform, bounds, effective clip, visibility/occlusion status, paint-order key and optional interaction region.

Layout, visibility/culling, clipping, paint ordering, pointer hit-testing, hover/selection targeting and accessibility bounds MUST derive from this result or deterministic backend projections of it. A renderer adapter MUST NOT maintain an independent semantic hit-test/layout model that can disagree with the published geometry. Backend pixel coverage may differ at rasterisation boundaries; the adapter must still map hits to the correct presentation-node ID and scene generation.

A hit/pick result is valid only for the scene generation against which it was computed. If the current scene generation has advanced, reject or re-resolve the result; never dispatch an action against a stale node mapping. Hit testing respects clipping, visibility, paint order and interaction policy. Coordinate transforms remain explicitly framed, including output-logical, output-physical, viewport and spatial/world frames.

This is a consistency contract, not a mandate for one geometry library or one layout algorithm. Spatial scene layout, conventional UI layout and native-window geometry may use distinct policies while producing compatible resolved geometry records.

## 4. Renderer adapter boundary

The engine emits renderer-neutral descriptions: stable presentation-node IDs, canonical correspondence, geometry intent, transforms with named coordinate frames, bounds, semantic style tokens, text/assets, LOD alternatives, interaction affordances and aggregation/omission metadata.

A renderer adapter compiles these descriptions into backend-specific scene and render structures. It owns backend object identity, resource allocation, GPU synchronization and disposal. Backend handles MUST NOT cross the presentation contract or be persisted as domain state.

Three.js is the preferred candidate for the first spatial renderer prototype, subject to M006 validation:
- Three.js Scene/Object3D hierarchy is a backend implementation detail, not the canonical presentation graph.
- Three.js objects, geometries, materials, textures, render targets, cameras and renderer instances are transient and revision-scoped.
- Picking resolves through a versioned adapter mapping from backend pick/object to presentation-node ID and then canonical references. Do not embed mutable domain objects in scene nodes or userData.
- React Three Fiber may be evaluated as an adapter. Its reconciler/component model MUST NOT enter renderer-neutral contracts.
- WebGL and WebGPU capability differences are explicit adapter capabilities; feature parity is not assumed.
- React/SVG/canvas remain valid alternative renderers. Not every information space should be 3D.

## 5. Revision and snapshot contract

Every scene snapshot MUST identify canonical runtime/entity/context revisions; information space, context, view and output/viewport frame; scene schema and layout/LOD policy versions; transformation/projection versions; build generation; creation time; and resource dependencies.

Build from immutable inputs. Publish atomically only if input revisions and request generation remain current. Cancel obsolete work where practical; otherwise discard it. A stale completion MUST NOT overwrite newer navigation, layout or context. Consumers may retain the last valid snapshot while a replacement is prepared.

Scene snapshots are derived and rebuildable. Persist user-authored anchors, pins, layout constraints, bookmarks and preferences as domain/session state; do not persist transient GPU objects or treat generated coordinates as canonical unless explicitly committed.

## 6. Asynchronous preparation pipeline

1. Receive typed view request and capture input revisions.
2. Resolve context, permissions and information-space projection.
3. Fetch bounded canonical data through runtime services.
4. Construct scene nodes and explicit entity/representation correspondence.
5. Apply hierarchy and LOD; calculate layout and bounds.
6. Run visibility and resource-demand analysis.
7. Prepare renderer-independent assets and renderer-specific resources asynchronously.
8. Validate generation/revisions and resource budget.
9. Publish prepared snapshot and transition UI to it.
10. Retire obsolete resources only after consumers and in-flight GPU work release them.

No database query, unbounded graph traversal, blocking IPC, layout solve, asset decode or GPU allocation belongs in compositor frame/input callbacks or React render functions.

## 7. LOD

LOD is semantic as well as graphical:
- **Visual:** geometry, text, labels, effects and texture fidelity.
- **Semantic:** category/summary → salient attributes → detailed properties/evidence.
- **Structural:** project → subsystem → package → file; cluster → member.
- **Data:** aggregate/statistics → sampled records → full detail.
- **Interaction:** overview selection → contextual actions → direct manipulation.

Each alternative declares omissions, aggregation/approximation and drill-down path. Low-detail MUST NOT imply omitted entities/relationships do not exist. Selection/navigation remain possible at overview levels. Thresholds require hysteresis.

## 8. Visibility and culling

Visibility is a presentation decision, not semantic fact. Apply measurable stages: context eligibility; information-space scope; structural/region traversal; spatial bounds; viewport clipping; screen-space/LOD; overlap/occlusion; renderer submission.

Hidden, filtered, off-screen, occluded, unloaded and nonexistent are distinct states. UI affordances should make meaningful exclusions discoverable.

## 9. Paging and resource lifecycle

Large spaces MUST be pageable. Scene fragments/resources use Requested → Loading → Preparing → Resident → Dormant → Evictable → Released, with Failed/Cancelled paths. Transitions are observable and idempotent.

Budgets account for CPU/GPU memory, decoded assets, scene-node counts and concurrent preparation. Eviction considers recency, visibility, view importance, pinning, transition dependencies and reuse. Pinned content and in-flight transition resources are protected. GPU resources are not destroyed until submitted work referencing them completes. Allocation failure falls back to lower detail/reduced mode.

Renderer adapters MUST deterministically dispose geometries, materials, textures, render targets and other owned resources. Removing a node from a Three.js scene does not itself release every referenced resource. Shared resources need explicit ownership/reference counting. Device/context loss and renderer teardown are tested lifecycle events.

## 9.1 Presentation-node lifecycle and ownership

Presentation-node lifecycle MUST distinguish reversible detachment from final destruction:

- **Attach/detach:** changes parentage or membership in a published/prepared scene. Detachment alone does not imply destruction; a node may be reparented or retained for reuse.
- **Destroy:** terminal, idempotent transition. It unregisters the node from indexes, releases node-owned CPU resources and subscriptions, invalidates interaction/focus references and schedules release of node-owned backend resources.
- **Recursive destroy:** explicit operation for owners that own an entire subtree. Parent destruction MUST NOT silently destroy independently owned/shared children.
- **Retirement:** backend resources referenced by submitted GPU work remain alive until the relevant completion/fence/lifetime condition is satisfied.

Each resource has one declared owner or an explicit shared-ownership/reference-count policy. Disposal is deterministic and idempotent; shared assets are released only when their final owner/reference is gone. Reparenting must not trigger final cleanup. Renderer teardown, device/context loss, failed preparation, cancellation and partial construction all exercise the same ownership rules.

These rules apply to ORRERY's renderer-neutral presentation objects and adapter-owned resources, without importing a third-party class hierarchy or lifecycle API.

## 10. Multi-view and coordinate frames

Views may share canonical state but maintain independent snapshots, camera/navigation, LOD, viewport and budgets. Cross-view selection resolves through canonical identity, not shared scene-node pointers.

World, region, output-logical, output-physical, viewport and surface coordinates remain distinct. Large-scale CPU calculations SHOULD use double precision where needed. GPU-relative coordinates may use camera-relative origin and suitable local precision. Origin rebasing MUST NOT alter canonical identity or saved anchors.

## 11. Traversal

Presentation traversal may support bounds, visibility, LOD, selection, hit testing, transition planning and diagnostics. It MUST be bounded/cancellable where appropriate and operate on immutable revisions. Semantic graph queries belong to runtime domain services.

## 12. Observability and acceptance

Record scene build duration, node counts, context-resolution cost, layout duration, LOD distribution, culling ratios, page-in/out latency, CPU/GPU residency, allocation failures, cache hit rates, stale-build discards, transition duration, frame/present timing, draw calls, GPU timings where available, resource counts and revision lag.

Acceptance requires deterministic results for identical inputs/policies, stale-result rejection, no canonical-state mutation from presentation, bounded memory, graceful paging/OOM behaviour, identity continuity across views, deterministic resource retirement and no blocking work in frame/input-critical paths.


## Organic visual language and design tokens

The Presentation Engine consumes renderer-neutral visual descriptions and design tokens; it does not own palette generation or domain semantics. The approved [Living Computational Ecosystem Art Direction](../design/ART_DIRECTION.md) defines the visual language. M006's pure Chromatic Engine supplies deterministic theme tokens, semantic roles and material parameters. Renderer adapters translate these into backend-specific materials, geometry and effects. Environmental variation must not redefine semantic colours, canonical identity, visibility or authorisation.

Organic branching, landmarks, atmospheric depth and adaptive detail are presentation concerns. Persistent spatial landmarks may be represented in OpenUSD when they have durable presentation value; transient particles, shader noise and decorative geometry remain renderer-owned and disposable. All generated work is bounded, revision-aware, LOD-aware and kept off compositor input/frame-critical paths. The interface remains functional with effects disabled.
