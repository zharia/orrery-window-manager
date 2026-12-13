# XWayland state ownership in ORRERY

Status: implemented for issue #71; the compositor spawns XWayland, installs the XWM on the shared typed calloop loop, and reports readiness and shutdown status. Clipboard/XDND remain follow-ups.

## Smithay 0.4.4 contract

ORRERY pins Smithay 0.4.4. In that version:

- `XWayland::spawn` returns an XWayland event source and a Wayland client.
- On `XWaylandEvent::Ready`, `X11Wm::start_wm` installs the X11 window-manager source into a calloop loop.
- The loop userdata type must implement both `XwmHandler` and `XWaylandShellHandler`.
- The Wayland-side `XWaylandShellState` records serial-to-`WlSurface` associations. The XWM consults that state when an X11 window reports its `WL_SURFACE_SERIAL`.

The two serial halves must meet in the same Smithay shell state. A second, independently instantiated `XWaylandShellState` is not equivalent: the XWM will fail to resolve a serial when the Wayland client sets it, or vice versa.

## Current ORRERY ownership

The integration is now implemented at the compositor-service level:

- The compositor uses `EventLoop<WaylandState>`; the live `WaylandState` is both calloop userdata and Smithay's `Display<WaylandState>` dispatch state.
- `WaylandState` owns the single `XWaylandShellState` and the active `X11Wm`.
- `XWayland::spawn` registers its source on the same event loop. `XWaylandEvent::Ready` installs `X11Wm::start_wm` using the shared loop handle and the XWayland client.
- `ORRERY_XWAYLAND` accepts `optional` (default), `required`, or `disabled`. Optional mode preserves native Wayland startup when the host binary is absent or startup fails; required mode fails with an actionable error.
- The reserved X display number is tracked and exported as `DISPLAY` to compositor-launched clients; `WAYLAND_DISPLAY` remains set to ORRERY's native socket. If XWayland fails, the display is withdrawn.
- The XWM's `surface_associated` callback registers the associated `WlSurface` in the scene registry used by the renderer. Override-redirect surfaces share scene rendering and stacking, but remain a distinct input/lifecycle class: XWM MapNotify/UnmapNotify own their visibility, buffer commits do not trigger ordinary toplevel mapping or keyboard-focus repair, and keyboard-focus fallback excludes them.
- XWayland client protocol objects use `XWaylandClientData`; native clients retain their compositor client data. Client-state lookup handles both types.

This resolves the former `Rc<RefCell<WaylandState>>`/untyped-loop ownership blocker. It does not, by itself, prove that arbitrary X11 applications render and interact correctly on the target GPU.

## Implementation status and remaining acceptance

Implemented and CI-verified in the XWayland integration commit:

- Smithay 0.4.4 feature enablement and typed calloop userdata.
- Optional XWayland spawn, readiness, XWM attachment, display tracking and shutdown.
- Shared XWayland shell-state serial handshake.
- Scene registration and lifecycle callbacks for associated X11 surfaces.
- Configuration parsing, missing-binary behaviour and client DISPLAY environment tests.

Still required before issue #71 is complete:

- Run a real X11 client under the live ORRERY session and verify visible content, keyboard, pointer, focus, configure/resize and close.
- Launch Chromium explicitly through its X11 backend and verify it appears and remains interactive as an ORRERY-managed window.
- Confirm native Kitty remains functional concurrently.
- Verify physical hardware presentation and clean shutdown on the target CachyOS/NVIDIA machine.
- Clipboard/primary-selection and advanced XDND remain explicitly deferred follow-up compatibility work.

The implementation uses the host XWayland binary and host graphics stack. It does not introduce a standalone Xorg desktop or a software-rendering fallback.

## Runtime sequence and acceptance

