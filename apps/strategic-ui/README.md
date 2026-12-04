# Strategic Interface

React + TypeScript graphical client for ORRERY-specific interfaces and composition where existing software does not adequately meet a requirement. React is not the mandatory renderer for desktop components and does not replace existing Wayland clients. It owns its graphical content composition, component-specific interaction, transient UI state, accessibility and user-intent orchestration. The Rust/Smithay compositor owns native surface lifecycle, placement, visibility, focus and input policy, and implements protocol-defined desktop roles as required by adopted clients. This client consumes compositor presentation contracts, prepared revisioned scene snapshots and typed runtime events/commands; it does not own desktop component lifecycle, canonical entity identity, relationships, persistence or transformation truth.

Three.js is the preferred candidate for the first spatial-rendering prototype, pending M006 validation. Keep it inside a renderer adapter. React renders the Strategic Interface's surrounding controls, in-application panels and accessibility. This does not implement or replace independent desktop panels; those are adopted as existing Wayland clients where possible. The compositor owns native surface presentation and policy. The adapter owns Three.js canvas/render lifecycle, cameras, scene objects, materials, geometry and GPU resources. Three.js Object3D identity and hierarchy are not ORRERY identity or semantic relationships.

M006 must compare direct Three.js integration with React Three Fiber, validate WebGPU/WebGL on the actual Linux host, test fallback/reduced mode, and benchmark realistic scene density, LOD, culling, paging, memory, frame times and selection latency.

Not every view is 3D. React/SVG/canvas or other specialised renderers may be more suitable for timelines, tables, dense comparisons and accessible data views. The renderer-neutral Presentation Engine contract must not depend on Three.js or React Three Fiber.

## Integration-first relationship to desktop software

The Strategic Interface is not intended to recreate conventional desktop utilities. Existing launchers, panels, notification services, status utilities, settings applications and other compatible Wayland clients should be adopted and integrated before equivalent React interfaces are considered. The compositor hosts and applies native presentation policy; the client toolkit remains the choice of the adopted application. React is used for ORRERY-specific interfaces and for composition that cannot be met adequately by existing software.

## Relationship to terminal applications

The Strategic Interface is one optional React/TypeScript Wayland client for ORRERY-specific graphical functionality. It participates in the compositor's native presentation policy but does not own native surface lifecycle or placement. Adopted third-party desktop clients remain independent applications using their own toolkits. It does not render terminal cells or embed OpenTUI as a React component. ORRERY terminal applications are separate PTY-based processes, preferably authored with OpenTUI, and may be hosted by an external emulator or by the native ORRERY terminal-surface integration. The Strategic Interface may compose surrounding graphical controls and panel chrome around a terminal surface, but terminal emulation remains the responsibility of an adopted upstream emulator.

See [Terminal Hosting Architecture](../../docs/architecture/TERMINAL_HOSTING_ARCHITECTURE.md).

**Bootstrap status:** The executable UI shell is intentionally deferred to M006. This directory currently contains only its workspace placeholder.
