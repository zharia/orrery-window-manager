# Issue #90 — establish Chromium's popup withdrawal trigger

## Objective

The Chromium toolbar (⋮) menu is still invisible on hardware. The previous retry did not fix it. Do not repeat the previous lifecycle predicate refactor or add speculative compositor focus/rendering changes.

Establish why Chromium calls `XUnmapWindow` on its own override-redirect toolbar menu immediately after its XI pointer-grab lifecycle, before the initiating button release reaches the popup.

## Evidence already in the repository

Read the complete history in `docs/testing/XWAYLAND_MENU_INVESTIGATION.md`, `docs/architecture/XWAYLAND_STATE_OWNERSHIP.md`, issue #90 comments, and release `evidence/issue-90-20261210`.

Known facts:
- The popup is created, associated with a Wayland surface, registered in the scene, raised and receives a real buffer.
- XWM subsequently reports it unmapped.
- Protocol evidence attributes the `UnmapWindow` request to Chromium, not ORRERY or XWayland.
- The request follows XI pointer-grab release; the exact cancellation trigger is not established.
- The previous keyboard-focus and pointer-focus corrections did not make the toolbar menu visible.
- A right-click context menu has worked in at least one recorded session; routing the initiating release to the parent alone is not sufficient to explain the toolbar failure.
- The retry3 code commit primarily extracted predicates and added unit tests. It did not establish or fix the Chromium-side cancellation trigger.

## Required investigation

1. Reconstruct the exact evidence timeline from the existing protocol trace and compositor logs. Identify the Chromium X connection/client and distinguish requests from server-generated events. Do not infer causality from timestamp adjacency alone.
2. Compare the failing toolbar-menu sequence against the known working right-click context-menu sequence. Find the first reliable divergence in:
   - XI pointer-grab acquire/release and grab mode;
   - pointer/crossing/focus events delivered to Chromium;
   - window map/configure/stack requests;
   - Chromium's own `UnmapWindow` request.
3. Audit the matching Chromium menu code path (version/build used in the captured session) for the cancellation condition that calls `Widget::Hide()` / `XUnmapWindow()`. Trace the condition to a concrete event or state transition.
4. Check whether ORRERY violates an X11/XWayland contract at that point. If so, identify the precise violating request/event and the smallest correction.
5. If the existing artifacts cannot establish the cause, state exactly which event is missing and implement a bounded, opt-in X protocol capture that automatically archives both a working context-menu cycle and a failing toolbar-menu cycle to issue #90. Do not require the user to copy/paste logs. Do not enable syscall tracing, screenshots, or profiling.

## Change policy

- No speculative compositor patches.
- No refactoring solely to make predicates testable.
- No changes to focus, stacking, pointer routing or rendering without a demonstrated protocol-contract violation.
- Preserve hardware rendering and current working VT/session behaviour.
- Keep changes narrowly scoped to issue #90.
- Do not close issue #90 until hardware acceptance is confirmed.

## Deliverables

- A concise, evidence-backed root-cause report in `docs/testing/XWAYLAND_MENU_INVESTIGATION.md`.
- If a contract violation is proven, implement the minimal fix and a regression test that exercises the actual lifecycle contract, not merely a boolean helper.
- If more evidence is needed, implement automatic bounded evidence capture and explain the exact one-time hardware action needed to collect it.
- Run formatting, relevant Rust tests, Clippy and CI checks. Report exact commands and results.
