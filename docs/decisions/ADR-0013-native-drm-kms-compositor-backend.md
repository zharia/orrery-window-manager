# ADR-0013: Native DRM/KMS Compositor Backend

- **Status:** Accepted
- **Date:** 2026-12-04
- **Decision owners:** ORRERY architecture
- **Scope:** Initial native compositor backend and rendering path

## Context

ORRERY is a native Wayland compositor built on Smithay. A nested Winit/X11 compositor would be useful as a development harness, but it would not exercise the production responsibilities that determine the compositor's architecture: session ownership, DRM/KMS output lifecycle, GPU buffer allocation/import, physical input, device hotplug and real presentation.

The Smithay 0.4.4 audit established that the current dependency enabled only `wayland_frontend`. A physical compositor requires an explicit backend, session, allocator, renderer and input stack.

## Decision

ORRERY's initial implementation target is a **direct DRM/KMS compositor**.

The initial Smithay feature set is:

```toml
smithay = {
  version = "0.4",
  default-features = false,
  features = [
    "wayland_frontend",
    "backend_drm",
    "backend_gbm",
    "backend_udev",
    "backend_session_libseat",
    "backend_libinput",
    "renderer_gl",
  ],
}
```

The selected path is:

- **Device discovery and display:** udev + DRM/KMS.
- **Session and device access:** libseat through Smithay's session abstraction.
- **Buffer allocation:** GBM.
- **Graphics context and rendering:** EGL + Smithay GLES renderer.
- **Physical input:** libinput, with udev device discovery.
- **Event integration:** calloop.
- **Protocol server:** Smithay Wayland frontend.

The initial target is a single-GPU DRM/KMS compositor. Multi-GPU rendering is deferred until there is a concrete hardware requirement and a tested cross-device import strategy.

### First hardware-validation target

The first target machine reports:

- GPU: NVIDIA GeForce GTX 1650, TU116 (Turing; PCI device family `1F0A`).
- Board subsystem: Micro-Star International (MSI), subsystem device `8d97`.
- Active kernel driver: `nvidia` (the `nouveau` module is present but not active).

The initial implementation remains driver-neutral, but its first hardware spike must explicitly validate NVIDIA's proprietary-driver GBM/EGL path. NVIDIA documents a GBM backend for GBM-based Wayland compositors; this path requires DRM KMS and compatible GBM/EGL components. Do not infer that GBM works merely because the driver is loaded or `nvidia-smi` succeeds.

Before attempting compositor startup, record at least:

```sh
nvidia-smi
modinfo nvidia | grep -E '^(version|license):'
cat /sys/module/nvidia_drm/parameters/modeset
cat /sys/module/nvidia_drm/parameters/fbdev 2>/dev/null || true
ls -l /dev/dri/by-path/
ls -l /dev/dri/
eglinfo -B
```

The `modeset` parameter must report enabled for the intended DRM/KMS path. Confirm that the selected DRM card corresponds to the GTX 1650, that libseat can grant the compositor access, and that GBM allocation plus EGL/GLES initialisation succeed on that same device. Record the NVIDIA driver version, kernel version, GBM/EGL vendor strings and actual presentation result in the hardware test report. The reported active module name does not establish whether NVIDIA's open or proprietary kernel-module flavour is installed.

#### Initial diagnostic results (2026-12-04)

The user supplied the following results from the target machine:

| Diagnostic | Observed result |
|---|---|
| `nvidia-smi` | GeForce GTX 1650; NVIDIA driver/KMD 615.71.09; GPU active and driving a display |
| `modinfo nvidia` | Version 615.71.09; `license: Dual MIT/GPL` (open kernel-module flavour) |
| `/sys/module/nvidia_drm/parameters/modeset` | `Y` |
| `/dev/dri/by-path` | PCI `0000:26:00.0` maps to `/dev/dri/card1` and `/dev/dri/renderD128` |
| `eglinfo -B`, GBM platform | EGL 1.5, vendor NVIDIA; GTX 1650; GLES 3.2 |
| `eglinfo -B`, Wayland platform | EGL 1.5, vendor NVIDIA; GTX 1650; GLES 3.2 |

**Assessment:** NVIDIA GBM/EGL and GLES initialisation are demonstrated on the target GPU. DRM KMS is enabled and the GPU's DRM nodes are present. This is sufficient to proceed with the single-GPU Smithay backend implementation and hardware spike. It does **not** yet demonstrate that ORRERY can open the DRM node through libseat, allocate a GBM scanout buffer, create a KMS framebuffer, modeset a connector, submit a page flip or recover from VT/session transitions.

