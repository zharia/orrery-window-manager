# M001 — Native Compositor Foundation

- Status: Planned
- Objective: Reliable minimal Rust/Smithay Wayland compositor with window lifecycle, focus and fallback.
- Dependencies: Repository bootstrap.

## Scope

Rust/Cargo workspace; Smithay capability spike; process skeleton; native Wayland clients; input/focus; output lifecycle; XWayland feasibility; fallback.

Use the [Wayland Protocol Reference](../../docs/architecture/WAYLAND_PROTOCOL_REFERENCE.md) as the protocol inventory and M001 validation baseline. Verify support and exact APIs against the resolved Smithay version and enabled features. Do not implement a broad bespoke protocol set without a concrete client requirement. The reference distinguishes core requirements, desktop-shell interoperability, output/input/presentation extensions and later optional protocols.

## Sprint breakdown

S001-01 toolchain; S001-02 compositor skeleton; S001-03 native surfaces/input/fallback.

## Acceptance criteria

- [ ] Reproducible build with exact Smithay version and enabled backend/features recorded.
- [ ] Core Wayland globals, SHM buffer path, XDG Shell toplevels and popups validated.
- [ ] Keyboard/pointer focus and basic clipboard behaviour validated.
- [ ] WLR Layer Shell interoperability validated for selected desktop-shell clients, including exclusive-zone behaviour.
- [ ] Output announcement and lifecycle validated; multi-output behaviour documented.
- [ ] linux-dmabuf and presentation-time support assessed against the selected renderer/backend; SHM fallback remains functional.
- [ ] Required versus deferred protocols and any unsupported client requirements recorded in the protocol reference.
- [ ] Native test client displays; focus/close work.
- [ ] Compositor remains usable without Node.
- [ ] Tests and manual environment documented.

## Reference

- [Wayland Protocol Reference](../../docs/architecture/WAYLAND_PROTOCOL_REFERENCE.md)
- [Smithay 0.4 API documentation](https://docs.rs/smithay/0.4.0/smithay/)
