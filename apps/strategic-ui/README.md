# Strategic Interface

React + TypeScript client for ORRERY. Owns presentation, interaction, transient UI state, accessibility and visualisation. WebGPU is preferred for complex rendering, pending M006 Linux host validation.

The UI consumes versioned snapshots/events and issues typed commands. It does not own canonical entity identity, relationships, persistence or transformation truth.
