# Sprint Status

- Execution policy: **Working Core MVP first. M001 is the only active milestone.**
- Active implementation focus: **S001-03 — correct input delivery and physical-client verification.**
- S001-04 implementation is in place provisionally, including compositor-owned window fade transitions; its two-client and visual acceptance remain open. S001-05 is final integrated acceptance.
- M002–M012 remain parked until the full M001 acceptance journey passes on target hardware.

A sprint closes only with evidence for its user-visible exit criterion. Tests and documentation support delivery; neither is a substitute for working behaviour. Keep one active sprint at a time.

| Order | Sprint | Objective | Current evidence/status |
|---:|---|---|---|
| 1 | S001-01 | Reproducible build and safe VT/DRM lifecycle | VT4 → VT1 → VT4 round-trip now passes on target hardware, including terminal input after return; remaining safe shutdown/full lifecycle acceptance remains open |
| 2 | S001-02 | Present ordinary XDG/SHM client buffers on DRM/KMS | Renderer path imports surface-tree elements and submits GBM frames; physical client presentation still needs target-hardware acceptance |
| 3 | S001-03 | Functional seat, keyboard, pointer and focus | libinput forwarding, dynamic seat capabilities, hit-testing and click-to-focus/raise are present in code; keyboard and pointer events use Smithay's millisecond timestamp conversion; Alt+F4 and Alt+Arrow target the keyboard-focused mapped toplevel; compositor shortcuts consume matching press/release events and clear stale modifier state when the keyboard capability disappears; focus falls back to the topmost mapped client after unmap/destruction; full CI, Clippy, workspace tests and live Wayland SHM/XDG smoke pass (including fade-aware focus/key delivery); physical client testing remains open |
| 4 | S001-04 | Basic window management | Middle-button drag move, Alt+Arrow resize, Alt+F4 close, Super+Enter Kitty launch and 220 ms XDG/XWayland window transitions are implemented; CI and live SHM/XDG lifecycle smoke pass; two-client, popup/transient and target-hardware visual acceptance remain open |
| 5 | S001-05 | Integrated Working Core MVP | Blocked until S001-01 through S001-04 are demonstrated; then execute full launch/interact/shutdown on target hardware |

## Immediate work order

1. Verify keyboard/pointer events, focus changes and focus recovery with real clients on target hardware; VT4 → VT1 → VT4 and post-return terminal input are confirmed; CI and protocol-level SHM/XDG smoke pass, including the fade-aware focus/key lifecycle.
2. Verify Super+Enter launches Kitty and S001-04 controls with two mapped clients; fix only observed failures. Do not build a full shell.
3. Verify two ordinary clients: mapping, stacking, click-to-focus, keyboard/pointer delivery, move, resize, close and continued compositor operation.
4. Complete S001-05 target-hardware acceptance and document the exact tested environment and remaining limitations.

## Scope lock

No work on M002–M012 until M001 acceptance. Do not introduce Node, Hyrx, OpenUSD, Contexts, strategic UI, general-purpose launcher, terminal hosting, spatial navigation, OpenVDB/NanoVDB, multi-output policy, clipboard, layer-shell or XWayland to solve problems outside the MVP.

Future messaging is HyrxCore/HyrxMQ only; Hyrx++ is not part of ORRERY. Pull requests are reserved for significant milestones, not incremental commits.
