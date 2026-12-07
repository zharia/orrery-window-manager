# Smithay 0.4.4 API and Feature Audit

**Status:** Source-level dependency audit complete; compositor implementation and runtime protocol validation remain pending.  
**Audited dependency:** `smithay = 0.4.4` (resolved by `rust/Cargo.lock`).  
**Selected feature set:** `wayland_frontend`, `backend_drm`, `backend_gbm`, `backend_udev`, `backend_session_libseat`, `backend_libinput`, `renderer_gl` in `rust/compositor/Cargo.toml` (default features remain disabled).  
**Source authority:** Smithay tag [v0.4.4](https://github.com/Smithay/smithay/tree/v0.4.4), especially its [Cargo feature declarations](https://github.com/Smithay/smithay/blob/v0.4.4/Cargo.toml), [Wayland modules](https://github.com/Smithay/smithay/tree/v0.4.4/src/wayland), and [backend modules](https://github.com/Smithay/smithay/tree/v0.4.4/src/backend).

This audit answers two separate questions:

1. Does Smithay 0.4.4 contain a helper/API for the protocol or subsystem?
2. Does the current ORRERY crate enable and wire that helper, backend, policy and runtime behaviour?

A positive answer to the first is not evidence of the second. The Rust compositor currently remains a bootstrap placeholder; there are no protocol globals, handlers, delegates, backend setup or renderer wired in ORRERY.

## 1. Executive findings

- The exact resolved version is **Smithay 0.4.4**, not an unspecified 0.4 release.
- The initial feature selection is now explicitly **DRM/KMS + GBM + EGL/GLES + udev + libseat + libinput + Wayland frontend**. Winit, X11, Vulkan, Pixman, XWayland and multi-GPU rendering remain excluded.
- Smithay 0.4.4 has first-party helpers for the principal M001 protocols: compositor surfaces, SHM, XDG Shell, WLR Layer Shell, seats, data-device/clipboard, outputs including XDG Output, linux-dmabuf, presentation-time, viewporter, fractional scaling, XDG decoration, XDG activation and primary selection.
- Smithay's API is deliberately compositional. ORRERY must own a compositor state type, store each helper state, implement required handler traits, invoke the matching `delegate_*` macros, and supply policy callbacks. Helpers are not a turnkey desktop shell.
- Smithay's DRM/GBM/libinput/udev/session/EGL/GLES modules are now selected explicitly in the compositor manifest; runtime initialisation remains unimplemented.
- No Smithay helper was identified in the 0.4.4 source tree for the WLR output-management protocol. It is not needed for compositor-driven output configuration; defer it until a concrete settings client requires it.
- The source-level audit does not establish that ORRERY has a working compositor. The DRM/KMS feature selection is now committed, but the lockfile still needs regeneration with the expanded optional dependency graph, followed by a build and real-hardware validation.

## 2. Dependency and feature resolution

### 2.1 Exact dependency

The repository contains:

```toml
# rust/compositor/Cargo.toml
smithay = { version = "0.4", default-features = false, features = ["wayland_frontend", "backend_drm", "backend_gbm", "backend_udev", "backend_session_libseat", "backend_libinput", "renderer_gl"] }
```

The Rust lockfile resolves this to:

- Smithay: **0.4.4**
- wayland-server: 0.31.14
- wayland-protocols: 0.32.13
- wayland-protocols-wlr: 0.3.12
- wayland-protocols-misc: 0.3.12

The Smithay version requirement `0.4` is a compatible-version range, not a pin. The lockfile currently fixes the reproducible build at 0.4.4. Keep the lockfile committed and review any future Smithay update as an API/behaviour change.

### 2.2 Enabled feature

`wayland_frontend` enables Smithay's Wayland server and protocol crates, including core/staging/unstable protocol definitions and the WLR and misc protocol families. It exposes the `smithay::wayland` helpers.

The manifest deliberately disables Smithay's default feature set. The selected native DRM/KMS feature set is enabled explicitly. The following table distinguishes selected features from excluded features:

| Feature | What it unlocks | Current state |
|---|---|---|
| `backend_drm` | DRM/KMS device and output integration | **Selected** |
| `backend_gbm` | GBM buffer allocation/import path | **Selected** |
| `backend_egl` | EGL context support | **Enabled transitively by `renderer_gl`** |
| `backend_libinput` | libinput event backend | **Selected** |
| `backend_udev` | udev device discovery | **Selected** |
| `backend_session` | Session/seat resource management abstraction | **Enabled transitively by `backend_session_libseat`** |
| `backend_session_libseat` | libseat session integration | **Selected** |
| `renderer_gl` | GLES2 renderer and EGL dependencies | **Selected** |
| `renderer_glow` | Glow renderer integration | Not enabled |
| `renderer_pixman` | Pixman software renderer | Not enabled |
| `renderer_multi` | Multi-GPU renderer support | Not enabled |
| `backend_vulkan` | Vulkan backend/allocator support | Not enabled |
| `backend_winit` | Nested development backend | Not enabled |
| `backend_x11` | Nested X11 development backend | Not enabled |
| `xwayland` | XWayland integration helpers | Not enabled |

The generic `backend::input`, `backend::allocator` and `backend::renderer` abstractions are present. Selected concrete modules are now compiled, but a generic trait or enabled feature is not equivalent to a configured and operational hardware path.

### 2.3 Feature strategy

Do not enable Smithay's entire default feature set merely to make the crate compile. It would introduce multiple backends and renderers that ORRERY has not selected.

The initial native hardware target is now selected by [ADR-0013](../decisions/ADR-0013-native-drm-kms-compositor-backend.md). The first validation machine is an MSI-subsystem NVIDIA GeForce GTX 1650 (TU116/Turing), using the `nvidia` kernel driver. NVIDIA documents a GBM backend for Wayland compositors when DRM KMS and compatible GBM/EGL components are available; this is a testable target, not a guarantee of compatibility for the machine's as-yet-unrecorded driver version. The chosen feature set is:

- `backend_drm`
- `backend_gbm`
- `renderer_gl` (enables `backend_egl`)
- `backend_libinput`
- `backend_udev`
- `backend_session_libseat` (enables `backend_session`)

This is the selected initial feature set. Initial target-machine diagnostics now confirm NVIDIA GBM EGL 1.5 and GLES 3.2 on a GTX 1650/TU116 using driver 615.71.09, with DRM KMS enabled and device nodes present. This is a graphics-stack preflight, not end-to-end DRM/KMS validation: libseat acquisition, GBM scanout allocation, framebuffer creation, modesetting, page-flip presentation and VT recovery remain untested. See ADR-0013 for the captured diagnostic results. Pixman, Winit, X11, Vulkan, XWayland and multi-GPU support remain deferred. SHM client-buffer support is not equivalent to a Pixman software compositor.

## 3. Protocol and helper coverage matrix

Legend:

- **Helper present** — Smithay 0.4.4 contains first-party helper code for the protocol.
- **Wire in ORRERY** — ORRERY must initialise the state/global, implement handler traits and delegate dispatch.
- **Policy / backend** — ORRERY or the selected backend must provide behaviour beyond the helper.
- **Not audited as implemented** — ORRERY has not wired or tested it.

| Requirement / protocol | Smithay 0.4.4 source/API | Current ORRERY state | Remaining ORRERY work |
|---|---|---|---|
| Core `wl_compositor`, `wl_surface`, regions, subsurfaces | `wayland::compositor` | Not wired | Store `CompositorState`; implement `CompositorHandler`; delegate compositor; define client state, commit processing, surface lifecycle, damage and scene integration |
| SHM / `wl_shm` | `wayland::shm` | Not wired | Initialise `ShmState`; handler/delegate; validate buffer lifecycle and software rendering path |
| Stable XDG Shell: toplevels and popups | `wayland::shell::xdg` | Not wired | Initialise XDG shell state; implement `XdgShellHandler`; delegate; handle configure/ack lifecycle, popup grabs/positioners, transient parenting, ping/timeout and compositor policy |
| WLR Layer Shell | `wayland::shell::wlr_layer` | Not wired | Initialise state; implement `WlrLayerShellHandler`; delegate; define output/layer/Workspace association, anchors, exclusive zones, keyboard interactivity, popup tracking and stacking |
| `wl_seat`, keyboard, pointer, touch | `input::Seat`, `input::SeatState`, `SeatHandler`; Wayland seat helpers | Not wired | Create seat and device capabilities; implement focus/cursor callbacks; route libinput events; define grabs, keymaps, repeat and focus policy |
| Data device / clipboard / drag-and-drop | `wayland::selection::data_device`, selection handlers | Not wired | Initialise selection/data-device state; implement selection handler and focus handoff; test MIME transfer, DnD and client isolation |
| Primary selection | `wayland::selection::primary_selection` | Helper present; not wired | Initialise and delegate; synchronise primary-selection focus with keyboard focus; decide whether to advertise |
| `wl_output` | `wayland::output` | Not wired | Create/update/remove Smithay outputs from backend facts; define logical geometry, mode, scale, transform, names and output hotplug lifecycle |
| XDG Output | `wayland::output::xdg` | Helper present; not wired | Enable output helper path and verify client-visible logical geometry/position, scale and update ordering |
| WLR output management | No corresponding helper found in v0.4.4 Wayland source tree | Not wired | Defer; if a chosen configuration client requires it, integrate protocol separately and validate permissions/configuration transactions |
| XDG decoration | `wayland::shell::xdg::decoration` | Helper present; not wired | Delegate and define server/client-side decoration policy; ensure no duplicate frame decoration |
| XDG activation | `wayland::xdg_activation` | Helper present; not wired | Delegate; validate activation tokens and implement anti-focus-stealing policy |
| linux-dmabuf | `wayland::dmabuf` | Helper present; not wired; backend path absent | Initialise allocator/import feedback; connect to actual allocator and renderer; advertise only formats/modifiers importable on every relevant target |
| Presentation-time | `wayland::presentation` | Helper present; not wired | Initialise global; connect feedback to actual presentation timestamps/sequence/refresh data; do not fabricate presentation events |
| Viewporter | `wayland::viewporter` | Helper present; not wired | Delegate; ensure renderer honours source/destination viewport state |
| Fractional scale | `wayland::fractional_scale` | Helper present; not wired | Delegate; coordinate with output scale and client buffer scale; test mixed-DPI transitions |
| Relative pointer | `wayland::relative_pointer` | Helper present; not wired | Delegate and emit relative motion only under correct pointer/focus conditions |
| Pointer constraints | `wayland::pointer_constraints` | Helper present; not wired | Delegate; enforce confinement/lock lifetime and restore pointer state correctly |
| Pointer gestures | `wayland::pointer_gestures` | Helper present; not wired | Delegate only if target clients require client-visible gestures; distinct from ORRERY compositor gesture recognition |
| Keyboard shortcuts inhibit | `wayland::keyboard_shortcuts_inhibit` | Helper present; not wired | Delegate; implement strict eligibility and active-surface policy |
| Text input v3 | `wayland::text_input` | Helper present; not wired | Delegate; integrate with input-method lifecycle and focused text-input surface |
| Input method v2 | `wayland::input_method` | Helper present; not wired | Delegate; authorise input-method clients, manage popup surfaces and keyboard grabs |
| Tablet | `wayland::tablet_manager` | Helper present; not wired | Delegate and connect to tablet-capable input backend; optional hardware scope |
| Cursor shape | `wayland::cursor_shape` | Helper present; not wired | Delegate and translate shape requests into compositor cursor policy |
| Session lock | `wayland::session_lock` | Helper present; not wired | Implement secure lock lifecycle and exclusive rendering/input; required before claiming session-lock readiness |
| Idle inhibit / idle notify | `wayland::idle_inhibit`, `wayland::idle_notify` | Helpers present; not wired | Connect to session/power policy and define client permissions |
| Foreign toplevel list | `wayland::foreign_toplevel_list` | Helper present; not wired | Expose only if a selected taskbar/switcher client needs it; do not assume full WLR foreign-toplevel-management compatibility |
| XDG foreign | `wayland::xdg_foreign` | Helper present; not wired | Use for explicit cross-process parent/export relationships where needed |
| XDG system bell | `wayland::xdg_system_bell` | Helper present; not wired | Optional; define audible/visual system-bell policy |
| Virtual keyboard | `wayland::virtual_keyboard` | Helper present; not wired | Defer; only expose to trusted clients through explicit authorisation |
| WLR data control | `wayland::selection::wlr_data_control` | Helper present; not wired | Trusted clipboard-manager integration only; avoid unrestricted clipboard access |
| DRM lease / DRM syncobj | `wayland::drm_lease`, `wayland::drm_syncobj` | APIs gated by `backend_drm`; not enabled | Defer; specialised hardware/VR and explicit synchronisation only |
| FIFO / commit timing | `wayland::fifo`, `wayland::commit_timing` | Helpers present; not wired | Later frame-pacing integration; validate renderer scheduling semantics |
| Content type / alpha modifier | `wayland::content_type`, `wayland::alpha_modifier` | Helpers present; not wired | Optional hints/modifiers; only advertise when renderer/compositor semantics are implemented |
| XWayland shell / keyboard grab | `wayland::xwayland_shell`, `wayland::xwayland_keyboard_grab` | Modules gated by `xwayland`; feature not enabled | Separate XWayland feasibility/integration milestone; no current support claim |

### 3.1 Important interpretation

Smithay helper modules generally follow a common pattern:

1. Create a module-specific state object using the display handle.
2. Store that state in ORRERY's compositor state.
3. Implement the protocol-specific handler trait on ORRERY's state.
4. Invoke the matching `delegate_*` macro.
5. Supply compositor-specific behaviour in callbacks and event processing.

The exact required traits differ by module. The API is not simply a list of globals that can be switched on. Some helpers also require `SeatHandler`, `CompositorHandler`, `SelectionHandler`, or other shared state traits. The v0.4 API follows the `wayland-server` 0.31 dispatch/delegation model; do not copy examples written for Smithay 0.3 or earlier without porting them.

## 4. Backend and renderer audit

| Subsystem | Smithay 0.4.4 capability | Enabled today? | ORRERY decision / work |
|---|---|---:|---|
| Event loop | Smithay integrates with calloop | Transitive calloop dependency; no event loop in ORRERY | Build compositor event loop and source registration |
| Session | `backend::session`, libseat adapter behind features | No | Select direct TTY/session strategy; prefer explicit session ownership, VT switching and device release/reacquire |
| Device discovery | `backend::udev` | No | Enable only with selected DRM/udev deployment; handle hotplug and device removal |
| DRM/KMS | `backend::drm` | No | Needed for direct hardware output; select atomic/legacy policy and output lifecycle |
| GBM allocator | `backend::allocator::gbm` | No | Candidate allocator for DRM/EGL path; test import/export and format modifiers |
| EGL | `backend::egl` | No | Needed for GLES/EGL path; driver/context lifecycle and GPU reset handling |
| GLES renderer | `backend::renderer::gles` | No | Candidate first accelerated renderer; not a project commitment until spike |
| Pixman renderer | `backend::renderer::pixman` | No | Candidate software fallback; assess performance and supported element path |
| Vulkan | `backend::vulkan` and Vulkan allocator | No | Defer unless a measured requirement justifies it |
| libinput | `backend::libinput` | No | Candidate physical input backend; must integrate with session/device lifecycle |
| Nested Winit | `backend::winit` | No | Useful development harness; not production display ownership |
| Nested X11 | `backend::x11` | No | Alternative development harness; requires GBM/DRM/EGL dependency chain in this release |
| XWayland | `xwayland` integration modules | No | Separate process, XWM, surfaces, input, clipboard and lifecycle work |

### 4.1 Hardware compositor minimum

The selected feature set provides the dependency-level building blocks for a direct-to-hardware compositor. It does not yet configure a backend or render a frame: ORRERY still needs session acquisition, DRM device/output setup, GBM/EGL renderer creation, libinput dispatch and Wayland state wiring.

The first implementation spike must implement and demonstrate, as one coherent path:

- Session acquisition and release.
- DRM device discovery and KMS output configuration.
- Buffer allocation/import.
- Renderer composition and damage.
- Page-flip/presentation lifecycle.
- Physical input acquisition and libinput event dispatch.
- Seat focus and protocol event delivery.

The selected stack must be validated on the actual target hardware. Do not equate enabling Cargo features with proving a driver path works.

### 4.2 Session resume and DRM-master semantics (Smithay 0.4.4)

The pinned implementation exposes a critical lifecycle caveat:

- `DrmDevice::activate(false)` attempts to reacquire DRM master only when its `DrmDeviceFd` was classified as privileged at construction.
- A DRM-master acquisition error is logged and suppressed; the method can still return `Ok(())` and set the internal device-active flag.
- `DrmDeviceFd::new` similarly records whether initial master acquisition succeeded. Its privilege flag is private to Smithay and cannot be queried by ORRERY.
- Consequently, neither `activate(false).is_ok()` nor `DrmDevice::is_active()` proves that a primary-node device has regained DRM master.
- libseat's `ActivateSession` event proves that the seat session resumed; it does not prove that the existing DRM FD, DRM master state, GBM device, EGL context or renderer are valid for continued use.

**ORRERY policy:** the current diagnostic monitor fails closed on session reactivation and exits for a full device-resource reacquisition. It does not call `DrmDevice::activate(false)` and does not report the old device graph as ready. A future recovery implementation must reopen the selected node through the active libseat session, construct a fresh DRM device/notifier and GBM device, rebuild renderer/output resources, and only then transition to Active. The old event sources and resources must be retired in a controlled order. This is not yet implemented.

Source references: [Smithay DRM device implementation](https://github.com/Smithay/smithay/blob/v0.4.4/src/backend/drm/device/mod.rs) and [DRM FD implementation](https://github.com/Smithay/smithay/blob/v0.4.4/src/backend/drm/device/fd.rs).


## 4.3 DRM resource ownership and event generations

The diagnostic backend now groups one initialised device generation in `DrmResourceOwner` (`rust/compositor/src/drm_resources.rs`). It owns the GBM device, Smithay DRM device, weak `LibSeatSession` handle and selected-device identity. The identity deliberately distinguishes:

- Configured selector path: the stable administrator-selected path, which may be a `/dev/dri/by-path` symlink.
- Resolved node path: the canonical DRM node path opened through libseat.
- Discovered `dev_t`: the transient udev device identity for the current discovery.
- Resource generation: a monotonically intended generation label; the current diagnostic implementation initialises generation 1.

Smithay 0.4.4's `LibSeatSession` contains a weak reference to the session implementation. The registered `LibSeatSessionNotifier` owns the strong reference. Therefore the monitor retains the notifier through dispatch and releases the DRM/GBM owner before dropping the event loop and notifier sources. The resource owner does not keep the session alive independently.

Session, udev and DRM callbacks capture the generation for which they were registered and compare it with the monitor's current generation before mutating state. This establishes the stale-event rejection rule required by future replacement. It does **not** yet replace a notifier or resource generation: the current monitor has only generation 1 and still fails closed on session activation or selected-device removal.

The pinned libseat API provides the required reacquisition seam: `LibSeatSession::open` opens a device through the live session, while `LibSeatSessionNotifier::session()` can produce another weak session handle tied to the notifier's strong session implementation. The current owner already retains a weak handle that remains valid while the notifier remains registered. A fresh DRM FD can therefore be acquired through libseat after activation without reopening the seat session itself.

Future replacement must remove the old DRM notifier registration using its calloop `RegistrationToken` before retiring the old device graph, open a fresh FD through the still-live libseat session, construct the replacement DRM/GBM graph and notifier, register the replacement notifier with its new generation, and publish that generation only after the replacement resources and event source are ready. A partial replacement must remain failed/paused and must never report Active. **Unresolved gate:** Smithay's `DrmDeviceFd` keeps its master-acquisition classification private. The resource-owner work must establish a trustworthy DRM-master readiness check before a replacement can be promoted to Active; `DrmDevice::is_active()` is not that check.

### 4.4 DRM-master readiness probe investigation

The readiness check must distinguish three outcomes: **Master**, **NotMaster** and **Indeterminate**. Only an affirmative, well-understood result may permit a resource generation to become Active. A boolean wrapper that treats every error other than one expected denial as success is not acceptable.

The source review establishes the following:

- libdrm's `drmIsMaster(fd)` is implemented by attempting `DRM_IOCTL_AUTH_MAGIC` with magic value zero. Its source comment explains that the ioctl requires master; a non-master descriptor is rejected with `EACCES`, while a master descriptor reaches the handler and zero is rejected as an invalid magic value. The helper returns true for every result other than `-EACCES`. That final boolean conversion is too permissive for ORRERY because unrelated failures can be reported as “master”.
- Linux registers `DRM_IOCTL_AUTH_MAGIC` with the `DRM_MASTER` permission flag. The DRM ioctl permission check rejects a non-current-master file with `EACCES` before invoking the handler. This gives a plausible strict classifier for the Linux DRM core: `EACCES` means NotMaster; the expected invalid-zero-token response (`EINVAL`) means Master; all other errors mean Indeterminate.
- This probe relies on an implementation detail documented in libdrm's source rather than a dedicated stable “is master” UAPI. It also requires constructing the architecture-correct ioctl request number. Hard-coding the common Linux request constant would silently assume one ioctl encoding across every supported architecture.
- `drm::Device::authenticated()` is not a general master query: authentication and current-master status are distinct DRM concepts. ORRERY must not promote a generation merely because a descriptor is authenticated.
- `DrmDevice::is_active()` remains an internal Smithay lifecycle flag, not kernel confirmation of DRM master.

**Decision:** do not add a libdrm FFI dependency or hard-code an ioctl number yet. The strict AUTH_MAGIC probe is a candidate for a Linux-specific adapter, but its exact error mapping, architecture-specific request construction, kernel compatibility and interaction with the pinned Smithay 0.4.4 descriptor must first be covered by source-level tests and a real-device test. Until then, session activation remains fail-closed and no resource replacement may publish Active.

A future adapter should expose a tri-state result and preserve the raw OS error for diagnostics. Its pure classifier must map only the explicitly verified outcomes to Master or NotMaster; unknown errno values, unsupported ioctls, invalid descriptors and unexpected kernel behaviour must map to Indeterminate. Unit tests for the classifier are necessary but do not substitute for a real DRM device test.

## 5. Specific findings and corrections to the protocol reference

1. **XDG Output is supported by a first-party Smithay helper** in `wayland::output::xdg`; it should be classified as helper-present, not as an unknown external integration.
2. **WLR Layer Shell is supported** by `wayland::shell::wlr_layer`. It still requires ORRERY layer/Workspace/output policy and popup handling.
3. **XDG decoration and XDG activation are supported** in the 0.4.4 API. Activation policy remains compositor-owned.
4. **Primary selection is supported** through `wayland::selection::primary_selection`.
5. **Viewporter and fractional scale are supported** through first-party helpers. Output scale, surface viewport and renderer behaviour still require coherent integration.
6. **Text input and input-method support are present** (`text_input` and `input_method`). The input-method protocol is not equivalent to shipping an IME; ORRERY still needs a trusted input-method client and correct focus/popup lifecycle.
7. **The DRM lease and DRM syncobj modules are feature-gated** by `backend_drm`; the current manifest does not compile them.
8. **WLR output management is not represented by a Smithay 0.4.4 helper** in the source tree. Do not infer support merely because WLR Layer Shell is supported.
9. **No implementation in ORRERY is currently evidenced.** The compositor `main.rs` is a placeholder and the Rust README describes the crate as bootstrap-only.

## 6. M001 implementation order

The order below minimises premature protocol breadth and keeps the compositor independently useful without Node.

### S001-02 — compositor bootstrap and backend spike

- Decide whether the first runnable target is nested development (Winit/X11) or direct DRM/KMS. A nested backend accelerates iteration but does not discharge the production hardware milestone.
- Select session manager, DRM device path, allocator and renderer as one tested combination.
- Introduce calloop event loop, Wayland display/socket and client lifecycle.
- Add the minimum backend feature set explicitly; continue disabling unused defaults.
- Keep Node IPC absent from frame and input paths.

### S001-03 — native client path

- Wire compositor state, SHM, seat, output and stable XDG Shell.
- Map one ordinary SHM-backed client; configure, resize, focus and close it.
- Implement popup/transient semantics before claiming ordinary desktop compatibility.
- Add data-device clipboard after focus and seat semantics are stable.

### S001-04 — desktop shell and output/input interoperability

- Wire WLR Layer Shell; implement layer ordering, output mapping, anchors, margins, exclusive zones and keyboard-interactivity policy.
- Wire XDG Output and test logical output geometry.
- Add XDG decoration and activation only with their policies.
- Validate pointer constraints, relative pointer, shortcut inhibition and text input against actual target clients.

### S001-05 — accelerated buffer and presentation path

- Wire linux-dmabuf with allocator/renderer import validation and feedback.
- Keep SHM fallback operational.
- Wire presentation-time and report feedback only from actual presentation results.
- Add viewporter/fractional-scale only with tested renderer geometry and mixed-DPI handling.

## 7. Required acceptance evidence

A source/API audit is not an implementation test. M001 is not complete until the following evidence exists:

- [ ] `cargo tree -e features -i smithay` output is captured and reviewed.
- [ ] `cargo check --locked` succeeds for the selected target feature set.
- [ ] Backend/session/renderer feature set is explicit and minimal.
- [ ] Wayland socket starts and a native client connects.
- [ ] SHM-backed XDG toplevel maps, configures, resizes and closes.
- [ ] XDG popup and transient relationships behave correctly.
- [ ] Keyboard/pointer focus and seat capability transitions are correct.
- [ ] Clipboard and drag/drop work between native clients.
- [ ] Layer-shell test client validates all required layers, anchors, exclusive zones and keyboard modes.
- [ ] Output hotplug and logical geometry updates are correct.
- [ ] DMABUF advertises only tested formats/modifiers and SHM fallback remains available.
- [ ] Presentation feedback is tied to actual output presentation.
- [ ] Unimplemented or unsupported protocol globals are not advertised.
- [ ] Basic compositor/window operation continues when Node is unavailable.

## 8. Upstream references

- [Smithay v0.4.4 Cargo.toml and feature declarations](https://github.com/Smithay/smithay/blob/v0.4.4/Cargo.toml)
- [Smithay v0.4.4 Wayland module source](https://github.com/Smithay/smithay/tree/v0.4.4/src/wayland)
- [Smithay v0.4.4 backend module source](https://github.com/Smithay/smithay/tree/v0.4.4/src/backend)
- [Smithay v0.4.4 compositor example](https://github.com/Smithay/smithay/blob/v0.4.4/examples/compositor.rs)
- [Smithay v0.4.4 minimal example](https://github.com/Smithay/smithay/blob/v0.4.4/examples/minimal.rs)
- [Smithay v0.4.4 changelog](https://github.com/Smithay/smithay/blob/v0.4.4/CHANGELOG.md)
- [Versioned Smithay 0.4.4 API docs](https://docs.rs/smithay/0.4.4/smithay/)

---

**Audit conclusion:** Smithay 0.4.4 is a suitable protocol/compositor foundation for ORRERY's selected Wayland baseline. The current ORRERY dependency configuration is only a Wayland frontend scaffold. The immediate architectural gap is not a missing protocol framework; it is the absence of a selected and enabled backend/renderer path, plus ORRERY's compositor state, handler wiring and spatial/window policy.
