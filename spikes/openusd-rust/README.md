# Rust OpenUSD evaluation spike

This isolated crate evaluates the Rust-native OpenUSD implementation. It is
intentionally **not** a member of `rust/Cargo.toml`: upstream `openusd 0.9.0`
requires Rust 1.96, whereas the Smithay compositor remains pinned to its own
toolchain.

## First slice

- Create an in-memory OpenUSD stage.
- Author a minimal ORRERY prim hierarchy using typed Xform/Scope prims.
- Store stable ORRERY identities as namespaced custom attributes, not prim paths.
- Traverse the composed stage.
- Save a USDA stage, reopen it, and verify stable IDs survive.

This is an API and serialization smoke test only. It does not establish
composition parity, production resolver safety, complete schema support,
transactional rollback, or performance.

## Run

From this directory, run `cargo fmt --check`, `cargo clippy --all-targets --
-D warnings`, and `cargo test`.

The local `rust-toolchain.toml` pins Rust 1.96.0, the upstream crate's declared
minimum. The compositor toolchain is unchanged.

## Next gates

1. Compare Rust-composed snapshots against
   `packages/contracts/test/fixtures/openusd-scene-v1.json`.
2. Exercise layer strength, edit targets, references, variants, payload load
   policy, reparenting and transactional edits.
3. Test representative USDA/USDC/USDZ assets against reference OpenUSD.
4. Only then implement the existing versioned Unix scene-service protocol.


## wgpu GLES backend smoke

The evaluation crate also depends on wgpu 31 with the native GLES backend enabled and Vulkan disabled. Its headless CI probe forces Mesa software rendering, selects the `Gl` backend, creates an adapter/device and allocates an offscreen RGBA render target. The successful run selected llvmpipe (LLVM 20.1.2). This is software-backend validation only, not proof of physical GPU support or interoperation with Smithay's EGL/GBM resources.


The GLES test now submits an actual offscreen render pass that clears the texture and submits its command buffer. CI verifies this on Mesa llvmpipe. The next renderer gate is a deterministic WGSL draw/readback, followed by investigating whether wgpu's EGL context/resources can be shared or exported into Smithay's existing EGL/GLES renderer. A successful headless pass is not evidence of that interop.


The wgpu GLES probe now compiles a WGSL shader, draws a triangle into a 64×64 offscreen RGBA texture, copies it to a mapped buffer and verifies the centre pixel. CI run [47849138909](https://github.com/zharia/orrery-window-manager/actions/runs/47849138909) passed on llvmpipe. This validates the native GLES backend's shader/render/readback path in software, not physical GPU behaviour or Smithay resource interoperability.


The Rust adapter also enables `openusd-schemas/geom` and tests standard `UsdGeomXform` authoring plus nested local-to-world composition with `XformCache`. The wgpu probe now compiles WGSL, draws a triangle, copies the 64×64 target into a mapped buffer and checks the centre pixel. CI [47850740230](https://github.com/zharia/orrery-window-manager/actions/runs/47850740230) passed on Mesa llvmpipe; core CI [47850740020](https://github.com/zharia/orrery-window-manager/actions/runs/47850740020) passed. Neither is target-GPU or Smithay interop validation.


## Smithay EGL/GBM interoperability gate

The wgpu 31 source audit is documented in [WGPU ↔ Smithay Interoperability Audit](../../docs/architecture/WGPU_SMITHAY_INTEROP_AUDIT.md). The GLES HAL has a native EGL DMA-BUF import path, but the stock wgpu-owned EGL display is not explicitly pinned to ORRERY's selected GBM device. Its external-current-context adapter path does not carry an EGL display and therefore cannot use that stock DMA-BUF import helper. The next integration prototype must prove same-device identity, import and rendering into the same GBM allocation, synchronization, and subsequent Smithay/KMS consumption. The existing llvmpipe shader test is not a substitute.


A compile-time bridge check in `tests/wgpu_dmabuf_api.rs` verifies that the GLES HAL import API can be called through `Device::as_hal::<Gles>()` and wrapped with `Device::create_texture_from_hal::<Gles>()`. It does not invoke the import against a real allocation. CI [47853281937](https://github.com/zharia/orrery-window-manager/actions/runs/47853281937) passed the compile check, Clippy, existing OpenUSD tests and llvmpipe shader draw/readback; core CI [47853282044](https://github.com/zharia/orrery-window-manager/actions/runs/47853282044) passed. Hardware interop remains open.


## Smithay interoperability boundary

The Linux-only `wgpu_dmabuf_api` test compile-checks the native GLES HAL import and high-level wrapping sequence for a GBM-exported DMA-BUF. It intentionally does not fabricate a file descriptor. The GLES adapter probe also asserts that a wgpu-owned adapter exposes its EGLDisplay/EGL version, which is required by the stock DMA-BUF import helper.

The source audit is in [WGPU ↔ Smithay Interoperability Audit](../../docs/architecture/WGPU_SMITHAY_INTEROP_AUDIT.md). The first real integration route is wgpu-owned EGL importing the exact GBM BO allocated by ORRERY's selected DRM device. EGL/DRM device identity, producer/consumer fences, BO lifetime and KMS presentation remain hardware-gated. An external Smithay-current-context adapter is not wired into high-level wgpu because the required `create_adapter_from_hal` instance-ownership safety contract has not been established.


## Hardware experiment protocol (2026-12-07)

The next gate is an actual GBM allocation from ORRERY's selected DRM resource generation. The acceptance protocol is documented in [wgpu → GBM → Smithay hardware experiment](../../docs/testing/WGPU_GBM_HARDWARE_EXPERIMENT.md).

The protocol explicitly requires wgpu/GBM device identity, exact BO metadata, rendering into that BO, verified producer completion, consumption of the same BO through Smithay, and lifetime/generation tests. It also distinguishes a copy-based bridge from genuine zero-copy.

**Status:** protocol documented; executable hardware harness not yet implemented or run. The current compile-time bridge check and llvmpipe render test do not satisfy this gate.
