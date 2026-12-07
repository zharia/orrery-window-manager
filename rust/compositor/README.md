# Native Wayland Compositor

Rust / Smithay native execution subsystem. Owns Wayland protocol, surfaces, input, focus, outputs, frame scheduling and presentation, plus basic fallback window policy.

## Initial backend

The initial target is direct DRM/KMS, not a nested Winit/X11 compositor:

- udev device discovery and output hotplug;
- libseat session/device ownership;
- DRM/KMS output configuration and presentation;
- GBM buffer allocation;
- EGL + Smithay GLES rendering;
- libinput physical input;
- calloop event integration.

The selected Smithay features are declared explicitly in this crate's Cargo manifest. See [ADR-0013](../../docs/decisions/ADR-0013-native-drm-kms-compositor-backend.md) and the [Smithay 0.4.4 API audit](../../docs/architecture/SMITHAY_0_4_API_FEATURE_AUDIT.md).

The feature selection is not evidence of a working backend. Session acquisition, device setup, renderer creation, output presentation and physical input still require implementation and target-hardware validation. SHM client-buffer support is retained; it must not be confused with a CPU software-composition renderer.

Must remain usable without Node.js or the database. Must not absorb ontology, semantic graph, transformation, session persistence or strategic navigation responsibilities. No blocking IPC in frame/input paths.


## DRM/GBM hardware preflight

An opt-in probe exercises libseat device access and Smithay's DRM/GBM initialisation
without changing connector modes or submitting a page flip. Run it from a dedicated
TTY after the current graphical session has relinquished the GPU:

```sh
ORRERY_DRM_DEVICE=/dev/dri/by-path/pci-0000:26:00.0-card \
  cargo run --manifest-path rust/Cargo.toml -p orrery-compositor -- --probe-drm
```

The device path is explicit by design: DRM card numbering is not stable, and ORRERY
must not assume that the target GPU is `card0`. The probe confirms seat discovery,
libseat opening, Smithay DRM device creation and GBM device creation. It does not
modeset, allocate a scanout buffer, initialise EGL/GLES, or prove page-flip presentation.
