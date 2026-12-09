# M001 — Native Compositor Foundation / Working Core MVP

- Status: **Only active milestone**
- Dependencies: Repository bootstrap
- Sprint count: 5
- Objective: Deliver a usable DRM/KMS-backed Smithay Wayland compositor that hosts and operates ordinary native Wayland clients without Node, Hyrx or higher-level ORRERY services.

## Definition of the Working Core MVP

M001 is complete only when, on the target Linux machine:

1. ORRERY starts on a supported virtual terminal and acquires one DRM/KMS output.
2. An ordinary XDG-Shell Wayland client connects, maps a toplevel and displays committed SHM-backed pixels on the physical display.
3. ORRERY advertises a functional wl_seat; physical keyboard and pointer events reach the correct client, with coherent keyboard and pointer focus.
4. Basic map/unmap, stacking, focus, move, resize and close behaviour work for ordinary clients.
5. Two clients can be used in one session without deadlock, crash or loss of compositor control.
6. ORRERY shuts down cleanly and releases VT, DRM, GBM and input resources.

**Target-hardware evidence (2026-12-09):** ORRERY has completed a VT4 → VT1 → VT4 round-trip with terminal interaction restored; two different applications have been launched and interacted with independently in one session; and ORRERY has been started, run and shut down cleanly. This accepts the lifecycle, ordinary-client presentation and independent multi-client operation gates. It does not by itself accept every move/resize/close control or popup/transient behaviour.

A protocol smoke harness or diagnostic test pattern does not satisfy client presentation. CI is necessary, but target-hardware acceptance is mandatory.

## Sequential sprint gates

| Sprint | Objective | Exit criterion |
|---|---|---|
| S001-01 | Reproducible build and safe VT/DRM lifecycle | Repeatable target-machine start/stop without stranded display resources; VT departure/return and clean shutdown confirmed |
| S001-02 | Native client buffer presentation | A real XDG/SHM client window is visible and interactive on the physical output |
| S001-03 | Seat, keyboard, pointer and focus | Input forwarding, dynamic seat capabilities, hit-testing and click-to-focus are implemented; independent interaction with two ordinary applications verified on target hardware |
| S001-04 | Minimal window management | Map/unmap, stacking, middle-button drag move, Alt+Arrow resize and Alt+F4 close; two ordinary clients can be operated together; popup/transient lifecycle and placement verified |
| S001-05 | Integrated Core MVP acceptance | Full launch → operate clients → shutdown journey passes on target hardware after S001-04 closes |

## Strict scope boundary

**Included:** Rust/Smithay, one DRM/KMS output, libseat, Wayland core, XDG-Shell, SHM client buffers, seat/input/focus, basic toplevel move/resize/close policy and safe shutdown.

**Deferred:** multiple outputs, layer-shell, clipboard, custom launcher, terminal emulator/hosting, Node runtime, Hyrx messaging, Context containers, OpenUSD scene projection, spatial navigation, gesture engine, volumetric effects, clouds/smoke/fog, advanced GPU/DMA-BUF optimisation and production packaging.

SHM is the mandatory first presentation path. GPU optimisation must not hold the core hostage. The compositor must remain usable with Node runtime and broker absent. Future messaging may use HyrxCore/HyrxMQ only; Hyrx++ is excluded.

## References

- [Canonical implementation plan](../DELIVERY_PLAN.md)
- [Roadmap](../ROADMAP.md)
- [Sprint status](../tracking/SPRINT_STATUS.md)
- [ADR-0013 — Native DRM/KMS compositor backend](../../docs/decisions/ADR-0013-native-drm-kms-compositor-backend.md)
- [Smithay 0.4 API audit](../../docs/architecture/SMITHAY_0_4_API_FEATURE_AUDIT.md)
- [Wayland protocol reference](../../docs/architecture/WAYLAND_PROTOCOL_REFERENCE.md)
