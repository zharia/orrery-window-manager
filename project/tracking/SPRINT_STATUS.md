# Sprint Status

- Execution policy: **Working Core MVP first. M001 is the only active milestone.**
- Active implementation focus: **S001-04 — finish and verify basic window management, then close remaining transient/popup gaps.**
- S001-01 lifecycle, S001-02 client presentation and the core S001-03 input/multi-client path now have target-hardware evidence. S001-04 remains open for the complete window-operation contract and transient/popup behaviour. Smithay PopupManager now supplies tracked popup trees and parent-relative popup render entries; CI is pending for this implementation. Popup input grabs, popup-aware hit-testing, parent-close dismissal and hardware verification remain open. S001-05 remains final integrated acceptance.

A sprint closes only with evidence for its user-visible exit criterion. Tests and documentation support delivery; neither is a substitute for working behaviour. Keep one active sprint at a time.

| Order | Sprint | Objective | Current evidence/status |
|---:|---|---|---|
| 1 | S001-01 | Reproducible build and safe VT/DRM lifecycle | Target hardware confirms VT4 → VT1 → VT4 with terminal input restored, and ORRERY start → run → clean shutdown. Lifecycle exit criterion accepted. |
| 2 | S001-02 | Present ordinary XDG/SHM client buffers on DRM/KMS | Two ordinary applications launched and were independently interactive on the physical output. Client presentation accepted on target hardware. |
| 3 | S001-03 | Functional seat, keyboard, pointer and focus | User confirms independent interaction with two applications in one session. CI/protocol smoke also exercises keyboard keymap/enter/key/leave and two independent client connections. The basic physical input/focus path is accepted; exhaustive focus recovery and edge cases remain part of integrated window-operation verification. |
| 4 | S001-04 | Basic window management | Mapping, 220 ms XDG/XWayland transitions, middle-button drag move, Alt+Arrow resize, Alt+F4 close and Super+Enter Kitty launch are implemented in code. Two-client independent interaction is confirmed, but the complete control contract, popup/transient placement/dismissal and visual transition quality have not all been individually accepted. Sprint remains open. |
| 5 | S001-05 | Integrated Working Core MVP | Start/run/shutdown, ordinary client presentation, independent two-client interaction and VT round-trip are confirmed. Final integrated acceptance is blocked only by remaining S001-04 behaviour and its end-to-end verification. |

## Immediate work order

1. Complete popup interaction semantics: implement Smithay's xdg_popup keyboard/pointer grabs, popup-aware hit-testing and parent-close dismissal; then verify parent-relative rendering and dismissal on hardware. Popup tree tracking and render entries are now implemented using Smithay's PopupManager; CI is pending.
2. Verify the basic controls on hardware: stacking/click-to-focus, middle-button drag move, Alt+Arrow resize, Alt+F4 close and Super+Enter Kitty launch. Fix only observed failures.
3. Verify popup/transient behaviour and transition/focus recovery with ordinary clients, including parent close and popup dismissal.
4. Close S001-04 only when its complete user-visible contract is demonstrated; then perform and record S001-05 integrated acceptance.

## Scope lock

No work on M002–M012 until M001 acceptance. Do not introduce Node, Hyrx, OpenUSD, Contexts, strategic UI, general-purpose launcher, terminal hosting, spatial navigation, OpenVDB/NanoVDB, multi-output policy, clipboard or layer-shell to solve problems outside the MVP.

Future messaging is HyrxCore/HyrxMQ only; Hyrx++ is not part of ORRERY. Pull requests are reserved for significant milestones, not incremental commits.
