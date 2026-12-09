# wgpu GLES ↔ Smithay EGL/GBM interoperability audit

- **Status:** Source audit complete; executable interop remains unverified
- **Date:** 2026-12-07
- **Pinned wgpu source audited:** `v31.0.0`
- **Related:** [ADR-0018](../decisions/ADR-0018-rust-openusd-wgpu-rendering.md), [Smithay API audit](SMITHAY_0_4_API_FEATURE_AUDIT.md)

## Finding

The wgpu GLES backend contains a concrete native DMA-BUF import path. This materially improves the prospects of integrating it with ORRERY's existing Smithay GBM/EGL output path. It does **not** yet prove that the path can import buffers from the particular DRM device selected by ORRERY, or that producer/consumer synchronization is correct.

Two possible integration routes must be distinguished.

## Route A — wgpu-owned EGL context, import Smithay GBM buffers

In wgpu 31, `wgpu_hal::gles::Device::texture_from_dmabuf_fd` imports a single-plane DMA-BUF as a GLES `GL_TEXTURE_2D` through `EGL_EXT_image_dma_buf_import`. The call accepts:

- an owned DMA-BUF file descriptor;
- a wgpu texture descriptor;
- DRM fourcc;
- optional DRM format modifier;
- byte stride and plane offset.

The helper creates an EGLImage, binds it to a GL texture and returns a HAL texture. Its documented constraints are one 2D plane, one array layer, one mip level and one sample. Modifier import additionally requires `EGL_EXT_image_dma_buf_import_modifiers`. Synchronization with the DMA-BUF producer is explicitly outside the helper's contract.

The high-level wgpu API exposes the necessary bridge points: `Device::as_hal::<Gles>()` obtains the backend device guard, and `Device::create_texture_from_hal::<Gles>()` wraps a HAL texture as a wgpu texture. Both are unsafe/backend-specific interfaces and require strict lifetime and descriptor matching. The imported BO must remain alive until all wgpu submissions referencing it have completed. The renderer must not return a GBM buffer to the allocator while wgpu still owns in-flight work against it.

This route can, in principle, render directly into a GBM allocation and avoid an intermediate pixel copy. It is the first route to prototype.

### Device-selection obstacle

The audited wgpu 31 GLES EGL initialisation path selects an EGL display from a Wayland/X11 display handle, or uses the surfaceless/default EGL platform when no supported window-system handle is supplied. It does not expose a public GBM-device selector in the audited instance initialisation path.

ORRERY, by contrast, creates its Smithay EGL display from the explicitly selected GBM device belonging to its DRM resource generation. A wgpu-owned EGL display therefore cannot be assumed to refer to the same physical GPU, particularly on hybrid or multi-GPU systems.

Before importing a Smithay buffer, the prototype must establish that wgpu's EGL display targets the same DRM device as the GBM allocation. Compare device identity using driver/EGL device-query evidence and reject mismatches. If the default EGL display cannot be pinned to ORRERY's selected device, the options are a narrowly scoped wgpu-hal extension/fork that accepts the selected GBM device/display, or another interop route. Silently importing across devices is not acceptable.

## Route B — wrap Smithay's existing current GLES context

wgpu-hal 31 also exposes `gles::Adapter::new_external`, which wraps an already-current GLES context using a supplied GL procedure loader. Its safety contract requires that the external context be current whenever wgpu-hal objects are accessed or dropped.

This may avoid a second EGL context and inherit Smithay's selected GBM device. However, the external adapter's `AdapterContext` has no owned EGL instance/display (`egl = None`). The stock `texture_from_dmabuf_fd` helper explicitly requires those EGL objects and returns `MissingEglContext` / `MissingEglDisplay` when they are absent. Therefore the stock DMA-BUF helper cannot simply be combined with `new_external`.

