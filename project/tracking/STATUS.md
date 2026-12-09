# Project Status

- Current milestone: **M001 — Native Compositor Foundation / Working Core MVP**
- Execution policy: **core first; one active sprint; no feature expansion before the working core is accepted**
- Current implementation focus: **S001-03 — physical input and focus integration**, followed immediately by S001-04 window operations.
- No claim of a complete interactive desktop or target-hardware acceptance is made.

## Verified implementation state

The repository contains a native Rust/Smithay compositor path with:
- libseat-managed DRM acquisition and generation-owned GBM/EGL/GLES resources;
- KMS output planning, diagnostic modeset/page-flip submission and session pause/resume handling; target-hardware VT4 → VT1 → VT4 round-trip verified, including restored terminal interaction after DRM reactivation;
- a Wayland server exposing compositor, subcompositor, SHM, XDG-Shell and KMS-derived output globals;
- a native Wayland client smoke path covering XDG configure, SHM buffer attach/commit and disconnect;
- XDG toplevel map/unmap tracking and GLES surface-tree rendering into GBM output buffers;
- frame callbacks associated with the exact completed DRM page-flip;
- libinput device discovery, dynamic wl_seat capability updates, pointer motion/button forwarding, keyboard event forwarding, pointer hit-testing and click-to-focus/raise logic.

The client-presentation path is implemented in code, but its full physical-output behaviour is not yet accepted on target hardware. The latest input/focus increments use Smithay's time_msec conversion for keyboard and pointer events, track left and right Alt and Super independently, consume complete compositor-shortcut key sequences, launch Kitty on Super+Enter using ORRERY's own Wayland socket, and restore keyboard focus to the topmost remaining mapped client after unmap or destruction. Window mapping/unmapping now uses compositor-owned 220 ms smoothstep transitions for XDG and XWayland toplevels, with input withheld during entry and removed immediately on exit. Full CI passes, including rustfmt, Clippy, workspace tests, compositor build and fade-aware live Wayland SHM/XDG lifecycle smoke. Physical keyboard/pointer operation with ordinary clients, two-client behaviour and visual transition quality still require target-machine verification; VT round-trip and post-return interaction are now confirmed on target hardware. Do not confuse protocol-level client smoke coverage or diagnostic output with a usable desktop.

## Remaining M001 work

1. Verify input/focus delivery against ordinary Wayland clients, including keyboard repeat/keymap behaviour, pointer focus and millisecond event timestamps; the protocol-level smoke and CI gates now pass.
2. Verify basic compositor controls on hardware: middle-button drag moves the topmost window; Alt+Arrow resizes it in 40-logical-pixel steps (minimum 320×200); Alt+F4 closes the keyboard-focused XDG/XWayland client; Super+Enter spawns Kitty with the compositor's Wayland display selected. Keyboard shortcuts target the actual keyboard-focused mapped toplevel; destroyed windows release active drag state. The latest change is committed, but its CI verification and physical-client behaviour are still pending.
3. Complete window transition coverage for popup/transient surfaces, then verify fade-in/fade-out quality and two ordinary clients on the NVIDIA target.
4. VT switch-away and return, including post-return terminal interaction, are confirmed on target hardware; verify clean DRM/input shutdown and the full launch → interact → shutdown journey.

## Explicitly parked

M002–M012 remain parked until M001 acceptance. Do not add a general launcher, terminal hosting, Context orchestration, Hyrx IPC, OpenUSD projection, spatial navigation, multiple outputs, layer-shell, clipboard, OpenVDB/NanoVDB or advanced GPU paths to the critical path. XWayland compatibility is an explicitly authorised bounded exception tracked in issue #71.

Hyrx++ is excluded from ORRERY. Future messaging may use HyrxCore/HyrxMQ only, and is not needed for the compositor MVP.

## Acceptance discipline

- A compile, unit test, smoke harness or CI pass is supporting evidence, not proof of a working desktop.
- Hardware claims require a recorded run on the target machine.
- Only close a sprint when its stated user-visible behaviour works end to end.
- Only significant milestones warrant a pull request; incremental work is committed directly to the development branch.
