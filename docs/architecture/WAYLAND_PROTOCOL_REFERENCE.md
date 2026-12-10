# Wayland Protocol Reference

**Status:** Architecture reference; protocol selection is a planned M001 implementation baseline, not a claim of implemented support.  
**Baseline:** Repository resolves Smithay **0.4.4** and currently enables only `wayland_frontend`. The source-level findings and enabled-feature gap are documented in the [Smithay 0.4.4 API and Feature Audit](SMITHAY_0_4_API_FEATURE_AUDIT.md).

This document identifies the protocol contracts ORRERY needs to host ordinary desktop applications, desktop-shell surfaces, physical outputs, input devices and rendered frames. It distinguishes protocol requirements from compositor policy and from backend facilities.

## 1. Reading this reference

- **Core** means part of the Wayland core protocol family and foundational to ordinary clients.
- **Stable extension** means a standardised extension with stable protocol status.
- **Staging / unstable / ecosystem-specific** means support is optional and compatibility must be checked against the actual target clients.
- A protocol being available in Smithay does not mean ORRERY has implemented its policy, rendering path, security model or tests.
- A protocol being absent from Smithay does not automatically justify inventing an ORRERY protocol. First check whether a separate protocol crate, narrow adapter or compatible external client is appropriate.

Primary protocol catalogue: [Wayland Protocols](https://wayland.app/protocols/). Smithay implementation overview: [Smithay Wayland module](https://docs.rs/smithay/0.4.0/smithay/wayland/).

## 2. Ordinary application windows

| Protocol / interface | Status | Purpose in ORRERY | Priority |
|---|---|---|---|
| `wl_display`, `wl_registry` | Core | Connection, global discovery and protocol binding | Required |
| `wl_compositor`, `wl_surface`, `wl_region`, `wl_subcompositor`, `wl_subsurface` | Core | Surface creation, damage/regions, subsurface trees and composition | Required |
| `xdg_wm_base` / XDG Shell (`xdg_surface`, `xdg_toplevel`, `xdg_popup`) | Stable | Standard desktop windows, configure/acknowledge lifecycle, transient parents, popups and positioning | Required |
| `wl_shm`, `wl_shm_pool`, `wl_buffer` | Core | Software/shared-memory client buffers; essential fallback even when GPU rendering is available | Required |
| `xdg-decoration` (`zxdg_decoration_manager_v1`) | Unstable extension | Client-side versus server-side decoration negotiation | Recommended |
| `xdg-activation` (`xdg_activation_v1`) | Staging extension | Token-mediated activation/focus requests without unrestricted focus stealing | Recommended |
| XWayland | Compatibility subsystem, not a Wayland protocol | Hosts legacy X11 applications through a compositor-owned X server and X11 window manager bridge | Required compatibility milestone; tracked in issue #71 |

**Policy notes**

- XDG Shell is the normal application-window contract. Implement toplevels, transient relationships, popup grabs/positioners, configure serial handling and client ping/timeout behaviour correctly.
- The compositor decides placement, stacking, focus, visibility and Workspace assignment. XDG Shell does not prescribe ORRERY's spatial layout.
- Popups are not ordinary independent windows. Their parentage, positioning constraints, grabs and dismissal semantics must be preserved.
- Render snapshots flatten XDG popup surfaces immediately after their root toplevel for stacking, but each popup intentionally inherits the root's generation-scoped surface binding. Frame-callback validation must therefore accept a rendered surface when Smithay's popup tree resolves it back to the exact registered root; it must still reject an unknown popup, a different root, or an expired generation.
- Decoration negotiation does not require ORRERY to force server-side decorations. Define a coherent default and allow client-side decoration.
- Activation requests are requests, not authority to steal focus. Validate activation tokens and apply compositor policy.
- XWayland is now an explicit ORRERY compatibility requirement (issue #71). Implement server lifecycle, XWM integration, X11/Wayland surface association, input and scene/window policy. Clipboard, primary selection and advanced XDND may follow; do not describe XWayland as an XDG protocol.

## 3. Desktop-shell surfaces: panels, launchers and overlays

| Protocol / interface | Status | Purpose in ORRERY | Priority |
|---|---|---|---|
| `zwlr_layer_shell_v1` (`zwlr_layer_surface_v1`) | wlroots ecosystem protocol; widely used, not core Wayland | Backgrounds, panels, docks, launchers and overlays with layer ordering, edge anchors, margins, exclusive zones and keyboard-interactivity hints | Required for initial desktop-shell interoperability |
| XDG Shell | Stable | Ordinary application windows and their popups; not a substitute for layer-shell placement | Required |

Layer-shell is the practical interoperability contract for conventional panels and desktop utilities. It is not a generic widget framework. ORRERY must implement its layer ordering, output association, anchors, sizing, margins, exclusive-zone and keyboard-interactivity semantics. Define how these surfaces relate to ORRERY Workspaces and outputs; do not assume the protocol defines Workspace semantics.

The protocol is ecosystem-specific rather than a core Wayland standard. Its widespread use makes it a pragmatic initial choice, but every target client still needs compatibility testing. Smithay 0.4 release notes list a WLR Layer Shell implementation; verify the precise API and behaviour in the resolved 0.4 dependency.

Do not implement a bespoke ORRERY panel/launcher protocol merely to express the spatial desktop. Use ordinary Wayland clients and established shell roles wherever they suffice.

## 4. Outputs and display configuration

| Protocol / interface | Status | Purpose in ORRERY | Priority |
|---|---|---|---|
| `wl_output` | Core | Advertises physical/logical output geometry, modes, scale, transform and descriptive metadata to clients | Required |
| `zxdg_output_manager_v1` (XDG Output) | Unstable extension | Supplements output information with logical position and size, useful for multi-monitor and scaled layouts | Recommended |
| `zwlr_output_manager_v1` (WLR Output Management) | wlroots ecosystem protocol | Allows privileged desktop utilities to inspect and request output configuration | Defer until a concrete configuration client is selected |
| `wp_fractional_scale_manager_v1` | Staging extension | Communicates fractional buffer scale for HiDPI displays | Recommended after baseline |
| `wp_viewporter` | Stable extension | Allows surface buffer cropping and destination scaling | Recommended |
| `zwlr_output_power_manager_v1` | wlroots ecosystem protocol | Output power on/off control | Optional; power-management integration gate |
| `wp_drm_lease_device_v1` | Staging extension | Grants direct display resources to specialised clients such as VR systems | Out of initial scope |

**Important distinction:** `wl_output` advertises output state; it does not configure monitors. Display discovery/configuration is also a backend/session responsibility (DRM/KMS and the selected Smithay backend). Output-management protocols expose configuration to clients; they are not prerequisites for the compositor to drive a display.

ORRERY's output model must distinguish physical mode, logical geometry, scale, transform and output identity. Workspace geometry and spatial scene coordinates must use a documented logical coordinate system. Test hotplug, removal, mode changes, mixed DPI, rotation and fractional scaling.

## 5. Input and user interaction

| Protocol / interface | Status | Purpose in ORRERY | Priority |
|---|---|---|---|
| `wl_seat`, `wl_keyboard`, `wl_pointer`, `wl_touch` | Core | Seat capabilities and keyboard, pointer and touch event delivery/focus | Required |
| `wl_data_device_manager`, `wl_data_device`, `wl_data_source`, `wl_data_offer` | Core | Clipboard and drag-and-drop between clients | Required baseline |
| `zwp_primary_selection_device_manager_v1` | Unstable extension | Primary-selection clipboard convention (often middle-click paste) | Recommended |
| `zwp_relative_pointer_manager_v1` | Unstable extension | Relative pointer motion for games and pointer-locked applications | Recommended |
| `zwp_pointer_constraints_v1` | Unstable extension | Confine or lock pointer to a surface | Recommended |
| `zwp_pointer_gestures_v1` | Unstable extension | Client-visible swipe/pinch/hold gestures | Optional |
| `zwp_keyboard_shortcuts_inhibit_manager_v1` | Unstable extension | Allows eligible clients, such as remote-desktop/game clients, to inhibit compositor shortcuts under policy | Recommended |
| `zwp_text_input_manager_v3` + input-method protocol | Unstable extension family | IME composition, candidate text and software keyboard integration | Recommended for full desktop usability |
| `zwp_tablet_manager_v2` | Stable extension | Graphics tablets, tools, pads and stylus input | Optional; hardware-dependent |
| `wp_cursor_shape_manager_v1` | Staging extension | Standard cursor-shape selection | Optional |
| Virtual keyboard / virtual pointer protocols | Unstable or ecosystem-specific | Synthetic input from trusted integrations | Defer; security-sensitive |

The compositor owns physical device acquisition through its input/backend stack and translates device events into Wayland seat events. Wayland protocols describe what clients receive; they do not replace libinput, device discovery, session management or compositor-side input policy.

Input focus, keyboard grabs, pointer constraints, shortcut inhibition and synthetic input are security-sensitive. Do not grant them merely because a client is a desktop utility. Gesture-driven ORRERY navigation can be implemented in the compositor/input policy without requiring every application to understand an ORRERY gesture protocol.

## 6. Buffer transport, rendering and frame presentation

| Protocol / interface | Status | Purpose in ORRERY | Priority |
|---|---|---|---|
| `wl_shm` | Core | CPU/shared-memory buffers | Required fallback |
| `zwp_linux_dmabuf_v1` | Linux Wayland extension | GPU buffer allocation/import and zero-copy-capable paths | Required for accelerated desktop target |
| `wp_presentation` (presentation-time) | Stable extension | Reports presentation feedback and precise presentation timing to clients | Recommended |
| `wp_viewporter` | Stable extension | Buffer crop/scale operations | Recommended |
| `wp_fractional_scale_v1` | Staging extension | Fractional scaling coordination | Recommended |
| `wp_linux_drm_syncobj_v1` | Staging extension | Explicit GPU synchronization for supported DRM drivers | Later optimisation; backend/driver-dependent |
| `wp_tearing_control_v1` | Staging extension | Per-surface tearing policy | Optional; only with validated display pipeline |
| `wp_fifo_v1` | Staging extension | Frame pacing/throttling hints | Optional; validate against renderer scheduling |
| `wp_color_management_v1` | Staging extension | Colour spaces and advanced colour handling | Later enhancement |
| `wp_content_type_v1` | Staging extension | Hints for content type, e.g. video/game | Optional |

These protocols do not implement the renderer. The compositor still needs a rendering/backend pipeline, buffer lifetime and synchronization management, damage tracking, output scheduling, composition and presentation. Smithay's renderer/backend abstractions and the selected DRM/EGL/GLES/Vulkan path are implementation concerns distinct from the Wayland protocol surface.

Use SHM to guarantee a basic software path. Use linux-dmabuf for accelerated clients where the chosen allocator/renderer/backend can import and sample the advertised formats/modifiers. Do not advertise formats that the compositor cannot safely import. Explicit synchronization is not a substitute for correct implicit synchronization and should only be enabled after driver/backend validation.

Presentation-time is particularly useful for accurate frame feedback and frame pacing. It does not itself schedule frames or guarantee a particular refresh rate.

## 7. Additional protocols to evaluate against actual clients

These are not prerequisites for the first ordinary-window milestone, but should be considered when selecting real desktop integrations:

| Protocol | Why it may matter | Initial decision |
|---|---|---|
| `ext_foreign_toplevel_list_v1` or `zwlr_foreign_toplevel_management_v1` | Taskbars, window switchers and external window observers | Evaluate only if adopting a client that needs it; management protocol exposes powerful control |
| `ext_session_lock_v1` | Secure lock-screen surface management | Required before claiming a production-ready desktop/session lock; not a casual overlay |
| `zwp_idle_inhibit_manager_v1`, `ext_idle_notifier_v1` | Preventing display sleep and reporting idle state | Integrate with session/power policy |
| `zwp_screencopy_manager_v1`, `ext_image_copy_capture`, `ext_image_capture_source` | Screenshot, recording and capture clients | Prefer portal-mediated capture for application screen sharing; define trust and consent |
| `zwp_data_control_manager_v1` / `ext_data_control_manager_v1` | Clipboard-manager access beyond ordinary data-device semantics | Trusted clipboard integration only |
| `xdg-foreign` | Cross-process transient-parent relationships | Evaluate for file dialogs/portals where required |
| `xdg-dialog` | Dialog/modal semantics | Evaluate with target toolkit and Smithay support |
| `xdg-system-bell` | System bell events | Optional |
| `xwayland-shell`, XWayland keyboard grab | XWayland surface association and keyboard behaviour | Only with XWayland scope |

Portal interfaces (for example, screen cast, screenshot, file chooser and OpenURI) are D-Bus desktop APIs, not Wayland protocols. D-Bus, xdg-desktop-portal, PipeWire and their permission flows belong in the separate host-integration inventory. A Wayland compositor should not expose unrestricted capture or host resources merely to make a portal client work.

## 8. M001 recommended protocol baseline

Implement and validate in this order:

1. **Core surface and buffer path:** `wl_compositor`, `wl_subcompositor`, `wl_shm`, `wl_seat`, `wl_output`, `wl_data_device_manager`.
2. **Ordinary desktop windows:** stable XDG Shell, including toplevels, popups, transient relationships and configure lifecycle.
3. **Basic output/input behaviour:** output announcement and hotplug; keyboard/pointer (touch if supported by the initial hardware target); focus and selection/clipboard.
4. **Desktop-shell interoperability:** WLR Layer Shell with output association, layer ordering, exclusive zones and keyboard-interactivity policy.
5. **GPU and frame path:** linux-dmabuf import and feedback, presentation-time feedback, damage/frame scheduling, plus SHM fallback.
6. **Usability extensions:** XDG decoration, XDG activation, XDG Output, primary selection, viewporter and fractional scaling, subject to exact Smithay 0.4 support.
7. **Compatibility gate:** test chosen real clients and record protocol versions, required behaviours and known limitations. Assess XWayland separately.

This is a recommended order, not a mandate to implement every optional extension before the first useful compositor. A protocol is promoted to required when an explicit target client or ORRERY requirement depends on it.

## 9. Smithay 0.4 verification checklist

The repository currently resolves Smithay 0.4.4 and declares:

```toml
smithay = { version = "0.4", default-features = false, features = ["wayland_frontend"] }
```

The source-level API and feature audit is complete; see [Smithay 0.4.4 API and Feature Audit](SMITHAY_0_4_API_FEATURE_AUDIT.md). The remaining checklist below concerns ORRERY integration and runtime validation, not whether upstream helper modules exist:

- [ ] Core compositor, SHM, seat, output, selection/data-device and XDG Shell handlers/delegation.
- [ ] XDG popup and popup-grab handling, not only toplevel creation.
- [ ] WLR Layer Shell handler and desktop layer-map/popup handling.
- [ ] linux-dmabuf protocol, allocator feedback and renderer import compatibility.
- [ ] presentation-time feedback and correct frame callback delivery.
- [ ] XDG Output, decoration, activation, viewporter, fractional-scale and primary-selection availability/API.
- [ ] Input extensions selected for the initial client set.
- [ ] Select and explicitly enable the required DRM/KMS, session management, libinput, allocator and renderer features; `wayland_frontend` alone is not a complete hardware compositor.
- [ ] No protocol is advertised unless its semantics are implemented and tested.
- [ ] Document any protocol that requires direct wayland-protocols integration or a separate adapter rather than a Smithay helper.

**Version caution:** Smithay's online `latest` documentation may describe a newer release than this repository's 0.4 dependency. Use versioned docs and the resolved Cargo source as the authority. The 0.4 release notes specifically record additions including WLR Layer Shell, XDG activation, XDG decoration, viewporter, primary selection, input-method/text-input support and touch support; this is evidence of inclusion in that release line, not proof that ORRERY has wired them up or that every protocol in this reference is covered.

## 10. Acceptance tests for the protocol spike

The M001 spike should include, at minimum:

- A minimal SHM-backed XDG toplevel can map, receive configure events, resize, close and remap.
- A transient dialog and nested popup position correctly, remain associated with their parent and dismiss correctly.
- Two or more clients receive correct keyboard and pointer focus transitions; input does not leak to an unfocused client.
- Clipboard copy/paste and basic drag-and-drop work between two native clients.
- A layer-shell test client can create background, bottom, top and overlay surfaces; anchoring, margins, exclusive zones and keyboard-interactivity behave correctly.
- Multiple outputs can be announced; output removal/addition and scale/mode changes do not leave stale surface mappings.
- A linux-dmabuf client can negotiate only supported formats/modifiers; SHM remains usable if GPU import is unavailable.
- Frame callbacks and presentation feedback are delivered consistently with actual rendering/presentation.
- Unsupported protocol requests fail according to protocol semantics; the compositor does not advertise unimplemented globals.
- Compositor operation and basic window management continue when the Node runtime is unavailable.

## 11. Reference sources

- [Wayland Protocols catalogue](https://wayland.app/protocols/) — protocol names, status and specifications.
- [Wayland protocol repository](https://gitlab.freedesktop.org/wayland/wayland-protocols) — stable, staging and unstable extension XML/specifications.
- [Wayland core protocol](https://wayland.freedesktop.org/docs/html/) — core object and request/event semantics.
- [Smithay 0.4 Wayland API documentation](https://docs.rs/smithay/0.4.0/smithay/wayland/) — versioned Rust helper API.
- [Smithay 0.4 shell API](https://docs.rs/smithay/0.4.0/smithay/wayland/shell/) — XDG and layer-shell handler modules.
- [Smithay 0.4 release notes](https://github.com/Smithay/smithay/releases/tag/0.4.0) — release-specific implementation additions.
- [Smithay desktop abstractions](https://docs.rs/smithay/0.4.0/smithay/desktop/) — spaces, windows, layers and rendering helpers.
- [XDG Shell specification](https://wayland.app/protocols/xdg-shell)
- [WLR Layer Shell specification](https://wayland.app/protocols/wlr-layer-shell)
- [Presentation-time specification](https://wayland.app/protocols/presentation-time)
- [Linux DMA-BUF specification](https://wayland.app/protocols/linux-dmabuf)

## 12. Scope boundary

This reference does not define ORRERY's complete desktop UX, Workspace protocol, container-to-host integration policy, portal permissions, renderer implementation or production security model. It is an inventory and validation baseline for the native compositor. Add protocols only against concrete client compatibility or system requirements, and update this reference when a decision is made.
