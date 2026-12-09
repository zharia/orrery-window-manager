# Working Core MVP — operator notes

This is the deliberately small native compositor milestone. It is not the finished spatial desktop. It exists to prove that ORRERY can host ordinary Wayland applications before runtime, Context, scene-graph and strategic-interface work resumes.

## Start the compositor

Run the repository launcher from a Linux virtual terminal (not from inside an existing graphical desktop). Press Ctrl+Alt+F4, log in, enter the repository directory and run:

```bash
bash run.sh
```

The launcher checks the active VT and DRM device, builds with the native host Rust toolchain, and starts the interactive compositor. Every attempt is logged under `~/.local/state/orrery/logs/`. When the compositor exits—whether normally or after a failure—the launcher automatically creates a GitHub issue containing the latest 50 KB of the launch and runtime log. This transfers live input, cursor and compositor diagnostics without requiring you to copy or upload anything. Logs can contain local paths and device information. If GitHub CLI (`gh`) is unavailable or unauthenticated, the log remains on disk and the launcher reports the reason.

The lower-level Cargo invocation remains available for development and debugging, but is not the normal operator path.

ORRERY is a native CachyOS application built with the host Rust toolchain. Graphics and desktop libraries are resolved from the host, including NVIDIA's driver, GLVND/EGL, GBM, DRM, Wayland, libinput and libseat. Keep host development packages installed so `pkg-config` and the linker resolve those native dependencies. The build preflights host `libseat.pc` before compiling, because Smithay's `libseat-sys` build requires the native development package.

**Hardware rendering is mandatory.** The build and launcher must not inject foreign graphics libraries or override host EGL/GBM/DRI vendor discovery. The compositor must load CachyOS's native NVIDIA GLVND/EGL/GBM stack. The compositor verifies `GL_RENDERER` at startup and exits if it detects a software rasteriser. A successful build is not evidence that the host hardware renderer is active.

Use the actual primary DRM node for the machine. The compositor prints the Wayland socket name and the selected DRM device. `--compositor-smoke` is the persistent interactive compositor path; despite the historical option name, it runs the Wayland server, libinput, client-surface renderer and DRM output in one event loop.

Do not use `--monitor-drm` to evaluate client presentation. That mode is a diagnostic monitor and presents diagnostic frames, not application windows.

## Launch clients

Press **Super+Enter** to launch Kitty from the compositor. ORRERY sets `WAYLAND_DISPLAY` to its own socket for the child process; `XDG_RUNTIME_DIR` is inherited from the compositor session. When XWayland spawns, the child also receives `DISPLAY` set to the reserved X11 display number, so legacy X11 clients (Chromium/X11, xterm) launched from it reach the compositor-owned X server even during XWayland's short startup window; if XWayland is unavailable, disabled or fails, `DISPLAY` is removed from the child environment so no dead X display leaks into native Wayland clients. XWayland itself is optional at runtime and controlled by `ORRERY_XWAYLAND` (`optional` by default, `required` to fail startup when the host `Xwayland` binary is missing, `disabled` to skip the service). Kitty must be installed and discoverable through `PATH`. The launch log records successful Kitty spawns and failures. Super+Enter is edge-triggered: key-repeat events remain consumed but cannot spawn additional terminal instances. Other ordinary native Wayland applications may still be launched from another terminal/VT or a remote shell in the same user session. Begin with Kitty or another simple XDG-Shell client.

Frame scheduling is damage-driven at the scene-invalidation level. DRM page-flip events only retire the outstanding buffer; they do not render the next client scene from inside the DRM callback. After each event-loop dispatch, the compositor checks whether the scene is dirty and whether the output has no outstanding page flip. If both conditions hold, it submits one client-scene frame. Multiple input/protocol invalidations in one dispatch are coalesced, and a dirty scene remains pending until the current buffer retires. The current implementation nevertheless clears and redraws the full output for every submitted frame; it does not yet implement buffer-age-aware partial repaint. Pointer movement therefore causes a full-output repaint, although it does not independently queue multiple simultaneous frames. A future damage-region implementation must preserve the full-redraw fallback until buffer age/history is proven correct. High-frequency input and frame paths must not write per-event diagnostics to stdout; retain aggregate counters and error-only logging instead. Slow interactive frames emit thresholded timings for surface-tree construction, drawing, frame.finish(), renderer unbind and DRM buffer queueing. This isolates the operation responsible for a blocked event loop.

