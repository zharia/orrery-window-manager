# ADR-0003: Strategic UI Rendering Strategy

- Status: Proposed; decision gate in M006
- Date: 2026-12-02

React + TypeScript is the UI composition direction; WebGPU is preferred for accelerated visualisation. Do not yet mandate a WebView, browser host or native shell.

The rendering architecture MUST consume renderer-neutral, immutable, revisioned presentation scene snapshots. Canonical information state is runtime-owned; presentation scene graph is derived; render graph and GPU resources are renderer-owned. The Presentation Engine responsibilities and trade-offs are specified in [ADR-0004](ADR-0004-presentation-and-rendering-architecture.md).

M006 compares Linux host strategies for WebGPU/driver support, input/focus, accessibility, GPU lifecycle, memory/startup, packaging, debugging, tests, multi-monitor and fractional scaling. It must include a realistic scene-density/LOD/paging prototype and record selected host in a superseding ADR with fallback rendering/reduced mode.

Do not adopt a native Vulkan/VSG subsystem solely because it offers advanced scene-graph features. Reconsider only with measured evidence that the selected host/renderer cannot meet requirements.
