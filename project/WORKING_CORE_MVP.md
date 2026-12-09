# Working Core MVP — operator notes

This is the deliberately small native compositor milestone. It is not the finished spatial desktop. It exists to prove that ORRERY can host ordinary Wayland applications before runtime, Context, scene-graph and strategic-interface work resumes.

## Start the compositor

Run the repository launcher from a Linux virtual terminal (not from inside an existing graphical desktop). Press Ctrl+Alt+F4, log in, enter the repository directory and run:

```bash
bash run.sh
```

The launcher checks the active VT and DRM device, enters the Nix development shell when available, and starts the interactive compositor. Every attempt is logged under `~/.local/state/orrery/logs/`. When the compositor exits—whether normally or after a failure—the launcher automatically creates a GitHub issue containing the latest 50 KB of the launch and runtime log. This transfers live input, cursor and compositor diagnostics without requiring you to copy or upload anything. Logs can contain local paths and device information. If GitHub CLI (`gh`) is unavailable or unauthenticated, the log remains on disk and the launcher reports the reason.

The lower-level Cargo invocation remains available for development and debugging, but is not the normal operator path.

The Nix development shell supplies the compositor's runtime libraries, including `libgbm`, `libglvnd` (`libEGL.so.1`), the versioned `libudev` implementation from `systemd`, and Wayland, DRM and input libraries. Do not substitute `libudev-zero`: it lacks symbol-version metadata expected by Nixpkgs' libinput/libgudev dependencies.

**Hardware rendering is mandatory.** The dev shell must not set `GBM_BACKENDS_PATH` or `LIBGL_DRIVERS_PATH` to Nix Mesa plugins: that overrides host GPU vendor selection and can force software rendering (observed on the NVIDIA host as `llvmpipe`). Leave EGL/GBM vendor-plugin discovery to the host's installed GPU driver. The compositor verifies `GL_RENDERER` at startup and exits if it detects a software rasteriser. A successful build is not evidence that the host EGL/GBM driver stack is configured correctly.

Use the actual primary DRM node for the machine. The compositor prints the Wayland socket name and the selected DRM device. `--compositor-smoke` is the persistent interactive compositor path; despite the historical option name, it runs the Wayland server, libinput, client-surface renderer and DRM output in one event loop.

Do not use `--monitor-drm` to evaluate client presentation. That mode is a diagnostic monitor and presents diagnostic frames, not application windows.

## Launch clients

Press **Super+Enter** to launch Kitty from the compositor. ORRERY sets `WAYLAND_DISPLAY` to its own socket for the child process; `XDG_RUNTIME_DIR` is inherited from the compositor session. Kitty must be installed and discoverable through `PATH`. The launch log records successful Kitty spawns and failures. Super+Enter is edge-triggered: key-repeat events remain consumed but cannot spawn additional terminal instances. Other ordinary native Wayland applications may still be launched from another terminal/VT or a remote shell in the same user session. Begin with Kitty or another simple XDG-Shell client.

Frame scheduling is damage-driven. DRM page-flip events only retire the outstanding buffer; they do not render the next client scene from inside the DRM callback. After each event-loop dispatch, the compositor checks whether the scene is dirty and whether the output has no outstanding page flip. If both conditions hold, it submits one client-scene frame. This ordering is essential: Wayland commits and input events can invalidate the scene even when no page flip is outstanding, while a dirty scene must remain pending until the current buffer retires. Pointer events are coalesced into one frame, and idle outputs are not continuously redrawn. High-frequency input and frame paths must not write per-event diagnostics to stdout; retain aggregate counters and error-only logging instead. Slow interactive frames emit thresholded timings for surface-tree construction, drawing, `frame.finish()`, renderer unbind and DRM buffer queueing. This isolates the operation responsible for a blocked event loop.

The compositor currently draws a high-contrast software pointer directly with GLES rectangle primitives after the client scene. This deliberately bypasses the SVG texture path, because successful SVG import did not establish visible output. The SVG asset remains in the repository but is not the active cursor renderer. The pointer is positioned at the compositor's normalised physical-output coordinates; the target-machine run must confirm that it is visible and tracks the device.

The first required client-buffer path is SHM. DMA-BUF optimisation, XWayland and shell-specific protocols are deliberately outside this MVP gate.

## Current MVP interactions

| Interaction | Operation |
|---|---|
| Focus and raise | Primary-button click on a mapped window |
| Move | Hold the middle mouse button over a window and drag |
| Resize | Hold Alt and press an arrow key; each press changes the corresponding dimension by 40 logical pixels |
| Launch terminal | Press Super+Enter; ORRERY spawns Kitty against its own Wayland socket; key repeat is ignored |\n| Close | Hold Alt and press F4; ORRERY sends the XDG toplevel close request |

