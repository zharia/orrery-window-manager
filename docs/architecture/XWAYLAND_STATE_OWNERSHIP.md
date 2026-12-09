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
- The XWM's `surface_associated` callback registers the associated `WlSurface` in the same scene-toplevel registry used by native XDG surfaces. X11 map/unmap/destroy and configure callbacks update that scene lifecycle, focus and render invalidation.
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
