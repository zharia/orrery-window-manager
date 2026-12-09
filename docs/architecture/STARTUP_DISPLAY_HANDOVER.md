# Startup Display Handover

**Status:** read-only scanout export, selected-device EGLImage import and GPU-only offscreen sampling are verified on the target GTX 1650. The persistent compositor now best-effort retains the imported DMA-BUF/EGL texture before creating output surfaces and draws it as the startup background while the existing 440ms Bézier transition fades it away. Survival of the source allocation across the first modeset and stability of its contents remain hardware-acceptance gates.

## Goal

When ORRERY is launched from a Linux virtual-terminal shell, prefer a visual handover in which the existing terminal image remains behind the newly rendered desktop and is then faded away. The ordinary black-to-desktop reveal remains the reliable fallback.

This is a best-effort enhancement, not a startup prerequisite.

## Current ownership sequence

The native compositor creates a libseat session and acquires the selected DRM device through that session. The compositor then creates its DRM/GBM resources and output surfaces. The current startup transition begins with an opaque black veil and reveals the first compositor-owned scene.

The outgoing terminal's final image is owned by the previous display client (typically the kernel VT console/fbcon path, depending on the driver and system configuration). ORRERY must not assume that its framebuffer remains available after the VT/DRM ownership transition.

## Read-only scanout capability probe

A first native probe now inspects the framebuffer reported by each CRTC immediately after libseat opens the selected DRM node and before ORRERY creates output surfaces or submits its first modeset. It uses the existing session-owned DRM FD; it does not open another DRM node, request a second master, alter KMS state, or capture pixels through CPU readback.

The probe uses the DRM CRTC framebuffer query, then DRM framebuffer metadata (GETFB2) and PRIME handle-to-FD export where the kernel exposes GEM handles. Linux only populates the GETFB2 GEM handles for a DRM master or a process with CAP_SYS_ADMIN; metadata may be available without exportable handles. PRIME export can also fail for driver-specific reasons. Temporary GEM handles are closed after export, while exported DMA-BUF FDs are held until the diagnostic report exits.

Run it from the normal VT launch context:

```sh
ORRERY_DRM_DEVICE=/dev/dri/by-path/<selected-card> \
  cargo run --manifest-path rust/Cargo.toml -p orrery-compositor -- --probe-current-scanout
```

This probe establishes only whether the current CRTC framebuffer can be identified and exported at that point in the handover. It does not yet prove that the framebuffer is the terminal's final image, that its contents remain stable after the first ORRERY modeset, that EGL can import its format/modifier, or that it can be sampled and synchronized safely. It does not change normal startup behaviour.

## Selected-device EGL import probe

The successful PRIME export on the target NVIDIA system established that the active 3840×2160 XR24/linear scanout can be exported through the libseat-owned DRM FD. The next increment uses the existing Smithay EGL/GLES renderer rather than creating a second wgpu EGL display: this renderer is created from the same GBM device owned by the selected DRM resource generation.

The opt-in `--probe-scanout-import` path now:

1. Queries the current CRTC framebuffer before output surfaces are created.
2. Exports its single DMA-BUF plane and preserves the kernel-reported dimensions, fourcc, modifier, stride and offset in a Smithay `Dmabuf`.
3. Initializes the normal selected-device Smithay EGL/GLES renderer.
4. Checks that the renderer advertises the exact DMA-BUF format/modifier and imports it through `GlesRenderer::import_dmabuf`.
5. Samples the imported texture through Smithay's GLES shader path into a 64×64 renderer-owned offscreen target.
6. Waits on the renderer's bounded EGL completion fence, then drops the imported texture and exits without CPU readback, KMS commit or modeset.

A successful result proves EGLImage import and GPU texture sampling on the selected device. The bounded fence proves completion of this diagnostic sampling operation; it does not establish synchronization with the terminal's producer, retention after the VT owner changes, survival across ORRERY's first modeset, or safe presentation. Those remain separate gates. Any unsupported plane count, format, import, render or fence operation fails closed; normal compositor startup remains unchanged.

