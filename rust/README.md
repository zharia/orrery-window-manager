# Rust workspace

The Rust workspace contains the native Wayland compositor. Smithay owns Wayland protocol and native compositor facts; the compositor must remain usable without Node.

The initial backend is direct DRM/KMS with udev, libseat, libinput, GBM and EGL/GLES. Nested Winit/X11 is not the primary target. See [ADR-0013](../docs/decisions/ADR-0013-native-drm-kms-compositor-backend.md).

The current crate is still a compilation/bootstrap placeholder: selecting Cargo features does not initialise a DRM device, acquire a session, create a renderer or present frames. Those implementation gates are tracked in M001.
