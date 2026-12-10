---
issue: 90
---

# Diagnose and fix Chromium XWayland popup lifecycle failure

Issue: https://github.com/zharia/orrery-window-manager/issues/90

The bridge invocation defect has been corrected on main. This fresh task ID retries the investigation that did not execute previously.

## Evidence
Chromium toolbar menu XID 4194321 was observed:
- X11 override-redirect window created and mapped.
- Associated with a wl_surface; scene entry created and raised.
- A real buffer was committed at logical size 454x760.
- The X11 window was subsequently reported mapped=false.
The evidence does not establish who initiated the unmap or why.

## Work
1. Inspect git status first; preserve all existing local changes.
2. Trace the complete XWayland lifecycle in this repository and the exact Smithay version: create/map/unmap/configure/destroy, wl_surface association and commits, surface tree, scene snapshot, stacking, damage/frame scheduling, hit testing, focus and X11 grabs.
3. Establish from code and dependency semantics whether Chromium/X11, XWayland, or ORRERY initiates the observed unmap. Do not infer causality from log ordering alone.
4. Compare with any working XWayland popup/context-menu path and identify the material difference.
5. Add narrowly scoped structured diagnostics only if needed. No strace, eBPF, screenshot automation, or broad per-frame logging.
6. Implement the causal correction. Do not force override-redirect windows to remain mapped or repeat speculative focus/stacking changes.
7. Add a regression test that exercises the identified lifecycle/render defect.
8. Run focused tests, formatting, and relevant test suites. Inspect the final diff.

## Acceptance
- Chromium menus and context menus visibly render above their parent.
- Interaction and dismissal work normally.
- Regression test covers the actual failure mechanism.
- Report root cause, evidence, files changed, commands/tests and results, and remaining hardware validation.

## Constraints
- Work in the current local checkout through this bridge.
- Do not ask the user to copy/paste logs or run long manual commands.
- Do not push or publish changes. Leave implementation local and report diff/commit state.
- Do not close issue #90 until hardware acceptance is confirmed.
