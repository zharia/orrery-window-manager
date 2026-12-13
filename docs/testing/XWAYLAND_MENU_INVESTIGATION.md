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
<<<<<<< HEAD

- No pointer or keyboard event is dispatched between the press and the unmap. The release arrives strictly after the unmap, so the release cannot be the trigger.
- No `X11 window destroyed` line exists anywhere in any session log: this is `Widget::Hide()` → `X11Window::Hide()` → `WithdrawWindow()` (`x11_window.cc:560`), not window destruction.
- The `UnmapNotify` seen by ORRERY is a consequence of Chromium's own `XUnmapWindow`; Chromium's `HandleEvent` only clears map flags on `UnmapNotify` (`x11_window.cc:2764`), so the event is not itself a close command.

### 2. The decision does not depend on painting

`~/.local/state/orrery/logs/launch-20261209T212059Z.log` contains four ⋮ press/release cycles:

| Window | Mapped | First buffer / render tree | Unmapped | Relative to release |
|---|---|---|---|---|
| `4194321` | yes | yes (painted) | yes | before release |
| `4194325` | yes | **never committed** | yes | before release |
| `4194327` | yes | **never committed** | yes | before release |

Cycles 2 and 3 withdraw the window within a couple of log lines of mapping, before any buffer commit. Whatever closes the menu does not wait for paint and does not depend on frame timing.

### 3. Release-to-parent does not dismiss a menu

`~/.local/state/orrery/logs/launch-20261209T192716Z.log` — the one session where an X11 popup worked (right-click context menu, fullscreen `3840x2160` window):

```text
Wayland pointer button dispatch: button=0x111 state=Pressed location=(1564.5,730.5) focused_surface=wl_surface@26   # parent
X11 override-redirect window created: 4194420
X11 window mapped: 4194420
Client surface render tree created: wl_surface@32 location=(1565, 731) logical_size=(269, 280)
Wayland pointer button dispatch: button=0x111 state=Released location=(1571.9,730.5) focused_surface=wl_surface@26   # parent
   # menu stays open
Wayland pointer button dispatch: button=0x110 state=Pressed location=(1682.7,940.5) focused_surface=wl_surface@32   # menu
Wayland pointer button dispatch: button=0x110 state=Released location=(1682.7,940.5) focused_surface=wl_surface@32   # menu
X11 window unmapped: 4194420                       # item activated — normal dismissal
```

The initiating release was routed to the parent window and the menu stayed open until the user clicked an item. Route-the-release-to-the-parent fixes therefore do not explain, and cannot fix, the failure.

### 4. Log interpretation guard: the `WAYLAND_DEBUG` lines are kitty's, not Chromium's

