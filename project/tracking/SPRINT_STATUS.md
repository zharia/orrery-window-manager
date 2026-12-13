# Sprint Status

- Execution policy: **one active sprint; preserve the working native compositor and advance the golden path.**
- M001 has been accepted by the product owner as the interim native-desktop baseline. Target-hardware and two-client verification remain documented follow-up work, not a claim of completed evidence.
- Active milestone: **M002 — Runtime and Messaging Foundation**.
- Active implementation focus: **S002-01 — Runtime Shell and Typed Contracts**. S002-03 Hyrx capability/topology validation is the next gate after S002-01; S002-02 production Hyrx integration follows that evidence. Do not extend the bespoke UDS prototype.

A sprint closes only with evidence for its user-visible exit criterion. Tests and documentation support delivery; neither is a substitute for working behaviour. Keep one active sprint at a time.

| Order | Sprint | Objective | Current evidence/status |
|---:|---|---|---|
| 1 | S001-01 | Reproducible build and safe VT/DRM lifecycle | Substantial infrastructure exists; repeatable target-hardware lifecycle acceptance remains open |
| 2 | S001-02 | Present ordinary XDG/SHM client buffers on DRM/KMS | Renderer path imports surface-tree elements and submits GBM frames; physical client presentation still needs target-hardware acceptance |
| 3 | S001-03 | Functional seat, keyboard, pointer and focus | libinput forwarding, dynamic seat capabilities, hit-testing and click-to-focus/raise are present in code; keyboard and pointer events use Smithay's millisecond timestamp conversion; Alt+F4 and Alt+Arrow target the keyboard-focused mapped toplevel; compositor shortcuts consume matching press/release events and clear stale modifier state when the keyboard capability disappears; focus falls back to the topmost mapped client after unmap/destruction; full CI, Clippy, workspace tests and live Wayland SHM/XDG smoke pass; physical client testing remains open |
| 4 | S001-04 | Basic window management | Middle-button drag move, Alt+Arrow resize, Alt+F4 close and Super+Enter Kitty launch (with explicit Wayland socket selection) are implemented in code; keyboard shortcuts target keyboard focus; two-client operation and target-hardware behaviour remain unverified |
| 5 | S001-05 | Integrated Working Core MVP | Product-owner accepted as interim baseline; target-hardware journey remains unverified and deferred |

## Immediate work order

1. Complete S002-01: deterministic runtime lifecycle, service composition, public command/query/event/error/snapshot envelopes, schema/version validation, structured logs, correlation, health and startup rollback.
2. Complete S002-03 as an evidence-based Hyrx capability/topology decision; HyrxCore/HyrxMQ only, never Hyrx++.
3. Implement S002-02 as the production Hyrx compositor/runtime boundary. Treat existing bespoke UDS code as migration evidence only; do not extend or production-wire it.
4. Complete S002-04 only after the topology gate; keep the compositor independent of runtime and broker failure.
5. Resume M003 registry-aware semantic validation, then M004 Workspace/spatial semantics. M006 delivers the visual metaphor; M007 remains optional.

## Scope discipline

M001's product-owner acceptance releases the roadmap gate. Do not reopen or expand the native compositor unless a concrete defect blocks the accepted baseline. Keep M002 bounded to runtime contracts, IPC, Hyrx topology evidence and global service supervision. M004 is the first milestone that should change canonical Workspace/spatial behaviour; M006 is the first visual delivery milestone. Do not pull advanced geometry, volumetrics or decorative environmental simulation forward.

Future messaging is HyrxCore/HyrxMQ only; Hyrx++ is not part of ORRERY. Pull requests are reserved for significant milestones, not incremental commits.
