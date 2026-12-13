# Project Status

- Current milestone: **M002 — Runtime and Messaging Foundation**
- Current implementation focus: **S002-01 — Runtime Shell and Typed Contracts**.
- M001 disposition: **accepted by the product owner as the interim native-desktop baseline**, with target-hardware and two-client verification explicitly deferred.
- This is an acceptance of the current product baseline, not a claim that every M001 hardware criterion has been demonstrated.

## Verified implementation state

The repository contains a native Rust/Smithay compositor path with:
- libseat-managed DRM acquisition and generation-owned GBM/EGL/GLES resources;
- KMS output planning, diagnostic modeset/page-flip submission and session pause/resume handling;
- a Wayland server exposing compositor, subcompositor, SHM, XDG-Shell and KMS-derived output globals;
- a native Wayland client smoke path covering XDG configure, SHM buffer attach/commit and disconnect;
- XDG toplevel map/unmap tracking and GLES surface-tree rendering into GBM output buffers;
- frame callbacks associated with the exact completed DRM page-flip;
- libinput device discovery, dynamic wl_seat capability updates, pointer motion/button forwarding, keyboard event forwarding, pointer hit-testing and click-to-focus/raise logic.

The client-presentation path is implemented in code, but its full physical-output behaviour is not yet accepted on target hardware. The latest input/focus increments use Smithay's time_msec conversion for keyboard and pointer events, track left and right Alt and Super independently, consume complete compositor-shortcut key sequences, launch Kitty on Super+Enter using ORRERY's own Wayland socket, and restore keyboard focus to the topmost remaining mapped client after unmap or destruction. Full CI now passes, including rustfmt, Clippy, workspace tests, compositor build and live Wayland SHM/XDG lifecycle smoke. Physical keyboard/pointer operation and client presentation still require target-machine verification. Do not confuse protocol-level client smoke coverage or diagnostic output with a usable desktop.

## M001 known limitations — accepted for now

1. Rebuild and verify input/focus delivery against ordinary Wayland clients, including keyboard repeat/keymap behaviour, pointer focus and millisecond event timestamps.
2. Implemented basic compositor controls: middle-button drag moves the topmost window; Alt+Arrow resizes it in 40-logical-pixel steps (minimum 320×200); Alt+F4 sends XDG close; Super+Enter spawns Kitty with the compositor's Wayland display selected. The Kitty binding and existing controls still require CI and target-hardware verification. These controls still require CI and target-hardware verification. Keyboard shortcuts now target the actual keyboard-focused mapped toplevel rather than assuming the topmost stacked window; destroyed windows release any active drag state. The latest change is committed, but its CI verification and physical-client behaviour are still pending.
3. Exercise Kitty plus a second ordinary client in one session, with no Node or broker dependency.
4. Verify clean VT/DRM/input shutdown and the full launch → interact → shutdown journey on target hardware.

These checks remain useful follow-up validation, but they no longer block progression: physical keyboard/pointer verification, two-client operation, and the complete target-hardware launch/interact/shutdown journey. Do not describe these as passed until evidence is recorded.

## Sequencing

M002 is active. M003 remains next for completion of registry-aware semantic validation. M004 then supplies the canonical Workspace and spatial-navigation semantics required by the articulated-workspace metaphor. M006 owns the first strategic visual interface. Keep one active implementation sprint at a time; do not pull M007 advanced geometry or volumetrics into the golden path.

Hyrx++ is excluded from ORRERY. Future messaging may use HyrxCore/HyrxMQ only, and is not needed for the compositor MVP.

## Acceptance discipline

- A compile, unit test, smoke harness or CI pass is supporting evidence, not proof of a working desktop.
- Hardware claims require a recorded run on the target machine.
- The product owner may explicitly accept an interim baseline with documented limitations; such acceptance must not be represented as hardware verification.
- Only close a technical acceptance gate when its stated user-visible behaviour works end to end.
- Only significant milestones warrant a pull request; incremental work is committed directly to the development branch.
