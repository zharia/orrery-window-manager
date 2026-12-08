# Working Core MVP — operator notes

This is the deliberately small native compositor milestone. It is not the finished spatial desktop. It exists to prove that ORRERY can host ordinary Wayland applications before runtime, Context, scene-graph and strategic-interface work resumes.

## Start the compositor

Run the repository launcher from a Linux virtual terminal (not from inside an existing graphical desktop). Press Ctrl+Alt+F4, log in, enter the repository directory and run:

```bash
bash run.sh
```

The launcher checks the active VT and DRM device, enters the Nix development shell when available, and starts the interactive compositor. Every attempt is logged under `~/.local/state/orrery/logs/`. When the compositor exits—whether normally or after a failure—the launcher automatically creates a GitHub issue containing the latest 50 KB of the launch and runtime log. This transfers live input, cursor and compositor diagnostics without requiring you to copy or upload anything. Logs can contain local paths and device information. If GitHub CLI (`gh`) is unavailable or unauthenticated, the log remains on disk and the launcher reports the reason.

The lower-level Cargo invocation remains available for development and debugging, but is not the normal operator path.

The Nix development shell supplies the compositor's runtime graphics libraries, including `libgbm` (GBM), `libglvnd` (`libEGL.so.1`), the versioned `libudev` implementation from `systemd`, and the Wayland, DRM, Mesa and input libraries. Do not substitute `libudev-zero` here: it lacks the symbol-version metadata expected by Nixpkgs' libinput/libgudev runtime dependencies. It also sets `GBM_BACKENDS_PATH` and `LIBGL_DRIVERS_PATH` to the Mesa plugin directories from the pinned Nixpkgs package. This is required on non-NixOS hosts, where `/run/opengl-driver` is not populated by NixOS system configuration. Successful compilation alone does not prove that the dynamic loader or Mesa plugin loader can start the compositor.

Use the actual primary DRM node for the machine. The compositor prints the Wayland socket name and the selected DRM device. `--compositor-smoke` is the persistent interactive compositor path; despite the historical option name, it runs the Wayland server, libinput, client-surface renderer and DRM output in one event loop.

Do not use `--monitor-drm` to evaluate client presentation. That mode is a diagnostic monitor and presents diagnostic frames, not application windows.

## Launch clients

Press **Super+Enter** to launch Kitty from the compositor. ORRERY sets `WAYLAND_DISPLAY` to its own socket for the child process; `XDG_RUNTIME_DIR` is inherited from the compositor session. Kitty must be installed and discoverable through `PATH`. The launch log records successful Kitty spawns and failures. Super+Enter is edge-triggered: key-repeat events remain consumed but cannot spawn additional terminal instances. Other ordinary native Wayland applications may still be launched from another terminal/VT or a remote shell in the same user session. Begin with Kitty or another simple XDG-Shell client.

Frame scheduling is damage-driven. DRM page-flip events only retire the outstanding buffer; they do not render the next client scene from inside the DRM callback. After each event-loop dispatch, the compositor checks whether the scene is dirty and whether the output has no outstanding page flip. If both conditions hold, it submits one client-scene frame. This ordering is essential: Wayland commits and input events can invalidate the scene even when no page flip is outstanding, while a dirty scene must remain pending until the current buffer retires. Pointer events are coalesced into one frame, and idle outputs are not continuously redrawn. High-frequency input and frame paths must not write per-event diagnostics to stdout; retain aggregate counters and error-only logging instead. Slow interactive frames emit a thresholded timing record separating surface-tree construction, GPU draw work and submission, so performance regressions can be attributed without flooding the log.

