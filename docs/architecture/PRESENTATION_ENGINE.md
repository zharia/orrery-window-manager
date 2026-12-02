# Presentation Engine

- Status: Architectural direction; implementation deferred to M006+
- Normative terms MUST, MUST NOT and SHOULD are requirements.

## 1. Purpose and boundary

The Presentation Engine converts authoritative, revisioned information-environment state into one or more prepared visual representations. It is the boundary between the Information Environment Runtime's domain model and the Strategic Interface's rendering implementation.

It is not a second ontology, a general-purpose scene editor, a GPU API, or a replacement for the compositor. It MUST NOT become authoritative for entity identity, semantic relationships, provenance, transformation truth or durable session state.

The engine may initially be implemented as packages within the Node runtime, with expensive preparation in bounded workers. Its placement in a separate process or native rendering worker is an evidence-led future decision, not a prerequisite.

## 2. Three distinct models

1. **Canonical information model:** entities, relationships, spaces, contexts, evidence, provenance and transformations. Owned by the runtime.
2. **Presentation scene graph:** revisioned, contextual, derived nodes describing what may be presented, their hierarchy, anchors, bounds, visual encodings, LOD alternatives and references to canonical entities/representations.
3. **Render graph:** renderer-owned passes, pipelines, textures, buffers, synchronization and concrete draw/dispatch work. Owned by the UI/render backend.

These models MUST NOT be conflated. A scene node is not an entity; a render resource is not a representation identity; scene hierarchy does not imply semantic containment. Scene nodes carry stable presentation IDs and explicit references to canonical IDs. Many scene nodes may represent one entity in different contexts or views.

## 3. Responsibilities

- Scene Graph Builder: constructs immutable scene snapshots from canonical runtime projections.
- LOD Manager: selects visual, semantic, structural, data and interaction detail.
- Visibility Engine: applies contextual, spatial, viewport and screen-space visibility constraints.
- Layout Coordinator: calculates deterministic placement and bounded transitions.
- Scene Pager: loads and unloads scene fragments and large contextual data asynchronously.
- Resource Manager: tracks CPU/GPU resource preparation, residency, budgets and safe retirement.
- Transition Coordinator: coordinates revision changes and continuity-preserving transitions.
- Presentation Cache: caches derived work keyed by explicit inputs and revisions.

These are logical responsibilities, not a mandate for one package/process per component.

## 4. Revision and snapshot contract

Every scene snapshot MUST identify:
- canonical runtime revision(s) and relevant entity/context revisions;
- selected information space, context, view and output/viewport coordinate frame;
- scene schema and layout/LOD policy versions;
- transformation and projection versions where used;
- build generation, creation time and resource dependencies.

Build from immutable inputs. Publish a prepared snapshot atomically only if its input revisions and request generation remain current. Cancel obsolete work where practical; otherwise discard its result. A stale completion MUST NOT overwrite newer navigation, layout or context. Consumers may retain the last valid snapshot while a replacement is prepared.

Scene snapshots are derived/cacheable and rebuildable. Persist user-authored anchors, pins, layout constraints, bookmarks and preferences as domain/session state; do not persist transient GPU objects or treat generated coordinates as canonical unless the user explicitly commits them.

## 5. Asynchronous preparation pipeline

1. Receive a typed view request and capture input revisions.
2. Resolve context, permissions and information-space projection.
3. Fetch bounded canonical data through runtime-owned services.
4. Construct scene nodes and explicit entity/representation correspondence.
5. Apply hierarchy and LOD policy; calculate layout and bounds.
6. Run visibility and resource-demand analysis.
7. Prepare renderer-independent assets and renderer-specific resources asynchronously.
8. Validate generation/revisions and resource budget.
9. Publish the prepared snapshot; transition the UI to it.
10. Retire obsolete resources only after consumers and in-flight GPU work release them.

No database query, unbounded graph traversal, blocking IPC, layout solve, asset decode or GPU allocation belongs in compositor frame/input callbacks or React render functions.

## 6. Levels of detail

LOD is semantic as well as graphical:

- **Visual LOD:** geometry, text, labels, effects and texture fidelity.
- **Semantic LOD:** broad category/summary → salient attributes → detailed properties/evidence.
- **Structural LOD:** project → subsystem → package → file; cluster → member.
- **Data LOD:** aggregate/statistics → sampled records → full detail.
- **Interaction LOD:** overview selection → contextual actions → direct manipulation.

Each LOD alternative declares what is omitted, aggregated or approximated and how the user can drill down. A low-detail representation MUST NOT silently imply that omitted entities or relationships do not exist. Selection and navigation MUST remain possible at overview levels. LOD thresholds require hysteresis to prevent flicker.

## 7. Visibility and culling

Visibility is a presentation decision, not a semantic fact. Apply filters in a staged, measurable pipeline: context eligibility; information-space scope; structural/region traversal; spatial bounds; viewport clipping; screen-space/LOD policy; overlap/occlusion; renderer submission.

Do not equate semantic relevance with geometric visibility. Hidden, filtered, off-screen, occluded, unloaded and nonexistent are distinct states. UI affordances should make meaningful exclusions discoverable.

## 8. Paging and resource lifecycle

Large spaces MUST be pageable. Scene fragments and resources use explicit states such as Requested → Loading → Preparing → Resident → Dormant → Evictable → Released, with Failed/Cancelled paths. State transitions are observable and idempotent.

Budgets account for CPU memory, GPU memory, decoded assets, scene-node counts and concurrent preparation. Eviction policy may consider recency, visibility, view importance, pinning, transition dependencies and expected reuse. User-pinned content and resources needed by an in-flight transition are protected. GPU resources are not destroyed until submitted work that references them has completed. Handle allocation failure gracefully and fall back to lower detail or reduced mode.

## 9. Multi-view and coordinate frames

Multiple views may share canonical state while maintaining independent scene snapshots, camera/navigation state, LOD, viewport and resource budgets. Examples include strategic overview, operational workspace, contextual detail, minimap and secondary output. Cross-view selection resolves through canonical identity, not shared scene-node pointers.

World coordinates, region coordinates, output-logical, output-physical, viewport and surface coordinates remain distinct. Large-scale world coordinates SHOULD use double precision in CPU domain/layout calculations where needed. GPU-relative coordinates may use a camera-relative origin and suitable local precision. Origin rebasing MUST NOT alter canonical identity or saved anchors.

## 10. Traversal and visitors

Presentation-graph traversal may support bounds, visibility, LOD, selection, hit testing, transition planning and diagnostics. Traversals MUST be bounded, cancellable where appropriate, and operate on immutable scene revisions. Do not use scene traversal as a substitute for semantic graph queries; those belong to the runtime's canonical domain services.

## 11. Observability and acceptance

Record scene build duration, node counts, context-resolution cost, layout duration, LOD distribution, culling ratios, page-in/out latency, CPU/GPU residency, allocation failures, cache hit rates, stale-build discards, transition duration, frame/present timing and revision lag.

Acceptance requires deterministic results for identical inputs/policies, stale-result rejection, no canonical-state mutation from presentation, bounded memory, graceful paging/oom behaviour, identity continuity across views, and no blocking work in frame/input-critical paths.