Issue #21 confirmed that Kitty connects and maps. Issue #24 exposed a frame-scheduling regression. Issue #25 then recorded two Kitty launches from one Super+Enter gesture, a 211 ms libinput processing delay and no visible cursor. The compositor now advertises `zxdg_decoration_manager_v1` and forces server-side decoration mode while drawing no replacement chrome; this tells clients such as Kitty not to render their own title bars or controls. Super+Enter is edge-triggered to suppress key-repeat launches. Thresholded frame timings distinguish scene-tree construction, drawing, `frame.finish()`, unbind and DRM queueing. Issue #26 recorded 234–433 ms in the former aggregate submit interval. Issue #27 isolates the delay to `GbmBufferedSurface::queue_buffer()` (220–435 ms), while drawing remains around 1 ms; Kitty receives ordinary key presses with a mapped focus surface and dispatch completes without interception. Smithay's GBM submit implementation can CPU-wait for GPU completion when explicit DRM fencing is unavailable, making that a leading hypothesis rather than a confirmed cause. Commit `39f0e82` adds a separate native-fence exportability probe beside the queue timing to discriminate the synchronization path on the next run. The SVG texture loaded but was not visible, so the active cursor has been switched to the direct GLES primitive path; Issue #27 does not establish whether that cursor is visible. None of these changes is considered physically verified until the target-machine acceptance run confirms the result. The resize floor is 320×200 logical pixels. The compositor tracks left and right Alt and Super independently. Keyboard focus is repaired when a keyboard capability appears and immediately before forwarding each key event, covering clients that map before libinput announces the keyboard. Smithay's libinput backend converts evdev keycodes to XKB keycodes by adding 8; compositor shortcut comparisons therefore use the XKB values. Libinput event timestamps are forwarded in milliseconds. Temporary diagnostic records now trace physical key arrival, the focused surface selected by the compositor, and completion of Smithay's keyboard dispatch; these records are intended to distinguish input-device delivery from Wayland client delivery. Super+Enter, Alt+Arrow and Alt+F4 are compositor-owned shortcuts: the shortcut key press and matching release are consumed rather than leaked to the focused application. Super+Enter launches Kitty directly without invoking a shell; launch failures are logged and do not terminate the compositor. Ordinary keyboard events continue to the focused client. These are intentionally provisional controls; no panel, title bar, window decoration or full desktop shell is required for the core acceptance gate.

## Diagnostics

Hardware troubleshooting is governed by [`DIAGNOSTIC_REGIME.md`](DIAGNOSTIC_REGIME.md). Do not ask the operator to run serial probes or reproduce a list of manual test cases. The intended operator contract is one launch, one consolidated unattended collection session, and one automatically uploaded report. The regime is not complete until its phase markers, aggregate latency histograms, graphics/KMS capability inventory and shutdown summary are implemented. Do not request another hardware run before that implementation is complete.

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


### Host GBM backend discovery

The compositor uses Nix's `libgbm`, but the GBM backend is a host GPU-driver plugin. The development shell must discover the host plugin rather than assume the NixOS-only `/run/opengl-driver/lib/gbm/dri_gbm.so` exists. It searches common host plugin directories for `nvidia-drm_gbm.so` (selecting `GBM_BACKEND=nvidia-drm`) or `dri_gbm.so` (selecting `GBM_BACKEND=dri`), then sets `GBM_BACKENDS_PATH`. Hardware renderer validation remains mandatory after EGL initialisation.


### Host EGL vendor discovery
Issue #45 showed that host GBM discovery alone is insufficient on non-NixOS: GBM initialised with the host NVIDIA plugin, but Nix's EGL loader could not obtain a valid display because the host NVIDIA EGL vendor manifest was not selected. When the shell selects `GBM_BACKEND=nvidia-drm`, it now searches `/usr/share/glvnd/egl_vendor.d` and `/etc/glvnd/egl_vendor.d` for an NVIDIA vendor JSON file and sets `__EGL_VENDOR_LIBRARY_FILENAMES` unless the operator has already supplied that variable. The shell prints the selected manifest. This is a discovery correction, not proof of a working renderer; the next target launch must show EGL/GLES initialisation and the actual hardware renderer, and must still reject software rendering.


### Host NVIDIA EGL ICD library resolution
Issue #46 confirmed that selecting the host NVIDIA vendor manifest alone did not make EGL initialisation succeed. The GLVND manifest identifies an EGL vendor library, commonly by a soname rather than an absolute path; a Nix development shell may not include the host driver's directory in its dynamic-library search path. The shell resolves the manifest's `library_path` against common host driver directories. **Do not append the host driver directory (e.g. `/usr/lib`) wholesale to Nix's `LD_LIBRARY_PATH`**: Issue #47 demonstrated that this exposes host `libc.so.6` to Nix-built executables and causes `GLIBC_PRIVATE` symbol failures. Instead, the shell builds a private filtered runtime directory containing only NVIDIA vendor objects (`libnvidia-*.so*`, `libEGL_nvidia.so*`, `libGLX_nvidia.so*`) and appends that directory to `LD_LIBRARY_PATH`; generic dependencies continue to resolve from the Nix runtime path. The shell prints the manifest, resolved vendor library, host directory and filtered runtime directory. This is still not proof of successful EGL initialisation; CI and a subsequent hardware launch remain the acceptance gates.\n\nThe host Kitty client must not inherit the Nix `LD_LIBRARY_PATH` **or** receive the filtered NVIDIA directory through a replacement `LD_LIBRARY_PATH`. Issue #49 showed that the compositor can render hardware frames while Kitty's host EGL client still fails during EGL display/resource initialisation. The compositor's filtered NVIDIA runtime directory exists only for the Nix-built compositor; Kitty is a host executable and must resolve host `libEGL`, GLVND, the NVIDIA ICD and their dependencies through the host loader's default paths. The Kitty launcher therefore removes `LD_LIBRARY_PATH` and does not inject `ORRERY_NVIDIA_EGL_RUNTIME_DIR`. The next runtime report must confirm that Kitty's EGL initialisation succeeds and that an actual client frame/screenshot is produced; drawing a cursor or submitting compositor frames alone does not prove client presentation.