The compositor cursor is bundled at `rust/compositor/assets/orrery-cursor.svg`. It uses SVG cubic Bézier paths, including smooth continuation (`S`) segments, in the ORRERY palette. The compositor rasterises this asset once per DRM renderer generation and imports it as a GLES texture; it does not depend on the host's Xcursor theme. A procedural primitive remains only as an emergency fallback if SVG rasterisation or texture import fails. Issues #24 and #25 confirm that the SVG texture loads, but visible cursor presentation remains unverified. The cursor is drawn after the client scene in each submitted frame; the latest diagnostics must establish whether rendering, submission or texture import is preventing it from appearing. The cursor hotspot is `(5, 4)` in the 64×64 source image.

The first required client-buffer path is SHM. DMA-BUF optimisation, XWayland and shell-specific protocols are deliberately outside this MVP gate.

## Current MVP interactions

| Interaction | Operation |
|---|---|
| Focus and raise | Primary-button click on a mapped window |
| Move | Hold the middle mouse button over a window and drag |
| Resize | Hold Alt and press an arrow key; each press changes the corresponding dimension by 40 logical pixels |
| Launch terminal | Press Super+Enter; ORRERY spawns Kitty against its own Wayland socket; key repeat is ignored |\n| Close | Hold Alt and press F4; ORRERY sends the XDG toplevel close request |

Issue #21 confirmed that Kitty connects and maps. Issue #24 exposed a frame-scheduling regression. Issue #25 then recorded two Kitty launches from one Super+Enter gesture, a 211 ms libinput processing delay and no visible cursor. The compositor now advertises `zxdg_decoration_manager_v1` and forces server-side decoration mode while drawing no replacement chrome; this tells clients such as Kitty not to render their own title bars or controls. Super+Enter is edge-triggered to suppress key-repeat launches. Thresholded frame-stage timings have been added to distinguish scene-tree construction, GPU draw and submission costs. None of these changes is considered physically verified until the target-machine acceptance run confirms the result. The resize floor is 320×200 logical pixels. The compositor tracks left and right Alt and Super independently. Keyboard focus is repaired when a keyboard capability appears and immediately before forwarding each key event, covering clients that map before libinput announces the keyboard. Smithay's libinput backend converts evdev keycodes to XKB keycodes by adding 8; compositor shortcut comparisons therefore use the XKB values. Libinput event timestamps are forwarded in milliseconds. Super+Enter, Alt+Arrow and Alt+F4 are compositor-owned shortcuts: the shortcut key press and matching release are consumed rather than leaked to the focused application. Super+Enter launches Kitty directly without invoking a shell; launch failures are logged and do not terminate the compositor. Ordinary keyboard events continue to the focused client. These are intentionally provisional controls; no panel, title bar, window decoration or full desktop shell is required for the core acceptance gate.

## Acceptance sequence

1. Start ORRERY on the target VT and confirm one physical DRM/KMS output is active.
2. Launch one ordinary Wayland client and confirm its actual contents—not a diagnostic test pattern—are visible.
3. Type into the client and verify keyboard focus.
4. Move the pointer, click the client, and verify pointer delivery and focus.
5. Press Super+Enter and confirm Kitty opens as an ordinary Wayland client. Middle-drag the window, resize it with Alt+Arrow, and close it with Alt+F4.
6. Launch a second client and repeat focus, stacking, move, resize and close operations.
7. Stop ORRERY with Ctrl+C and confirm the VT, DRM and input resources are released.

Record the machine, GPU/driver, DRM node, client applications, commit SHA, observed behaviour and logs under `reports/presentation/`. A CI pass or protocol smoke test is not a substitute for this physical acceptance run.

## Explicit limitations

- One output and a provisional 2D surface placement policy.
- No title bars, decorations, panels, graphical launcher, notification service or settings UI. Super+Enter is a single-purpose Kitty launch binding, not a general application launcher.
- No Workspace navigation, Context runtime, Node dependency, Hyrx dependency or OpenUSD scene projection.
- No XWayland, layer-shell, clipboard or advanced GPU/DMA-BUF optimisation.
- Physical output, keyboard, pointer, multi-client behaviour and clean shutdown still require target-machine acceptance.

The critical path ends when the ordinary-client journey above works reliably. Only then may feature expansion resume.
