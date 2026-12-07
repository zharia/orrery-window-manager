# wgpu → GBM → Smithay hardware experiment

- **Status:** Protocol defined; executable hardware path not yet implemented or run
- **Date:** 2026-12-07
- **Related:** [wgpu ↔ Smithay interop audit](../architecture/WGPU_SMITHAY_INTEROP_AUDIT.md), [ADR-0018](../decisions/ADR-0018-rust-openusd-wgpu-rendering.md)

## Purpose

Prove that wgpu GLES renders into an actual GBM allocation created by ORRERY's selected DRM resource generation, and that Smithay subsequently consumes that same allocation with correct synchronization and lifetime.

This experiment is deliberately narrower than a production renderer. It must not create a second DRM owner, select a different GPU, change scene authority, or infer zero-copy from the existence of a DMA-BUF FD.

## Current evidence and non-evidence

Already established:

- wgpu 31 GLES initialises and executes a deterministic WGSL render/readback on Mesa llvmpipe in CI.
- The pinned wgpu GLES HAL exposes DMA-BUF import and the high-level API can wrap its HAL texture.
- ORRERY's DRM resource owner creates generation-owned GBM/EGL/Smithay resources.

Not established:

- wgpu EGL and the selected GBM device identify the same physical DRM device.
- A real GBM BO can be imported by wgpu and rendered into.
- Smithay consumes that BO after wgpu completes.
- Explicit or implicit synchronization is correct for the target driver.
- The buffer is zero-copy all the way to KMS, or that the path performs acceptably.

## Implementation boundary

The first executable harness belongs beside the native compositor, not in the Rust OpenUSD spike. The spike uses Rust 1.96 and is intentionally isolated; Smithay's compositor uses its own pinned toolchain. Avoid coupling the compositor to the OpenUSD crate merely to perform this test.

The harness must reuse the existing `DrmResourceOwner` and its selected device identity. It must not open an independent DRM node or silently choose a default GPU.

Expose a clearly opt-in hardware command, for example `--probe-wgpu-gbm`, only after its implementation can fail closed. It must require `ORRERY_DRM_DEVICE`, an active libseat session and a compatible renderable allocation. It must never modeset or replace the current diagnostic output unless the test explicitly enters a separate presentation phase.

## Experiment phases

### A. Device identity

1. Acquire ORRERY's existing selected DRM/GBM resource generation.
2. Record the resolved DRM node, `dev_t`, driver identity and generation.
3. Create the wgpu GLES adapter and inspect its EGL device/display identity using supported EGL device-query facilities.
4. Compare the identities. If the EGL implementation cannot provide trustworthy evidence, or the devices differ, stop before import. Do not treat adapter name equality as proof.

### B. Allocation and metadata

1. Allocate a small renderable GBM BO from the existing GBM device (initial target: 64×64).
2. Export an owned DMA-BUF FD from that exact BO.
3. Capture metadata from the allocation, not from a guessed descriptor: fourcc, modifier, plane count, per-plane stride and offset, dimensions and usage.
4. Require a single-plane 2D format supported by both the selected EGL import path and the planned Smithay consumer. Reject unsupported modifiers; do not silently substitute.

### C. wgpu render

1. Import the owned FD with wgpu-hal GLES `texture_from_dmabuf_fd`.
2. Wrap the HAL texture using `Device::create_texture_from_hal` with a descriptor that exactly matches the BO.
3. Render a deterministic pattern containing distinct corner and centre colours, plus a frame sequence value.
4. Submit and obtain completion through a documented GPU synchronization mechanism. CPU return from `queue.submit` is not completion.
5. Retain the BO, FD references, EGLImage/GL texture and wgpu texture until all GPU use has retired.

### D. Smithay consumption

1. Enter the existing Smithay renderer's required context-current critical section.
2. Import or bind the same allocation through the supported Smithay/EGL path.
3. Verify the rendered pattern using a GPU readback or an equivalent deterministic observation before KMS presentation.
4. Queue the buffer only after producer completion is established.
5. Retain it until both GPU consumers and any KMS/page-flip ownership have retired.