The convenience script `scripts/diagnostics/probe-current-scanout.sh` now runs the import-and-sampling probe and automatically reports both success and failure to issue #82. The target GTX 1650 hardware report confirms GPU sampling completed and its EGL fence retired successfully. The lower-level `--probe-current-scanout` inspection command remains available.

## Experimental runtime handover path

The persistent compositor now attempts the handover automatically after acquiring the libseat-owned DRM device and before creating output surfaces:

1. Query and PRIME-export the currently attached CRTC framebuffer through the already-acquired DRM FD.
2. Initialise the normal selected-device Smithay GLES renderer.
3. Import the DMA-BUF as an EGLImage and retain both the DMA-BUF handle and `GlesTexture` in the DRM resource generation.
4. Draw that texture behind the first compositor scene. The existing 440ms cubic Bézier transition alpha is applied to the terminal texture instead of the black veil.
5. Release the retained source only after the final fade frame's GPU completion fence has retired and the independent compositor output buffer has been queued.

This is deliberately best-effort. Missing scanout, export failure or import failure logs a warning and leaves the established black reveal intact. It does not invoke CPU readback or a second rendering device. The retained EGL texture is the original scanout allocation, not a private immutable copy; therefore the source allocation's survival and content stability across the first modeset are not yet established. The first target-hardware startup run must verify that the image remains coherent, does not flicker or tear, and fades cleanly. If the driver invalidates or mutates the source, the runtime path must be revised to create a private GPU-owned snapshot before modeset.

## Required capture/import contract

A terminal-image handover may be enabled only when all of the following are true:

1. The outgoing scanout image can be identified while the previous display owner is still active, without bypassing seat ownership or opening a competing DRM master.
2. The image's backing storage can be retained beyond the VT handover.
3. The storage can be imported by ORRERY's hardware renderer using a supported path (preferably DMA-BUF/PRIME), with format, modifier, plane layout, dimensions and synchronization all validated.
4. The imported image remains valid until the first ORRERY scene frame has been presented and the handover animation has completed.
5. Failure at any stage abandons the image and uses the existing black reveal. No startup failure, software-rendering fallback, blocking GPU readback, or display-mode manipulation is permitted.

A DRM framebuffer ID alone is not sufficient: identifying a framebuffer does not establish that its storage can be exported, imported by EGL, or retained after the previous owner relinquishes the device. A framebuffer readback path would also introduce a GPU synchronization/readback cost and is not the preferred implementation.

## Proposed transition

When a supported retained image is available:

1. Acquire the seat and initialise ORRERY's normal hardware rendering path.
2. Import and validate the retained terminal image.
3. Present the terminal image as the initial output background.
4. Composite the first ORRERY scene above it.
5. Fade the terminal image away using the existing compositor transition curve.
6. Release the retained image only after its final presentation has retired.

When capture or import is unavailable, start with the current opaque-black initial frame and reveal the desktop. The fallback must be visually deterministic and must not delay startup while probing unsupported paths.

## Driver and platform constraints

The handover is driver-dependent. The existence of /dev/fb0, a DRM framebuffer object, or an active KMS CRTC does not prove that its backing storage is exportable or importable. Proprietary and open drivers may expose different console scanout arrangements. The feature must be capability-detected, not inferred from the GPU vendor or a device-node name.

ORRERY's current NVIDIA target must be treated as unsupported until an end-to-end hardware probe proves the complete retention and import contract. Do not add a driver-specific assumption based solely on the presence of nvidia-drm.

## Acceptance

- The existing black-to-desktop startup reveal continues to work when no retained terminal image is available.
- A supported terminal image is shown without a black flash, tearing, stale buffer reuse or software rendering.
- Import failure falls back cleanly without delaying compositor startup.
- The retained image is released only after its last use has completed.
- VT switching, orderly shutdown and error reporting remain unchanged.
