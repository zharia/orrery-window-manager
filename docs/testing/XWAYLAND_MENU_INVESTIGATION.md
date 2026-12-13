# XWayland menu investigation (issue #90)

- **Status:** Open — Chromium's XWayland toolbar menu still withdraws before it becomes usable.
- **Scope:** Establish and correct the XWayland popup lifecycle, geometry, pointer-grab and focus behaviour. CI success is necessary but hardware interaction acceptance is the release criterion.
- **Canonical issue:** [#90](https://github.com/zharia/orrery-window-manager/issues/90)
- **Historical record:** [XWayland menu investigation history](archive/XWAYLAND_MENU_INVESTIGATION_HISTORY.md)

## Current investigation position

The compositor has received several source-grounded corrections covering override-redirect scene mapping, keyboard-focus ownership, menu pointer targeting, implicit-grab handling and parent-relative popup geometry. These changes have not yet established a hardware-validated resolution.

The latest reported session showed the popup being associated with a Wayland surface, receiving a buffer and entering the render tree before it was unmapped. Its runtime commit could not be matched to the published repository history, so it does not validate the current published `main`. See the [2026-12-13 retest report](xwayland-menu/2026-12-13-runtime-provenance-and-popup-unmap.md).

Do not infer a root cause from map/render/unmap ordering alone. The remaining task is to identify the first causal divergence in a reproducible run built from the exact current `main` head, then make only a correction supported by that evidence.

## Acceptance criteria

1. Build and launch from the exact published `main` commit under test.
2. Chromium's XWayland toolbar menu appears at the correct parent-relative position and remains mapped after the opening click.
3. Pointer motion, hover and item selection operate on the menu.
4. Escape and outside-click dismissal work normally.
5. The parent retains keyboard focus and remains interactive.
6. The right-click context menu continues to work.
7. Relevant CI checks pass; hardware acceptance is recorded separately and explicitly.

## Evidence workflow

- Keep this file as a stable index. Do not append session logs, raw traces, or dated findings here.
- Put each new hardware run or materially distinct investigation in its own dated file under `docs/testing/xwayland-menu/`, for example `2026-12-13-toolbar-menu-retest.md`.
- Each report must identify the tested commit SHA, hardware/session, exact reproduction, concise observations, and what the evidence does and does not establish.
- Link the report from issue #90. Update this index only when the current investigation position or acceptance status materially changes.
- Preserve older findings in the history archive; do not repeatedly rewrite it.
- Do not add speculative focus, grab, coordinate or rendering workarounds. Distinguish observed facts from hypotheses.
- Do not use a local report as evidence for published `main` unless its runtime SHA is present in the repository and matches the tested source.

## Report template

Use this structure for each new dated report:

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