The lower-level `texture_from_raw` API can wrap a GL texture name created in the shared context. That suggests a possible same-context bridge, but it requires proving that Smithay safely exposes a context-current critical section and GL procedure loader, and that wgpu's high-level core can safely own/use an externally-created HAL adapter. The high-level `Instance::create_adapter_from_hal` API requires the HAL adapter to originate from that instance's internal handle; do not assume the external adapter can be inserted into an ordinary wgpu instance without satisfying this contract. This route remains exploratory.

## Synchronization and ownership requirements

DMA-BUF file-descriptor sharing is not synchronization. The bridge must define:

1. **Producer completion:** Smithay/GBM allocation and any prior GPU writes must be complete before wgpu samples or renders to the allocation.
2. **Consumer completion:** wgpu submissions must complete before Smithay imports, samples or queues the buffer for KMS.
3. **Fence transfer:** use explicit sync-file fences where supported and correctly propagated; otherwise establish the exact implicit-sync guarantees of the EGL/GBM/DRM driver path. Never infer completion from CPU submission return.
4. **Buffer lifetime:** retain the GBM BO, DMA-BUF reference, wgpu texture wrapper and any EGLImage/GL texture resources until all dependent GPU work and KMS use have retired.
5. **Generation fencing:** an imported image is bound to the DRM/GBM/EGL resource generation that created it. Device loss or generation replacement invalidates all imported handles.
6. **Format truth:** preserve fourcc, modifier, plane count, stride and offset from the actual GBM allocation. No guessed format conversion or modifier fallback.
7. **Failure policy:** unsupported import, device mismatch, missing modifier support or unavailable synchronization must fail closed to a documented copy/2D fallback, never corrupt or prematurely recycle the buffer.

## Required prototype

Implement a hardware-gated integration test, separate from the existing llvmpipe offscreen test:

1. Acquire the same DRM/GBM device through the existing Smithay resource owner.
2. Allocate one renderable GBM buffer with a format/modifier supported by both Smithay and wgpu's EGL import path.
3. Export its DMA-BUF metadata and verify the wgpu EGL display is associated with the same DRM device.
4. Import the BO through `texture_from_dmabuf_fd`, wrap it through `create_texture_from_hal`, and render a deterministic WGSL pattern.
5. Wait on the correct GPU completion primitive, then consume the exact same allocation through Smithay's GLES renderer and queue it through the existing output owner.
6. Repeat across resize/reallocation, buffer recycling, surface destruction, output-generation replacement and shutdown.
7. Record whether the path is genuinely zero-copy, which synchronization path was used, and per-frame CPU/GPU/transfer costs.

A test that only imports a DMA-BUF or renders offscreen is not sufficient. The acceptance condition is that the *same GBM allocation* is written by wgpu and subsequently consumed by Smithay/KMS with verified synchronization and lifetime.

## Evidence boundary

- **Verified:** wgpu 31 native GLES backend initialises under Mesa llvmpipe; WGSL pipeline creation, triangle rendering and pixel readback pass in CI.
- **Verified by source audit:** wgpu-hal 31 contains EGL DMA-BUF import and external-current-context APIs with the constraints described above.
- **Not verified:** import of ORRERY's actual GBM buffers, EGL device identity, target-GPU behaviour, shared-buffer synchronization, zero-copy presentation, KMS scanout or performance.


## Compile-time bridge check

