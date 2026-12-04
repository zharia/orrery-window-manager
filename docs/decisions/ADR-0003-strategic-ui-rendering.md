# ADR-0003: Strategic UI Rendering Strategy

- Status: Proposed; decision gate in M006
- Date: 2026-12-02

React + TypeScript is the UI composition direction. A renderer-neutral Presentation Engine contract is mandatory. WebGPU is preferred for accelerated visualisation where supported, but no host, renderer or GPU API is yet a production commitment.

The rendering architecture MUST consume renderer-neutral, immutable, revisioned presentation scene snapshots. Canonical information state is runtime-owned; presentation scene graph is derived; render graph and GPU resources are renderer-owned. See ADR-0004.

## Three-dimensional renderer candidate

Three.js is the preferred candidate for the first M006 spatial-rendering prototype. It may render 3D scenes and 2D/orthographic presentations. It MUST remain behind a renderer adapter and MUST NOT become the canonical scene or information model.

React owns the ORRERY Strategic Interface's application chrome, controls, accessibility, in-application panels and orchestration. This does not prescribe React for independent Wayland desktop panels or other adopted desktop clients. Three.js owns its canvas/render loop, camera, backend scene objects, geometry, materials and GPU resources. The Presentation Engine owns renderer-neutral scene snapshots and correspondence to canonical entities.

Two integration approaches remain open:
- Direct Three.js: React controls canvas lifecycle while an imperative renderer subsystem owns the Three.js scene and render loop.
- React Three Fiber: a React renderer reconciles declarative React components into Three.js objects.

Do not let this framework choice leak into domain or presentation contracts. Select after comparing lifecycle control, React scheduling, performance, debugging, accessibility, WebGPU maturity and maintainability. R3F is an optional adapter, not an architectural dependency.

## M006 decision gate

M006 compares Linux host strategies for WebGPU/driver support, input/focus, accessibility, GPU lifecycle, memory/startup, packaging, debugging, tests, multi-monitor and fractional scaling. It must include:
- representative Three.js spatial scene and equivalent simpler 2D view;
- WebGPU and WebGL paths where available, including fallback/reduced mode;
- actual target Linux host and driver testing rather than browser support assumptions;
- realistic scene density, instancing/batching, LOD, culling, paging and multi-view tests;
- frame-time percentiles, CPU/GPU memory, draw calls, scene preparation, selection latency and resource retirement measurements;
- direct Three.js versus React Three Fiber comparison;
- explicit record of unavailable features and backend differences.

Record selected host/backend and evidence in a superseding ADR. Do not adopt native Vulkan/VSG solely for advanced scene-graph features. Reconsider only with measured evidence that the selected host/renderer cannot meet requirements.
