# M001 — Native Compositor Foundation

- Status: Planned
- Objective: Reliable minimal Rust/Smithay Wayland compositor with window lifecycle, focus and fallback.
- Dependencies: Repository bootstrap.

## Scope

Rust/Cargo workspace; Smithay capability spike; process skeleton; native Wayland clients; input/focus; output lifecycle; XWayland feasibility; fallback.

Use the [Wayland Protocol Reference](../../docs/architecture/WAYLAND_PROTOCOL_REFERENCE.md) as the protocol inventory and M001 validation baseline. The source-level audit is recorded in [Smithay 0.4.4 API and Feature Audit](../../docs/architecture/SMITHAY_0_4_API_FEATURE_AUDIT.md). It confirms the lockfile resolves Smithay 0.4.4 and the current crate enables only `wayland_frontend`; no physical backend, session manager, input backend or renderer is enabled. Treat helper availability separately from ORRERY wiring, compositor policy and runtime support. Do not implement a broad bespoke protocol set without a concrete client requirement.

## Sprint breakdown

S001-01 toolchain; S001-02 compositor skeleton; S001-03 native surfaces/input/fallback.

## Acceptance criteria

- [x] Source/API audit against exact resolved Smithay 0.4.4 and current Cargo features documented.
- [ ] Select and enable an explicit minimal backend/session/allocator/renderer feature set; `wayland_frontend` alone is not a runnable hardware compositor.
- [ ] Reproducible build with exact Smithay version and enabled backend/features recorded.
- [ ] Core Wayland globals, SHM buffer path, XDG Shell toplevels and popups validated.
- [ ] Keyboard/pointer focus and basic clipboard behaviour validated.
- [ ] WLR Layer Shell interoperability validated for selected desktop-shell clients, including exclusive-zone behaviour.
- [ ] Output announcement and lifecycle validated; multi-output behaviour documented.
- [ ] linux-dmabuf and presentation-time support assessed against the selected renderer/backend; SHM fallback remains functional.
- [x] Smithay helper availability, feature gates, required ORRERY wiring and deferred protocol gaps recorded in the API/feature audit.
- [ ] Required versus deferred protocols and any unsupported client requirements recorded in the protocol reference.
- [ ] Native test client displays; focus/close work.
- [ ] Compositor remains usable without Node.
- [ ] Tests and manual environment documented.

## Reference

- [Wayland Protocol Reference](../../docs/architecture/WAYLAND_PROTOCOL_REFERENCE.md)
- [Smithay 0.4.4 API and Feature Audit](../../docs/architecture/SMITHAY_0_4_API_FEATURE_AUDIT.md)
- [Smithay 0.4 API documentation](https://docs.rs/smithay/0.4.0/smithay/)