1. Spawn XWayland with a controlled environment and capture its `Ready`/failure event.
2. Start `X11Wm` on the compositor's typed loop handle.
3. Associate `X11Surface` with the corresponding `WlSurface` after Smithay's serial handshake.
4. Map, unmap, configure and destroy X11 windows through ORRERY's existing scene lifecycle.
5. Route keyboard focus, pointer focus, stacking and client environment (`DISPLAY`) through the compositor.
6. Verify a simple X11 client, then Chromium using its X11 backend, on the same hardware-rendered output as native Wayland clients.
7. Verify native Kitty remains unaffected and shutdown tears down XWayland cleanly.

A green native Wayland smoke test or a successful XWayland process spawn is not X11 acceptance. Issue #71 remains open until the X11 client lifecycle and Chromium acceptance pass.

 
## Override-redirect popup lifecycle and stationary-pointer focus

XWayland override-redirect surfaces (application menus, context menus, tooltips and drag UI) have a lifecycle distinct from managed X11 toplevels:

- X11 MapNotify/UnmapNotify and xwayland-shell surface_associated are independent notifications. ORRERY records X11 map state separately and refreshes its retained X11Surface handle when the associated WlSurface becomes available.
- A mapped override-redirect surface is raised in the scene and hit-tested using its X11 geometry, including before its first Wayland buffer commit.
- Mapping or unmapping can change the topmost surface beneath a stationary pointer. Physical pointer motion is not a prerequisite for a focus transition. After applying each X11 mapping transition, ORRERY re-runs scene hit-testing at the last pointer location and passes the result through Smithay PointerHandle::motion and frame. This emits the appropriate pointer enter/leave and motion to the newly focused surface, or clears focus on unmap.
- The lifecycle refresh reuses the latest libinput event timestamp, updated by both pointer-motion and pointer-button events; it does not invent a new hardware event or change keyboard focus. Override-redirect menus are pointer-interactive transient surfaces, not independent keyboard-focused application windows.
- The refresh runs after both map and unmap. If the X11 map event precedes surface association, the later association path applies the saved map state and performs the same refresh.

This corrects ORRERY's compositor-side stationary-pointer focus gap, but it has not resolved Chromium's toolbar menu. The 2026-12-10 hardware retest shows Chromium withdrawing the menu before the initiating release; some cycles have no buffer commit, and the pointer being just outside the menu in one cycle does not explain earlier failures with the pointer inside. A captured XI grab acquire/release sequence precedes withdrawal, but the causal relationship is unproven and the trace decoder reports an invalid extension event code. Do not infer causation from missing XI events. The next step is a controlled protocol-trace comparison between a working right-click context menu and the failing toolbar menu. Hardware acceptance requires the menu to remain visible and interactive, not merely a correct scene entry or green CI.


### Override-redirect keyboard-focus invariant (2026-12-10)

Override-redirect X11 menus and tooltips are transient popup surfaces, not application toplevels. They may be represented in the shared scene registry for rendering, stacking and geometry-based pointer hit-testing, but they must not participate in ordinary keyboard-focus repair.

The generic Wayland root-surface commit path must not treat their first buffer attachment as a toplevel map. Their visibility is owned by XWM MapNotify/UnmapNotify. Otherwise, the popup can become the newest mapped scene entry, receive keyboard focus, and cause the X11 owner (for example Chromium) to dismiss the menu after focus loss.

The retained X11Surface association must also survive lifecycle callbacks that carry an X11 handle without a resolvable `wl_surface`. An unassociated callback handle must not replace a previously associated handle; unmap processing should resolve the retained handle by X11 window ID.

Regression coverage is in `wayland_server.rs`: root-surface buffer commits own mapping for ordinary surfaces, but not for override-redirect surfaces. Hardware validation is still required before claiming Chromium menu acceptance.

## Regression coverage of the override-redirect invariants

The override-redirect lifecycle invariants are expressed as named predicates in `rust/compositor/src/wayland_server.rs` and covered by unit tests in the `wayland_server` test module:

- `should_replace_override_redirect_handle` — an unassociated lifecycle callback handle must not replace a previously associated retained X11Surface handle.
- `scene_entry_holds_keyboard_focus` — override-redirect scene entries are excluded from keyboard-focus validation and fallback.
- `x11_geometry_contains_point` — mapped override-redirect popups are hit-tested with their X11 geometry, even before their first Wayland buffer commit.
- `x11_surface_commit_owns_mapping` — a Wayland buffer commit owns mapping for ordinary surfaces but never for override-redirect windows.