`eglinfo` also enumerated Mesa EGL devices. One Mesa device probe failed with `driver (null)` / `failed to create dri2 screen`, while the NVIDIA GBM and Wayland platform probes succeeded. Treat this as a failed auxiliary Mesa device enumeration, not as a failure of the NVIDIA GBM platform. Do not silently select the Mesa llvmpipe device as ORRERY's rendering device.

## Explicit exclusions from the initial backend

- Winit and X11 nested backends are not the primary development or production architecture.
- Vulkan is deferred; GLES/EGL is the initial rendering path.
- Pixman is not included in the initial feature set. A client SHM buffer path is a protocol/buffer compatibility requirement, not proof of a software compositor renderer.
- XWayland remains a separate later integration milestone.
- Smithay `renderer_multi` and multi-GPU support are deferred.
- WLR output management is not a prerequisite for compositor-owned DRM/KMS output configuration.

A nested backend may be added later as a separately selected developer convenience, but it must not become a hidden runtime dependency or substitute for DRM/KMS acceptance.

## Operational assumptions and constraints

1. The first deployment target is Linux with a working DRM/KMS-capable GPU driver and a supported GBM/EGL stack.
2. The compositor acquires display/input devices through libseat. It must not assume unrestricted access to `/dev/dri` or `/dev/input`.
3. The session backend owns device acquire/release and must handle VT/session suspension and resumption correctly.
4. Output discovery, connector/mode selection, hotplug, modesetting and page-flip completion are backend facts; semantic Workspace policy remains outside the DRM layer.
5. Advertised DMA-BUF formats/modifiers must be supported by the actual allocator/import/render path. Never advertise guessed capabilities.
6. SHM remains a required Wayland client buffer path. It does not by itself provide a CPU software renderer for final composition.
7. The compositor must continue basic native operation without Node, Hyrx, or the database.
8. Container GPU access is a separate mediated host-integration decision. This ADR does not grant Context containers direct DRM device access.

## Consequences

- The Cargo feature set includes DRM, GBM, udev, libseat, libinput and GLES/EGL support explicitly.
- CI and developer environments need the corresponding Linux development packages.
- Initial hardware validation must occur on a real target machine; CI compilation cannot prove driver or presentation correctness.
- Implementation order begins with session acquisition and one DRM output, then renderer/presentation, physical input, Wayland clients and multi-output lifecycle.
- Backend-specific types remain behind a narrow compositor backend boundary. Domain semantics and Workspace identity do not leak into DRM/KMS implementation details.
- Failure to acquire a session, device or renderer is a clear startup/degraded-mode error. There is no fallback to running the compositor as an ordinary host application or silently changing the execution model.

## Acceptance gates

- [ ] Selected feature set builds reproducibly with the committed lockfile.
- [ ] CI installs and validates the required system development dependencies.
- [ ] Compositor acquires and releases a libseat session correctly.
- [ ] DRM device and at least one connected output are discovered.
- [ ] A GBM buffer is allocated and imported by the selected GLES renderer.
- [ ] A rendered frame is presented through DRM/KMS with completion feedback.
- [ ] Physical keyboard and pointer events arrive through libinput and reach the Wayland seat.
- [ ] VT/session suspend and resume do not leave stale device or renderer state.
- [ ] Output hotplug and mode changes are handled without corrupting surface state.
- [ ] SHM-backed native Wayland client works; DMA-BUF is advertised only for verified formats/modifiers.
- [ ] The compositor operates without Node or database services.

## References

- [Smithay 0.4.4 API and Feature Audit](../architecture/SMITHAY_0_4_API_FEATURE_AUDIT.md)
- [Wayland Protocol Reference](../architecture/WAYLAND_PROTOCOL_REFERENCE.md)
- [M001 — Native Compositor Foundation](../../project/milestones/m001-native-compositor-foundation.md)
- [Smithay v0.4.4 feature declarations](https://github.com/Smithay/smithay/blob/v0.4.4/Cargo.toml)
- [Smithay v0.4.4 DRM backend](https://github.com/Smithay/smithay/tree/v0.4.4/src/backend/drm)
- [Smithay v0.4.4 udev backend](https://github.com/Smithay/smithay/tree/v0.4.4/src/backend/udev)
