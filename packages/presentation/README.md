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

Dependencies point inward to stable domain contracts; do not import SurrealDB SDK types, React components, Three.js classes, WebGPU/Vulkan objects or Smithay types. Renderer adapters consume presentation contracts. Runtime owns orchestration and persistence.

Three.js is a candidate backend, not a dependency of this package. The presentation model MUST remain usable by 2D renderers and alternative 3D backends. Keep Three.js scene objects and resource handles inside the strategic UI renderer adapter; selection correspondence uses stable presentation IDs and explicit canonical references.

See Presentation Engine, Scene Graph Model, LOD and Visibility, and Scene Paging and Resources.
