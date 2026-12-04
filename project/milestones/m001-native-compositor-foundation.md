# M001 — Native Compositor Foundation

- Status: Planned
- Objective: Reliable minimal Rust/Smithay Wayland compositor with window lifecycle, focus and fallback.
- Dependencies: Repository bootstrap.

## Scope
Rust/Cargo workspace; Smithay capability spike; process skeleton; Wayland clients; input/focus; output lifecycle; XWayland feasibility; fallback. Inventory the desktop protocols required by candidate integration targets and validate support/feasibility in the selected Smithay version; do not implement a broad bespoke desktop protocol set without a client requirement.

## Sprint breakdown
S001-01 toolchain; S001-02 compositor skeleton; S001-03 native surfaces/input/fallback.

## Acceptance criteria
- [ ] Reproducible build
- [ ] native test client displays
- [ ] focus/close work
- [ ] compositor usable without Node
- [ ] tests/manual environment documented.
