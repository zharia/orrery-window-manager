# M001 — Native Compositor Foundation

- Status: In progress — S001-01 and S001-02
- Dependencies: Repository bootstrap
- Objective: Deliver a real, minimal DRM/KMS-backed Smithay compositor that hosts ordinary Wayland clients independently of Node and Hyrx.
- Sprint count: 5

Detailed sprint goals, work items and exit criteria: [Canonical M001 plan](../DELIVERY_PLAN.md#m001--native-compositor-foundation).

## Scope
Rust/Smithay; DRM/KMS, libseat, udev, GBM/EGL/GLES; Wayland globals/XDG Shell; input/focus; output lifecycle; selected layer-shell/clipboard support; buffer presentation and fallback.

## Acceptance
Interactive compositor on supported TTY; native test client maps/draws/receives input/closes; output/input lifecycle works; compositor survives runtime/broker absence; no blocking domain work in compositor hot paths; protocol gaps documented.

## References
[ADR-0013](../../docs/decisions/ADR-0013-native-drm-kms-compositor-backend.md) · [Smithay API audit](../../docs/architecture/SMITHAY_0_4_API_FEATURE_AUDIT.md) · [Wayland protocol reference](../../docs/architecture/WAYLAND_PROTOCOL_REFERENCE.md)
