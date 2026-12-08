# Sprint Status

- Execution policy: **Working Core MVP first. M001 is the only active milestone.**
- Active implementation focus: **S001-03 — physical input/focus integration and verification.**
- S001-04 begins only after S001-03 behaviour is demonstrated; S001-05 is final integrated acceptance.
- M002–M012 remain parked until the full M001 acceptance journey passes on target hardware.

A sprint closes only with evidence for its user-visible exit criterion. Tests and documentation support delivery; neither is a substitute for working behaviour. Keep one active sprint at a time.

| Order | Sprint | Objective | Current evidence/status |
|---:|---|---|---|
| 1 | S001-01 | Reproducible build and safe VT/DRM lifecycle | Substantial infrastructure exists; repeatable target-hardware lifecycle acceptance remains open |
| 2 | S001-02 | Present ordinary XDG/SHM client buffers on DRM/KMS | Renderer path imports surface-tree elements and submits GBM frames; physical client presentation still needs target-hardware acceptance |
| 3 | S001-03 | Functional seat, keyboard, pointer and focus | libinput forwarding, dynamic seat capabilities, hit-testing and click-to-focus/raise are present in code; complete CI and hardware verification remain open |
| 4 | S001-04 | Basic window management | Move, resize and close policy remain to be implemented and demonstrated; two-client operation is the exit test |
| 5 | S001-05 | Integrated Working Core MVP | Blocked until S001-01 through S001-04 are demonstrated; then execute full launch/interact/shutdown on target hardware |

## Immediate work order

1. Finish S001-03 verification and fix only defects blocking real client input/focus.
2. Implement S001-04 as a deliberately small policy: drag-move from a title-bar region, edge/corner resize, and close via a minimal compositor decoration/control or documented keyboard shortcut. Do not build a full shell.
3. Verify two ordinary clients: mapping, stacking, click-to-focus, keyboard/pointer delivery, move, resize, close and continued compositor operation.
4. Complete S001-05 target-hardware acceptance and document the exact tested environment and remaining limitations.

## Scope lock

No work on M002–M012 until M001 acceptance. Do not introduce Node, Hyrx, OpenUSD, Contexts, strategic UI, launcher, terminal hosting, spatial navigation, OpenVDB/NanoVDB, multi-output policy, clipboard, layer-shell or XWayland to solve problems outside the MVP.

Future messaging is HyrxCore/HyrxMQ only; Hyrx++ is not part of ORRERY. Pull requests are reserved for significant milestones, not incremental commits.