If the current Smithay API cannot safely consume a foreign wgpu-created allocation, stop and document the precise missing bridge. Do not fake success by copying into a different GBM BO without marking the copy path as such.

### E. Lifetime and failure matrix

Exercise, with assertions and logs:

- repeated render/consume/recycle cycles;
- resize and BO reallocation;
- buffer import failure and unsupported modifier;
- wgpu device loss or submission failure;
- surface unmap/destroy;
- DRM resource-generation replacement;
- session pause/resume;
- orderly shutdown with work in flight.

Every imported image must carry the owner generation. A stale generation must be rejected before use.

## Synchronization contract

The test must record which mechanism is actually used:

- explicit sync-file fence exported/imported across the producer/consumer boundary; or
- driver-specific implicit synchronization, with the relevant EGL/GBM/DRM guarantees identified and validated.

If neither can be established, the test must stop before handing the BO to Smithay/KMS. A shared FD is a reference to storage, not a completion signal.

## Evidence artifact

Each hardware run should emit a machine-readable record with:

- date, kernel, Mesa/EGL/GL versions and GPU/driver identifiers;
- selected DRM node and ORRERY resource generation;
- wgpu adapter/backend and EGL device identity;
- BO dimensions, format, modifier, planes, stride and offset;
- import result and synchronization mechanism;
- pattern verification result;
- same-BO identity evidence across producer and consumer;
- cycle count, failures, CPU/GPU timings and any copies;
- whether KMS presentation was tested and page-flip completion observed.

Do not publish device serials or unrelated host identifiers.

## Acceptance criteria

The experiment passes only when all of the following are true:

1. wgpu and GBM device identity are proven equal.
2. wgpu writes the exact GBM BO allocated by ORRERY.
3. Smithay consumes that same BO after verified producer completion.
4. The deterministic pattern is observed correctly.
5. BO lifetime and generation fencing survive recycling and teardown tests.
6. No unreported staging or transfer copy occurs.

A successful render into a wgpu-owned texture, successful DMA-BUF import alone, or successful KMS presentation of a different buffer is **not** acceptance. If the path includes a copy, report it as a copy-based interop result; do not call it zero-copy.

## Run policy

This is a physical-device experiment and cannot be completed by ordinary software CI. CI should compile the harness, test metadata validation and state transitions, and keep the llvmpipe render test. A hardware run must be executed on the target machine with the selected DRM device and the exact committed revision recorded.

Until a successful hardware record exists, zero-copy remains an unverified architectural possibility.


## Implemented first hardware increment (2026-12-07)

The compositor now exposes `--probe-gbm-export`. It uses the existing `ORRERY_DRM_DEVICE` selector, libseat session and generation-owned `DrmResourceOwner`; it does not open a second DRM node.

The probe initialises Smithay EGL/GLES on that owner, allocates a 64×64 renderable single-plane GBM BO, exports it through Smithay's `AsDmabuf` implementation, and reports the real allocation's dimensions, fourcc, modifier, plane count, stride, offset, FD validity and DRM-node hint. The allocation and exported DMA-BUF remain alive through the report.

Run on the target machine:

```sh
ORRERY_DRM_DEVICE=/dev/dri/by-path/<selected-card> \
  cargo run --manifest-path rust/Cargo.toml -p orrery-compositor -- --probe-gbm-export
```

This increment establishes only GBM allocation and DMA-BUF export on the selected device. It does **not** import the allocation into wgpu, prove the wgpu EGL display matches the selected device, render into it, synchronize it, or present it through Smithay/KMS. The next increment must preserve this BO rather than allocate a replacement.

Software verification: CI run [47860538208](https://github.com/zharia/orrery-window-manager/actions/runs/47860538208) passed both jobs on commit `77b65b4f2e11a0b6d7e3b77ee727ade60155a654`: Rust formatting, Clippy with warnings denied, workspace tests and live Wayland protocol smoke checks; TypeScript build, typecheck and tests. This validates the compiled probe and repository gates only. The command above has **not** been executed against a physical DRM device, so allocation/export success on target hardware remains unverified.