**Client-surface continuity:** a mapped XDG toplevel must not disappear merely because one render-tree reconstruction yields zero elements during a buffer transition/import. When a previously visible tree exists, an empty replacement is rejected and the last-known-good elements remain in the scene; the cache revision is not advanced, so the next dirty frame retries the import. A genuinely unmapped root is removed through the Wayland mapping lifecycle and is not kept alive by this fallback. This prevents a transient empty import from being presented as a full-screen compositor-background flash. It does not conceal a permanent import failure: the rejected replacement is logged, and successful client content must still be verified on target hardware.

The compositor currently draws a high-contrast pointer directly with GLES rectangle primitives after the client scene. The SVG cursor asset is not the active renderer until its visible output is verified. The pointer is positioned at the compositor's normalised physical-output coordinates; the target-machine run must confirm that it is visible and tracks the device.

The first required client-buffer path is SHM. DMA-BUF optimisation and shell-specific protocols remain outside this MVP gate. XWayland compatibility is now a separately tracked requirement in [issue #71](https://github.com/zharia/orrery-window-manager/issues/71): legacy X11 applications must run through a compositor-owned XWayland server, not a separate Xorg desktop.

## Current MVP interactions

| Interaction | Operation |
|---|---|
| Focus and raise | Primary-button click on a mapped window |
| Move | Hold Super and drag with the primary mouse button over a window; the press and release are consumed by the compositor, so the client sees no click. Middle-button drag also still moves the topmost window |
| Resize | Hold Alt and press an arrow key; each press changes the corresponding dimension by 40 logical pixels |
| Launch terminal | Press Super+Enter; ORRERY spawns Kitty against its own Wayland socket; key repeat is ignored |
| Close | Hold Alt and press F4; ORRERY sends the XDG toplevel close request |
| Exit ORRERY | Press Super+Shift+Q; ORRERY fades the live scene to black over 440 ms, waits for the final page flip to retire, then releases its Wayland, input and DRM resources |
| Switch virtual terminal | Press Ctrl+Alt+F1 through Ctrl+Alt+F12; ORRERY requests the target VT through the active libseat session and consumes the function-key edge |

Issue #21 confirmed that Kitty connects and maps. Issue #24 exposed a frame-scheduling regression. Issue #25 then recorded two Kitty launches from one Super+Enter gesture, a 211 ms libinput processing delay and no visible cursor. The compositor now advertises `zxdg_decoration_manager_v1` and forces server-side decoration mode while drawing no replacement chrome; this tells clients such as Kitty not to render their own title bars or controls. Super+Enter is edge-triggered to suppress key-repeat launches. Thresholded frame timings distinguish scene-tree construction, drawing, `frame.finish()`, unbind and DRM queueing. Issue #26 recorded 234–433 ms in the former aggregate submit interval. Issue #27 isolates the delay to `GbmBufferedSurface::queue_buffer()` (220–435 ms), while drawing remains around 1 ms; Kitty receives ordinary key presses with a mapped focus surface and dispatch completes without interception. Smithay's GBM submit implementation can CPU-wait for GPU completion when explicit DRM fencing is unavailable, making that a leading hypothesis rather than a confirmed cause. Commit `39f0e82` adds a separate native-fence exportability probe beside the queue timing to discriminate the synchronization path on the next run. The SVG texture loaded but was not visible, so the active cursor has been switched to the direct GLES primitive path; Issue #27 does not establish whether that cursor is visible. None of these changes is considered physically verified until the target-machine acceptance run confirms the result. The resize floor is 320×200 logical pixels. The compositor tracks left and right Alt and Super independently. Keyboard focus is repaired when a keyboard capability appears and immediately before forwarding each key event, covering clients that map before libinput announces the keyboard. Smithay's libinput backend converts evdev keycodes to XKB keycodes by adding 8; compositor shortcut comparisons therefore use the XKB values. Libinput event timestamps are forwarded in milliseconds. Temporary diagnostic records now trace physical key arrival, the focused surface selected by the compositor, and completion of Smithay's keyboard dispatch; these records are intended to distinguish input-device delivery from Wayland client delivery. Super+Enter, Super+Shift+Q, Alt+Arrow and Alt+F4 are compositor-owned shortcuts: the shortcut key press and matching release are consumed rather than leaked to the focused application. Ctrl+Alt+F1 through Ctrl+Alt+F12 are session-owned VT-switch commands: ORRERY calls Smithay's libseat `Session::change_vt` for the requested VT rather than relying on the legacy kernel tty keyboard handler to receive a chord after libinput has acquired the keyboard. Super+Enter launches Kitty directly without invoking a shell; launch failures are logged and do not terminate the compositor. Ordinary keyboard events continue to the focused client. These are intentionally provisional controls; no panel, title bar, window decoration or full desktop shell is required for the core acceptance gate.

## Diagnostics

Hardware troubleshooting is governed by [`DIAGNOSTIC_REGIME.md`](DIAGNOSTIC_REGIME.md). Do not ask the operator to run serial probes or reproduce a list of manual test cases. The intended operator contract is one launch, one consolidated unattended collection session, and one automatically uploaded report. The regime is not complete until its phase markers, aggregate latency histograms, graphics/KMS capability inventory and shutdown summary are implemented. Do not request another hardware run before that implementation is complete.

## Acceptance sequence

1. Start ORRERY on the target VT and confirm one physical DRM/KMS output is active.
2. Launch one ordinary Wayland client and confirm its actual contents—not a diagnostic test pattern—are visible.
3. Type into the client and verify keyboard focus.
4. Move the pointer, click the client, and verify pointer delivery and focus.
5. Press Super+Enter and confirm Kitty opens as an ordinary Wayland client. Move the window with Super+primary-button drag (and with middle-drag), resize it with Alt+Arrow, and close it with Alt+F4.
6. Launch a second client and repeat focus, stacking, move, resize and close operations.
7. Exit ORRERY with Super+Shift+Q and confirm the VT, DRM and input resources are released. Ctrl+C remains an ordinary client key and is forwarded to the focused terminal/application.

Record the machine, GPU/driver, DRM node, client applications, commit SHA, observed behaviour and logs under `reports/presentation/`. A CI pass or protocol smoke test is not a substitute for this physical acceptance run.

## Explicit limitations

- One output and a provisional 2D surface placement policy.
- No title bars, decorations, panels, graphical launcher, notification service or settings UI. Super+Enter is a single-purpose Kitty launch binding, not a general application launcher. Super+Shift+Q requests orderly compositor shutdown; Ctrl+C is never repurposed as a compositor exit key.
- No Workspace navigation, Context runtime, Node dependency, Hyrx dependency or OpenUSD scene projection.
- XWayland compatibility is tracked separately in [issue #71](https://github.com/zharia/orrery-window-manager/issues/71); layer-shell, clipboard and advanced GPU/DMA-BUF optimisation remain deferred.
- Physical output, keyboard, pointer, multi-client behaviour and clean shutdown still require target-machine acceptance.

The critical path ends when the ordinary-client journey above works reliably. Only then may feature expansion resume.


### Native graphics runtime boundary

The compositor and its host clients run against CachyOS's native graphics stack. The build environment must not:

- place non-host `libEGL`, `libGL`, `libgbm`, `libdrm` or other graphics libraries on the host application's runtime search path;
- set `LD_LIBRARY_PATH` to foreign graphics libraries or a filtered host NVIDIA library directory;
- set `__EGL_VENDOR_LIBRARY_FILENAMES`, `GBM_BACKENDS_PATH`, `GBM_BACKEND` or `LIBGL_DRIVERS_PATH` to force vendor selection.

The host driver and GLVND perform normal vendor discovery. The compositor's hardware-renderer gate remains mandatory and software rendering remains a hard failure. This avoids mixing userspace graphics loaders with CachyOS's NVIDIA driver ABI. Host Kitty must be launched without inherited foreign graphics-library overrides and must create/map a real client frame before the session is considered successful.
