# ADR-0003: Strategic UI Rendering Strategy

- Status: Proposed; decision gate in M006
- Date: 2026-12-02

React + TypeScript is the UI composition direction; WebGPU is preferred for accelerated visualisation. Do not yet mandate a WebView, browser host or native shell.

M006 compares Linux host strategies for WebGPU/driver support, input/focus, accessibility, GPU lifecycle, memory/startup, packaging, debugging, tests, multi-monitor and fractional scaling. Record selected host in a superseding ADR and define fallback rendering/reduced mode.
