# Presentation Package

**Status:** Planned architectural package; not yet implemented.

Owns renderer-neutral, derived presentation contracts:
- immutable scene snapshots and node identity/correspondence;
- scene construction input/output contracts;
- semantic, structural, data, visual and interaction LOD policy;
- visibility state and culling policy;
- scene paging and resource-demand metadata;
- transition and multi-view correspondence contracts.

Does not own canonical ontology/entity identity, semantic graph truth, database access, durable user session state, GPU handles, render passes or compositor lifecycle.

Dependencies should point inward to stable domain contracts; do not import SurrealDB SDK types, React components, WebGPU/Vulkan objects or Smithay types. Renderer adapters consume presentation contracts. Runtime owns orchestration and persistence. See [Presentation Engine](../../docs/architecture/PRESENTATION_ENGINE.md), [Scene Graph Model](../../docs/architecture/SCENE_GRAPH_MODEL.md), [LOD and Visibility](../../docs/architecture/LOD_AND_VISIBILITY.md) and [Scene Paging and Resources](../../docs/architecture/SCENE_PAGING_AND_RESOURCES.md).
