# M001 — Native Compositor Foundation

- Status: Planned
- Objective: Reliable minimal Rust/Smithay Wayland compositor with window lifecycle, focus and fallback.
- Dependencies: Repository bootstrap.

## Scope

Rust/Cargo workspace; Smithay capability spike; process skeleton; native Wayland clients; input/focus; output lifecycle; XWayland feasibility; fallback.

Use the [Wayland Protocol Reference](../../docs/architecture/WAYLAND_PROTOCOL_REFERENCE.md) as the protocol inventory and M001 validation baseline. The accepted backend decision is [ADR-0013: Native DRM/KMS Compositor Backend](../../docs/decisions/ADR-0013-native-drm-kms-compositor-backend.md). The source-level audit is recorded in [Smithay 0.4.4 API and Feature Audit](../../docs/architecture/SMITHAY_0_4_API_FEATURE_AUDIT.md). It confirms the lockfile resolves Smithay 0.4.4. The compositor now selects DRM/KMS, GBM, EGL/GLES, udev, libseat and libinput explicitly; nested Winit/X11 are not the target backend. Treat helper availability separately from ORRERY wiring, compositor policy and runtime support. Do not implement a broad bespoke protocol set without a concrete client requirement.

## Sprint breakdown

- **S001-01 — Toolchain:** Rust workspace, pinned toolchain and CI.
- **S001-02 — DRM/KMS backend:** session/libseat acquisition, udev discovery, DRM device and connector lifecycle, GBM/EGL/GLES renderer bootstrap, calloop integration. An opt-in libseat + udev + DRM + GBM preflight command is now implemented in `rust/compositor/src/hardware_probe.rs`; it deliberately does not modeset. Compile validation and execution on the target TTY remain pending.
- **S001-03 — Native Wayland clients:** compositor state, SHM, XDG Shell, seat, output, focus and popup lifecycle.
- **S001-04 — Desktop shell and input:** layer shell, libinput event routing, clipboard, output lifecycle and policy.
- **S001-05 — GPU buffers and presentation:** linux-dmabuf negotiation, frame scheduling and presentation feedback.

## Acceptance criteria

- [x] Source/API audit against exact resolved Smithay 0.4.4 and current Cargo features documented.
- [x] Select and enable the explicit DRM/KMS + GBM + EGL/GLES + udev + libseat + libinput feature set (ADR-0013).
- [ ] Regenerate and commit `rust/Cargo.lock` with the selected optional dependency graph; verify `cargo check --locked`.
- [ ] Reproducible build with exact Smithay version and enabled backend/features recorded.
- [x] Initial graphics-stack preflight on target hardware: NVIDIA GTX 1650/TU116, driver 615.71.09, open kernel-module flavour, DRM KMS enabled, NVIDIA GBM EGL 1.5 and GLES 3.2 confirmed.
- [ ] libseat session acquisition, DRM device discovery and one physical output validated on target hardware (first target: NVIDIA GTX 1650/TU116; DRM card1 / renderD128).
- [ ] GBM buffer allocation, EGL/GLES renderer initialisation and first DRM/KMS presentation validated.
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
- [ADR-0013: Native DRM/KMS Compositor Backend](../../docs/decisions/ADR-0013-native-drm-kms-compositor-backend.md)
- [Smithay 0.4 API documentation](https://docs.rs/smithay/0.4.4/smithay/)
