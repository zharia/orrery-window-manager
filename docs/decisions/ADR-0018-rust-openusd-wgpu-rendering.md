# ADR-0018: Rust OpenUSD and wgpu Rendering Architecture

- **Status:** Accepted direction; backend interoperability remains a required validation gate
- **Date:** 2026-12-07
- **Related:** ADR-0004, ADR-0005, ADR-0008, ADR-0013, ADR-0017

## Context

ORRERY has adopted OpenUSD as its canonical composed scene description. It now needs a renderer that can consume that scene without introducing a second semantic authority or displacing Smithay's ownership of native Wayland presentation.

ORRERY is a Wayland compositor and spatial desktop, not a game. A game-engine ECS, window lifecycle, input system or frame scheduler must not become a competing compositor. The renderer must support spatial Workspace presentation while preserving native surface lifetime, output scheduling, input/focus and security boundaries.

The Rust `openusd` implementation is a candidate for the production scene adapter. The `bevy_openusd` integration is built on that Rust USD implementation, but its Bevy runtime and engine integration are not required to use the underlying USD crate.

## Decision

Adopt **Rust OpenUSD + wgpu** as the preferred implementation direction for ORRERY's scene and strategic rendering path. Do not adopt Bevy as an architectural dependency or production runtime at this stage.

1. **OpenUSD remains canonical.** The Rust OpenUSD implementation is the preferred candidate for the production scene-service adapter, subject to format, composition, value-resolution, schema and persistence conformance gates against reference OpenUSD behaviour. The existing Python adapter remains an evaluation/reference implementation until Rust parity is demonstrated.
2. **wgpu is the rendering API.** The Presentation Engine consumes immutable, revisioned scene snapshots and produces renderer work. wgpu owns GPU resource creation and scene rendering; it does not own domain identity, USD composition, Wayland surface lifecycle or compositor policy.
3. **GLES is the first interoperability target.** Evaluate wgpu's GLES backend against ORRERY's existing Smithay EGL/GLES/GBM path. Do not assume that selecting the GLES backend automatically shares EGL contexts, devices, textures, synchronization primitives or buffer ownership with Smithay. Prove the actual resource-sharing path on supported drivers.
4. **Backend choice remains evidence-led.** Vulkan may be evaluated where it provides a more reliable or performant path, but it must demonstrate a viable hand-off into Smithay's output pipeline. Backend selection may vary by device capability; it must not create divergent scene semantics.
5. **Smithay remains the compositor.** Smithay retains authority over Wayland protocol objects, surface/buffer lifetime, focus, input routing, output configuration, damage/frame scheduling, presentation and DRM/KMS ownership. The renderer receives generation-checked opaque surface bindings or imported image resources; it cannot prolong or resurrect native resources.
6. **No Bevy authority.** Bevy is not part of the production dependency graph or architecture decision. Its upstream integration may be consulted as a reference or isolated experiment, but Bevy ECS, asset ownership, windowing, input and scheduling must not become ORRERY's parallel runtime.
7. **No hot-path USD access.** USD composition, asset resolution, traversal and authoring remain behind the scene-service boundary. The renderer consumes bounded snapshots/deltas and never synchronously queries or mutates USD from input, Wayland protocol or frame-critical callbacks.
8. **Renderer independence.** The Presentation Engine exposes a narrow renderer contract. wgpu is the selected implementation direction, not a reason to leak wgpu types into domain contracts or USD schemas. A reduced 2D presentation remains available if GPU feature or interop requirements cannot be met.
9. **No assumed zero-copy path.** DMA-BUF import/export, EGL image sharing, external memory, explicit/implicit synchronization and fence ownership must be measured and verified. A copy-based bridge is acceptable for an early proof only if its latency and bandwidth costs are recorded; it is not presumed suitable for production.

## Required validation

The S004-01 evaluation increment must establish:

- Rust OpenUSD parsing, composition, value resolution, layer/edit-target behaviour, custom metadata/schema handling, serialization and representative asset compatibility against reference fixtures.
- A renderer-neutral snapshot-to-render-scene projection with stable presentation IDs and revision rejection.
- A minimal wgpu scene containing Workspace frames, Context groupings, transformed window planes and picking geometry.
- A working GLES-backend path on the target Linux stack, including a concrete resource hand-off into Smithay's EGL/GLES output renderer.
- Resource lifetime and synchronization correctness across surface unmap/destroy, output-generation replacement, renderer/device loss and shutdown.
- Measurements for frame latency, CPU/GPU time, memory, transfer/copy overhead and scene sizes at 100, 1,000 and 10,000 presentation objects.
- A functioning 2D fallback when wgpu initialisation or required interop is unavailable.

CI may validate software contracts, headless rendering and deterministic tests. It cannot establish target-driver correctness, real DMA-BUF interoperability, visible output or hardware performance; those require execution on representative physical GPUs.

## Interoperability source audit

The detailed wgpu 31 / Smithay EGL-GBM source audit is maintained in [WGPU ↔ Smithay Interoperability Audit](../architecture/WGPU_SMITHAY_INTEROP_AUDIT.md). It identifies the stock GLES DMA-BUF import path, the external-context constraints, the selected-GBM-device issue and the required hardware-gated proof. The source audit does not change the acceptance gate: actual buffer hand-off and synchronization must be demonstrated before production adoption.

## Consequences

This direction avoids making a game engine the centre of a compositor architecture and keeps OpenUSD, renderer and native presentation responsibilities distinct. Rust can provide a common implementation language for the scene adapter and GPU integration.

The principal risk is not the WebGPU API itself but the seam between wgpu's backend/device/context and Smithay's existing EGL/GLES/GBM ownership. The GLES backend may still require explicit context/device integration or an image/buffer bridge. If that seam proves unreliable, the architecture permits a Vulkan path or a narrower native GLES renderer without changing OpenUSD's authority or the Presentation Engine contract.

## Implementation sequence

1. Keep the current Python OpenUSD service as the reference while building Rust OpenUSD parity tests.
2. Add a minimal Rust OpenUSD adapter behind the existing versioned scene-service contract.
3. Add a standalone wgpu GLES offscreen prototype and inspect its actual EGL/device/resource ownership.
4. Integrate one rendered image into the Smithay output path using the smallest proven interop mechanism.
5. Add window-plane projection, transforms, picking and revision handling.
6. Benchmark and run target-hardware tests before promoting the path from evaluation to production.

## References

- [wgpu](https://github.com/gfx-rs/wgpu)
- [wgpu documentation](https://wgpu.rs/)
- [Rust OpenUSD](https://github.com/mxpv/openusd)
- [bevy_openusd](https://github.com/openusd-rs/bevy_openusd) — reference integration only; not an ORRERY dependency
- [Smithay](https://github.com/Smithay/smithay)
