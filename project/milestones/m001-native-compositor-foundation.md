# M001 — Native Compositor Foundation / Working Core MVP

- Status: **Product-owner accepted as interim baseline; hardware acceptance evidence deferred**
- Dependencies: Repository bootstrap
- Sprint count: 5
- Objective: Deliver a usable DRM/KMS-backed Smithay Wayland compositor that hosts and operates ordinary native Wayland clients without Node, Hyrx or higher-level ORRERY services.

## Definition of the Working Core MVP

The technical acceptance definition remains the target state. The product owner has elected to accept the current native desktop as the interim baseline and proceed without claiming that every item below has been demonstrated. Outstanding verification is retained as known limitation rather than a roadmap blocker.

The full technical acceptance definition is:

1. ORRERY starts on a supported virtual terminal and acquires one DRM/KMS output.
2. An ordinary XDG-Shell Wayland client connects, maps a toplevel and displays committed SHM-backed pixels on the physical display.
3. ORRERY advertises a functional wl_seat; physical keyboard and pointer events reach the correct client, with coherent keyboard and pointer focus.
4. Basic map/unmap, stacking, focus, move, resize and close behaviour work for ordinary clients.
5. Two clients can be used in one session without deadlock, crash or loss of compositor control.
6. ORRERY shuts down cleanly and releases VT, DRM, GBM and input resources.

A protocol smoke harness or diagnostic test pattern does not satisfy client presentation. CI is necessary, but target-hardware acceptance is mandatory.

## Product-owner disposition

The current native desktop is accepted for continued ORRERY development. This decision does not certify physical-output presentation, two-client operation or clean target-hardware lifecycle. Reopen M001 only if a concrete defect prevents subsequent runtime, Workspace or interface work, or when a deliberate hardware-validation pass is scheduled.

## Sequential sprint gates

| Sprint | Objective | Exit criterion |
|---|---|---|
| S001-01 | Reproducible build and safe VT/DRM lifecycle | Repeatable target-machine start/stop without stranded display resources |
| S001-02 | Native client buffer presentation | A real XDG/SHM client window is visible on the physical output |
| S001-03 | Seat, keyboard, pointer and focus | Input forwarding, dynamic seat capabilities, hit-testing and click-to-focus are implemented; physical client operation verified on target hardware |
| S001-04 | Minimal window management | Map/unmap, stacking, middle-button drag move, Alt+Arrow resize and Alt+F4 close; two ordinary clients can be operated together |
| S001-05 | Integrated Core MVP acceptance | Full launch → operate clients → shutdown journey passes on target hardware |

## Strict scope boundary

**Included:** Rust/Smithay, one DRM/KMS output, libseat, Wayland core, XDG-Shell, SHM client buffers, seat/input/focus, basic toplevel move/resize/close policy and safe shutdown.

**Deferred:** multiple outputs, layer-shell, clipboard, XWayland, custom launcher, terminal emulator/hosting, Node runtime, Hyrx messaging, Context containers, OpenUSD scene projection, spatial navigation, gesture engine, volumetric effects, clouds/smoke/fog, advanced GPU/DMA-BUF optimisation and production packaging.

SHM is the mandatory first presentation path. GPU optimisation must not hold the core hostage. The compositor must remain usable with Node runtime and broker absent. Future messaging may use HyrxCore/HyrxMQ only; Hyrx++ is excluded.

## References

- [Canonical implementation plan](../DELIVERY_PLAN.md)
- [Roadmap](../ROADMAP.md)
- [Sprint status](../tracking/SPRINT_STATUS.md)
- [ADR-0013 — Native DRM/KMS compositor backend](../../docs/decisions/ADR-0013-native-drm-kms-compositor-backend.md)
- [Smithay 0.4 API audit](../../docs/architecture/SMITHAY_0_4_API_FEATURE_AUDIT.md)
- [Wayland protocol reference](../../docs/architecture/WAYLAND_PROTOCOL_REFERENCE.md)