Added `spikes/openusd-rust/tests/wgpu_dmabuf_api.rs` to compile the intended high-level bridge: obtain the GLES HAL device with `wgpu::Device::as_hal::<Gles>()`, call `texture_from_dmabuf_fd`, then wrap the imported HAL texture with `wgpu::Device::create_texture_from_hal::<Gles>()` as a colour target. Rust OpenUSD CI [47853281937](https://github.com/zharia/orrery-window-manager/actions/runs/47853281937) passed formatting, Clippy, this bridge-signature compilation, the llvmpipe WGSL draw/readback test and the complete Rust test suite. Core CI [47853282044](https://github.com/zharia/orrery-window-manager/actions/runs/47853282044) passed both compositor Rust and TypeScript jobs. This is compile-time API validation only: the helper is not invoked with a real DMA-BUF, and no Smithay/GBM hand-off is claimed.


## Compile-time API verification update

The isolated Rust spike now contains a Linux compile-time bridge check for the native GLES HAL sequence: obtain the device HAL guard, call `texture_from_dmabuf_fd` with an owned FD plus exact fourcc/modifier/stride/offset metadata, then wrap the returned HAL texture using `Device::create_texture_from_hal`. The test intentionally never fabricates an FD, so it proves API compatibility only. Rust OpenUSD CI [47853281937](https://github.com/zharia/orrery-window-manager/actions/runs/47853281937) passed this check together with the Mesa GLES shader/readback test and the OpenUSD tests; core CI [47853282044](https://github.com/zharia/orrery-window-manager/actions/runs/47853282044) passed TypeScript and compositor Rust.

The exploratory external-current-context test was removed rather than retaining an unsafe call whose `create_adapter_from_hal` precondition was not established. The route remains source-audited, not executable. The first real interop proof remains a wgpu-owned EGL context importing a GBM BO from the exact selected DRM device, with producer/consumer fences and BO lifetime verified.


The Mesa wgpu GLES test additionally asserts that the normal wgpu-owned HAL adapter exposes a non-null raw EGLDisplay and EGL version through `Adapter::adapter_context()`. CI [47854167259](https://github.com/zharia/orrery-window-manager/actions/runs/47854167259) passed this assertion alongside the WGSL draw/readback and DMA-BUF API compile check; core CI [47854167137](https://github.com/zharia/orrery-window-manager/actions/runs/47854167137) passed Rust compositor and TypeScript. This confirms that the stock wgpu adapter has an EGL display usable by its import helper, not that it is the same EGL/DRM device as ORRERY's selected GBM owner. Device identity remains the next gate.


## Hardware experiment protocol

The detailed executable acceptance protocol is now maintained in [wgpu → GBM → Smithay hardware experiment](../testing/WGPU_GBM_HARDWARE_EXPERIMENT.md). It defines the device-identity check, exact GBM metadata, producer/consumer completion, same-BO verification, generation fencing, lifetime/failure matrix and evidence record.

The protocol now has a first executable hardware increment: `--probe-gbm-export` allocates and exports a single-plane GBM BO through the existing generation-owned `DrmResourceOwner`, using ORRERY's selected DRM device and libseat session. It reports allocation metadata and retains the BO/DMA-BUF through the report; it does not modeset.

CI run [47860538208](https://github.com/zharia/orrery-window-manager/actions/runs/47860538208) passed both Rust compositor and TypeScript jobs on code commit `77b65b4f2e11a0b6d7e3b77ee727ade60155a654`. The hardware command has not yet been run on a physical device. No wgpu import, render into the same BO, synchronization, Smithay hand-off, KMS presentation or zero-copy result is established. The next gate is to run the selected-device export probe on target hardware; after that, add verifiable EGL/DRM identity and import of this exact allocation, without creating a second DRM selection path.


## Terminal scanout handover route selection

For the terminal-image startup handover, ORRERY will first use the existing Smithay EGL/GLES renderer rather than wgpu's independent EGL initialisation. Smithay's renderer is constructed from the compositor's generation-owned GBM device, so its DMA-BUF import path is inherently tied to the selected DRM device. The new `--probe-scanout-import` experiment tests `GlesRenderer::import_dmabuf` against the actual outgoing CRTC framebuffer. This does not invalidate the separate wgpu ↔ GBM experiment for scene rendering; it avoids introducing an unnecessary second EGL device-selection boundary into the VT handover path.

The current probe stops after EGLImage import. It does not claim that the texture has been sampled, that synchronization is correct, or that the buffer survives the VT transition and first ORRERY modeset.
