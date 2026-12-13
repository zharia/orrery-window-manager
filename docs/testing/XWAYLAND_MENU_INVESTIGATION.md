# XWayland menu investigation (issue #90)

- **Status:** Open — Chromium's XWayland toolbar menu has not yet passed hardware acceptance.
- **Scope:** Correct and validate XWayland popup lifecycle, geometry, pointer-grab and focus behaviour.
- **Canonical issue:** [#90](https://github.com/zharia/orrery-window-manager/issues/90)
- **Historical record:** [Investigation history](archive/XWAYLAND_MENU_INVESTIGATION_HISTORY.md)

## Current position

The compositor now contains corrections for override-redirect scene mapping, keyboard-focus ownership, menu pointer targeting, implicit-grab handling and parent-relative popup geometry. These changes are not yet a hardware-validated resolution.

The 13 December report showed the popup being associated with a Wayland surface, receiving a buffer and entering the render tree before it was unmapped. The runtime commit `2b1fef9` is now present in the published repository history. However, that report's X11 protocol capture was unusable (nine lines, no decoded popup lifecycle), so it does not identify why the popup was unmapped. See the [dated hardware report](xwayland-menu/2026-12-13-runtime-provenance-and-popup-unmap.md).

The next hardware test must identify the exact `main` commit at launch. If the failure reproduces, investigate the unmap cause from a valid event trace; do not infer causality from compositor map/render/unmap ordering or add speculative focus/grab workarounds.

## Acceptance criteria

1. Record the exact published `main` SHA used to build and launch.
2. Chromium's XWayland toolbar menu appears at the correct position and survives the opening click.
3. Pointer hover and item selection work.
4. Escape and outside-click dismissal work.
5. The parent retains keyboard focus and remains interactive.
6. The right-click context menu remains functional.
7. Relevant CI checks pass; hardware acceptance is recorded separately.

## Evidence workflow

- This file is a stable index. Do not append session logs, raw traces or dated findings.
- Put each new hardware run or materially distinct investigation in its own dated report under `docs/testing/xwayland-menu/`.
- Each report records the exact commit SHA, build provenance, hardware/session, reproduction, observations, established facts, unresolved questions and next action.
- Link each report from issue #90.
- Update this index only when the investigation position or acceptance status materially changes.
- Preserve prior evidence in the history archive; do not repeatedly rewrite it.
- Distinguish observed facts from hypotheses. Do not make compositor changes without evidence of a violated X11/ICCCM/XWayland contract.

## Report template

```markdown
# XWayland menu retest — YYYY-MM-DD

- Tested commit:
- Build/result provenance:
- Hardware/session:
- Reproduction:

## Observations

## Established

## Not established

## Acceptance checklist

## Next action
```
