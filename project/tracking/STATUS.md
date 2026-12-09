# Project Status

- Current milestone: **M001 — Native Compositor Foundation / Working Core MVP**
- Execution policy: **core first; one active sprint; no feature expansion before the working core is accepted**
- Current implementation focus: **S001-04 — complete and verify basic window operations, including remaining transient/popup behaviour**.
- No claim of a complete interactive desktop or M001 acceptance is made.

## Verified implementation state

The repository contains a native Rust/Smithay compositor path with:
- libseat-managed DRM acquisition and generation-owned GBM/EGL/GLES resources;
- KMS output planning, diagnostic modeset/page-flip submission and session pause/resume handling; target-hardware VT4 → VT1 → VT4 round-trip verified, including restored terminal interaction after DRM reactivation;
- a Wayland server exposing compositor, subcompositor, SHM, XDG-Shell and KMS-derived output globals;
- a native Wayland client smoke path covering XDG configure, SHM buffer attach/commit and disconnect; CI coverage now exercises two concurrent independent client connections;
- XDG toplevel map/unmap tracking and GLES surface-tree rendering into GBM output buffers;
- frame callbacks associated with the exact completed DRM page-flip;
- libinput device discovery, dynamic wl_seat capability updates, pointer motion/button forwarding, keyboard event forwarding, pointer hit-testing and click-to-focus/raise logic.

**Target-hardware acceptance recorded 2026-12-09:**
- VT4 → VT1 → VT4 succeeds and terminal interaction is restored after return.
- Two different applications were launched and interacted with independently in one ORRERY session.
- ORRERY was started, run and shut down cleanly.
- These observations establish real multi-client operation and the complete compositor lifecycle on the target machine. They do not yet establish every window-management control or popup/transient behaviour.

The client-presentation path is now demonstrated through ordinary applications on the physical output. Physical input and independent interaction with two applications are confirmed. Window mapping/unmapping uses compositor-owned 220 ms smoothstep transitions for XDG and XWayland toplevels, with input withheld during entry and removed immediately on exit. Full CI passes are required supporting evidence, but visual transition quality and the remaining window operations still require targeted acceptance.

## Remaining M001 work

1. Verify the complete basic window-management contract on hardware: stacking and click-to-focus; middle-button drag move; Alt+Arrow resize; Alt+F4 close; Super+Enter launches Kitty with ORRERY's Wayland display selected. Record only controls actually exercised.
2. Complete popup/transient surface placement, rendering, dismissal and parent/child lifecycle handling; verify transitions where applicable.
3. Verify visual transition quality and focus recovery when multiple ordinary clients map, unmap, close and are destroyed.
4. With the remaining S001-04 behaviours verified, execute and record the final integrated M001 acceptance journey. VT handoff, two-client independent interaction and clean start/run/shutdown are already confirmed.

## Explicitly parked

M002–M012 remain parked until M001 acceptance. Do not add a general launcher, terminal hosting, Context orchestration, Hyrx IPC, OpenUSD projection, spatial navigation, multiple outputs, layer-shell, clipboard, OpenVDB/NanoVDB or advanced GPU paths to the critical path. XWayland compatibility is an explicitly authorised bounded exception tracked in issue #71.

Hyrx++ is excluded from ORRERY. Future messaging may use HyrxCore/HyrxMQ only, and is not needed for the compositor MVP.

## Acceptance discipline

- A compile, unit test, smoke harness or CI pass is supporting evidence, not proof of a working desktop.
- Hardware claims require a recorded run on the target machine.
- Only close a sprint when its stated user-visible behaviour works end to end.
- Only significant milestones warrant a pull request; incremental work is committed directly to the development branch.
