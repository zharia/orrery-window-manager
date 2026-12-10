---
issue: 93
title: Diagnose and resolve Valheim Vulkan software rendering under ORRERY
---

# Objective

Resolve Valheim running through Steam under ORRERY with a software Vulkan renderer. The target is the NVIDIA GTX 1650 (TU116, PCI 0000:26:00.0), using the host NVIDIA driver. The operator explicitly launched Valheim with Vulkan; the observed game renderer still appears to be software.

# Required investigation

1. Audit the entire launch chain: run.sh, DRM selection, compositor renderer/device creation, Wayland and XWayland client spawning, Steam environment, pressure-vessel/container runtime, Vulkan loader and ICD discovery.
2. Determine whether the compositor selects the correct DRM card and whether the selected render node is passed/available to clients. Do not assume the compositor's DRM card and Vulkan device must be identical; establish the actual device topology.
3. Inspect environment sanitisation/propagation. In particular, identify any accidental removal or overriding of NVIDIA/Vulkan variables or ICD manifests, and any Steam Runtime incompatibility with host NVIDIA userspace libraries. Preserve GLVND and Vulkan loader vendor discovery; do not hard-code transient library paths or set VK_ICD_FILENAMES blindly.
4. Distinguish the compositor's GLES/EGL renderer from Valheim's Vulkan physical device. Existing GL_RENDERER checks are not sufficient.
5. Build a reliable Vulkan diagnostic (prefer a small native Vulkan probe using the system loader, enumerating VkPhysicalDevice name, vendor/device IDs, driver properties and driver name/info; report all devices and selected device). It must run under the same environment/runtime boundary as a Steam-launched client where feasible. Ensure it distinguishes NVIDIA from lavapipe, SwiftShader and other software implementations.
6. Identify and implement the root-cause correction. Avoid forcing DRI_PRIME or NVIDIA offload flags unless hardware topology proves they are needed. Avoid modifying user-wide shell configuration.
7. Add automated tests for environment propagation/device selection or the most deterministic regression boundary available. Add a single operator-facing verification command/report; do not ask the operator to copy/paste logs or run a long sequence of probes.
8. Update relevant operator/graphics documentation and CI.

# Constraints

- Work directly on main; no branch/PR unless a significant milestone genuinely requires it.
- Hardware rendering is mandatory. Never silently accept software rendering.
- Keep the correction narrowly scoped and compatible with the existing CachyOS/NVIDIA driver stack.
- Do not add strace, automatic screenshots, or invasive tracing.
- No speculative changes. Record facts, hypotheses and conclusions separately.

# Acceptance

- A Steam-launched Valheim process under ORRERY selects NVIDIA GTX 1650 as its Vulkan physical device and uses the NVIDIA hardware driver.
- Diagnostic output clearly shows Vulkan device/driver identity and rejects software devices for acceptance.
- Other Wayland and XWayland clients continue to function.
- Relevant CI passes.
- State explicitly what still requires a target-machine validation if CI cannot prove the actual GPU path.