These unit tests cover the compositor-side decision logic; the Chromium toolbar menu still requires hardware validation before issue #90 can be closed.


### Pointer activation and keyboard-focus ownership

Pointer focus and keyboard focus are deliberately independent for XWayland override-redirect surfaces. A mapped popup may receive pointer enter, motion, button and frame events through the normal hit-test path, but clicking it must not promote it to an independent keyboard-focused toplevel. Pointer activation therefore changes keyboard focus only for ordinary scene surfaces; override-redirect surfaces retain the owning application's existing keyboard focus.

This matches the conservative part of established X11 window-manager practice: transient menus remain transient, and focus is not inferred merely from pointer containment. It also avoids treating an X11 popup as a nested XDG popup grab chain, which cannot represent every flat/sibling X11 popup relationship. A future focus exception must be based on explicit X11 input hints/window semantics and covered by an integration test; it must not be inferred from the override-redirect flag alone.

Regression coverage: pointer_press_changes_keyboard_focus verifies that ordinary surfaces can receive click-to-focus while override-redirect surfaces cannot. This is a compositor policy test, not proof that Chromium's toolbar menu is fixed.

### X11 active-menu pointer routing

A mapped X11 override-redirect window with EWMH type `_NET_WM_WINDOW_TYPE_MENU`, `_POPUP_MENU`, or `_DROPDOWN_MENU` is treated as an active pointer-grab target. While such a menu is mapped and associated with a Wayland surface, pointer hit-testing selects that menu regardless of whether the physical pointer is inside its rectangle. The global pointer location is retained; Smithay computes coordinates relative to the menu surface, allowing XWayland to translate the grabbed stream into X11 root coordinates.

This is intentionally narrower than treating every override-redirect surface as a grab target. Tooltips, drag icons and other transient windows continue to use their actual input geometry. The policy does not change keyboard focus ownership.

The implementation is in `surface_under_pointer`; `is_x11_grabbed_menu` classifies only the three EWMH menu types. Unit coverage excludes tooltip, normal and untyped windows.

### Implicit-grab transfer when an X11 menu maps

Pointer retargeting alone is insufficient while Smithay's implicit click grab remains attached to the parent surface. When a mapped EWMH menu becomes the pointer target, ORRERY now inspects the grab's start focus and the current focus. It releases the implicit grab only if:
1. the current pointer focus is still the surface that started the grab;
2. the menu surface and grab-start surface belong to the same Wayland client (XWayland's single Wayland client); and
3. the new target is a mapped X11 menu type.

The pointer is then moved to the menu surface while preserving the global pointer location. This lets XWayland translate the event coordinates into X11 root coordinates and deliver the initiating button release to the actual menu window. Grabs crossing client boundaries are never released by this rule.

The policy is implemented in `refresh_pointer_focus` and tested through `should_release_grab_for_x11_menu`.

### Synchronising compositor moves with XWayland coordinates

The compositor owns scene placement, but XWayland maintains a separate X11 root-coordinate model. Moving an X11 toplevel only in the compositor scene leaves its X11 geometry at the old origin. Override-redirect menus are positioned relative to that X11 parent, so translating the menu into scene coordinates alone is insufficient: XWayland can calculate pointer root coordinates from the stale parent origin and Chromium may interpret the resulting crossing as an outside-menu transition.

After a compositor-owned move completes (middle-button move or Super+left move), ORRERY now configures the corresponding managed X11 toplevel to the final scene origin. This keeps the X11 parent origin, popup-relative geometry, scene position and pointer coordinate transform in the same coordinate space. The configure is issued once at drag completion, not on every pointer-motion event. Native Wayland surfaces are unaffected.

CI verifies the implementation compiles and passes the Rust workspace checks. Chromium toolbar-menu visibility and interaction remain subject to hardware acceptance on VT4.
