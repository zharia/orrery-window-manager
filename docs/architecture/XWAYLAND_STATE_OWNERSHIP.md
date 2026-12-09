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

The current server is `Display<WaylandState>`, while:

- calloop is `EventLoop<()>;`
- the live `WaylandState` is stored in `Rc<RefCell<WaylandState>>`;
- the display source dispatches clients by borrowing that `Rc` state;
- renderer and input paths access server methods through a cloned `WaylandServer`.

This arrangement is valid for the current native Wayland protocol set, but it cannot directly satisfy Smithay's XWM callback contract. A callback cannot return `&mut X11Wm` or `&mut XWaylandShellState` through a temporary `RefCell` borrow.

## Required refactor

Do not insert an XWayland process into `EventLoop<()> ` and declare compatibility complete. Do not create an isolated second XWayland shell state.

The implementation must establish one typed compositor dispatch owner that:

1. Is the calloop userdata passed to `X11Wm::start_wm`.
2. Owns the active `X11Wm` and the single `XWaylandShellState`.
3. Is also the state used to dispatch the Wayland display's XWayland-shell protocol, so serial association is coherent.
4. Provides the existing ORRERY scene, input, focus and output state to XWM callbacks without returning references through a `RefCell` guard.
5. Keeps renderer-facing scene snapshots and frame-callback completion tied to the same live surface identities.

The likely clean direction is to make the compositor's typed dispatch state the event-loop userdata and move the display's dispatch state into that owner, rather than adding another event loop or a disconnected XWM adapter. Existing `WaylandServer` accessors and event sources must then be adjusted to read or mutate that single owner.

## Runtime sequence and acceptance

1. Spawn XWayland with a controlled environment and capture its `Ready`/failure event.
2. Start `X11Wm` on the compositor's typed loop handle.
3. Associate `X11Surface` with the corresponding `WlSurface` after Smithay's serial handshake.
4. Map, unmap, configure and destroy X11 windows through ORRERY's existing scene lifecycle.
5. Route keyboard focus, pointer focus, stacking and client environment (`DISPLAY`) through the compositor.
6. Verify a simple X11 client, then Chromium using its X11 backend, on the same hardware-rendered output as native Wayland clients.
7. Verify native Kitty remains unaffected and shutdown tears down XWayland cleanly.

A green native Wayland smoke test or a successful XWayland process spawn is not X11 acceptance. Issue #71 remains open until the X11 client lifecycle and Chromium acceptance pass.
