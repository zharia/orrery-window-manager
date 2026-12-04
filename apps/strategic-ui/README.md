# Strategic Interface

React + TypeScript client for ORRERY. Owns application composition, interaction, transient UI state, accessibility and orchestration. It consumes prepared, revisioned scene snapshots and typed runtime events/commands; it does not own canonical entity identity, relationships, persistence or transformation truth.

Three.js is the preferred candidate for the first spatial-rendering prototype, pending M006 validation. Keep it inside a renderer adapter. React owns surrounding controls, panels and accessibility; the adapter owns Three.js canvas/render lifecycle, cameras, scene objects, materials, geometry and GPU resources. Three.js Object3D identity and hierarchy are not ORRERY identity or semantic relationships.

M006 must compare direct Three.js integration with React Three Fiber, validate WebGPU/WebGL on the actual Linux host, test fallback/reduced mode, and benchmark realistic scene density, LOD, culling, paging, memory, frame times and selection latency.

Not every view is 3D. React/SVG/canvas or other specialised renderers may be more suitable for timelines, tables, dense comparisons and accessible data views. The renderer-neutral Presentation Engine contract must not depend on Three.js or React Three Fiber.

## Relationship to terminal applications

The Strategic Interface is the graphical React/TypeScript client. It does not render terminal cells or embed OpenTUI as a React component. ORRERY terminal applications are separate PTY-based processes, preferably authored with OpenTUI, and may be hosted by an external emulator or by the native ORRERY terminal-surface integration. The Strategic Interface may compose surrounding graphical controls and panel chrome around a terminal surface, but terminal emulation remains the responsibility of an adopted upstream emulator.

See [Terminal Hosting Architecture](../../docs/architecture/TERMINAL_HOSTING_ARCHITECTURE.md).

**Bootstrap status:** The executable UI shell is intentionally deferred to M006. This directory currently contains only its workspace placeholder.
