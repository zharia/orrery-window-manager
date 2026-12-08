# Rust workspace

The Rust workspace contains the native Wayland compositor. Smithay owns Wayland protocol and native compositor facts; the compositor must remain usable without Node.

The initial backend is direct DRM/KMS with udev, libseat, libinput, GBM and EGL/GLES. Nested Winit/X11 is not the primary target. See [ADR-0013](../docs/decisions/ADR-0013-native-drm-kms-compositor-backend.md).

The current crate is still a compilation/bootstrap placeholder: selecting Cargo features does not initialise a DRM device, acquire a session, create a renderer or present frames. Those implementation gates are tracked in M001.


## Optional OpenVDB native bridge

`orrery-openvdb-bridge` dynamically loads the versioned OpenVDB C ABI at runtime. It deliberately has no link-time OpenVDB dependency: absence of the shared library disables the optional volume metadata capability without preventing the compositor from building or starting.

The wrapper verifies ABI major version 1, retains the loaded library for function-pointer lifetime, serializes native calls, performs a bounded two-call output-buffer negotiation, validates NUL termination and UTF-8, and returns schema-v1 metadata JSON. Only trusted deployment-controlled library paths may be loaded. Input paths must refer to resolver-staged assets; the bridge does not resolve URIs, verify content digests, admit scene descriptors, decode voxel payloads or expose native pointers.

The OpenVDB evaluation workflow builds the shared library, generates a real VDB fixture, and runs an ignored Rust integration test explicitly against that library. This exercises dynamic loading, ABI negotiation, the bounded two-call buffer protocol and JSON return across the actual Rust/C++ boundary. A production-safe library deployment/loading policy remains outstanding. Actual decoded-grid handles and sampling remain outside this metadata-only ABI.


## Native grid handles and world-space sampling

ABI v1 also exposes opaque, library-owned grid handles. The Rust wrapper acquires a handle through `OpenVdbLibrary::load_grid` and releases it deterministically through `Drop`; the Rust grid borrows the library, so the shared library cannot unload while a native handle exists. C++ objects and OpenVDB pointers remain behind the C ABI. The native handle registry validates stale/foreign handles and serializes sampling versus release.

The initial sampling API accepts world-space metre coordinates and returns a trilinearly interpolated scalar value plus an active-voxel indicator for the nearest voxel. It is a CPU reference path, not a GPU upload interface or production volume renderer. The native/Rust integration test verifies active-density sampling, background sampling and handle lifetime.
