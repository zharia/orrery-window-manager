# Smithay 0.4.4 API and Feature Audit

**Status:** Source-level dependency audit complete; DRM/GBM/EGL/GLES diagnostic presentation is implemented; interactive Wayland compositor integration and target-hardware validation remain pending.  
**Audited dependency:** `smithay = 0.4.4` (resolved by `rust/Cargo.lock`).  
**Selected feature set:** `wayland_frontend`, `backend_drm`, `backend_egl`, `backend_gbm`, `backend_udev`, `backend_session_libseat`, `backend_libinput`, `renderer_gl`, `xwayland` in `rust/compositor/Cargo.toml` (default features remain disabled).  
**Source authority:** Smithay tag [v0.4.4](https://github.com/Smithay/smithay/tree/v0.4.4), especially its [Cargo feature declarations](https://github.com/Smithay/smithay/blob/v0.4.4/Cargo.toml), [Wayland modules](https://github.com/Smithay/smithay/tree/v0.4.4/src/wayland), and [backend modules](https://github.com/Smithay/smithay/tree/v0.4.4/src/backend).

This audit answers two separate questions:

1. Does Smithay 0.4.4 contain a helper/API for the protocol or subsystem?
2. Does the current ORRERY crate enable and wire that helper, backend, policy and runtime behaviour?

A positive answer to the first is not evidence of the second. The distinction remains important, but the implementation status below supersedes older statements in this audit that describe the compositor as a bootstrap placeholder.

## Current implementation status (2026-12-07)

The current code has a persistent **diagnostic DRM presentation path**, not an interactive Wayland compositor:

- `--probe-drm` is a bounded 100 ms source-registration smoke and does not modeset or present.
- `--monitor-drm` owns a persistent calloop loop, libseat/udev/DRM event sources, generation-scoped DRM/GBM/EGL/GLES resources, KMS output assignments, buffered GBM scanout surfaces and atomic test-only buffer validation.
- It queues an initial diagnostic frame per output, then uses per-CRTC vblank events to retire the exact pending frame and queue one successor. Pending frames have monotonic three-second deadlines checked at 250 ms intervals; identity mismatch, timeout, render/submission failure, DRM notifier error, selected-device removal and failed session reacquisition are fatal.
- Session resume drops the old notifier/resource graph, opens and master-verifies a fresh libseat-managed DRM descriptor, rebuilds renderer/output state, registers the replacement notifier and publishes the next generation only after the staged transaction succeeds.
- The Wayland server is registered on the compositor's shared calloop event loop with DRM/libseat/udev and libinput sources. It exposes `wl_compositor`/`wl_subcompositor`, `wl_shm`, `xdg_wm_base`, KMS-derived `wl_output` globals and a capability-empty `wl_seat`. The live client smoke verifies globals, XDG configure/ack, SHM attach/detach and root lifecycle. Mapped XDG roots carry deterministic cascade positions and are rendered through Smithay surface-tree GLES elements into GBM output buffers; frame callbacks are keyed to exact queued frame IDs and completed only after matching page-flip retirement. Initial configure sizing derives a logical suggestion from mode, scale and transform (80% of the first output's logical extent); actual buffer dimensions remain client-controlled. This is an early compositor path, not a finished desktop: workspace/context assignment, interactive move/resize, focus/input routing, stacking policy, damage scheduling and hardware validation remain outstanding. The standalone `--wayland-smoke` has no output global; the combined `--compositor-smoke` is the integration target.
- XWayland is an optional runtime service (issue #71): the compositor spawns the host `Xwayland` binary as a child of the shared calloop event loop, and `XWaylandEvent::Ready` installs the X11 window manager through `X11Wm::start_wm`. The loop userdata is `WaylandState` itself, which implements both `XwmHandler` and `XWaylandShellHandler`, and a single `XWaylandShellState` instance is shared between the shell protocol and the XWM. A missing `Xwayland` binary degrades to native Wayland with a warning; `ORRERY_XWAYLAND=required` fails startup with an actionable message, and `ORRERY_XWAYLAND=disabled` skips the service. The live smoke records the ready state and assigned `DISPLAY` number, and compositor shutdown terminates XWayland with the loop. Clipboard/XDND remain follow-ups (see `XWAYLAND_STATE_OWNERSHIP.md`).
- CI verifies formatting, Clippy, Rust tests, TypeScript build/typecheck/tests. It does not prove that a physical GPU successfully modesets, page-flips continuously, survives VT switching or behaves correctly under driver failure. Those remain explicit hardware-validation gates.

The following historical audit sections remain useful for exact Smithay 0.4.4 API semantics. Where their earlier implementation-status wording conflicts with this current-status section, this section is authoritative.

## 1. Executive findings

- The exact resolved version is **Smithay 0.4.4**, not an unspecified 0.4 release.
- The initial feature selection is now explicitly **DRM/KMS + GBM + EGL/GLES + udev + libseat + libinput + Wayland frontend**. Winit, X11, Vulkan, Pixman and multi-GPU rendering remain excluded; the `xwayland` feature was added later for issue #71 (see the current-status section).
- Smithay 0.4.4 has first-party helpers for the principal M001 protocols: compositor surfaces, SHM, XDG Shell, WLR Layer Shell, seats, data-device/clipboard, outputs including XDG Output, linux-dmabuf, presentation-time, viewporter, fractional scaling, XDG decoration, XDG activation and primary selection.
- Smithay's API is deliberately compositional. ORRERY must own a compositor state type, store each helper state, implement required handler traits, invoke the matching `delegate_*` macros, and supply policy callbacks. Helpers are not a turnkey desktop shell.
- Smithay's DRM/GBM/libinput/udev/session/EGL/GLES modules are selected explicitly. ORRERY initialises a generation-owned EGL/GLES renderer and GBM buffered output path in the persistent diagnostic monitor; Wayland client and input integration remain unimplemented.
- No Smithay helper was identified in the 0.4.4 source tree for the WLR output-management protocol. It is not needed for compositor-driven output configuration; defer it until a concrete settings client requires it.
- The source-level audit does not establish that ORRERY has a working interactive compositor. The current diagnostic output path is CI-verified at the software level; real-hardware validation and the Wayland client lifecycle remain outstanding.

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
| `xwayland` | XWayland integration helpers | **Selected** (issue #71) |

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

This is the selected initial feature set. Initial target-machine diagnostics now confirm NVIDIA GBM EGL 1.5 and GLES 3.2 on a GTX 1650/TU116 using driver 615.71.09, with DRM KMS enabled and device nodes present. This is a graphics-stack preflight, not end-to-end DRM/KMS validation: libseat acquisition, GBM scanout allocation, framebuffer creation, modesetting, page-flip presentation and VT recovery remain untested. See ADR-0013 for the captured diagnostic results. Pixman, Winit, X11, Vulkan and multi-GPU support remain deferred; XWayland was enabled later as an optional runtime service for issue #71. SHM client-buffer support is not equivalent to a Pixman software compositor.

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
| XWayland shell / keyboard grab | `wayland::xwayland_shell`, `wayland::xwayland_keyboard_grab` | Feature enabled; `xwayland_shell` global published, XWM wired | Implemented for issue #71; keyboard grab and clipboard/XDND remain follow-ups |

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
| GBM allocator | `backend::allocator::gbm` | Module enabled; allocator not instantiated | Create per-output `GbmAllocator`; test import/export and format modifiers |
| EGL | `backend::egl` | EGL display/context initialised in persistent monitor | Validate target driver; handle EGL context loss and GPU reset; rebuild per generation |
| GLES renderer | `backend::renderer::gles` | `GlesRenderer` initialised in persistent monitor | Integrate renderer formats with GBM allocator and buffered outputs; add render/presentation loop |
| Pixman renderer | `backend::renderer::pixman` | No | Candidate software fallback; assess performance and supported element path |
| Vulkan | `backend::vulkan` and Vulkan allocator | No | Defer unless a measured requirement justifies it |
| libinput | `backend::libinput` | No | Candidate physical input backend; must integrate with session/device lifecycle |
| Nested Winit | `backend::winit` | No | Useful development harness; not production display ownership |
| Nested X11 | `backend::x11` | No | Alternative development harness; requires GBM/DRM/EGL dependency chain in this release |
| XWayland | `xwayland` integration modules | Yes (optional at runtime) | Spawn, ready reporting, XWM lifecycle and clean shutdown implemented for issue #71; input focus policy reused from the Wayland path, clipboard/XDND outstanding |

### 4.1 Hardware compositor minimum

The selected feature set provides the dependency-level building blocks for a direct-to-hardware compositor. ORRERY now acquires a libseat session, creates a master-verified DRM/GBM resource generation, plans and retains Smithay DRM output surfaces, and can initialise an EGL display/context/GLES renderer in persistent-monitor mode. It still does not allocate GBM scanout buffers, construct buffered output surfaces, commit a modeset, dispatch libinput or expose Wayland state.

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

**ORRERY policy and current diagnostic implementation:** the monitor does not call `DrmDevice::activate(false)`. On `ActivateSession`, it enters Acquiring, removes the old DRM notifier registration, drops the old generation owner (closing the old DRM FD and its GBM/EGL/GLES resources), opens a fresh FD through the still-live libseat session, constructs a new DRM device/notifier and GBM device, explicitly verifies DRM-master acquisition, initialises a fresh EGL display/context/GLES renderer, reconstructs KMS output surfaces, registers the replacement notifier, and only then publishes the incremented resource generation and returns the diagnostic lifecycle to Active. Any failure leaves the lifecycle Failed and requests shutdown. This is still diagnostic monitor recovery: no buffered output, modeset, compositor surface state or Wayland display state is rebuilt yet.

Source references: [Smithay DRM device implementation](https://github.com/Smithay/smithay/blob/v0.4.4/src/backend/drm/device/mod.rs) and [DRM FD implementation](https://github.com/Smithay/smithay/blob/v0.4.4/src/backend/drm/device/fd.rs).


## 4.3 DRM resource ownership and event generations

The diagnostic backend now groups one initialised device generation in `DrmResourceOwner` (`rust/compositor/src/drm_resources.rs`). It owns the GBM device, Smithay DRM device, weak `LibSeatSession` handle and selected-device identity. The identity deliberately distinguishes:

- Configured selector path: the stable administrator-selected path, which may be a `/dev/dri/by-path` symlink.
- Resolved node path: the canonical DRM node path opened through libseat.
- Discovered `dev_t`: the transient udev device identity for the current discovery.
- Resource generation: a monotonically increasing `u64` generation label; the diagnostic implementation initialises generation 1 and rejects overflow.

Smithay 0.4.4's `LibSeatSession` contains a weak reference to the session implementation. The registered `LibSeatSessionNotifier` owns the strong reference. Therefore the monitor retains the notifier through dispatch and releases the DRM/GBM owner before dropping the event loop and notifier sources. The resource owner does not keep the session alive independently.

The DRM notifier callback captures the resource generation for which it was registered and rejects stale events. The libseat session notifier and udev monitor are seat/device-discovery sources, not per-resource-generation sources, so they remain registered across DRM replacement. Udev removal of the originally selected device remains fatal; hotplug-driven selector re-resolution is not implemented.

The pinned libseat API provides the reacquisition seam: `LibSeatSession::open` opens a device through the live session, and `LibSeatSession` is a cloneable weak handle whose strong implementation remains owned by the registered `LibSeatSessionNotifier`. `DrmResourceOwner::session_handle()` clones that weak handle before the old owner is dropped.

**Implemented replacement transaction:** `execute_replacement_transaction` sequences five fallible stages: retire the old DRM notifier; release the old owner (GBM then DRM FD); acquire a replacement resource graph through the live libseat session (fresh descriptor, explicit DRM-master verification and GBM initialisation); register the replacement notifier; and publish the new owner, notifier token and generation while transitioning Acquiring → Active. The pending owner/notifier are held separately and are not published until notifier registration succeeds. The publication stage validates that both pending resources exist before it changes lifecycle state. The session notifier can insert the replacement DRM source from within its callback because calloop permits source insertion during dispatch. Any partial failure leaves no published replacement owner, sets Failed and requests shutdown. The old generation is never marked active after a failed replacement.

The transaction coordinator is independently unit-tested with injected failure at each of its five stages: a failure prevents every subsequent stage from running. A success-path test verifies exact stage order. This validates orchestration and short-circuit behaviour without physical DRM hardware; it does not simulate kernel/libseat/GBM failures inside the resource-acquisition stage itself. Generation consistency, monotonic increment, overflow, and lifecycle preconditions have separate tests. Before replacement, the owner generation must equal the monitor's published generation; divergence is treated as an invariant violation and fails closed. Generation increment uses checked arithmetic, so exhaustion cannot wrap and make stale callbacks appear current. Unit tests cover consistency, monotonic increment, overflow, and lifecycle transition preconditions.

The implementation currently reopens the same configured/resolved node and carries forward its original udev `dev_t`. It is therefore **session-resume reacquisition for the same selected device**, not device hotplug recovery. A device removal remains fatal. The diagnostic monitor now reconstructs EGL/GLES and the planned DRM output-surface registry, but has no GBM buffered surfaces, committed KMS output configuration or Wayland state to rebuild; those remain prerequisites before this mechanism can be promoted into the actual compositor backend.

### 4.4 DRM-master readiness gate

The readiness gate must establish that the exact descriptor owned by a resource generation can perform DRM-master operations. Smithay 0.4.4 already exposes a suitable public operation through its re-exported `drm-rs` `Device` trait: `acquire_master_lock()`.

The source audit establishes:

- `DrmDeviceFd::new` attempts `acquire_master_lock()` and stores the success/failure in its private `privileged` flag. It logs and suppresses failure, allowing unprivileged DRM access.
- `DrmDevice` itself implements `drm::Device`, and Smithay re-exports that crate as `smithay::reexports::drm`. ORRERY can therefore invoke the public trait method on the exact descriptor owned by the `DrmDevice`.
- Linux's `DRM_IOCTL_SET_MASTER` handler returns success when the calling file is already the current master. If it is not current master, the kernel attempts acquisition subject to the DRM master and session permission rules; contention or permission failures are returned as errors. Thus a successful call is an affirmative acquisition result, not an inference from Smithay's internal active flag.
- Calling this method after `DrmDevice::new` is safe for the normal already-master case: the kernel treats the repeated SET_MASTER operation as success. It also catches the failure which Smithay's constructor intentionally suppresses. If an initially unsuccessful acquisition becomes possible by the explicit retry, the call itself obtains master; closing the descriptor still releases its kernel master reference even if Smithay's private bookkeeping did not record the later retry.
- `drm::Device::authenticated()` remains unsuitable as a general master query: authentication and current-master status are distinct. `DrmDevice::is_active()` remains only a Smithay lifecycle flag.

**Implementation:** `DrmResourceOwner::acquire` now invokes `drm.acquire_master_lock()` after constructing the Smithay device and before creating GBM. Failure is surfaced as a permission/readiness error and aborts resource acquisition; a generation cannot be reported as ready merely because `DrmDevice::new` returned successfully. This uses the pinned public API and avoids libdrm FFI, private-field access, raw ioctl encoding and the ambiguous `drmIsMaster` boolean wrapper.

This is an acquisition gate, not a perpetual guarantee: master can subsequently be revoked or handed to another session. The event-driven lifecycle transitions away from Active on pause and calls `DrmDevice::activate(false)` on the retained device when the session returns. The libseat-opened FD, GBM/EGL objects and output surfaces remain alive across the VT switch; reopening the DRM node is deliberately avoided. Activation or rendering failure still fails closed. Device removal remains fatal. Real-device VT/session-resume and hotplug validation remain outstanding.

### 4.5 Read-only KMS connector discovery

The diagnostic preflight now performs an initial connector inventory after DrmResourceOwner has acquired and explicitly master-verified the selected DRM device. rust/compositor/src/kms_discovery.rs queries the current resource handles and calls get_connector(handle, false) for each connector. It reports the connector handle, interface and interface ID, connection state, advertised mode count, encoder count and current encoder.

This is intentionally a read-only discovery pass:

- It does not force-probe connectors. Smithay's pinned drm-rs API documents forced probing as potentially blocking and capable of causing display flicker. The current inventory therefore reports the kernel's available/cached metadata and must not be treated as a guaranteed fresh hotplug snapshot.
- It builds a deterministic independent-output proposal, including an encoder/CRTC assignment and a baseline mode choice; this is not yet user-configurable output policy.
- After reporting the read-only inventory and proposal, the same diagnostic path creates generation-owned `DrmSurface` objects for planned outputs. This claims Smithay primary planes but does not disable connectors, change a CRTC, commit KMS state or present a frame.
- It does not yet subscribe to connector-specific hotplug changes or reconcile output objects after a udev event.

The discovery pass now also builds a deterministic *proposal* for independent outputs. For each connected connector with at least one advertised mode, it inspects the connector's encoder handles and each encoder's `possible_crtcs` filter against the device resource list. The hardware-independent `plan_independent_outputs` function sorts connector and encoder handles, first reserves all compatible current encoder/CRTC assignments across connectors before fallback, then selects the lowest unreserved compatible free CRTC in encoder-handle order, and never assigns one CRTC to two independent outputs. Connectors without modes or a compatible free CRTC are omitted.

The module also proposes one mode per connector through `select_mode`: an explicitly preferred mode wins; otherwise the largest pixel area is selected, then the highest refresh rate, with dimensions and mode name providing deterministic tie-breaks. This is a baseline heuristic, not a user-configurable display policy. Eleven hardware-independent unit tests cover output-assignment determinism, current-assignment preservation, CRTC uniqueness, missing modes/compatibility, encoder fallback, preferred-mode precedence, resolution/refresh ordering, tie-breaking and empty inventories.

For each proposed CRTC, the diagnostic queries Smithay's compatible plane inventory and reports primary, cursor and overlay plane counts, plus the format count of each primary plane. This is a read-only capability observation; it does not claim a plane or validate a renderer-selected format against the mode. A subsequent construction phase creates and retains the `DrmSurface`, thereby claiming the primary plane in Smithay, but still does not allocate a scanout buffer or commit KMS state.

Smithay 0.4.4's output-surface API has an important state boundary that constrains the next implementation slice:

- `DrmDevice::create_surface(crtc, mode, connectors)` creates a `DrmSurface` and claims a compatible primary plane. The call establishes an owned CRTC/plane/output object; it is not itself the scanout modeset.
- `DrmSurface::use_mode` and connector changes update pending surface state.
- `DrmSurface::commit` applies pending state and can trigger a full modeset. It is asynchronous and may flicker; the DRM device event source must already be registered before requesting a vblank event.
- `DrmSurface::page_flip` changes framebuffers without a modeset and likewise requires the device event source to be registered before requesting an event.
- `DrmSurface::test_state` can perform an atomic test-only validation. Smithay explicitly cannot provide an equivalent non-mutating modeset test for legacy DRM; its documented legacy path may only assume success when modesetting is not requested.

Smithay 0.4.4's `GbmBufferedSurface::new` is the relevant next integration boundary, rather than calling `DrmSurface::test_state` with a fabricated or empty plane list. Its implementation intersects the primary plane's advertised formats/modifiers with the renderer's supported formats, creates a GBM swapchain at the pending mode dimensions, allocates an initial buffer, exports it as a DRM framebuffer, and calls `DrmSurface::test_state([plane_state], true)` before returning the buffered surface. If no compatible format or testable allocation exists, construction fails before the first modeset. ORRERY now owns a `GbmDevice`, `EGLDisplay` (through the renderer context), `EGLContext` and `GlesRenderer` in persistent-monitor mode. A per-output `GbmAllocator`, renderer-format intersection, buffered surface construction, atomic test-only validation, first buffer allocation and presentation remain unimplemented. The pinned Anvil udev backend and `backend/drm/surface/gbm.rs` provide the source-level reference.

Consequently, ORRERY should separate *surface graph construction*, *atomic test/validation*, *initial modeset commit*, and *steady-state page-flip presentation*. The compositor-owned resource generation must retain each `DrmSurface` and drop surfaces before GBM and DRM resources. The current `DrmResourceOwner` has a generation-owned output registry and a `create_output_surface` method. The planner-to-surface path resolves each selected connector/encoder/CRTC/mode tuple against the current DRM snapshot, rejects duplicate connector/CRTC ownership, then creates and retains the Smithay surface. This is wired into initial diagnostic preflight and same-device session-resume reconstruction. It claims the primary plane in-process but does not call `commit` or apply a modeset. Event-loop presentation, renderer integration and hardware-tested KMS state remain absent. Do not call `commit` as part of a supposedly read-only discovery or preflight command. The event loop and DRM notifier must be live before any event-producing commit or page flip.

These proposals are not yet a complete output policy or KMS configuration. The implementation does not preserve clone/mirror groups, account for policy priorities such as primary output, or validate bandwidth/format/plane constraints. The planner itself remains a proposal and does not reserve kernel resources. The subsequent surface-construction phase claims Smithay primary planes and retains `DrmSurface` objects; it does not commit KMS state. Kernel-handle ordering is a reproducible baseline, not a user-facing ordering guarantee; a later policy layer must own primary-output selection, mirroring, per-output preferences and multi-GPU policy.

This is the first evidence-producing KMS discovery, planning and DRM surface-ownership slice, not output configuration. EGL/GLES renderer initialisation is now present in the persistent monitor, but the next backend step is to construct a per-output GBM allocator and buffered surface, allowing Smithay to validate concrete plane/framebuffer state atomically before designing a failure-safe initial modeset transaction. The DRM event source, buffer lifecycle and presentation path must be ready before any event-producing commit. Startup and hotplug refresh policy must explicitly decide when a forced probe is justified rather than performing it indiscriminately.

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


## Planner-to-surface integration (2026-12-07)

The deterministic independent-output plan now feeds `DrmResourceOwner::create_output_surface`. Each planned connector/encoder/CRTC assignment resolves its selected advertised mode to the kernel mode object and creates a retained `DrmSurface`. This claims Smithay primary-plane ownership but does not commit a KMS modeset or present buffers. The retained surface registry enforces unique connector and CRTC ownership and is dropped before GBM/DRM resources.

The same discovery/planning/surface-construction path runs when a replacement DRM/GBM generation is acquired after libseat session activation. Replacement output surfaces are reconstructed before the new owner and notifier registration are published. Any output reconstruction failure aborts replacement and the monitor fails closed. This remains diagnostic scaffolding: no hardware modeset, renderer, buffer allocation or presentation is performed.
## EGL/GLES renderer ownership (2026-12-07)

The persistent DRM monitor now optionally initialises an EGL display from the generation-owned GBM device, creates a configless EGL context, and constructs a Smithay GLES renderer. The renderer is stored inside DrmResourceOwner; field ordering ensures output surfaces and renderer/context/display are dropped before the underlying GBM and DRM resources. On same-device libseat session resumption, a fresh renderer is created for the replacement generation before KMS output surfaces are reconstructed and the generation is published.

The bounded --probe-drm remains a DRM/GBM-only diagnostic and does not require EGL/GLES. The persistent --monitor-drm initialises EGL/GLES as part of each generation acquisition and now uses that renderer to construct one buffered surface for each planned independent output.

For each output, ORRERY creates a GBM allocator with RENDERING and SCANOUT usage, then asks Smithay's GbmBufferedSurface::new to test the ordered baseline formats (ABGR2101010, ARGB2101010, ABGR8888, ARGB8888). Smithay intersects the candidate format/modifier sets advertised by the primary plane and EGL renderer, allocates an initial GBM buffer, exports its framebuffer and performs atomic test-only state validation before returning. Failure to establish a supported buffered surface aborts initial monitor setup or the replacement generation; it is not silently downgraded to an unvalidated output. The selected format and buffered/unbuffered state are reported in the retained output registry.

The renderer, per-output allocator and buffered surfaces remain inside the same generation-owned resource graph. Output surfaces are dropped before the renderer and GBM/DRM device. The bounded probe still creates only unbuffered diagnostic DrmSurface objects. This remains source/CI verification until exercised on target hardware. No real KMS modeset, page flip, frame rendering, hotplug reconciliation, or physical VT-resume validation is claimed.


## GBM page-flip completion ownership (2026-12-07)

The generation-owned output registry now routes DRM vblank events to the matching output CRTC. For buffered outputs, the handler calls `GbmBufferedSurface::frame_submitted`, allowing Smithay to retire the pending swapchain slot only after the corresponding page-flip event. Events are generation-fenced; stale notifier callbacks are ignored. Buffer-retirement errors are fatal to the monitor generation and request shutdown. The monitor records vblank sequence numbers and counts completed buffers.

This paragraph records the state before renderer-backed submission was implemented. The later diagnostic-frame sections below supersede it: the persistent monitor now calls `next_buffer`, renders, queues through `queue_buffer`, and retires submitted buffers on vblank. Physical-device validation remains outstanding.


## Renderer-backed diagnostic frame submission (2026-12-07)

The persistent monitor now has an explicit diagnostic submission path. For each buffered output, it acquires the next GBM buffer, binds its exported DMA-BUF as a GLES render target, clears it to a deterministic dark-blue field, finishes the GLES frame to obtain a `SyncPoint`, unbinds the renderer target, and queues the buffer through `GbmBufferedSurface::queue_buffer`. The queue carries a monotonically increasing frame identifier as user data. The existing CRTC-matched vblank callback retires the corresponding pending buffer through `frame_submitted`.

The initial diagnostic frame is queued only after the DRM notifier has been registered, so the event source exists before Smithay's first commit. On session resume, the replacement notifier is registered and the new generation published before its first diagnostic frame is queued. Smithay's `GbmBufferedSurface::submit` performs the initial pending commit (modeset) and subsequent page flips; ORRERY does not call a competing low-level commit path.

This implementation is hardware-dependent and CI only validates compilation/tests. No physical GPU run has confirmed EGL DMA-BUF binding, rendering, atomic commit, page-flip completion or VT resume. The later sections document the added geometric markers, visible frame identifier and vblank-paced redraw loop.


## Exact diagnostic frame completion correlation (2026-12-07)

The GBM completion path now preserves the user data attached to each queued frame. `ManagedOutputSurface::frame_submitted` returns the `Option<u64>` produced by Smithay 0.4.4's `GbmBufferedSurface::frame_submitted`, rather than reducing it to a boolean. `DrmResourceOwner::handle_vblank` returns the completed frame identifiers for the matching CRTC. The notifier logs those identifiers alongside the kernel vblank sequence and resource generation; the cumulative completed-frame counter advances by the number of identifiers returned.

This uses Smithay's documented queue/retirement contract: `queue_buffer(..., user_data)` stores user data with the queued framebuffer, and `frame_submitted` returns that data when the corresponding pending framebuffer becomes current. A vblank with no pending framebuffer yields an empty identifier list and is not counted as a completed ORRERY frame. This is stronger than counting arbitrary vblanks or inferring completion from the existence of a callback.

The frame identifier is diagnostic correlation metadata, not a globally persistent presentation timestamp. The counter is generation-local because the resource owner is reconstructed on session resume. No physical GPU validation has yet established actual kernel event timing or display scanout.


## Diagnostic geometry and visible frame identifier (2026-12-07)

The diagnostic render now supplements the dark background with a centred 3x5 bitmap representation of the queued frame identifier and four corner orientation markers plus a central horizontal reticle. It uses Smithay's existing GLES `Frame::clear` operation on bounded physical-pixel rectangles; no font system, texture atlas, shader pipeline or additional renderer dependency is introduced. The identifier is the same `u64` attached to `queue_buffer` and later returned by `frame_submitted`, so the visible numeral can be compared directly with the notifier's completion log.

This remains a diagnostic frame, not a compositor scene graph. The bitmap font is intentionally minimal, and very narrow outputs display only the trailing digits that fit. Hardware validation is still required to verify orientation, scaling and clipping on actual connectors.


## Vblank-paced diagnostic page-flip loop (2026-12-07)

The monitor now uses each output's own completion event to queue its next diagnostic frame. After `handle_vblank(crtc)` returns one or more completed frame identifiers, the notifier asks the resource owner to render and queue exactly one replacement frame for that CRTC. It does not render into unrelated outputs in response to another output's vblank. The next `frame_submitted` event retires that identifier and the cycle repeats.

This creates a refresh-paced diagnostic loop: the initial `queue_buffer` exercises the pending initial modeset commit; subsequent vblank-triggered `queue_buffer` calls exercise Smithay's steady-state page-flip path. The loop has no independent timer and does not queue ahead of the matching output's completion, so it naturally follows that output's event cadence and keeps at most one new frame queued per completion. A failed follow-up render/queue marks the monitor generation Failed and requests shutdown. The monitor's final summary reports submitted and completed frame totals separately.

The loop is opt-in under the persistent diagnostic monitor and intentionally renders a simple pattern continuously. It is not the future compositor scheduler or damage-driven repaint policy. No physical GPU test has yet confirmed sustained page-flip delivery or driver behaviour.


## Pending-frame ownership and completion watchdog (2026-12-07)

Each managed output now records the single frame identifier and monotonic queue instant currently awaiting completion. A second frame cannot be queued for that output until Smithay returns the previous identifier from `frame_submitted`. The owner verifies the returned identifier against its own pending record; an unexpected completion or identifier mismatch is a fatal presentation invariant violation. The pending record is cleared only when the expected identifier is returned.

The persistent monitor dispatches with a 250 ms maximum wait and checks pending-frame age after each dispatch. A frame that has not completed within three seconds causes a fatal page-flip completion timeout, transitions the backend lifecycle to Failed and requests shutdown. This closes the previous silent-stall case in which the event loop could wait indefinitely after a successful queue operation but never receive a completion event. The timeout uses monotonic `Instant`, not wall-clock time. These bounds are diagnostic defaults, not a user-configurable presentation policy.

Unit tests cover the deadline boundary and a clock value earlier than the queue instant. CI compilation/tests cannot prove the timeout behaves correctly against a wedged real DRM driver; hardware fault injection remains outstanding.


## Diagnostic command boundary (2026-12-07)

The two diagnostic modes have deliberately different side effects. `--probe-drm` is the bounded 100 ms source-registration smoke test: it does not create buffered output surfaces, commit a modeset or present a buffer. `--monitor-drm` is the persistent renderer path: after DRM/GBM/EGL initialisation and buffered-surface test-only validation, it queues the initial diagnostic frame (thereby applying the pending modeset), then uses matching vblank completions to drive steady-state page flips. Neither path is an interactive Wayland compositor or presents client content. Older general statements that the DRM diagnostics never modeset refer only to the bounded probe and are superseded for `--monitor-drm`.


## Pending-frame identity tests (2026-12-07)

The output owner delegates completion reconciliation to a hardware-independent function. Tests cover the exact match case (clear pending and return the completed ID), an unrelated vblank (preserve pending state), mismatched completion ID (reject), completion without an owned pending frame (reject), and an empty vblank with no pending frame (no-op). Together with the deadline-boundary tests, this exercises the software state invariants without requiring a DRM device. Driver-level event injection remains a hardware/integration test.


## Wayland client registry and initial XDG/SHM lifecycle (2026-12-07)

The `--wayland-smoke` bootstrap now has an external client/socket integration harness. `scripts/test-wayland-smoke.sh` launches the compositor in an isolated mode-0700 `XDG_RUNTIME_DIR`, discovers its dynamically allocated socket, and runs `wayland-info` to assert discovery of `wl_compositor`, `wl_subcompositor`, `wl_shm` and `xdg_wm_base`.

The harness then compiles and runs `scripts/wayland-client-smoke.c` against the system `libwayland-client`. The stable xdg-shell client protocol bindings are generated at test time from the installed `wayland-protocols` XML using `wayland-scanner`. The client binds the compositor, SHM and XDG globals; creates a wl_surface and xdg_toplevel; commits the initial empty surface; receives and acknowledges the initial xdg_surface configure; creates a 64×64 XRGB8888 SHM pool and buffer; attaches and commits the buffer; destroys its protocol objects and disconnects. CI installs `libwayland-dev`, `wayland-protocols` and `wayland-utils`, builds the compositor, and executes this harness against its real local Unix socket before requiring orderly SIGTERM shutdown.

The server no longer retains cloned `Client` handles in an unbounded vector; the display/backend owns connection lifetime, while `ClientData::disconnected` remains the disconnect observation hook.

**Evidence boundary:** this tests protocol transport and the initial SHM/XDG request lifecycle. It does not establish renderer import, scene mapping, visible presentation, frame callbacks, resize/configure policy, input, or output/seat interoperability. CI on `ab4b058` stopped at rustfmt; `2456765` corrected it. CI on `2456765` passed rustfmt but found an unused socket callback parameter; `0c22195` corrected it. CI on `0c22195` passed rustfmt, Clippy, all Rust tests, compositor build and TypeScript checks, but the live client exposed missing XDG toplevel event callbacks. Commit `b4c1037` added the callbacks. CI run [47754170198](https://github.com/zharia/orrery-window-manager/actions/runs/47754170198) then passed the complete software suite and the live Wayland registry/XDG/SHM lifecycle test. The harness was then strengthened to wait for and require the server's `ClientData::disconnected` callback after the native client closes its connection. CI run [47754359046](https://github.com/zharia/orrery-window-manager/actions/runs/47754359046) passed on `18f3941`, including this disconnect-observation assertion.

## Shared Wayland and DRM calloop registration (2026-12-07)

`WaylandServer::register` now accepts the existing `EventLoop<()>` and registers both the Wayland listening socket and the display-fd source on that loop. The new `--compositor-smoke` path invokes this registration alongside the existing libseat, udev and DRM sources, so protocol dispatch and device/session events share one event-loop domain. The standalone `--wayland-smoke` uses the same registration helper. This increment removes the separate-loop integration obstacle, but it does not yet make the Wayland server a complete compositor: no `wl_output` or `wl_seat` globals are advertised, no scene/focus policy exists, and client SHM buffers are not imported or presented. The integrated mode continues to run the DRM diagnostic pattern rather than client content. CI run [47754924824](https://github.com/zharia/orrery-window-manager/actions/runs/47754924824) passed formatting, Clippy, all Rust tests, compositor build, TypeScript checks and the live client harness on this refactor. Hardware execution of `--compositor-smoke` remains outstanding.

## Wayland output globals from the active DRM generation (2026-12-07)

The shared Wayland server can now publish Smithay `wl_output` globals from the active DRM output registry. The `--compositor-smoke` path does not advertise a KMS output merely because connector discovery found a connected monitor or because a `DrmSurface`/GBM swapchain was constructed. It waits until the initial diagnostic frame has been accepted by each buffered output, then publishes the corresponding connector identity and selected DRM mode. If the number of queued initial frames differs from the buffered output count, publication fails closed. Output positions are currently laid out horizontally in deterministic connector order. Physical dimensions and subpixel geometry are explicitly unknown rather than fabricated; only the selected mode is advertised. The standalone `--wayland-smoke` path remains hardware-independent and does not invent an output. Output hotplug/removal, mode changes, topology reconciliation, stable output objects across changed topology on session resume, and client surface enter/leave remain unimplemented. CI can compile and test the protocol machinery but cannot verify the hardware-gated publication path without DRM hardware.


## Libinput discovery and initial Wayland seat global (2026-12-07)

The shared Wayland server now creates a `wl_seat` global named `seat0`, initially with no advertised capabilities. This is intentional: the seat global itself is valid, but keyboard/pointer/touch capability advertisement is deferred until the compositor can route those events to a focused scene surface. The integrated `--compositor-smoke` path creates Smithay's `Libinput` context using `LibinputSessionInterface<LibSeatSession>` and assigns it to the active libseat seat. The `LibinputInputBackend` is registered on the same calloop event loop as Wayland, DRM, udev and libseat. Device-added/removed events update a deterministic device inventory keyed by libinput's live device ID; the inventory records actual keyboard, pointer and touch capabilities and is recomputed on removal. Non-device input events are counted but deliberately not delivered to clients: there is not yet a scene/focus model or input dispatch policy. On session pause, libinput is suspended before DRM is paused; on activation it is resumed before DRM generation reacquisition. A libinput resume failure marks the backend lifecycle Failed and requests shutdown. The standalone `--wayland-smoke` remains independent of libseat/libinput and advertises a capability-empty seat only. Automated CI can verify the integration compiles and tests; no real input device or VT-switch hardware test is implied.


### Libinput/seat implementation verification

The initial libinput and `wl_seat` increment is CI-verified on commit `421032cb9ec81d025e85399646e90f83564d2200`: [CI run 47757888876](https://github.com/zharia/orrery-window-manager/actions/runs/47757888876) passed Rust formatting, Clippy with warnings denied, all Rust workspace tests, compositor build, the native Wayland client smoke test, and the TypeScript build/typecheck/tests. The native client now binds `wl_seat` and asserts that its initial capabilities event is present and empty; this verifies the server does not claim input devices it has not routed. The input registry's three unit tests passed. The earlier Clippy compile failure in run `47757741905` exposed that libinput's inherent `Device::has_capability` expects the input-crate enum rather than Smithay's backend enum; commit `421032c` explicitly invokes Smithay's `Device` trait method, avoiding the type collision. This verifies software integration and protocol truthfulness, not real input hardware, event delivery, VT switching, or client focus.


## XDG toplevel scene lifecycle tracking (2026-12-07)

The compositor now retains a minimal scene record for each XDG toplevel root. `new_toplevel` registers the root as initially unmapped; `toplevel_destroyed` removes it. During `CompositorHandler::commit`, ORRERY reads the current `SurfaceAttributes.buffer` transition before calling Smithay's `on_commit_buffer_handler`, because that renderer helper consumes the buffer assignment while updating its `RendererSurfaceState`. A `NewBuffer` transition maps the tracked toplevel; `Removed` unmaps it; commits without a buffer transition do not change mapping. This is deliberately only lifecycle state: no workspace/context ownership, placement, focus, popup integration, buffer import into the compositor GLES renderer, damage scheduling, frame callbacks, or output presentation is implemented. The native C client now attaches an SHM buffer, explicitly detaches it with a null-buffer commit, then destroys the XDG toplevel. The smoke script requires created, mapped, unmapped and destroyed scene events in the server log.

Verification: [CI run 47758442328](https://github.com/zharia/orrery-window-manager/actions/runs/47758442328) **passed** on `3583d1baa4c232a69b392792de8d85a2b7504a70`: Rust formatting, Clippy with warnings denied, all Rust workspace tests, compositor build, native Wayland client smoke including the four scene lifecycle assertions, and TypeScript build/typecheck/tests. The previous run [47758300614](https://github.com/zharia/orrery-window-manager/actions/runs/47758300614) failed compilation because the `wayland_server::Resource` trait was not imported for diagnostic surface IDs; commit `3583d1b` adds the trait import. No real compositor presentation or hardware input/display test is implied.


## First Wayland client-content render path (2026-12-07)

The renderer now has a first end-to-end software path from mapped XDG surface trees to a generation-owned GBM output. WaylandServer::mapped_toplevels() returns a snapshot of mapped root surfaces. On a matching CRTC vblank, the DRM event handler asks the server for that snapshot and calls DrmResourceOwner::render_client_frame_for_crtc. Smithay's render_elements_from_surface_tree imports/updates client buffers through the compositor's existing on_commit_buffer_handler state; draw_render_elements composites the resulting surface-tree elements into the output's GLES frame, which is queued through the existing GbmBufferedSurface and exact pending-frame identity path. When the Wayland server is absent, --monitor-drm retains its diagnostic rendering behaviour.

This is deliberately a first rendering slice, not yet a complete compositor. All mapped toplevel roots currently use origin (0, 0), so multiple windows overlap; there is no workspace/context geometry, stacking policy, damage tracking, frame-callback scheduling, focus or input routing. Startup still queues the diagnostic frame before any client has mapped. Client content is queued on the next successfully completed output frame after mapping. Physical GPU/driver presentation remains unverified; CI must pass before this increment is marked verified.


Client-render CI verification: run [47804091667](https://github.com/zharia/orrery-window-manager/actions/runs/47804091667) **passed** on code commit `a94391b8f915068718111630cd5dda1a0a89c2db`. Rust formatting, Clippy with warnings denied, all Rust workspace tests, compositor build, native Wayland client smoke, and TypeScript build/typecheck/tests succeeded. The preceding run `47803849110` failed only at rustfmt; `a94391b` applied those exact corrections. This confirms compile/test verification only; physical GPU presentation is still untested.


## Frame callback presentation correlation (2026-12-07)

The Wayland server now extracts frame callbacks from the rendered surface trees and associates them with the queued GBM frame identifier. On the matching DRM completion event, the server sends wl_callback.done using a CLOCK_MONOTONIC millisecond timestamp. Callback lists are removed by exact frame ID; a different or unrelated vblank cannot complete them. This is the first presentation-correlated callback path. The callback capture/complete logic is software-implemented but awaits CI and physical presentation validation.


Frame-callback correction (2026-12-07): callback registration now validates the frame-ID uniqueness invariant *before* draining callback objects from Smithay's committed surface state. This prevents the duplicate-ID error path from consuming callbacks before returning failure. CI run [47804559187](https://github.com/zharia/orrery-window-manager/actions/runs/47804559187) failed only at rustfmt; formatting corrections were pushed in `abd0ff9` and `84b3fa8`, then the pre-consumption identity guard in `1a8665e`. The latest CI run [47805425967](https://github.com/zharia/orrery-window-manager/actions/runs/47805425967) is pending. The callback increment is not yet CI-verified.


Frame callback CI is now verified: [run 47805425967](https://github.com/zharia/orrery-window-manager/actions/runs/47805425967) passed on `1a8665e02b11b9cab57de01c1f8a0f7f9df9be59`, including Rust formatting, Clippy, workspace tests, compositor build, live Wayland smoke, and TypeScript build/typecheck/tests. The duplicate-frame-ID guard is checked before draining callback objects from Smithay's committed surface state. Physical GPU callback delivery remains untested.


Initial toplevel placement increment (2026-12-07): `SceneToplevel` now retains compositor-owned physical location. New roots receive a deterministic cascade position (48 px inset, 48 px offset per successive window, wrapping after five columns), and the mapped scene snapshot carries both `WlSurface` and location. Client render elements use this location rather than `(0, 0)`, so mapped roots no longer occupy the exact same origin. This is only provisional cascade placement; no configure-size negotiation, user-driven move/resize, workspace layout, output membership, stacking policy, or multi-output scene filtering exists. CI for the current code is pending.


Initial cascade placement software verification: [CI run 47806282965](https://github.com/zharia/orrery-window-manager/actions/runs/47806282965) **passed** on code commit `84a0e28b5e62e8f450ebc1200423b413e6291dd1`. Rust formatting, Clippy (`-D warnings`), workspace tests, compositor build, native Wayland client smoke and TypeScript checks succeeded. The preceding run `47806100014` caught a compile mismatch in callback traversal; `84a0e28` corrects it by passing `&MappedToplevel.surface`. Physical GPU rendering and actual visible cascade placement remain untested.


Cascade placement and callback traversal CI: [run 47806812109](https://github.com/zharia/orrery-window-manager/actions/runs/47806812109) **passed** on `4b4a7d35a05da7bb954016a5479eb7d891d4330b`. The cascade index is now monotonic across toplevel destruction (it is not derived from the current vector length), and the location helper saturates rather than overflowing for extreme indices. Unit tests cover deterministic column wrapping and saturation. The live Wayland smoke asserts the initial root is assigned `(48, 48)`. The preceding CI run `47806602585` failed only rustfmt; corrected in `4b4a7d3`. This verifies software behavior, not physical GPU placement.


## Client presentation continuity guard (2026-12-09)

The DRM surface-element cache now treats a non-empty render tree as last-known-good presentation state. When a mapped XDG root is rebuilt and Smithay returns an empty element list, ORRERY rejects that replacement, retains the prior visible elements, and leaves the cached surface revision unchanged so the import is retried on a subsequent dirty frame. A newly mapped root is not cached until it yields a non-empty tree. The root-unmap lifecycle still removes unmapped surfaces normally. This guards against a transient empty surface-tree reconstruction clearing a visible client to the compositor background. Unit tests cover empty replacement retention, successful replacement, and initial empty state. This is a targeted continuity fix, not proof that all physical flicker is resolved; KMS page-flip, GPU synchronization and driver-level faults remain separate acceptance concerns. CI and target-hardware verification are pending.
