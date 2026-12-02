# Presentation Scene Graph Model

## Design rule

The scene graph is a derived presentation structure. It is not the canonical information graph and not the renderer's render graph. It may be a tree, DAG or composition of subgraphs as required by presentation, but its structure MUST NOT be interpreted as semantic truth.

## Node contract

A scene node should carry:
- stable presentation-node ID within the presentation identity namespace;
- node kind (group, entity reference, representation, aggregate, annotation, spatial anchor, viewport aid, loading/error placeholder);
- zero or more canonical entity/relationship/space references;
- context and view scope;
- parent/child or edge relationships with presentation-only semantics explicitly named;
- local transform, bounds and coordinate-frame ID;
- visual/semantic encoding references;
- selectable/actionable capabilities;
- LOD alternatives and aggregation metadata;
- provenance back to canonical revision and transformation;
- lifecycle/resource references where relevant.

Do not copy the full canonical entity graph into every scene. Use compact references and bounded view projections. Avoid storing arbitrary executable callbacks in persisted scene data.

## Identity and correspondence

Canonical entity identity, representation identity, scene-node identity and renderer-resource identity are four distinct namespaces. A scene node may correspond to multiple entities (aggregate) or one entity may have many nodes (multi-view/context). Correspondence MUST be explicit and versioned. Selection resolves from scene node to canonical references through this mapping.

## Scene graph invariants

- Scene construction does not mutate canonical domain state.
- Scene hierarchy does not imply canonical Contains/BelongsTo.
- Scene adjacency does not imply semantic RelatedTo.
- Visual absence does not imply domain absence.
- Every aggregate declares membership and aggregation policy.
- Every lossy or sampled projection declares omissions/coverage.
- All transforms name source/destination coordinate frames.
- A snapshot is immutable after publication.
- Cross-view navigation uses canonical identity and runtime commands, never pointer identity.

## Layout and graph shape

Use hierarchical grouping where it improves traversal, but permit shared references and overlays without duplicating canonical entities. Cycles in semantic relationships MUST NOT be naively expanded into recursive scene children. Represent cross-links as explicit scene edges/overlays or navigable references. Apply bounded traversal depth and aggregation.

## Renderer independence

The scene model should be renderer-neutral. It may describe semantic style tokens, geometry intent, bounds, text, assets and interaction affordances, but MUST NOT embed Vulkan/WebGPU handles, command buffers, shader objects or backend synchronization primitives. Renderer adapters compile scene descriptions into render-graph resources.