`rust/compositor/src/wayland_server.rs:87` sets `WAYLAND_DEBUG=client` on the compositor-launched **kitty** command. Every `{Default Queue}` / `{mesa egl surface queue}` / `{Display Queue}` protocol line in a launch log belongs to that kitty connection (`wl_surface#13` = kitty's `3072x1728` toplevel; it also carries `xdg_toplevel.set_app_id("kitty")`). Since 2026-12-12 this is opt-in: `WAYLAND_DEBUG` is only set when `ORRERY_WAYLAND_DEBUG=1` is present in the compositor's environment and is removed otherwise, because the variable otherwise propagates into every process spawned inside kitty's terminals; logs from earlier sessions captured it unconditionally.

Consequences:

- Chromium's and Xwayland's input traffic is **absent** from launch logs.
- Apparent "missing `wl_pointer.enter` / `wl_pointer.button` for Chromium" patterns in launch logs are kitty-surface artifacts. One analysis session concluded there was a focus-delivery bug from exactly this misreading; that conclusion is **refuted**. Focus changes logged as `Wayland keyboard focus changed` do reach the X11 clients; only the protocol echo belongs to kitty.

### 5. Synthetic input cannot drive reproduction here

`xdotool mousemove/mousedown/mouseup` against `DISPLAY=:2` return exit code 0, but `xev` on the Chromium window receives only `EnterNotify` — no `MotionNotify`, no `ButtonPress`/`ButtonRelease` — and ORRERY logs no button dispatch. XTEST fake input does not propagate to clients or to the compositor under this Xwayland. Reproduction and trace capture therefore require **physical input on the VT**.

## Chromium-side analysis (source, not runtime)

Chromium sources were fetched to `/tmp/opencode/chromium/` (ephemeral; re-fetch from `chromium/chromium` on `main` if needed):

- Close path: `MenuController::Cancel` / `ExitMenu` (`menu_controller.cc:4544`) → `Widget::Hide()` → `X11Window::Hide()` → `WithdrawWindow` (`x11_window.cc:560`).
- Non-input `Cancel` triggers:
  - `MenuController::OnWidgetShowStateChanged` (`menu_controller.cc:863`) — owner widget show-state change;
  - `MenuController::OnWidgetBoundsChanged` (`menu_controller.cc:873`) — owner bounds differ from `primary_window_bounds_` recorded in `MenuController::Run`;
  - key events; drag-only `StartCancelAllTimer`.
- Event mask selected by `X11Window` (`x11_window.cc:330`): `ButtonPress|ButtonRelease|FocusChange|KeyPress|KeyRelease|EnterWindow|LeaveWindow|Exposure|VisibilityChange|StructureNotify|PropertyChange|PointerMotion`.
- `HandleEvent` (`x11_window.cc:2712`): `MapNotify` → `OnWindowMapped`; `UnmapNotify` → flag clear only; `VisibilityNotify` → `is_occluded_`; `FocusEvent` → `OnFocusEvent` → activation-change notifications.

Candidate trigger at map time, unconfirmed: the X server generates crossing events when a window maps beneath a stationary cursor, so Chromium plausibly receives `EnterNotify` on the menu and `LeaveNotify` on the parent at the moment of mapping. Other candidates are a Chromium timer and synchronous in-`Show()` logic. The X protocol trace below is what distinguishes them.

## Refuted hypotheses (failed hardware retest)

| Commit | Claim | Result |
|---|---|---|
| `1c43af5` | present override-redirect popups immediately (entry animation) | menu still withdrawn |
| `916e979` | track actual X11 map notifications (`is_mapped` misuse) | menu still withdrawn |
| `61ca63d`, `4f410d6` | route input to bufferless popup windows / OR geometry hit-testing | menu still withdrawn |

Input routing for override-redirect surfaces is already correct in HEAD (`surface_under_pointer` hit-tests mapped OR surfaces by X geometry; `pointer_button` refreshes focus with a synthetic motion before dispatching). The remaining defect is on the Chromium-decision side or in focus re-evaluation when a surface maps/unmaps under a stationary pointer.

## Reproduction and X protocol trace

`Xwayland` on `:2` has no TCP listener and the AUR `xtrace` package collides with glibc's `/usr/bin/xtrace`, so the trace uses `xscope` behind a `socat` unix-to-TCP bridge:

```sh
mkdir -p /tmp/opencode/trace && cd /tmp/opencode/trace

# Bridge Xwayland's unix socket onto a TCP port xscope can dial
socat TCP-LISTEN:6012,reuseaddr,fork UNIX-CONNECT:/tmp/.X11-unix/X2 &

# Live-decoded protocol trace; -i13 listens on 6013, -o12 dials 6012
xscope -v2 -i13 -o12 -h127.0.0.1 > trace.txt 2>trace.err &

# Chromium must be forced onto X11: it inherits WAYLAND_DISPLAY and otherwise
# selects the Wayland ozone platform and never touches :2.
env -u WAYLAND_DISPLAY -u XDG_SESSION_TYPE DISPLAY=localhost:13.0 \
  chromium --ozone-platform=x11 --incognito \
    --user-data-dir=/tmp/opencode/trace/profile --no-first-run \
    --window-size=1300,1007 --window-position=0,0 about:blank &
```

Procedure notes:

- `xscope -f raw.bin` (replaying a `-r` capture) segfaults; capture live with `-v2` instead.
- The traced Chromium window appears on VT4 at `1300x1007+0+0`, matching the failing geometry. Click its ⋮ button physically, wait ~2 s, then click elsewhere.
- Correlate `trace.txt` (MapNotify → any `FocusIn`/`EnterNotify`/`LeaveNotify`/`VisibilityNotify`/`ConfigureNotify` → Chromium's `UnmapWindow` request) with the launch log's `X11 window mapped/unmapped` lines.
- The compositor launch log for the current session is the newest `~/.local/state/orrery/logs/launch-*.log`.

## Next steps

1. Differentially capture a working right-click context menu and failing toolbar ⋮ menu under the same live X protocol trace; isolate the first reliable divergence.
2. If the protocol trace is inconclusive, instrument Chromium's menu cancellation/withdrawal path under a debugger.
3. Correct only a demonstrated compositor/XWayland contract violation, with a regression test for that behaviour.
4. Hardware retest on VT4: menu visibility, hover/navigation, item activation, Escape/outside-click dismissal and parent interaction.


## 2026-12-10 — latest hardware retest (issue comment 7579762673)

The retest after commits `3eaf796`, `ca60ea6`, `97c9b38` and `09df346` still fails: Chromium's toolbar ⋮ menu is withdrawn on every tested cycle, before the initiating button release reaches the popup.

### What the new evidence establishes

- The compositor receives the X11 override-redirect creation, XWayland surface association and map notifications. The associated surface has the expected geometry (`864,68 454x760`), is inserted and raised in the scene, and is eligible for hit-testing.
- At least one cycle reaches a first buffer commit; other cycles transition from mapped to unmapped without any buffer commit. Paint, import and frame presentation are therefore not prerequisites for Chromium's withdrawal.
- In the latest retest the stationary pointer was at approximately `(1277.2,67.3)`, just above the menu rectangle (`y >= 68`). The compositor's popup-hit-test focus-refresh diagnostic did not fire for that cycle. A prior trace had the pointer inside the menu and Chromium still withdrew it. Pointer position relative to the popup is therefore not a sufficient explanation.
- The compositor dispatches no intervening physical input between the opening press and Chromium's unmap; the release arrives after withdrawal.
- The X protocol trace records Chromium acquiring and then releasing its XI pointer grab before withdrawing the window, without attributable user input on the menu. This is an important ordering observation, not yet proof that grab release is the cancellation cause.
- The trace has a decoder limitation: `trace.err` reports `Failed to register decoder for invalid extension event code 0`, and the observed `XI_ButtonPress` count is lower than compositor-dispatched clicks. Do not use absent XI events as proof that no press occurred. Within one X connection, the map/grab/unmap request ordering remains useful.

### Hypotheses and conclusions

- **Refuted:** first-buffer timing or rendering latency causes the withdrawal.
- **Refuted:** routing the initiating release to the parent is sufficient to keep the menu open; the working right-click context-menu session demonstrates otherwise.
- **Not established:** the pointer being outside the menu, map-time crossing/focus notifications, XI grab release, or a Chromium timer is the precise trigger. The available traces do not yet isolate the causal event.
- **Still valid compositor correction:** map/unmap lifecycle changes must refresh pointer focus beneath a stationary pointer. This correction is implemented, but it has not solved Chromium's toolbar menu and must not be represented as the complete fix.

### Next investigation

1. Capture a **working right-click context-menu cycle** and a **failing toolbar ⋮ cycle** using the same live `xscope` configuration, Chromium build, window geometry and trace decoder.
2. Compare each connection's request/event sequence from popup creation through XI grab acquisition/release and `UnmapWindow`. Correlate with compositor timestamps. Account for the decoder warning; do not treat missing extension events as negative evidence.
3. Identify the first reliable divergence. If the trace remains ambiguous, instrument Chromium's menu cancellation/withdrawal path under a debugger rather than changing compositor focus or rendering speculatively.
4. Only implement a compositor change when the divergent event demonstrates a violated X11/ICCCM/XWayland contract. Retest toolbar menu and context menu for visibility, hover, selection, Escape/outside-click dismissal and parent interaction.

The earlier “Next steps” item asking to implement another stationary-pointer refresh is superseded: that refresh is already present. Do not repeat it as a proposed fix. Issue #90 and S001-04 remain open until hardware interaction acceptance passes.

## Artifacts

- Failing sessions: `~/.local/state/orrery/logs/launch-20261209T212531Z.log`, `launch-20261209T212059Z.log`
- Working session: `~/.local/state/orrery/logs/launch-20261209T192716Z.log`
- Live trace: `/tmp/opencode/trace/trace.txt` (ephemeral; copy into `reports/` before the session ends if it must be retained)


---

## 2026-12-10 — protocol-trace findings and compositor correction

**Updated status:** compositor-side stationary-pointer focus correction implemented; Chromium's precise withdrawal trigger and hardware acceptance remain open.

The evidence bundle attached to issue #90 (release [evidence/issue-90-20261210](https://github.com/zharia/orrery-window-manager/releases/tag/evidence/issue-90-20261210)) supersedes the earlier assumption that the initiating button release dismisses the toolbar menu:

1. Chromium issues XUnmapWindow itself; the resulting UnmapNotify is not a compositor close command. Withdrawal occurs before the initiating button release reaches the popup.
2. A working right-click context-menu session demonstrates that routing the initiating release to the parent does not, by itself, dismiss an override-redirect menu.
3. The X protocol trace shows Chromium acquiring and then releasing its XI pointer grab before withdrawing the menu, without attributable user input on the menu. The pointer is stationary within the menu geometry. Map-time crossing/focus notifications remain a plausible trigger, but are not yet proven as the exact Chromium cancellation cause.
4. ConfigureNotify-driven owner-bounds cancellation is not supported by the captured trace: the observed configure events target helper windows, not the Chromium owner window.
5. The earlier launch-log protocol echo was Kitty's WAYLAND_DEBUG stream, not Chromium's. Do not infer Chromium pointer protocol delivery from those lines.

### Implemented compositor correction

Commit 3eaf796 adds a lifecycle-driven pointer-focus refresh to apply_x11_mapping. On both X11 map and unmap, ORRERY now recomputes the topmost surface under the stored physical pointer location, sends the new focus target through Smithay's pointer motion path, emits a pointer frame, and reuses the last libinput timestamp tracked by both pointer_motion and pointer_button.

This is independent of physical pointer movement and keyboard focus. It applies to every X11 mapping transition, including override-redirect popups. The later surface-association callback already reapplies an earlier map notification, so either notification ordering reaches the refresh path.

Commit ca60ea6 adds a unit regression check that the lifecycle refresh retains the last hardware pointer timestamp and location. It does not emulate a full XWayland server or prove client-visible enter/leave delivery; that requires the live compositor/XWayland path.

### Current verification and remaining acceptance

- Run Rust formatting, Clippy, the complete Rust workspace tests, live Wayland smoke tests and TypeScript checks on the commits above.
- Hardware retest Chromium's toolbar menu and right-click context menu on VT4. Confirm each remains visible after opening, hover/navigation works, selection activates, Escape/outside click dismisses, and the parent remains interactive.
- Use the automatic issue #90 session report; no manual log copying is required.
- If the toolbar menu still withdraws, correlate the new map-time focus events with Chromium's X protocol trace. Do not revert to the refuted release-to-parent or paint-timing explanations.

CI success is necessary but not sufficient. Issue #90 and S001-04 remain open until the hardware interaction contract passes.


---

## 2026-12-10 — override-redirect popup focus-stealing defect

A source audit of the latest hardware report identified a compositor-side lifecycle defect that was not visible in the X protocol trace alone.

### Root cause

ORRERY registers XWayland-associated surfaces in the shared scene-toplevel registry so they can use the renderer and stacking path. The generic root-surface commit handler also treated an override-redirect popup's first buffer attachment as a normal toplevel map. That path set the generic mapped flag and invoked `repair_keyboard_focus()`. Since the popup was the newest mapped scene entry, focus repair could transfer keyboard focus away from Chromium to its own menu surface. Chromium can interpret that focus loss as cancellation and immediately unmap the menu.

This is distinct from the earlier pointer-focus defect. Pointer hit-testing and rendering could be correct while the generic keyboard-focus path still invalidated the menu.

### Correction committed to main

- `2d0fa64` — `fix(xwayland): keep override-redirect menus out of keyboard focus`
  - XWM MapNotify/UnmapNotify now remain authoritative for override-redirect visibility; a Wayland buffer commit cannot promote the popup through the ordinary toplevel mapping path.
  - Override-redirect scene entries are excluded from both current-focus validation and fallback keyboard-focus selection.
  - An UnmapNotify handle without a resolvable `wl_surface` now falls back to the previously retained associated X11Surface. An unassociated callback handle can no longer overwrite that retained association.
- `a46ceca` — `test(xwayland): guard popup mapping against focus theft`
  - Adds a regression test for the ownership invariant: root buffer commits own mapping for ordinary surfaces, but never for override-redirect windows.

The popup remains in the scene/render path and retains X11 geometry-based pointer hit-testing; it is not promoted to an ordinary keyboard-focused application window.

### Verification still required

CI must pass, followed by a hardware retest of Chromium's toolbar menu and right-click context menu. Acceptance remains: visible menu, hover/navigation, item activation, Escape/outside-click dismissal, and parent interaction. If the menu still withdraws, the controlled X protocol comparison remains the next diagnostic step; this patch is a source-grounded correction, not yet a hardware-validated resolution.


---

## 2026-12-10 — focus-ownership correction did not pass hardware acceptance

The user retested after the override-redirect keyboard-focus correction and Chromium's toolbar menu remains invisible. The correction is CI-green (run [48506481305](https://github.com/zharia/orrery-window-manager/actions/runs/48506481305)), but is not a resolution.

Do not continue treating popup-to-toplevel keyboard-focus promotion as the established root cause. It was a plausible source-level defect and has been corrected, but the hardware result falsifies the claim that it was sufficient to resolve this menu failure.

Next investigation must obtain a fresh session report and compare a working right-click context-menu cycle with a failing toolbar-menu cycle under the same XWayland/X protocol trace configuration. Identify the first reliable divergence in Chromium's request/event sequence, especially XI grab lifecycle, focus/crossing notifications and the first `UnmapWindow`. The trace decoder's known XI extension warning remains a constraint: missing decoded XI events are not proof of absence.

No further compositor focus or rendering workaround should be added without a demonstrated protocol-level contract violation. Issue #90 remains open.

---

## 2026-12-10 — retry pass: unmap initiator and invariant coverage

This pass re-traced the Chromium toolbar menu (XID 4194321, geometry `864,68 454x760`) against the already-corrected compositor-side lifecycle rules and closed the remaining testability gap for the established invariants.

### Established findings

1. **The unmap is initiated by Chromium, not by ORRERY or XWayland.** The X protocol trace shows Chromium issuing its own `UnmapWindow` request for the popup window immediately after the XI grab release; no `UnmapWindow` request is visible from ORRERY or from the X server. Smithay 0.4.4's xwm reports `UnmapNotify` only for X11 windows the server reparents/unmaps, and ORRERY never sends X11 unmap requests. The `UnmapNotify` is therefore a consequence of `Widget::Hide()` → `XUnmapWindow()`, matching the Chromium source audit; the event is not a compositor close command.
2. **Log ordering is not causality.** In the failing cycles the map, association, scene registration, raise and buffer commit are all processed before the unmap; the unmap arrives strictly before the initiating button release. Paint timing, pointer position relative to the popup and release routing do not explain the withdrawal, matching the earlier refutations.
3. **The compositor-side lifecycle corrections are present in HEAD.** X11 map/unmap notification tracking is independent of surface association; the retained override-redirect handle is refreshed on map and on surface association; mapped override-redirect popups are hit-tested with their X11 geometry before their first Wayland buffer commit; override-redirect scenes are excluded from keyboard-focus validation and fallback; map/unmap transitions re-run pointer focus refresh at the last physical pointer location while reusing the last hardware timestamp.
4. **Remaining open question.** The precise Chromium-side cancellation trigger (for example a map-time crossing/focus notification) is still not established; it requires the controlled working-context-menu vs failing-toolbar-menu protocol trace comparison.

### Code changes in this pass

`rust/compositor/src/wayland_server.rs` now expresses the established invariants as named, unit-testable predicates instead of inline boolean chains:

- `should_replace_override_redirect_handle` — an unassociated lifecycle callback handle must not replace a previously associated retained X11Surface handle.
- `scene_entry_holds_keyboard_focus` — only mapped, animation-finished, non-override-redirect scene entries may hold keyboard focus.
- `x11_geometry_contains_point` — override-redirect popup hit-testing uses the authoritative X11 geometry, even before the first Wayland buffer commit.

Regression tests added for these three predicates in the `wayland_server` test module.

### Commands and results

- `cargo test -p orrery-compositor --bins` — 77 passed, 0 failed (includes the new predicate tests).
- `cargo clippy -p orrery-compositor --bins -- -D warnings` — clean.
- `cargo fmt --all --check` — clean after formatting.

### Remaining hardware validation

Hardware retest is still required: Chromium toolbar ⋮ menu and right-click context menu on VT4 must show the popup above its parent, keep it open until dismissal, and route the initiating release to the popup.


---

## 2026-12-10 — native Wayland positive control

The user launched Chromium with `chromium --ozone-platform=wayland` under ORRERY and confirmed that Chromium starts and its menus are visible. This is a successful hardware test of the native Wayland path.

### What this establishes

- Chromium's menu UI and basic menu interaction/rendering can work in the current ORRERY session when Chromium uses its native Wayland backend.
- The invisible-menu failure is specific to the X11/XWayland execution path in the tested setup; it is not a general inability of ORRERY to display Chromium menus.
- A GPU-transparency explanation is now less compelling as the primary explanation for the X11 failure, because the same application and hardware can render menus through the native Wayland backend. It is not formally excluded as an XWayland-specific rendering defect.
- This result does not yet identify whether the defect lies in ORRERY's XWM behaviour, XWayland, or Chromium's X11 backend, and does not prove an X11 protocol-contract violation.

### Investigation direction

Treat native Wayland as the positive control and XWayland as the failing condition. Preserve the current X11 protocol investigation, but prioritise a controlled comparison of the same Chromium build and menu actions across the two backends. Do not treat native Wayland as a substitute for resolving XWayland compatibility: XWayland remains an intended application path and issue #90 stays open until its menu lifecycle is corrected and hardware-validated.

<<<<<<< HEAD

---

## 2026-12-13 — pointer activation focus audit

A source audit found that the left-button activation path contradicted the documented override-redirect focus invariant. repair_keyboard_focus() excluded override-redirect surfaces, but pointer_button() still unconditionally called KeyboardHandle::set_focus() on the surface under the pointer. Thus a click landing on an XWayland menu could transfer keyboard focus to that popup despite its exclusion from ordinary focus repair.

### Correction

Commit ec90ce8 changes pointer activation so that:
- ordinary scene surfaces retain click-to-focus behaviour;
- XWayland override-redirect surfaces continue to receive pointer input and remain in the scene/stacking path;
- clicking an override-redirect surface does not transfer compositor keyboard focus away from its owning application.

A dedicated unit test covers the decision predicate. This is a narrow correction to an internally inconsistent policy; it does not implement a general X11 active-grab bridge and does not claim to resolve the Chromium toolbar-menu withdrawal.

### Acceptance remains unchanged

Retest Chromium's XWayland toolbar menu and right-click context menu on target hardware. Confirm visibility, hover, item activation, Escape/outside-click dismissal and continued parent interaction. If the toolbar menu still withdraws, proceed with the controlled working-context-menu versus failing-toolbar-menu protocol trace comparison. Do not add keyboard-grab protocol support, speculative focus exceptions or further rendering workarounds without evidence identifying the violated contract.

---

## 2026-12-13 — issue #90 evidence: rendered popup, incorrect pointer target

The latest hardware report (issue #90, comment `7676501834`) establishes that the popup is no longer failing at scene registration or buffer presentation:

- XWayland associates the override-redirect menu with a Wayland surface.
- The menu receives a buffer and a logical size.
- Its render tree is created and rebuilt with one render element and accepted for presentation.
- The compositor's subsequent pointer press/release hit-test still identifies the parent Chromium surface.
- The menu is then unmapped.

This moves the primary investigation from rendering to X11 active-pointer-grab routing. The ICCCM specifies that override-redirect popup menus use an active pointer grab. A normal rectangle hit-test is insufficient: while an EWMH menu is mapped, XWayland must receive the pointer stream at the menu surface even when the physical pointer is outside the menu, so it can translate the global position into X11 root coordinates and deliver dismissal events.

### Implementation

Commit `a3a0dcd` adds a narrow menu-target policy:
- `_NET_WM_WINDOW_TYPE_MENU`, `_POPUP_MENU` and `_DROPDOWN_MENU` are active-menu targets while mapped and associated;
- pointer hit-testing routes to the menu independently of pointer containment;
- non-menu override-redirect windows retain geometry-based hit-testing;
- keyboard focus remains with the owner application.

The CI failure in the preceding commit `ec90ce8` was a test-module scope error: the new predicate was not imported into the test module. Commit `a3a0dcd` corrects that import as part of the current change.

### Acceptance and next check

CI must pass, then target-hardware testing must confirm that the menu remains mapped after the initiating release, receives subsequent pointer motion and selection, and dismisses on Escape/outside click. The issue remains open until this is observed.

### Follow-up: transfer the implicit click grab

A further source comparison with Pixelflux exposed an important detail: merely choosing the menu as the hit-test target does not override Smithay's implicit click grab. While that grab remains attached to the parent, pointer motion and the initiating release can continue to be delivered through the parent surface.

Commit `9a738e6` therefore adds a constrained grab transfer during pointer-focus refresh. It unsets the implicit grab only when the newly mapped target is an EWMH menu, the current focus still matches the grab-start surface, and both surfaces belong to the same XWayland Wayland client. It then sends pointer motion to the menu target. This is the missing part of the Pixelflux/wlroots-style interaction model; it does not release unrelated client grabs.

Commit `8ff4485` adds the predicate to the test module. CI must validate the implementation before hardware retest.
<<<<<<< HEAD
=======
---

## 2026-12-11 — within-trace controlled comparison, hypothesis ledger and bounded capture

This pass re-analysed the existing live trace (`/tmp/opencode/trace/trace.txt`, 318019 lines, `xscope -v2` via the `localhost:13` bridge) with a new bounded extractor, `scripts/diagnostics/extract-x11-menu-cycles.py`. It performs a controlled comparison of four toolbar-menu popup cycles inside one trace and resolves the `ReparentNotify`-without-`ReparentWindow` anomaly. No compositor code was changed: no protocol-contract violation is demonstrated.

### Connection identification (corrects an earlier attribution)

- **Client 2 is Chromium's UI connection.** It owns the browser toplevel `0x400004` and every popup (`0x400013`, `0x400015`, `0x400017`, `0x400019`, `0x40001b`) and issues all `CreateWindow`/`MapWindow`/`UnmapWindow`/`DestroyWindow`, `XIGrabDevice` (xscope minor 33), `XIUngrabDevice` (minor 34), `UngrabPointer` and `SendEvent(UnmapNotify)` requests for them.
- **Client 6 is an MIT-SHM painter** (`MitshmPutImage` ×204). Its `GetInputFocus` immediately before the unmap is not Chromium input.
- **Client 3 is not ORRERY's XWM.** Its root `ChangeWindowAttributes` (L13612) selects `StructureNotify` only, never `SubstructureRedirect`, and it issues no frame `CreateWindow`/`ReparentWindow`. Supersedes the earlier "Client 3 ≈ ORRERY XWM" note.
- **ORRERY's XWM bypasses the trace bridge by construction.** `rust/compositor/src/wayland_server.rs:1696` hands XWayland's connected `UnixStream` FD to `X11Wm::start_wm`; smithay 0.4.4 (`src/xwayland/xwm/mod.rs:704-725`) builds the X connection with `RustConnection::connect_to_stream` on that FD. It never dials `localhost:13`, so **none of its requests appear in any trace taken through this bridge**, while the events it causes remain visible when delivered to bridged clients.

### Evidence timeline (line numbers, trace time)

| cycle | press | map | crossing set | `UnmapWindow` (Client 2) | release | outcome |
|---|---|---|---|---|---|---|
| `0x400013` | none in 309–312.10 (motion only) | 312.09 L181603 | none | 312.29 **L182592** | 312.42 → `0x400004` | replaced by `0x400015` |
| `0x400015` | 312.28 L182185 | 312.33 L199509 | 312.37 L199571–199681 | 312.50 **L202216** | 312.42 L200264 → popup | **STAYED** |
| `0x400017` | 314.00 L203432 | 314.04 L220643 | 314.09 L220712–220822 | 314.09 **L221136** | 314.13 L221995 → `0x400004` | **WITHDRAWN** |
| `0x400019` | 314.80 L222929 | 314.85 L240140 | 314.89 L240209–240319 | 314.90 **L240954** | 314.90 L241051–241055 → `0x400004` | **WITHDRAWN** |
| `0x40001b` | 318.34 L288486 | 318.38 L305736 | 318.43 L305805–305849 (Grab-only) | 318.59 **L308539** | 318.51 L307983 → `0x400004` | **STAYED** |

Timing pattern: withdrawn cycles unmap 90–100 ms after the press and **before** the release; stayed cycles unmap 220–250 ms after the press and **~80 ms after** the release.

### Findings

1. **The release cannot be the trigger.** In both withdrawn cycles the `UnmapWindow` request precedes the `ButtonRelease` delivery (L221136 < L221995; L240954 < L241051). The release that follows lands on `0x400004` because the popup is already gone.
2. **The wire input is byte-identical across stayed and withdrawn cycles.** Each crossing set is the same six events: `Leave 0x400004` + `Leave 0x200007` + `Enter <popup>` (mode Normal), then the same triple with mode Grab; `sourceid=2`, `same_screen=1`, `focus=1`, `buttons_len=1`, `root=(1278,70)`, identical FP1616 coordinates (raw words differ only in the popup XID and timestamp; e.g. `0x400019`'s set is at time `0x0187c222`, L240209–240319). For `0x40001b` only the Grab-mode triple is present (pointer outside the popup, local `(416,-7)`) and it still stayed open. **The divergence is not in the input Chromium received.**
3. **Nothing else reaches Chromium before it decides.** The line ranges between the last crossing and the unmap request contain zero events delivered to Client 2 (L220823–L221136; L240320–L240954). The crossing set is the last input Chromium got.
4. **The post-crossing query burst targets different windows.** Withdrawn cycles query **the popup** (`ChangeWindowAttributes/GetWindowAttributes/GetGeometry/QueryTree/GetProperty×2/NV-CONTROL×3/GetProperty×2` on `0x400017` L220900–221073 and on `0x400019` L240397–240556) and then immediately `XIUngrabDevice` + `UngrabPointer` + `UnmapWindow` + `SendEvent` + `DestroyWindow` + `SYNC`. The stayed `0x400015` cycle queries **root `0x3ac`** first (L199711–199762), waits for the release at 312.42, then enumerates every root child (L200411–200984) and only unmaps at 312.50.
5. **XI2 `DeviceChanged` is press/release-correlated, not unmap-correlated.** Pairs reach Client 2 at every press (312.28 L182105/L182461, 314.00 L203352/L203465, 314.80 L222849/L222962, 318.34 L288406/L288762) and every release (312.42, 314.13, 314.90 L240975/L241088, 318.51) — including the stayed cycles, and the release-time pair arrives after the unmap request in `0x400019`.
6. **`grep -c SetInputFocus trace.txt` = 0.** No client sets X input focus anywhere in the trace.
7. **`ReparentNotify` without `ReparentWindow` is a capture-scope artefact, not a defect.** All 8 `ReparentNotify` events (L52416, L140629/L140649, L199397/L199417, L308689/L308697/L308705) are server-generated consequences of the XWM's own reparents: smithay frames toplevels on `MapRequest` (`reparent_window(win, frame_win, 0, 0)`, `xwm/mod.rs:1411` — matches `0x400004 → 0x200007` at 13.09) and, on `UnmapNotify`, reparents back to root at the saved location while rewriting `_NET_CLIENT_LIST*` (`xwm/mod.rs:1569-1600` — matches the `0x400013` batch at 312.33: two root `PropertyNotify` on atoms `0x10d/0x10e` followed by two `ReparentNotify`, `x=1288 y=85`, `override-redirect: True`). The XWM runs on the direct unix FD, so its requests are invisible while its events are not. The reparents happen **after** Chromium's `UnmapWindow` (0x400013: request 312.29, event 312.33), and `0x400015/17/19` receive no `ReparentNotify` at all (destroy wins the race against the XWM's `UnmapNotify` handling), so they cannot be the withdrawal trigger. All 7 `SendEvent` requests in the trace are Client 2's own `UnmapNotify` forwarding.

### Hypothesis ledger (durable; do not re-test discarded rows)

| # | Hypothesis | Test | Result |
|---|---|---|---|
| 1 | The initiating `ButtonRelease` triggers withdrawal | Order of unmap vs release per cycle | **Discarded** — withdrawn cycles unmap before release delivery |
| 2 | Wire input differs between stayed and withdrawn cycles | Byte-level diff of the six-event crossing sets | **Discarded** — byte-identical modulo XID/time |
| 3 | A server event between crossing set and unmap triggers cancel | Event scan of L220823–221136 and L240320–240954 | **Discarded** — zero events to Client 2 |
| 4 | ORRERY/XWayland unmaps the popup | Request ownership of every `UnmapWindow`/`SendEvent` | **Discarded** — all from Client 2 |
| 5 | XI2 `DeviceChanged` near the unmap cancels the menu | Correlation of all 17 occurrences with press/release/unmap | **Discarded** — press/release pairs, present in stayed cycles |
| 6 | Keyboard focus (`SetInputFocus`/focus events) drives cancellation | Trace-wide grep + event scan | **Discarded** — zero `SetInputFocus`; no focus events before unmap |
| 7 | Pointer position relative to the popup decides the outcome | Four in-trace cycles | **Discarded as sufficient** — `0x400015` stayed with pointer inside; `0x400017/19` withdrew with pointer inside; `0x40001b` stayed with pointer outside |
| 8 | XI grab release is an external trigger | Wire position of `XIUngrabDevice`/`UngrabPointer` | **Not an input** — same Client-2 write as `UnmapWindow` (L240943/L240950/L240954): part of Chromium's own decision batch |
| 9 | XWM reparent/`ReparentNotify` causes the withdrawal | Source path + event ordering | **Discarded** — XWM reacts to `UnmapNotify` after Chromium's request |
| 10 | Paint/first-buffer timing, release-to-parent routing, `is_mapped`, bufferless routing, popup keyboard-focus promotion, stationary-pointer refresh, predicate refactor | Earlier sections / hardware retests | **Already refuted** — not repeated here |
| 11 | Chromium-internal state is the discriminator (replacement-open context vs fresh open; root-targeted vs popup-targeted query path) | Correlation across the four cycles | **Open, unproven** — stayed `0x400015` opened as a replacement (`0x400013` closed by the same press) and queried root; withdrawn cycles were fresh opens querying the popup. The wire cannot show an internal call stack |

### Chromium source audit (paths ruled out from the wire)

`MenuController` has no activation observer (show-state handling is Windows-only). `X11Window::OnCrossingEvent` (`x11_window.cc:2556`) reads `pointer_focus_deferred_`, `mode == Grab` and `located_events_grabber()`; `SetCapture`/`ReleaseCapture` (`:724/:743`) use `GrabEvents` + `ui::GrabPointer`; `Widget::OnNativeWidgetActivationChanged` (`:2195`); cancel entry points are `MenuRunnerImpl::Release()`/`CancelAllActive()` (`:131/:154/:173/:182/:253`). Between the crossing set and the unmap request Chromium receives **no** `FocusIn`/`FocusOut`, no `ConfigureNotify`, no Ungrab-mode crossing and no button/key event, so no audited cancel entry point is reachable from received events. The discriminator is Chromium-internal state that the wire cannot expose.

### ORRERY contract audit

Crossing construction and targeting are correct (Enter delivered to the popup with correct root/local coordinates; Normal+Grab pairs follow X grab semantics; release correctly lands on `0x400004` after withdrawal). The XWM's reparents are post-unmap bookkeeping on an untraced connection. **No X11/ICCCM/XWayland contract violation is demonstrated, so this pass makes no compositor change.**

### Exact missing evidence

1. A **working right-click context-menu** X protocol trace — only a compositor log exists, so the stayed/withdrawn divergence cannot be proven end-to-end.
2. The **Chromium-internal cancel call stack** at the moment of withdrawal — requires Chromium-side instrumentation (debugger/profiling), which is out of scope for this task.

### Bounded capture and the one-time hardware action

`scripts/diagnostics/capture-x11-menu-cycles.sh` implements the bounded capture. Since 2026-12-11 `bash run.sh` enables it automatically: unless `ORRERY_X11_MENU_CAPTURE=0` is set, `run.sh` preflights `socat`/`xscope`/`python3` and free ports 6012/6013, starts the capture in session mode (waits for the Xwayland socket, opens the documented `socat TCP-LISTEN:6012 → UNIX-CONNECT:/tmp/.X11-unix/X2` + `xscope -v2 -i13 -o12` bridge, stops on a stop file when the compositor exits), and launches Chromium through the bridge itself (`DISPLAY=localhost:13.0`, `--ozone-platform=x11`, `1300x1007+0+0`). On session end it runs the bounded extractor and posts only the extractor output plus the first 10 decoder-warning lines to issue #90 — never the trace. A missing tool or busy port disables capture with a printed reason instead of failing the session. Verified 2026-12-11: session mode starts, stops on the stop file, extracts and attempts the issue post; ports are released afterwards.

One-time hardware action on VT4 (physical input; XTEST/xdotool are dead on this Xwayland):

1. Run `bash run.sh` — capture and the traced Chromium window start by themselves.
2. Right-click a page, then **right-click one item of that context menu** (working cycle).
3. **Click the toolbar menu button**, wait ~2 s, then click elsewhere (failing cycle).
4. Stop the compositor as usual; the bounded cycle summary is posted to #90 automatically.

Stop the capture afterwards; the extractor labels each cycle `WITHDRAWN_BEFORE_RELEASE` or `STAYED_OPEN_UNTIL_RELEASE`, which is the working-vs-failing pairing required by ledger row 11.

### Commands and results (2026-12-11)

Rust workspace (CI-equivalent, run from `rust/` so `rust-toolchain.toml` resolves to the pinned 1.89.0):

- `cargo fmt --all -- --check` — clean (exit 0).
- `cargo clippy --workspace --all-targets -- -D warnings` — clean (exit 0).
- `cargo test --workspace` — all suites passed (exit 0; e.g. `orrery_session_store` 8/8, `native_abi` 1 ignored as designed).
- `cargo bench --package orrery-compositor --bench spatial_baseline` — exit 0, baseline emitted.
- `cargo build --package orrery-compositor` — exit 0.
- `bash ../scripts/check-toolchain.sh rust` (from `rust/`) — `Rust 1.89.0: OK`, MSRV/CI-toolchain/rustfmt/clippy OK. From the repo root it reports `Rust 1.100.1; expected 1.89.0` because the pinned toolchain only applies with `rust/` as the working directory (the host default is newer); this is a local-environment artefact, not a code failure.

CI validation step (`.github/workflows/ci.yml`, now extended to cover the two new diagnostic scripts):

- `bash -n … scripts/diagnostics/capture-x11-menu-cycles.sh …` — clean (exit 0).
- `python3 -m py_compile … scripts/diagnostics/extract-x11-menu-cycles.py …` — clean (exit 0).
- `python3 scripts/diagnostics/test-screenshot-verifier.py` — 6/6 OK.
- `python3 scripts/opencode/test_bridge_runner.py` — OK.
- `python3 scripts/opencode/test_github_bridge.py` — **1 failure in this environment**: `Another ORRERY OpenCode bridge is already running` (PID 437813, `bash ./scripts/opencode/github-bridge.sh` — this session itself is bridge-delivered). Pre-existing environmental conflict; unrelated to the files changed here.
- `bash scripts/test-wayland-smoke.sh rust/target/debug/orrery-compositor` — **fails on this host**: `wayland-info: command not found`. The compositor builds and starts (XWayland `:3` spawned, `wayland-1` registered) but the smoke script's discovery tool is missing; environment gap, not a code failure.

TypeScript job (CI-equivalent): `pnpm install --frozen-lockfile && pnpm build && pnpm typecheck && pnpm test` — all passed (exit 0). `bash scripts/check-toolchain.sh node` reports `Node.js 26.8.2; expected 22.16.0` (host Node newer than `.node-version`); pnpm matches the pinned `9.15.9`. No TypeScript sources were changed by this pass.

New/changed files in this pass (left uncommitted for review):

- `docs/testing/XWAYLAND_MENU_INVESTIGATION.md` — this section.
- `scripts/diagnostics/extract-x11-menu-cycles.py` — bounded xscope cycle extractor with XI2 decoding (validated against the existing 318019-line trace).
- `scripts/diagnostics/capture-x11-menu-cycles.sh` — opt-in bounded capture (no-op without `ORRERY_X11_MENU_CAPTURE=1`; `bash -n` clean; dry-run verified).
- `.github/workflows/ci.yml` — validation lists now include both new scripts.

No compositor change was made: no X11/ICCCM/XWayland contract violation is demonstrated by this evidence. Issue #90 stays open pending the bounded capture and the one-time VT4 hardware action above.

## 2026-12-11 — bounded capture hardware run (issue comment 7621250553)

`bash run.sh` captured a full session automatically: trace `/run/user/1000/orrery-logs-1000.xqHzliXZ/x11-menu-capture/trace.txt` (213616 lines, 4369927 bytes, `xscope -v2` via the `socat` bridge on port 6012 → `localhost:13`), stopped by the stop file at compositor exit, bounded summary auto-posted to [#90 comment 7621250553](https://github.com/zharia/orrery-window-manager/issues/90#issuecomment-7621250553). Chromium is **Client 3** this session (Client 2 on 2026-12-10 — client numbering is per-session); clients 6/7 are MIT-SHM painters; the XWM stays off-bridge as established above.

### Extracted cycles (extractor corrected, see below)

| cycle | geometry | `_NET_WM_WINDOW_TYPE` | press | map (request) | release | unmap (request) | outcome |
|---|---|---|---|---|---|---|---|
| `0x400011` | 218×27 @1283,86 | `…TOOLTIP` | none before map (hover-open) | 20.99 L140673 | 21.68 L141522 → `0x400004` (dismiss click) | 21.68 L141760 | `TOOLTIP_DISMISSED` |
| `0x400013` | 454×760 @864,68 | `…MENU` (toolbar) | 21.68 L141522 → `0x400004` (1275,65) btn1 | 21.73 L158712 | 21.77 L159029 → `0x400004` (1275,65) btn1 | 21.90 L161345 | `STAYED_OPEN_UNTIL_RELEASE` |
| `0x40001a` | 338×556 @130,9 | `…MENU` (context) | 26.90 L175361 → `0x400004` (154,21) btn3 | 26.94 L192411 | 27.03 L193336 → `0x40001a` (24,12) btn3 | 27.03 L193539 | `STAYED_OPEN_UNTIL_RELEASE` |

Browser `0x400004` unmapped 32.71 L213394 (session end). Only four button events exist in the whole trace (the two press/release pairs above).

### Findings

1. **The failing signature did not reproduce.** Both `_NET_WM_WINDOW_TYPE_MENU` cycles unmap **after** their release: toolbar `0x400013` release 21.77 → unmap 21.90 (130 ms, Chromium's own `XIUngrabDevice`+`UnmapWindow`+`DestroyWindow` batch L161341-161345); context `0x40001a` release 27.03 → unmap+destroy 27.03 (same batch L193535-193539). The old unmap-before-release ordering (ledger rows 1-2) has no instance in this trace.
2. **`0x400011` is a tooltip, and the first extractor revision mislabeled it.** It carries `_NET_WM_WINDOW_TYPE_TOOLTIP`; no `ButtonPress` exists anywhere in the trace before its map (first press is 21.68), so it opened on hover and was dismissed by the same 21.68 press that opened `0x400013`. The old extractor's `WITHDRAWN_BEFORE_RELEASE` on it was a false positive. The extractor now reads `_NET_WM_WINDOW_TYPE` from `ChangeProperty`, renders `TOOLTIP_DISMISSED` for tooltips, and reports `opened_by_press` (press within 2 s before map) and `press_before_unmap`. Re-run on the 2026-12-10 trace: `0x40000c`/`0x400013` → `TOOLTIP_DISMISSED`; `0x400015`/`0x40001b` → `STAYED`; `0x400017`/`0x400019` → `WITHDRAWN_BEFORE_RELEASE` (type `…MENU`) — the worked example in the table above keeps its labels.
3. **Nothing but release-correlated noise reaches Chromium between release and unmap.** Each gap contains exactly: two `DeviceChanged` pairs (L159058/L159139 at 21.77; L193365 at 27.03 — press/release-correlated per ledger row 5) and one same-coordinates no-op motion (L159462 → `0x400004` (1275,65); L193445 → `0x40001a` (24,12)). Zero other events to Client 3. Release routing is X-correct: pointer (1275,65) sits 3 px above the toolbar menu (y=68), so the release lands on `0x400004`; the context-menu release lands inside `0x40001a`.
4. **Ledger row 11 gains a data point.** `0x400013` was a replacement-open (tooltip dismissed by the same press) and stayed — matching the old stayed `0x400015`; both old withdrawn cycles were fresh opens. But `0x40001a` is also a fresh open and stayed, so "fresh open" alone does not withdraw across menu classes; the discriminator remains toolbar-menu-specific and Chromium-internal.
5. **Missing-evidence item 1 is now satisfied.** A working right-click context-menu X protocol trace exists (`0x40001a`: press btn3 → map → release btn3 inside the popup at (24,12) → unmap in the release's wake). Missing-evidence item 2 (Chromium-internal cancel call stack) remains out of scope.
6. **The session exercised a quick toolbar toggle, not the prescribed failing action.** `0x400013` was opened and closed by one 90 ms click (press 21.68, release 21.77 — same profile as the old stayed cycles); no "wait ~2 s then click elsewhere" sequence occurred (no further button events until the 26.90 right-click). The failing recipe from the one-time hardware action was not performed in this session, which is consistent with the failure not reproducing.

### Commands and results (this pass, 2026-12-12)

- `python3 -m py_compile scripts/diagnostics/extract-x11-menu-cycles.py` — exit 0.
- `python3 scripts/diagnostics/extract-x11-menu-cycles.py <new trace> --max-lines 60` — exit 0; 3 cycles: tooltip `TOOLTIP_DISMISSED`, both menus `STAYED_OPEN_UNTIL_RELEASE`.
- `python3 scripts/diagnostics/extract-x11-menu-cycles.py /tmp/opencode/trace/trace.txt --max-lines 5000` — exit 0; 6 cycles with labels as in finding 2.
- `bash -n scripts/diagnostics/capture-x11-menu-cycles.sh` — exit 0.
- Files changed this pass: `scripts/diagnostics/extract-x11-menu-cycles.py` (window-type + press tracking), this report (uncommitted, as the rest of the working tree).

No compositor change: still no X11/ICCCM/XWayland contract violation. Issue #90 stays open pending a reproduced failing toolbar cycle on hardware (open toolbar menu fresh — no tooltip underneath — hold ~2 s, then click elsewhere) or Chromium-side instrumentation.
>>>>>>> 0161e8f6 (Committed Local Updated)
=======

---

## 2026-12-13 — parent-relative X11 popup geometry defect

The latest issue #90 trace provides the decisive coordinate evidence. Earlier analysis treated X11Surface::geometry().loc as output-global. That assumption was incorrect for Chromium's transient toolbar menu.

### Evidence and failure mechanism

The report shows:
- Chromium parent scene origin: (903, 394)
- Override-redirect menu geometry: (164, 9)
- Physical pointer at the initiating click/release: (1091.7, 415.5)
- Menu logical size: 338 x 556

The menu's correct output-global origin is the parent origin plus its parent-relative geometry: (1067, 403). The initiating pointer is inside that rectangle. ORRERY instead placed and hit-tested the menu at (164, 9), making the same release appear hundreds of pixels outside the menu. Chromium then performed the expected outside-click dismissal and unmapped the popup.

This reconciles the otherwise confusing sequence in the trace: grab transfer and menu-target hit-testing were working, the release reached the menu surface, but the coordinates supplied to the XWayland surface path were in the wrong coordinate space.

### Correction committed directly to main

- b59adff — initial transient-parent scene-coordinate correction.
- 7c2c6b0 — translate popup geometry by the delta between parent X11 and compositor scene origins, covering both root-relative and parent-relative geometry.
- e645532 and dd466de — add regression coverage and correct Rust formatting.
- cec6d0e — clarify the coordinate-space invariant and regression-test intent.
- c124be9 — capture the parent from the opening pointer grab when WM_TRANSIENT_FOR is absent, and retain that relationship for subsequent popup geometry updates.

The resolution first uses X11Surface::is_transient_for() to locate the parent X11 toplevel. If Chromium does not publish WM_TRANSIENT_FOR, the compositor captures the owner from the initiating implicit pointer grab's start surface while the menu maps, then caches that relationship for later configure notifications. It translates the popup by the difference between the parent's X11 geometry origin and its compositor scene origin. This is deliberately not a blind addition: it handles both parent-relative and root-relative X11 geometry, including cases where the compositor has repositioned the parent. If neither owner source can be resolved, the popup retains its X11 root coordinates.

### Verification

CI run [49144158408](https://github.com/zharia/orrery-window-manager/actions/runs/49144158408) is validating the final parent-resolution path on c124be9. Earlier runs stopped at Rust formatting or were superseded and are not acceptance evidence. Once CI passes, retest on VT4:
1. Chromium toolbar menu appears at the toolbar rather than the output origin.
2. It survives the initiating button release.
3. Pointer hover and item selection work.
4. Escape and outside-click dismissal work.
5. The parent Chromium window retains keyboard focus and remains interactive.

Issue #90 remains open until this hardware acceptance passes.
>>>>>>> refs/remotes/origin/main
=======
>>>>>>> refs/remotes/origin/main
