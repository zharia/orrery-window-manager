//! Smithay Wayland protocol server bootstrap and reusable calloop registration.
//!
//! The server exposes compositor, subcompositor, SHM and XDG Shell globals.
//! Its sources can be registered into the DRM backend's event loop so protocol
//! dispatch and device/session events share one compositor-owned dispatch domain.

use std::{
    collections::{HashMap, HashSet},
    error::Error,
    ffi::OsStr,
    path::PathBuf,
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use crate::window_animation::WindowAnimation;
use orrery_compositor::origami::{
    FacetCoordinate, FacetPose, FoldTransition, OrigamiWorkspace, WorkspaceTopology,
};
use orrery_compositor::spatial::{SurfaceBindingId, SurfaceBindingRegistry};

use calloop::{
    generic::Generic,
    signals::{Signal, Signals},
    EventLoop, Interest, Mode as PollMode, PostAction,
};
use smithay::{
    backend::{
        input::{ButtonState, KeyState, Keycode},
        renderer::utils::{on_commit_buffer_handler, with_renderer_surface_state},
    },
    delegate_compositor, delegate_seat, delegate_shm, delegate_xdg_shell,
    desktop::{
        find_popup_root_surface, PopupKeyboardGrab, PopupKind, PopupManager, PopupPointerGrab,
        PopupUngrabStrategy,
    },
    input::{
        keyboard::{FilterResult, KeyboardHandle, XkbConfig},
        pointer::{ButtonEvent, CursorImageStatus, Focus, MotionEvent, PointerHandle},
        Seat, SeatHandler, SeatState,
    },
    output::{Mode, Output, PhysicalProperties, Scale, Subpixel},
    reexports::wayland_protocols::xdg::decoration::zv1::server::zxdg_toplevel_decoration_v1::Mode as XdgDecorationMode,
    reexports::wayland_server::{
        backend::{ClientData, ClientId, DisconnectReason},
        protocol::{wl_buffer, wl_callback, wl_seat, wl_surface::WlSurface},
        Client, Display, DisplayHandle, Resource,
    },
    utils::{Logical, Point, Serial, Transform, SERIAL_COUNTER},
    wayland::{
        buffer::BufferHandler,
        compositor::{
            get_parent, with_states, with_surface_tree_downward, BufferAssignment,
            CompositorClientState, CompositorHandler, CompositorState, SurfaceAttributes,
            TraversalAction,
        },
        output::OutputHandler,
        shell::xdg::{
            decoration::{XdgDecorationHandler, XdgDecorationState},
            PopupSurface, PositionerState, ToplevelSurface, XdgShellHandler, XdgShellState,
        },
        shm::{ShmHandler, ShmState},
        socket::ListeningSocketSource,
        xwayland_shell::{XWaylandShellHandler, XWaylandShellState},
    },
    xwayland::{
        xwm::{Reorder, ResizeEdge, WmWindowType, XwmId},
        X11Surface, X11Wm, XWayland, XWaylandClientData, XWaylandEvent, XwmHandler,
    },
};

/// Build a host Kitty client environment without leaking Nix's runtime
/// library path. Kitty is a host executable: it must resolve libEGL, GLVND,
/// NVIDIA's EGL ICD and all driver dependencies from the host loader paths.
/// Injecting even a filtered NVIDIA-only LD_LIBRARY_PATH can make GLVND load a
/// mixed host/Nix EGL stack; the compositor's Nix runtime path is not suitable
/// for this separate host process.
fn kitty_command(socket_name: &str, x_display: Option<u32>) -> Command {
    let mut command = Command::new("kitty");
    command
        // Capture the client's actual GL/EGL renderer and GLFW diagnostics in
        // the unified launch log. Mapping alone does not prove Kitty rendered.
        .arg("--debug-gl")
        .arg("--override")
        .arg("hide_window_decorations=yes")
        .env("WAYLAND_DISPLAY", socket_name)
        .env_remove("LIBGL_DRIVERS_PATH")
        .env_remove("GBM_BACKENDS_PATH")
        .env_remove("LD_LIBRARY_PATH")
        // Kitty is a host executable and uses the host graphics stack.
        // Let host GLVND select the vendor from the host default manifests;
        // never inject a compositor-specific vendor manifest into the client.
        .env_remove("__EGL_VENDOR_LIBRARY_FILENAMES")
        .env_remove("ORRERY_NVIDIA_EGL_RUNTIME_DIR");

    // Compositor-launched clients inherit the XWayland display reserved by the
    // compositor so legacy X11 tooling started alongside them resolves the same
    // X server. The number is published as soon as XWayland spawns (the X11
    // lock is already held) and withdrawn again if the service fails, so a
    // missing DISPLAY only ever means XWayland is disabled or unavailable.
    // Kitty itself prefers Wayland: WAYLAND_DISPLAY above wins and
    // DISPLAY only matters for its X11 fallback paths.
    if let Some(display) = x_display {
        command.env("DISPLAY", format!(":{display}"));
    } else {
        command.env_remove("DISPLAY");
    }

    // Protocol capture in the unified launch log (the actual
    // wl_keyboard.enter/key messages — a compositor-side call to
    // KeyboardHandle::input is not proof the client received them) is
    // opt-in: WAYLAND_DEBUG propagates into every process spawned inside
    // Kitty's terminals, so it stays off unless ORRERY_WAYLAND_DEBUG=1
    // requests it. An inherited WAYLAND_DEBUG is removed either way.
    if std::env::var("ORRERY_WAYLAND_DEBUG").as_deref() == Ok("1") {
        command.env("WAYLAND_DEBUG", "client");
    } else {
        command.env_remove("WAYLAND_DEBUG");
    }

    command
}

/// How strongly the operator requires XWayland for this compositor run.
///
/// XWayland is optional by default: a host without the `Xwayland` binary must
/// still start the native Wayland compositor. `ORRERY_XWAYLAND=required` turns
/// the same absence into a startup failure with an actionable message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum XwaylandRequirement {
    Optional,
    Required,
    Disabled,
}

impl XwaylandRequirement {
    /// Parse `ORRERY_XWAYLAND`. An unset value means optional; an unknown value
    /// is a configuration error rather than a silent default.
    pub fn from_env_value(value: Option<&str>) -> Result<Self, String> {
        match value.map(str::trim) {
            None | Some("") | Some("optional") => Ok(Self::Optional),
            Some("required") => Ok(Self::Required),
            Some("disabled") => Ok(Self::Disabled),
            Some(other) => Err(format!(
                "invalid ORRERY_XWAYLAND value {other:?}; expected optional, required or disabled"
            )),
        }
    }

    pub fn from_environment() -> Result<Self, String> {
        let value = std::env::var_os("ORRERY_XWAYLAND");
        Self::from_env_value(value.as_deref().and_then(OsStr::to_str))
    }
}

/// Locate the host `Xwayland` executable on a PATH value without executing it.
///
/// This exists so a missing binary is reported as a compatibility decision
/// (optional warning versus required failure) instead of an opaque spawn error.
pub fn find_xwayland_binary(path: Option<&OsStr>) -> Option<PathBuf> {
    let path = path?;
    std::env::split_paths(path).find_map(|directory| {
        let candidate = directory.join("Xwayland");
        candidate.is_file().then_some(candidate)
    })
}

/// Runtime XWayland compatibility state, recorded for the run report.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum XwaylandStatus {
    /// XWayland was explicitly disabled by configuration.
    Disabled,
    /// No usable host `Xwayland` binary; native Wayland remains available.
    Unavailable { reason: String },
    /// The XWayland process was started and is awaiting its readiness event.
    Starting,
    /// XWayland is ready and the X11 window manager owns the display.
    Ready { display: u32 },
    /// XWayland started but failed afterwards; see the reason.
    Failed { reason: String },
}

impl XwaylandStatus {
    pub fn describe(&self) -> String {
        match self {
            Self::Disabled => "disabled".to_owned(),
            Self::Unavailable { reason } => format!("unavailable: {reason}"),
            Self::Starting => "starting".to_owned(),
            Self::Ready { display } => format!("ready DISPLAY=:{display}"),
            Self::Failed { reason } => format!("failed: {reason}"),
        }
    }
}

#[derive(Default)]
struct WaylandClientState {
    compositor: CompositorClientState,
}

/// X11 map notifications and xwayland-shell surface association are delivered
/// independently. Keep the XWM's actual map lifecycle rather than treating
/// the presence of an associated wl_surface as proof that the X11 window mapped.
/// X11 override-redirect visibility is governed by XWM MapNotify/UnmapNotify.
/// A wl_surface buffer commit must not promote a popup into a keyboard-focused
/// toplevel.
fn x11_surface_commit_owns_mapping(is_root_surface: bool, is_override_redirect: bool) -> bool {
    is_root_surface && !is_override_redirect
}

/// Decide whether a later override-redirect lifecycle callback handle may
/// replace the retained handle for the same X11 window.
///
/// Lifecycle callbacks can carry a handle without a resolvable
/// `wl_surface` (for example an UnmapNotify). Such a handle must not
/// replace a previously associated handle.
fn should_replace_override_redirect_handle(
    incoming_has_surface: bool,
    existing_has_surface: bool,
) -> bool {
    incoming_has_surface || !existing_has_surface
}

/// A scene entry may hold keyboard focus only if it is mapped, has finished
/// its animation, and is not an XWayland override-redirect popup.
fn scene_entry_holds_keyboard_focus(
    mapped: bool,
    animation_active: bool,
    is_override_redirect: bool,
) -> bool {
    mapped && !animation_active && !is_override_redirect
}

/// Pointer activation may focus ordinary toplevels, but must not transfer
/// keyboard focus to an XWayland override-redirect popup.
fn pointer_press_changes_keyboard_focus(is_override_redirect: bool) -> bool {
    !is_override_redirect
}

/// Translate X11 geometry into compositor scene coordinates using the offset
/// between a transient parent's X11 origin and its compositor-owned scene
/// origin. Without a resolvable parent, retain the X11 root coordinates.
fn x11_surface_location(
    parent: Option<((i32, i32), (i32, i32))>,
    geometry_location: (i32, i32),
) -> (i32, i32) {
    parent
        .map(|(scene_location, x11_location)| {
            (
                scene_location
                    .0
                    .saturating_add(geometry_location.0.saturating_sub(x11_location.0)),
                scene_location
                    .1
                    .saturating_add(geometry_location.1.saturating_sub(x11_location.1)),
            )
        })
        .unwrap_or(geometry_location)
}

/// X11 geometry containment for override-redirect popup hit-testing before
/// the first Wayland buffer commit, when the Wayland surface size is not
/// yet available.
fn x11_geometry_contains_point(
    left: f64,
    top: f64,
    width: f64,
    height: f64,
    location: Point<f64, Logical>,
) -> bool {
    let right = left + width;
    let bottom = top + height;
    location.x >= left && location.x < right && location.y >= top && location.y < bottom
}

#[derive(Default)]
struct X11WindowMapState {
    mapped_windows: HashSet<u32>,
}

impl X11WindowMapState {
    fn set_mapped(&mut self, window_id: u32, mapped: bool) {
        if mapped {
            self.mapped_windows.insert(window_id);
        } else {
            self.mapped_windows.remove(&window_id);
        }
    }

    fn is_mapped(&self, window_id: u32) -> bool {
        self.mapped_windows.contains(&window_id)
    }

    fn remove(&mut self, window_id: u32) {
        self.mapped_windows.remove(&window_id);
    }
}

impl ClientData for WaylandClientState {
    fn initialized(&self, client_id: ClientId) {
        println!("Wayland client initialised: {client_id:?}");
    }

    fn disconnected(&self, client_id: ClientId, reason: DisconnectReason) {
        println!("Wayland client disconnected: {client_id:?}: {reason:?}");
    }
}

/// Return true only for the initial key-down edge of a shortcut.
fn is_first_shortcut_press(
    consumed: &HashSet<Keycode>,
    keycode: Keycode,
    key_state: KeyState,
) -> bool {
    key_state == KeyState::Pressed && !consumed.contains(&keycode)
}

/// Track compositor-owned shortcut keys so clients receive neither edge.
fn intercept_shortcut_key(
    consumed: &mut HashSet<Keycode>,
    alt_pressed: bool,
    super_pressed: bool,
    shift_pressed: bool,
    keycode: Keycode,
    key_state: KeyState,
) -> bool {
    let raw = keycode.raw();
    // Libinput's Smithay backend converts evdev keycodes to XKB by adding 8.
    let alt_shortcut_key = matches!(raw, 70 | 111 | 113 | 114 | 116);
    let super_shortcut_key = matches!(raw, 36 | 41 | 111 | 113 | 114 | 116);
    match key_state {
        KeyState::Pressed => {
            let shutdown_shortcut_key = raw == 24 && super_pressed && shift_pressed;
            let intercept = (alt_shortcut_key && alt_pressed)
                || (super_shortcut_key && super_pressed)
                || shutdown_shortcut_key;
            if intercept {
                consumed.insert(keycode);
            }
            intercept
        }
        KeyState::Released => consumed.remove(&keycode),
    }
}

/// Resolve a live surface to its root with a defensive depth bound.
fn root_surface(surface: &WlSurface) -> Option<WlSurface> {
    let mut root = surface.clone();
    for _ in 0..256 {
        match get_parent(&root) {
            Some(parent) => root = parent,
            None => return Some(root),
        }
    }
    None
}

fn logical_output_size(mode: Mode, scale: Scale, transform: Transform) -> Option<(i32, i32)> {
    let scale = match scale {
        Scale::Integer(value) => f64::from(value),
        Scale::Fractional(value) => value,
        Scale::Custom { fractional, .. } => fractional,
    };
    if !scale.is_finite() || scale <= 0.0 {
        return None;
    }
    let (width, height) = if matches!(
        transform,
        Transform::_90 | Transform::_270 | Transform::Flipped90 | Transform::Flipped270
    ) {
        (mode.size.h, mode.size.w)
    } else {
        (mode.size.w, mode.size.h)
    };
    let width = (f64::from(width) / scale).floor();
    let height = (f64::from(height) / scale).floor();
    if !width.is_finite()
        || !height.is_finite()
        || width < 1.0
        || height < 1.0
        || width > f64::from(i32::MAX)
        || height > f64::from(i32::MAX)
    {
        return None;
    }
    Some((width as i32, height as i32))
}

fn initial_toplevel_size(mode: Mode, scale: Scale, transform: Transform) -> Option<(i32, i32)> {
    let (width, height) = logical_output_size(mode, scale, transform)?;

    // The initial suggestion occupies 80% of the output's logical extent,
    // leaving room for the provisional cascade and visible output margins.
    Some((
        ((i64::from(width) * 4) / 5) as i32,
        ((i64::from(height) * 4) / 5) as i32,
    ))
}

fn bounded_toplevel_location(
    index: usize,
    output_size: (i32, i32),
    window_size: (i32, i32),
) -> (i32, i32) {
    let cascade = initial_toplevel_location(index);
    let max_x = output_size
        .0
        .saturating_sub(window_size.0)
        .saturating_sub(48)
        .max(48);
    let max_y = output_size
        .1
        .saturating_sub(window_size.1)
        .saturating_sub(48)
        .max(48);
    (cascade.0.min(max_x), cascade.1.min(max_y))
}

fn initial_toplevel_location(index: usize) -> (i32, i32) {
    let column = (index % 5) as i32;
    let row = i32::try_from(index / 5).unwrap_or(i32::MAX / 48);
    (48 + column * 48, row.saturating_mul(48).saturating_add(48))
}

struct SceneToplevel {
    surface: WlSurface,
    binding_id: SurfaceBindingId,
    location: (i32, i32),
    mapped: bool,
    /// Monotonic root-surface commit revision; scopes the captured logical size.
    surface_revision: u64,
    animation: WindowAnimation,
    facet_coordinate: FacetCoordinate,
    destroyed: bool,
}

/// A render snapshot may contain either its registered root surface or an
/// XDG popup descended from that root. Popup snapshots deliberately inherit
/// the root binding; validate the ancestry rather than requiring surface
/// identity equality.
fn surface_matches_binding<S: PartialEq>(
    bound_root: &S,
    rendered_surface: &S,
    popup_root: Option<&S>,
) -> bool {
    bound_root == rendered_surface || popup_root.is_some_and(|root| root == bound_root)
}

/// Mapped XDG toplevel and its compositor-owned physical position.
#[derive(Clone)]
pub struct MappedToplevel {
    pub surface: WlSurface,
    /// Generation-scoped identity used to join this native surface to the scene projection.
    pub binding_id: SurfaceBindingId,
    pub location: (i32, i32),
    /// Snapshot of independent workspace fold and camera presentation state.
    pub workspace_pose: (f64, f64, f64, f64),
    /// Canonical rigid facet frame and dimensions used by rendering and input.
    pub facet_pose: FacetPose,
    pub facet_size: (f64, f64),
    /// Root toplevel centre shared by its popup descendants. Keeping one
    /// anchor prevents each popup from independently recentering the facet.
    pub facet_anchor: Option<(f64, f64)>,
    /// Pending scene-snapshot input; not yet consumed by render scheduling.
    #[allow(dead_code)]
    pub surface_size: Option<(i32, i32)>,
    /// Pending scene-snapshot input; not yet consumed by render scheduling.
    /// Origin may be negative when child surfaces extend above/left of root.
    #[allow(dead_code)]
    pub surface_tree_bounds: Option<(i32, i32, i32, i32)>,
    /// Root and descendant commit revision; pair with captured geometry fields.
    #[allow(dead_code)]
    pub surface_revision: u64,
    pub opacity: f32,
    pub closing: bool,
}

pub struct WaylandState {
    compositor: CompositorState,
    xdg_shell: XdgShellState,
    _xdg_decoration: XdgDecorationState,
    shm: ShmState,
    /// Smithay-owned xdg_popup tree and popup lifecycle.
    popup_manager: PopupManager,
    /// The single XWayland shell state. The XWM resolves `WL_SURFACE_SERIAL`
    /// through this same instance, so it must never be duplicated.
    xwayland_shell: XWaylandShellState,
    /// The active X11 window manager, installed once XWayland reports ready.
    xwm: Option<X11Wm>,
    /// XWayland display number, reserved at spawn and exported to
    /// compositor-launched clients as `DISPLAY`; withdrawn when the service
    /// fails, is disabled or is unavailable.
    x_display_number: Option<u32>,
    xwayland_status: XwaylandStatus,
    display_handle: DisplayHandle,
    socket_name: String,
    outputs: Vec<Output>,
    scene_toplevels: Vec<SceneToplevel>,
    origami_workspace: OrigamiWorkspace,
    /// Active compositor-clocked fold interpolation; independent of camera state.
    fold_transition: Option<(FoldTransition, Instant)>,
    /// X11 toplevel handles keyed through their associated Wayland root surface.
    x11_toplevels: Vec<X11Surface>,
    /// Override-redirect X11 popups, retained for geometry-based input before first buffer.
    x11_override_redirect_surfaces: Vec<X11Surface>,
    /// Parent X11 toplevel captured when an override-redirect popup maps. The
    /// active implicit grab identifies the owner even when WM_TRANSIENT_FOR is absent.
    x11_override_redirect_parents: HashMap<u32, u32>,
    /// Actual XWM map notifications, independent of wl_surface association order.
    x11_window_map_state: X11WindowMapState,
    surface_bindings: SurfaceBindingRegistry<WlSurface>,
    frame_callbacks: HashMap<u64, Vec<wl_callback::WlCallback>>,
    next_toplevel_index: usize,
    seat_state: SeatState<Self>,
    seat: Seat<Self>,
    keyboard: Option<KeyboardHandle<Self>>,
    pointer: Option<PointerHandle<Self>>,
    pointer_location: Point<f64, Logical>,
    /// Last hardware pointer timestamp, reused for lifecycle-driven focus refreshes.
    pointer_time: u32,
    /// Active middle-button drag; the compositor owns top-level placement.
    move_drag: Option<(WlSurface, Point<f64, Logical>)>,
    /// Tracks physical Alt state for the minimal Alt+F4/window-resize bindings.
    left_alt_pressed: bool,
    right_alt_pressed: bool,
    /// Tracks both Super keys for compositor-owned bindings.
    left_super_pressed: bool,
    right_super_pressed: bool,
    /// Tracks both Shift keys for the Super+Shift+Q compositor exit binding.
    left_shift_pressed: bool,
    right_shift_pressed: bool,
    /// A Super+left press was consumed as a compositor-side move; the matching
    /// release must be consumed too instead of reaching the client.
    super_move_active: bool,
    /// Shortcut key presses consumed by the compositor; retain until matching release.
    consumed_shortcut_keys: HashSet<Keycode>,
    shutdown_requested: bool,
    shutdown_complete: bool,
    dispatch_error: Option<String>,
    render_requested: bool,
    diagnostic_key_events: u64,
    diagnostic_forwarded_keys: u64,
    diagnostic_intercepted_keys: u64,
    diagnostic_unavailable_keys: u64,
}

/// One advertised KMS output: name, mode, and the EDID `(make, model)`
/// identity when a blob was read.
pub type OutputDescriptor = (String, Mode, Option<(String, String)>);

impl WaylandState {
    /// Reserve the next deterministic scene position for a new root surface.
    fn place_toplevel_location(&mut self) -> (i32, i32) {
        let index = self.next_toplevel_index;
        self.next_toplevel_index = self.next_toplevel_index.saturating_add(1);
        let output_geometry = self.outputs.first().and_then(|output| {
            let mode = output.current_mode()?;
            let logical_size =
                logical_output_size(mode, output.current_scale(), output.current_transform())?;
            let suggested_size =
                initial_toplevel_size(mode, output.current_scale(), output.current_transform())?;
            Some((logical_size, suggested_size))
        });
        output_geometry.map_or_else(
            || initial_toplevel_location(index),
            |(output_size, window_size)| bounded_toplevel_location(index, output_size, window_size),
        )
    }

    /// Register a root surface in the scene exactly once. Used by both XDG
    /// toplevels and XWayland-associated X11 windows so the renderer, focus and
    /// stacking policy treat them identically.
    fn register_scene_toplevel(&mut self, wl_surface: WlSurface) -> Result<bool, String> {
        if self
            .scene_toplevels
            .iter()
            .any(|toplevel| toplevel.surface == wl_surface)
        {
            return Ok(false);
        }
        let facet_coordinate =
            WorkspaceTopology::coordinate_for_index(self.next_toplevel_index as u64);
        let location = self.place_toplevel_location();
        let binding_id = self
            .surface_bindings
            .register(wl_surface.clone())
            .ok_or_else(|| "surface binding sequence exhausted".to_owned())?;
        self.scene_toplevels.push(SceneToplevel {
            surface: wl_surface.clone(),
            binding_id,
            location,
            mapped: false,
            surface_revision: 0,
            animation: WindowAnimation::visible(),
            facet_coordinate,
            destroyed: false,
        });
        self.render_requested = true;
        println!(
            "Scene toplevel created: {:?} location={location:?}",
            wl_surface.id()
        );
        Ok(true)
    }

    /// Record an XWayland lifecycle failure. A required XWayland configuration
    /// stops the compositor with an actionable message; the optional default
    /// keeps native Wayland running and only degrades compatibility.
    fn fail_xwayland(&mut self, reason: String, requirement: XwaylandRequirement) {
        // The X display is no longer usable; stop exporting it so clients
        // launched after a failure never inherit a dead DISPLAY.
        self.x_display_number = None;
        if requirement == XwaylandRequirement::Required {
            let message = format!(
                "{reason}; ORRERY_XWAYLAND=required, so native Wayland startup is refused. \
                 Install the host Xwayland binary so `Xwayland` resolves on PATH, \
                 or unset ORRERY_XWAYLAND to run without X11 compatibility."
            );
            eprintln!("{message}");
            self.xwayland_status = XwaylandStatus::Failed {
                reason: reason.clone(),
            };
            self.dispatch_error = Some(message);
            self.shutdown_requested = true;
            self.shutdown_complete = true;
        } else {
            println!("XWayland compatibility degraded: {reason}");
            self.xwayland_status = XwaylandStatus::Failed { reason };
        }
    }

    /// Project a stable facet into output coordinates. The same result is used by
    /// rendering and pointer hit-testing; client surface extents remain untouched.
    fn projected_location(&self, toplevel: &SceneToplevel) -> (i32, i32) {
        let output_size = self
            .outputs
            .first()
            .and_then(|output| {
                let mode = output.current_mode()?;
                logical_output_size(mode, output.current_scale(), output.current_transform())
            })
            .unwrap_or((1920, 1080));
        let window_size =
            with_renderer_surface_state(&toplevel.surface, |state| state.surface_size())
                .flatten()
                .map(|size| (size.w, size.h))
                .unwrap_or((output_size.0 * 4 / 5, output_size.1 * 4 / 5));
        self.origami_workspace.project_window_at(
            toplevel.facet_coordinate,
            toplevel.location,
            window_size,
            output_size,
        )
    }

    /// Keep keyboard focus on a mapped toplevel after unmap or destruction.
    /// If the current focus is no longer eligible, fall back to the topmost
    /// mapped toplevel; an empty scene receives no keyboard focus.
    fn repair_keyboard_focus(&mut self) {
        let focused_is_mapped = self
            .keyboard
            .as_ref()
            .and_then(|keyboard| keyboard.current_focus())
            .is_some_and(|focused| {
                self.scene_toplevels.iter().any(|window| {
                    window.surface == focused
                        && scene_entry_holds_keyboard_focus(
                            window.mapped,
                            window.animation.is_active(),
                            self.is_x11_override_redirect_surface(&window.surface),
                        )
                })
            });
        if focused_is_mapped {
            return;
        }

        let next_focus = self
            .scene_toplevels
            .iter()
            .rev()
            .find(|window| {
                scene_entry_holds_keyboard_focus(
                    window.mapped,
                    window.animation.is_active(),
                    self.is_x11_override_redirect_surface(&window.surface),
                )
            })
            .map(|window| window.surface.clone());
        if let Some(keyboard) = self.keyboard.clone() {
            println!(
                "Keyboard focus repaired: target={:?}",
                next_focus.as_ref().map(|surface| surface.id())
            );
            keyboard.set_focus(self, next_focus, SERIAL_COUNTER.next_serial());
        }
    }
}

impl CompositorHandler for WaylandState {
    fn compositor_state(&mut self) -> &mut CompositorState {
        &mut self.compositor
    }

    fn client_compositor_state<'a>(&self, client: &'a Client) -> &'a CompositorClientState {
        // Compositor clients carry WaylandClientState; the XWayland server
        // client is inserted by Smithay with XWaylandClientData instead.
        if let Some(state) = client.get_data::<WaylandClientState>() {
            return &state.compositor;
        }
        &client
            .get_data::<XWaylandClientData>()
            .expect("client carries compositor client state")
            .compositor_state
    }

    fn commit(&mut self, surface: &WlSurface) {
        self.render_requested = true;
        // Read the buffer transition before Smithay's renderer helper consumes
        // it. Only registered XDG toplevel roots participate in scene mapping.
        let buffer_update = with_states(surface, |states| {
            let mut attributes = states.cached_state.get::<SurfaceAttributes>();
            match attributes.current().buffer.as_ref() {
                Some(BufferAssignment::NewBuffer(_)) => Some(true),
                Some(BufferAssignment::Removed) => Some(false),
                None => None,
            }
        });

        // XDG popup initial configure is issued on its first wl_surface
        // commit, not in new_popup(). Smithay deliberately leaves this policy
        // to the compositor so the initial empty commit can complete the
        // configure/ack/buffer sequence required by xdg-shell.
        if let Some(PopupKind::Xdg(popup)) = self.popup_manager.find_popup(surface) {
            if !popup.is_initial_configure_sent() {
                if let Err(error) = popup.send_configure() {
                    eprintln!(
                        "Could not send initial xdg_popup configure: surface={:?} error={error}",
                        surface.id()
                    );
                } else {
                    println!(
                        "Scene xdg_popup initial configure sent: surface={:?}",
                        surface.id()
                    );
                }
            }
        }

        // Keep Smithay's popup tree in sync with xdg_surface commits before
        // taking scene snapshots or asking the renderer to import buffers.
        self.popup_manager.commit(surface);
        self.popup_manager.cleanup();

        // Let Smithay validate and track attached wl_buffer objects. The DRM
        // backend imports committed surface trees when constructing GLES elements.
        on_commit_buffer_handler::<Self>(surface);

        // Chromium's toolbar menu is an X11 override-redirect surface. Record
        // its actual Wayland buffer lifecycle separately from X11 MapNotify:
        // a mapped X window is not necessarily a committed/renderable surface.
        let x11_override_redirect_window = self
            .x11_override_redirect_surfaces
            .iter()
            .find(|window| window.wl_surface().as_ref() == Some(surface))
            .map(X11Surface::window_id);
        if let Some(window_id) = x11_override_redirect_window {
            let surface_size =
                with_renderer_surface_state(surface, |state| state.surface_size()).flatten();
            println!(
                "XWayland override-redirect surface commit: window={window_id:?} surface={:?} buffer_update={buffer_update:?} surface_size={surface_size:?}",
                surface.id()
            );
        }

        // Popup commits invalidate the owning toplevel's cached scene revision.
        if let Some(popup) = self.popup_manager.find_popup(surface) {
            if buffer_update == Some(true) {
                println!(
                    "Scene xdg_popup committed: surface={:?} popup_size={:?}",
                    surface.id(),
                    with_renderer_surface_state(surface, |state| state.surface_size())
                        .flatten()
                        .map(|size| (size.w, size.h))
                );
            }
            if let Ok(root) = find_popup_root_surface(&popup) {
                if let Some(toplevel) = self
                    .scene_toplevels
                    .iter_mut()
                    .find(|toplevel| toplevel.surface == root)
                {
                    toplevel.surface_revision = toplevel.surface_revision.saturating_add(1);
                }
            }
        }

        let mut mapping_changed = false;
        if let Some(root) = root_surface(surface) {
            if let Some(toplevel) = self
                .scene_toplevels
                .iter_mut()
                .find(|toplevel| toplevel.surface == root)
            {
                // Once a client unmaps or is destroyed, freeze the last imported
                // render tree. The renderer-owned textures remain valid for the
                // short exit transition; never re-import a detached client buffer.
                let begins_exit = root == *surface && buffer_update == Some(false);
                let reverses_exit = root == *surface && buffer_update == Some(true);
                if (!toplevel.animation.is_exiting() || reverses_exit) && !begins_exit {
                    toplevel.surface_revision = toplevel.surface_revision.saturating_add(1);
                }
                // X11 override-redirect mapping is owned by XWM MapNotify /
                // UnmapNotify, not by wl_surface buffer attachment. Treating
                // its first buffer commit as a normal toplevel map invokes
                // keyboard-focus repair and steals focus from the X11 owner;
                // Chromium then dismisses the menu it has just opened.
                if x11_surface_commit_owns_mapping(
                    root == *surface,
                    x11_override_redirect_window.is_some(),
                ) {
                    if let Some(mapped) = buffer_update {
                        if toplevel.mapped != mapped {
                            toplevel.mapped = mapped;
                            if mapped {
                                let now = Instant::now();
                                if toplevel.animation.is_exiting() {
                                    toplevel.animation.transition_to(1.0, now);
                                } else {
                                    toplevel.animation = WindowAnimation::entering(now);
                                }
                            } else {
                                toplevel.animation.transition_to(0.0, Instant::now());
                            }
                            println!(
                                "Scene toplevel {}: {:?}",
                                if mapped { "mapped" } else { "unmapped" },
                                surface.id()
                            );
                            mapping_changed = true;
                        }
                    }
                }
            }
        }

        // Preserve valid focus, or select the topmost mapped client if the
        // focused surface was unmapped. Pointer clicks handle ordinary changes.
        if mapping_changed {
            self.repair_keyboard_focus();
        }
    }
}

impl SeatHandler for WaylandState {
    type KeyboardFocus = WlSurface;
    type PointerFocus = WlSurface;
    type TouchFocus = WlSurface;

    fn seat_state(&mut self) -> &mut SeatState<Self> {
        &mut self.seat_state
    }

    fn focus_changed(&mut self, _seat: &Seat<Self>, focused: Option<&WlSurface>) {
        println!(
            "Wayland keyboard focus changed: surface={:?}",
            focused.map(Resource::id)
        );
    }

    fn cursor_image(&mut self, _seat: &Seat<Self>, _image: CursorImageStatus) {}
}

impl OutputHandler for WaylandState {}

/// ORRERY owns window presentation and therefore requires undecorated client
/// surfaces. Negotiate server-side mode so clients do not draw their own
/// title bars and controls; ORRERY deliberately draws no replacement chrome.
impl XdgDecorationHandler for WaylandState {
    fn new_decoration(&mut self, toplevel: ToplevelSurface) {
        toplevel.with_pending_state(|pending| {
            pending.decoration_mode = Some(XdgDecorationMode::ServerSide);
        });
        toplevel.send_configure();
    }

    fn request_mode(&mut self, toplevel: ToplevelSurface, _mode: XdgDecorationMode) {
        toplevel.with_pending_state(|pending| {
            pending.decoration_mode = Some(XdgDecorationMode::ServerSide);
        });
        toplevel.send_configure();
    }

    fn unset_mode(&mut self, toplevel: ToplevelSurface) {
        toplevel.with_pending_state(|pending| {
            pending.decoration_mode = Some(XdgDecorationMode::ServerSide);
        });
        toplevel.send_configure();
    }
}

impl BufferHandler for WaylandState {
    fn buffer_destroyed(&mut self, _buffer: &wl_buffer::WlBuffer) {
        // No renderer resources are attached to client buffers yet.
    }
}

impl ShmHandler for WaylandState {
    fn shm_state(&self) -> &ShmState {
        &self.shm
    }
}

impl XdgShellHandler for WaylandState {
    fn xdg_shell_state(&mut self) -> &mut XdgShellState {
        &mut self.xdg_shell
    }

    fn new_toplevel(&mut self, surface: ToplevelSurface) {
        self.render_requested = true;
        let wl_surface = surface.wl_surface().clone();
        // A temporary deterministic cascade keeps new roots distinguishable
        // until workspace layout and interactive placement are implemented.
        self.register_scene_toplevel(wl_surface)
            .expect("surface binding sequence exhausted");

        // Suggest a logical client size derived from the active output mode,
        // transform and scale. The client remains free to choose its actual
        // buffer size; mapping is still driven by its first non-null commit.
        if let Some(output) = self.outputs.first() {
            if let Some(mode) = output.current_mode() {
                if let Some((width, height)) =
                    initial_toplevel_size(mode, output.current_scale(), output.current_transform())
                {
                    surface.with_pending_state(|pending| {
                        pending.size = Some((width, height).into());
                    });
                    println!(
                        "Scene toplevel configure size: {:?} logical",
                        (width, height)
                    );
                }
            }
        }
        surface.send_configure();
    }

    fn toplevel_destroyed(&mut self, surface: ToplevelSurface) {
        self.render_requested = true;
        let wl_surface = surface.wl_surface().clone();
        let index = self
            .scene_toplevels
            .iter()
            .position(|toplevel| toplevel.surface == wl_surface);
        if let Some(index) = index {
            let (was_mapped, remove_now) = {
                let toplevel = &mut self.scene_toplevels[index];
                let was_mapped = toplevel.mapped;
                toplevel.destroyed = true;
                if was_mapped || toplevel.animation.is_active() {
                    toplevel.mapped = false;
                    if !toplevel.animation.is_exiting() {
                        toplevel.animation.transition_to(0.0, Instant::now());
                    }
                    (was_mapped, false)
                } else {
                    (was_mapped, true)
                }
            };
            if remove_now {
                let entry = self.scene_toplevels.remove(index);
                let removed = self.surface_bindings.remove(entry.binding_id);
                debug_assert!(removed.is_some());
            }
            if self
                .move_drag
                .as_ref()
                .is_some_and(|(dragged, _)| dragged == &wl_surface)
            {
                self.move_drag = None;
            }
            self.render_requested = true;
            println!(
                "Scene toplevel destroyed: {:?}, was_mapped={was_mapped}; retaining last GPU presentation for exit transition when available",
                wl_surface.id()
            );
            self.repair_keyboard_focus();
        }
    }

    fn new_popup(&mut self, surface: PopupSurface, _positioner: PositionerState) {
        // Smithay sends the initial xdg_surface.configure from its surface
        // commit path. Match the 0.4.4 reference compositor: track the popup
        // here, but do not send an early configure from this callback.
        if let Err(error) = self.popup_manager.track_popup(surface.into()) {
            eprintln!("Could not track xdg_popup: {error}");
            return;
        }
        self.render_requested = true;
    }

    fn grab(&mut self, surface: PopupSurface, seat_resource: wl_seat::WlSeat, serial: Serial) {
        let Some(seat) = Seat::<Self>::from_resource(&seat_resource) else {
            return;
        };
        let popup = PopupKind::Xdg(surface);
        let Some(root) = find_popup_root_surface(&popup).ok() else {
            return;
        };

        let Ok(mut grab) = self.popup_manager.grab_popup(root, popup, &seat, serial) else {
            return;
        };

        if let Some(keyboard) = seat.get_keyboard() {
            if keyboard.is_grabbed()
                && !(keyboard.has_grab(serial)
                    || keyboard.has_grab(grab.previous_serial().unwrap_or(serial)))
            {
                grab.ungrab(PopupUngrabStrategy::All);
                return;
            }
            keyboard.set_focus(self, grab.current_grab(), serial);
            keyboard.set_grab(self, PopupKeyboardGrab::new(&grab), serial);
        }

        if let Some(pointer) = seat.get_pointer() {
            if pointer.is_grabbed()
                && !(pointer.has_grab(serial)
                    || pointer.has_grab(grab.previous_serial().unwrap_or_else(|| grab.serial())))
            {
                grab.ungrab(PopupUngrabStrategy::All);
                return;
            }
            pointer.set_grab(self, PopupPointerGrab::new(&grab), serial, Focus::Keep);
        }
        self.render_requested = true;
    }

    fn reposition_request(
        &mut self,
        surface: PopupSurface,
        positioner: PositionerState,
        token: u32,
    ) {
        surface.with_pending_state(|state| {
            state.geometry = positioner.get_geometry();
            state.positioner = positioner;
        });
        surface.send_repositioned(token);
        self.render_requested = true;
    }
}

impl AsMut<CompositorState> for WaylandState {
    fn as_mut(&mut self) -> &mut CompositorState {
        &mut self.compositor
    }
}

delegate_compositor!(WaylandState);
delegate_seat!(WaylandState);
smithay::delegate_output!(WaylandState);
delegate_shm!(WaylandState);
delegate_xdg_shell!(WaylandState);
smithay::delegate_xdg_decoration!(WaylandState);
smithay::delegate_xwayland_shell!(WaylandState);

impl WaylandState {
    /// Apply an X11 map/unmap transition to the shared scene lifecycle.
    ///
    /// X11 windows and XDG toplevels are the same scene citizens: mapping only
    /// changes the scene entry, focus and repaint, never the presentation path.
    /// Keep the newest X11Surface handle for override-redirect windows.
    ///
    /// XWM may announce a window before its xwayland-shell surface association.
    /// The handle retained by new_override_redirect_window can therefore lack
    /// the wl_surface permanently; replace it when later lifecycle callbacks
    /// provide the associated handle, otherwise geometry hit-testing can never
    /// resolve the popup to a Wayland surface.
    fn retain_override_redirect_surface(&mut self, window: &X11Surface) {
        if !window.is_override_redirect() {
            return;
        }
        if let Some(existing) = self
            .x11_override_redirect_surfaces
            .iter_mut()
            .find(|existing| existing.window_id() == window.window_id())
        {
            // XWM lifecycle callbacks can carry a handle without the
            // xwayland-shell association. Never let such a handle replace the
            // associated handle already retained for this X11 window.
            if should_replace_override_redirect_handle(
                window.wl_surface().is_some(),
                existing.wl_surface().is_some(),
            ) {
                *existing = window.clone();
            }
        } else {
            self.x11_override_redirect_surfaces.push(window.clone());
        }
    }

    fn is_x11_override_redirect_surface(&self, surface: &WlSurface) -> bool {
        self.x11_override_redirect_surfaces
            .iter()
            .any(|window| window.wl_surface().as_ref() == Some(surface))
    }

    /// Translate a transient popup's X11 position into compositor scene space.
    /// The X11 parent may have been repositioned by the compositor, so apply
    /// the difference between the parent's X11 and scene origins.
    fn x11_surface_location(
        &self,
        window: &X11Surface,
        geometry_location: (i32, i32),
    ) -> (i32, i32) {
        let parent_id = self
            .x11_override_redirect_parents
            .get(&window.window_id())
            .copied()
            .or_else(|| window.is_transient_for());
        let parent = parent_id.and_then(|parent_id| {
            let parent = self
                .x11_toplevels
                .iter()
                .find(|parent| parent.window_id() == parent_id)?;
            let parent_surface = parent.wl_surface()?;
            let scene_location = self
                .scene_toplevels
                .iter()
                .find(|entry| entry.surface == parent_surface)?
                .location;
            let parent_geometry = parent.geometry();
            Some((
                scene_location,
                (parent_geometry.loc.x, parent_geometry.loc.y),
            ))
        });
        x11_surface_location(parent, geometry_location)
    }

    /// Keep XWayland's own root-coordinate model aligned with compositor-owned
    /// placement. Otherwise a transient menu is positioned using the parent's
    /// scene offset while XWayland still believes the parent is at its old X11
    /// origin; pointer crossing coordinates then disagree and Chromium cancels
    /// the menu as an outside-pointer transition.
    fn sync_x11_toplevel_position(&self, surface: &WlSurface) {
        let Some(window) = self
            .x11_toplevels
            .iter()
            .find(|window| window.wl_surface().as_ref() == Some(surface))
        else {
            return;
        };
        let Some(entry) = self
            .scene_toplevels
            .iter()
            .find(|entry| entry.surface == *surface)
        else {
            return;
        };
        let mut geometry = window.geometry();
        if (geometry.loc.x, geometry.loc.y) == entry.location {
            return;
        }
        let previous = (geometry.loc.x, geometry.loc.y);
        geometry.loc.x = entry.location.0;
        geometry.loc.y = entry.location.1;
        match window.configure(geometry) {
            Ok(()) => println!(
                "XWayland toplevel position synchronized: window={:?} from={previous:?} to={:?}",
                window.window_id(),
                entry.location
            ),
            Err(error) => eprintln!(
                "XWayland toplevel position synchronization failed: window={:?}: {error}",
                window.window_id()
            ),
        }
    }

    fn apply_x11_mapping(&mut self, window: &X11Surface, mapped: bool) {
        // XWM may deliver UnmapNotify with a handle that no longer resolves
        // WL_SURFACE_SERIAL. Keep using the associated handle captured earlier
        // so the scene entry follows the X11 map/unmap lifecycle.
        let retained_window = if window.wl_surface().is_some() {
            None
        } else {
            self.x11_override_redirect_surfaces
                .iter()
                .find(|tracked| tracked.window_id() == window.window_id())
                .filter(|tracked| tracked.wl_surface().is_some())
                .cloned()
        };
        let window = retained_window.as_ref().unwrap_or(window);
        let Some(surface) = window.wl_surface() else {
            eprintln!(
                "X11 window {:?} has no associated wl_surface: override_redirect={} mapped={}",
                window.window_id(),
                window.is_override_redirect(),
                mapped
            );
            return;
        };
        if mapped && window.is_override_redirect() {
            // WM_TRANSIENT_FOR is preferred, but Chromium's menu windows do
            // not consistently publish it. During the opening click, the
            // implicit grab's start surface is the authoritative owner.
            let parent_id = window
                .is_transient_for()
                .filter(|parent_id| {
                    self.x11_toplevels
                        .iter()
                        .any(|parent| parent.window_id() == *parent_id)
                })
                .or_else(|| {
                    self.pointer
                        .as_ref()
                        .and_then(|pointer| pointer.grab_start_data())
                        .and_then(|data| data.focus.map(|(surface, _)| surface))
                        .and_then(|surface| {
                            self.x11_toplevels
                                .iter()
                                .find(|parent| parent.wl_surface().as_ref() == Some(&surface))
                        })
                        .map(X11Surface::window_id)
                });
            if let Some(parent_id) = parent_id {
                self.x11_override_redirect_parents
                    .insert(window.window_id(), parent_id);
            }
        }

        let geometry = window.geometry();
        let scene_location = self.x11_surface_location(window, (geometry.loc.x, geometry.loc.y));

        // XWayland override-redirect windows (including many X11 application
        // menus and tooltips) do not participate in the normal toplevel
        // MapRequest path. Their XWM map notification can therefore arrive
        // without a prior XWayland-shell surface_associated scene entry.
        // Register lazily here so every mapped X11 surface reaches the same
        // renderer and stacking path as ordinary windows.
        if mapped
            && !self
                .scene_toplevels
                .iter()
                .any(|entry| entry.surface == surface)
        {
            match self.register_scene_toplevel(surface.clone()) {
                Ok(true) => println!(
                    "XWayland mapped surface registered lazily: {:?} window={:?} override_redirect={}",
                    surface.id(),
                    window.window_id(),
                    window.is_override_redirect()
                ),
                Ok(false) => {}
                Err(error) => {
                    eprintln!(
                        "XWayland mapped surface registration failed: {:?}: {error}",
                        surface.id()
                    );
                    return;
                }
            }
        }

        let mut transitioned = false;
        if let Some(entry) = self
            .scene_toplevels
            .iter_mut()
            .find(|entry| entry.surface == surface)
        {
            if entry.mapped != mapped {
                entry.mapped = mapped;
                let now = Instant::now();
                if mapped {
                    if window.is_override_redirect() {
                        // X11 override-redirect surfaces are interactive popups
                        // (menus, tooltips and drag UI), not independent app
                        // windows. They must be visible and hit-testable on the
                        // first frame: the normal entering animation suppresses
                        // pointer focus while active, which can make clients
                        // immediately dismiss their own popup before it is ever
                        // presented.
                        entry.animation = WindowAnimation::visible();
                    } else if entry.animation.is_exiting() {
                        entry.animation.transition_to(1.0, now);
                    } else {
                        entry.animation = WindowAnimation::entering(now);
                    }
                } else {
                    entry.animation.transition_to(0.0, now);
                }
                transitioned = true;
            }
            if mapped {
                // XWayland owns the X11-side position. Transient child
                // coordinates are relative to their parent, not the output.
                entry.location = scene_location;
                entry.surface_revision = entry.surface_revision.saturating_add(1);
            }
        } else {
            eprintln!(
                "X11 window {:?} mapped without a scene entry",
                window.window_id()
            );
            return;
        }

        if mapped && window.is_override_redirect() {
            // Override-redirect windows are unmanaged X11 popups (menus,
            // tooltips and similar transient UI). X11 maps them above the
            // existing stack; mirror that contract in the scene projection.
            // Surface association can precede the X11 map notification, so
            // registration order alone is not a sufficient stacking policy.
            if let Some(index) = self
                .scene_toplevels
                .iter()
                .position(|entry| entry.surface == surface)
            {
                let popup = self.scene_toplevels.remove(index);
                self.scene_toplevels.push(popup);
            }
            self.render_requested = true;

            let scene_index = self
                .scene_toplevels
                .iter()
                .position(|entry| entry.surface == surface);
            let surface_size =
                with_renderer_surface_state(&surface, |state| state.surface_size()).flatten();
            println!(
                "XWayland override-redirect scene mapping: window={:?} surface={:?} geometry={:?} scene_location={scene_location:?} surface_size={:?} scene_index={scene_index:?} raised=true",
                window.window_id(),
                surface.id(),
                geometry,
                surface_size
            );
        }

        if transitioned {
            self.render_requested = true;
            println!(
                "X11 window {}: {:?}",
                if mapped { "mapped" } else { "unmapped" },
                window.window_id()
            );
        }

        // Do not synthesize a Wayland pointer focus transition when an
        // override-redirect X11 popup maps or unmaps. XWayland owns the X11
        // active pointer grab and its crossing semantics; injecting a motion
        // here can generate XI2 enter/leave events that make Chromium dismiss
        // the menu before its grab has completed. Ordinary toplevel mapping
        // still refreshes the compositor's pointer focus normally.
        if !window.is_override_redirect() {
            self.refresh_pointer_focus();
        }

        // The entering window becomes keyboard-focusable only after its visual
        // transition completes; advance_window_animations repairs that focus.
        if !mapped {
            self.repair_keyboard_focus();
        }
    }

    /// Re-run pointer hit-testing after scene membership changes beneath a
    /// stationary pointer without disturbing an in-flight implicit pointer grab.
    fn refresh_pointer_focus(&mut self) {
        let location = self.pointer_location;
        let focus = Self::surface_under_pointer(self, location);
        let popup_window = focus.as_ref().and_then(|(surface, _)| {
            self.x11_override_redirect_surfaces
                .iter()
                .find(|window| window.wl_surface().as_ref() == Some(surface))
                .map(X11Surface::window_id)
        });
        if let Some(window_id) = popup_window {
            println!(
                "XWayland override-redirect pointer focus refresh: window={window_id:?} surface={:?} location=({:.1},{:.1}) time={}",
                focus.as_ref().map(|(surface, _)| surface.id()),
                location.x,
                location.y,
                self.pointer_time
            );
        }
        if let Some(pointer) = self.pointer.clone() {
            // Preserve Smithay's implicit grab on the surface that received the
            // initiating press. XWayland implements the X11 active pointer grab
            // inside its own server and uses that grab to retarget the opening
            // click's release to the override-redirect menu. Replacing the
            // Wayland grab with the menu surface here bypasses that X11 routing:
            // Chromium receives a synthetic enter/release sequence on the menu
            // and immediately dismisses it.
            pointer.motion(
                self,
                focus,
                &MotionEvent {
                    location,
                    serial: SERIAL_COUNTER.next_serial(),
                    time: self.pointer_time,
                },
            );
            pointer.frame(self);
        }
    }
}

impl XWaylandShellHandler for WaylandState {
    fn xwayland_shell_state(&mut self) -> &mut XWaylandShellState {
        &mut self.xwayland_shell
    }

    /// An X11 window published its `WL_SURFACE_SERIAL`. Register the matching
    /// wl_surface in the scene so X11 clients flow through the same map, focus,
    /// stacking and repaint lifecycle as native XDG toplevels.
    fn surface_associated(&mut self, _xwm: XwmId, surface: WlSurface, window: X11Surface) {
        // new_override_redirect_window can precede this callback. Refresh the
        // retained handle now that it can resolve the associated wl_surface.
        self.retain_override_redirect_surface(&window);

        // X11 map notifications and XWayland-shell surface association are
        // delivered by separate protocol paths. Preserve map notifications
        // received before association, but do not use X11Surface::is_mapped():
        // Smithay implements that as "has an associated wl_surface", not as
        // the X11 MapNotify lifecycle. Association alone must never map a window.
        let already_mapped = self.x11_window_map_state.is_mapped(window.window_id());
        match self.register_scene_toplevel(surface.clone()) {
            Ok(created) => {
                println!(
                    "XWayland surface associated: {:?} window={:?} override_redirect={} geometry={:?} scene_entry={created} mapped_at_association={already_mapped}",
                    surface.id(),
                    window.window_id(),
                    window.is_override_redirect(),
                    window.geometry()
                );
                if already_mapped {
                    self.apply_x11_mapping(&window, true);
                }
            }
            Err(error) => eprintln!("XWayland surface association rejected: {error}"),
        }
    }
}

impl XwmHandler for WaylandState {
    fn xwm_state(&mut self, _xwm: XwmId) -> &mut X11Wm {
        self.xwm
            .as_mut()
            .expect("XWayland XWM requested before readiness")
    }

    fn new_window(&mut self, _xwm: XwmId, window: X11Surface) {
        if !window.is_override_redirect()
            && !self
                .x11_toplevels
                .iter()
                .any(|existing| existing.window_id() == window.window_id())
        {
            self.x11_toplevels.push(window.clone());
        }
        println!(
            "X11 window created: {:?} title={:?} class={:?}",
            window.window_id(),
            window.title(),
            window.class()
        );
    }

    fn new_override_redirect_window(&mut self, _xwm: XwmId, window: X11Surface) {
        // Override-redirect windows (menus, tooltips, drag icons) position
        // themselves; ORRERY only reflects their geometry in the scene.
        println!(
            "X11 override-redirect window created: {:?}",
            window.window_id()
        );
        self.retain_override_redirect_surface(&window);
    }

    fn map_window_request(&mut self, _xwm: XwmId, window: X11Surface) {
        if let Err(error) = window.set_mapped(true) {
            eprintln!("XWayland map request failed: {error}");
            return;
        }
        self.x11_window_map_state
            .set_mapped(window.window_id(), true);
        self.apply_x11_mapping(&window, true);
    }

    fn mapped_override_redirect_window(&mut self, _xwm: XwmId, window: X11Surface) {
        // MapNotify can arrive either before or after surface association.
        // Retain whichever handle is newest; association refreshes it again
        // when the XWM reports the wl_surface later.
        self.retain_override_redirect_surface(&window);
        self.x11_window_map_state
            .set_mapped(window.window_id(), true);
        self.apply_x11_mapping(&window, true);
    }

    fn unmapped_window(&mut self, _xwm: XwmId, window: X11Surface) {
        self.x11_window_map_state
            .set_mapped(window.window_id(), false);
        if !window.is_override_redirect() {
            let _ = window.set_mapped(false);
        } else {
            self.retain_override_redirect_surface(&window);
        }
        self.apply_x11_mapping(&window, false);
    }

    fn destroyed_window(&mut self, _xwm: XwmId, window: X11Surface) {
        self.x11_window_map_state.remove(window.window_id());
        self.x11_toplevels
            .retain(|existing| existing.window_id() != window.window_id());
        self.x11_override_redirect_surfaces
            .retain(|existing| existing.window_id() != window.window_id());
        self.x11_override_redirect_parents
            .remove(&window.window_id());
        let Some(surface) = window.wl_surface() else {
            return;
        };
        let index = self
            .scene_toplevels
            .iter()
            .position(|entry| entry.surface == surface);
        if let Some(index) = index {
            let (was_mapped, remove_now) = {
                let entry = &mut self.scene_toplevels[index];
                let was_mapped = entry.mapped;
                entry.destroyed = true;
                if was_mapped || entry.animation.is_active() {
                    entry.mapped = false;
                    if !entry.animation.is_exiting() {
                        entry.animation.transition_to(0.0, Instant::now());
                    }
                    (was_mapped, false)
                } else {
                    (was_mapped, true)
                }
            };
            if remove_now {
                let entry = self.scene_toplevels.remove(index);
                let removed = self.surface_bindings.remove(entry.binding_id);
                debug_assert!(removed.is_some());
            }
            if self
                .move_drag
                .as_ref()
                .is_some_and(|(dragged, _)| dragged == &surface)
            {
                self.move_drag = None;
            }
            self.render_requested = true;
            println!(
                "X11 window destroyed: {:?} was_mapped={was_mapped}; retaining last GPU presentation for exit transition when available",
                window.window_id()
            );
            self.repair_keyboard_focus();
        }
    }

    fn configure_request(
        &mut self,
        _xwm: XwmId,
        window: X11Surface,
        x: Option<i32>,
        y: Option<i32>,
        w: Option<u32>,
        h: Option<u32>,
        _reorder: Option<Reorder>,
    ) {
        if window.is_override_redirect() {
            // Override-redirect windows set their own geometry.
            return;
        }
        let mut geometry = window.geometry();
        if let Some(x) = x {
            geometry.loc.x = x;
        }
        if let Some(y) = y {
            geometry.loc.y = y;
        }
        if let Some(w) = w {
            geometry.size.w = i32::try_from(w).unwrap_or(i32::MAX).max(1);
        }
        if let Some(h) = h {
            geometry.size.h = i32::try_from(h).unwrap_or(i32::MAX).max(1);
        }
        if let Err(error) = window.configure(geometry) {
            eprintln!("XWayland configure request failed: {error}");
        }
    }

    fn configure_notify(
        &mut self,
        _xwm: XwmId,
        window: X11Surface,
        geometry: smithay::utils::Rectangle<i32, Logical>,
        _above: Option<smithay::xwayland::xwm::X11Window>,
    ) {
        let Some(surface) = window.wl_surface() else {
            return;
        };
        let scene_location = self.x11_surface_location(&window, (geometry.loc.x, geometry.loc.y));
        if let Some(entry) = self
            .scene_toplevels
            .iter_mut()
            .find(|entry| entry.surface == surface)
        {
            entry.location = scene_location;
            entry.surface_revision = entry.surface_revision.saturating_add(1);
            self.render_requested = true;
        }
    }

    fn resize_request(
        &mut self,
        _xwm: XwmId,
        window: X11Surface,
        _button: u32,
        _resize_edge: ResizeEdge,
    ) {
        // Interactive resize grabs are compositor-owned policy; not implemented
        // for X11 clients yet. The configure path still honours client sizes.
        let _ = window;
    }

    fn move_request(&mut self, _xwm: XwmId, window: X11Surface, _button: u32) {
        // Compositor-side window movement (middle-drag) remains the MVP move
        // interaction for both XDG and X11 clients.
        let _ = window;
    }

    /// Clipboard/primary-selection interop is follow-up compatibility work for
    /// issue #71; deny selection access until it is implemented.
    fn allow_selection_access(
        &mut self,
        _xwm: XwmId,
        _selection: smithay::wayland::selection::SelectionTarget,
    ) -> bool {
        false
    }
}

/// Calloop userdata contract for the compositor's single dispatch domain.
///
/// The Wayland display dispatch state and the event-loop userdata must be the
/// same value: Smithay's XWM resolves the X11-to-Wayland surface serial through
/// `XWaylandShellHandler` on the loop userdata, while the shell protocol
/// dispatches through `Display<D>`. Two instances would silently disagree on
/// the serial handshake, so this trait is the only supported entry point.
pub trait CompositorLoopData: Sized + 'static {
    /// Build the userdata and register its event sources on `event_loop`.
    fn create(event_loop: &mut EventLoop<'static, Self>) -> Result<Self, Box<dyn Error>>;

    /// The live Wayland protocol state when this mode runs one.
    fn wayland_state(&mut self) -> Option<&mut WaylandState>;
}

impl CompositorLoopData for () {
    fn create(_event_loop: &mut EventLoop<'static, Self>) -> Result<Self, Box<dyn Error>> {
        Ok(())
    }

    fn wayland_state(&mut self) -> Option<&mut WaylandState> {
        None
    }
}

impl CompositorLoopData for WaylandState {
    fn create(event_loop: &mut EventLoop<'static, Self>) -> Result<Self, Box<dyn Error>> {
        Self::register(event_loop)
    }

    fn wayland_state(&mut self) -> Option<&mut WaylandState> {
        Some(self)
    }
}

impl WaylandState {
    /// Register the Wayland protocol sources plus the compositor-owned
    /// XWayland service, subject to `ORRERY_XWAYLAND`.
    pub fn register(
        event_loop: &mut EventLoop<'static, WaylandState>,
    ) -> Result<Self, Box<dyn Error>> {
        Self::register_with_options(event_loop, true)
    }

    /// `spawn_xwayland` exists so protocol-only unit tests can register the
    /// display sources without starting an X server.
    fn register_with_options(
        event_loop: &mut EventLoop<'static, WaylandState>,
        spawn_xwayland: bool,
    ) -> Result<Self, Box<dyn Error>> {
        let display = Display::<WaylandState>::new()?;
        let display_handle = display.handle();

        let compositor = CompositorState::new::<WaylandState>(&display_handle);
        let xdg_shell = XdgShellState::new::<WaylandState>(&display_handle);
        let xwayland_shell = XWaylandShellState::new::<WaylandState>(&display_handle);
        let xdg_decoration = XdgDecorationState::new::<WaylandState>(&display_handle);
        let shm = ShmState::new::<WaylandState>(&display_handle, vec![]);
        let mut seat_state = SeatState::new();
        let mut seat = seat_state.new_wl_seat(&display_handle, "seat0");
        // Advertise the compositor's stable input contract before any client can
        // bind wl_seat. Waiting for libinput DeviceAdded races client startup:
        // Kitty can bind a pointer-only seat and never acquire a keyboard object.
        // The seat is a compositor capability, not a live hardware inventory;
        // physical events are still sourced exclusively from libinput.
        let keyboard = seat
            .add_keyboard(XkbConfig::default(), 600, 25)
            .map_err(|error| format!("could not initialise XKB keyboard: {error}"))?;
        let pointer = seat.add_pointer();
        static NEXT_SERVER_GENERATION: AtomicU64 = AtomicU64::new(1);
        let generation_counter = NEXT_SERVER_GENERATION.fetch_add(1, Ordering::Relaxed);
        let clock_generation = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let binding_generation =
            clock_generation.wrapping_add(u128::from(generation_counter) << 64);

        let requirement = XwaylandRequirement::from_environment()?;
        let socket = ListeningSocketSource::new_auto()?;
        let socket_name = socket.socket_name().to_string_lossy().into_owned();

        let mut state = Self {
            compositor,
            xdg_shell,
            _xdg_decoration: xdg_decoration,
            xwayland_shell,
            xwm: None,
            x_display_number: None,
            xwayland_status: XwaylandStatus::Disabled,
            display_handle: display_handle.clone(),
            socket_name: socket_name.clone(),
            shm,
            popup_manager: PopupManager::default(),
            outputs: Vec::new(),
            scene_toplevels: Vec::new(),
            origami_workspace: {
                let mut workspace = OrigamiWorkspace::default();
                workspace.set_fold_degrees(22.0);
                workspace
            },
            fold_transition: None,
            x11_toplevels: Vec::new(),
            x11_override_redirect_surfaces: Vec::new(),
            x11_override_redirect_parents: HashMap::new(),
            x11_window_map_state: X11WindowMapState::default(),
            surface_bindings: SurfaceBindingRegistry::new(binding_generation),
            frame_callbacks: HashMap::new(),
            next_toplevel_index: 0,
            seat_state,
            seat,
            keyboard: Some(keyboard),
            pointer: Some(pointer),
            pointer_location: Point::from((0.0, 0.0)),
            pointer_time: 0,
            move_drag: None,
            left_alt_pressed: false,
            right_alt_pressed: false,
            left_super_pressed: false,
            right_super_pressed: false,
            left_shift_pressed: false,
            right_shift_pressed: false,
            super_move_active: false,
            consumed_shortcut_keys: HashSet::new(),
            shutdown_requested: false,
            shutdown_complete: false,
            dispatch_error: None,
            render_requested: true,
            diagnostic_key_events: 0,
            diagnostic_forwarded_keys: 0,
            diagnostic_intercepted_keys: 0,
            diagnostic_unavailable_keys: 0,
        };

        // The wl_seat global and its stable keyboard/pointer capabilities are
        // published before the first client can bind. libinput supplies events,
        // not the lifetime of the compositor's advertised seat contract.

        let mut client_display = display_handle.clone();
        event_loop
            .handle()
            .insert_source(socket, move |stream, _, _| {
                match client_display.insert_client(stream, Arc::new(WaylandClientState::default()))
                {
                    Ok(_client) => println!("Wayland client accepted"),
                    Err(error) => eprintln!("Wayland client insertion failed: {error}"),
                }
            })?;

        // The Display's poll fd is the backend's readiness descriptor. Dispatch
        // protocol requests only when readable, then flush client replies. The
        // Display remains owned by this registered Generic source, and the
        // callback receives the same WaylandState the rest of the loop dispatches.
        let display_source = Generic::new(display, Interest::READ, PollMode::Level);
        event_loop.handle().insert_source(
            display_source,
            move |_, display, state: &mut WaylandState| {
                // SAFETY: the Display remains owned by this registered Generic
                // source; this callback only dispatches/flushes it and never moves
                // or drops it.
                let display = unsafe { display.get_mut() };
                if let Err(error) = display.dispatch_clients(state) {
                    state.dispatch_error = Some(format!("Wayland client dispatch failed: {error}"));
                    state.shutdown_requested = true;
                    return Ok(PostAction::Remove);
                }
                if let Err(error) = display.flush_clients() {
                    state.dispatch_error = Some(format!("Wayland client flush failed: {error}"));
                    state.shutdown_requested = true;
                    return Ok(PostAction::Remove);
                }
                Ok(PostAction::Continue)
            },
        )?;

        if spawn_xwayland {
            state.start_xwayland(event_loop, requirement)?;
        } else if requirement == XwaylandRequirement::Disabled {
            state.xwayland_status = XwaylandStatus::Disabled;
        }

        println!("Wayland core server registered: socket={socket_name}");
        println!("Initial globals: wl_compositor, wl_subcompositor, wl_shm, xdg_wm_base, zxdg_decoration_manager_v1, xwayland_shell");
        println!(
            "KMS-backed wl_output globals are published only after initial DRM frame submission."
        );
        println!(
            "wl_seat global published with keyboard and pointer capabilities; physical events follow libinput."
        );
        println!("Client presentation is supplied by the DRM compositor backend; this server owns protocol and input state.");

        Ok(state)
    }

    /// Spawn the compositor-owned XWayland server and install its X11 window
    /// manager once it reports ready.
    ///
    /// XWayland is optional at runtime: a missing host binary keeps native
    /// Wayland alive with a compatibility warning unless `ORRERY_XWAYLAND`
    /// explicitly requires it.
    fn start_xwayland(
        &mut self,
        event_loop: &mut EventLoop<'static, WaylandState>,
        requirement: XwaylandRequirement,
    ) -> Result<(), Box<dyn Error>> {
        if requirement == XwaylandRequirement::Disabled {
            self.xwayland_status = XwaylandStatus::Disabled;
            println!("XWayland compatibility disabled by ORRERY_XWAYLAND=disabled");
            return Ok(());
        }

        let binary = find_xwayland_binary(std::env::var_os("PATH").as_deref());
        if binary.is_none() {
            let reason = "host `Xwayland` binary not found on PATH".to_owned();
            if requirement == XwaylandRequirement::Required {
                return Err(format!(
                    "{reason}; ORRERY_XWAYLAND=required, so native Wayland startup is refused. \
                     Install the host Xwayland package so `Xwayland` resolves on PATH, \
                     or unset ORRERY_XWAYLAND to run without X11 compatibility."
                )
                .into());
            }
            println!(
                "XWayland compatibility unavailable: {reason}; native Wayland startup continues"
            );
            self.xwayland_status = XwaylandStatus::Unavailable { reason };
            return Ok(());
        }

        let spawn_result = XWayland::spawn(
            &self.display_handle,
            None,
            std::iter::empty::<(String, String)>(),
            true,
            Stdio::null(),
            Stdio::null(),
            |_| (),
        );
        match spawn_result {
            Ok((source, client)) => {
                // The X11 display lock is reserved by spawn, so the display
                // number is known before XWayland reports ready. Publish it
                // immediately: clients launched during the short startup window
                // (auto diagnostic Kitty, early Super+Enter) must receive a
                // DISPLAY that becomes valid within milliseconds, not a missing
                // one that breaks legacy X11 clients such as Chromium.
                let display_number = source.display_number();
                let wm_handle = event_loop.handle().clone();
                event_loop
                    .handle()
                    .insert_source(source, move |event, _, state: &mut WaylandState| {
                        match event {
                            XWaylandEvent::Ready {
                                x11_socket,
                                display_number,
                            } => match X11Wm::start_wm(
                                wm_handle.clone(),
                                x11_socket,
                                client.clone(),
                            ) {
                                Ok(wm) => {
                                    state.xwm = Some(wm);
                                    state.x_display_number = Some(display_number);
                                    state.xwayland_status = XwaylandStatus::Ready {
                                        display: display_number,
                                    };
                                    println!(
                                        "XWayland ready: DISPLAY=:{display_number}; X11 window manager attached"
                                    );
                                }
                                Err(error) => state.fail_xwayland(
                                    format!("X11 window manager startup failed: {error}"),
                                    requirement,
                                ),
                            },
                            XWaylandEvent::Error => state.fail_xwayland(
                                "XWayland exited during startup".to_owned(),
                                requirement,
                            ),
                        }
                    })?;
                self.x_display_number = Some(display_number);
                self.xwayland_status = XwaylandStatus::Starting;
                println!(
                    "XWayland compatibility service spawned: {}; DISPLAY=:{display_number} reserved",
                    binary.unwrap_or_default().display()
                );
            }
            Err(error) => {
                let reason = format!("host Xwayland could not be started: {error}");
                if requirement == XwaylandRequirement::Required {
                    return Err(format!(
                        "{reason}; ORRERY_XWAYLAND=required, so native Wayland startup is refused. \
                         Install the host Xwayland package or unset ORRERY_XWAYLAND."
                    )
                    .into());
                }
                println!(
                    "XWayland compatibility unavailable: {reason}; native Wayland startup continues"
                );
                self.xwayland_status = XwaylandStatus::Unavailable { reason };
            }
        }
        Ok(())
    }

    /// Publish KMS outputs after their initial buffered frame has been queued.
    /// The caller supplies only outputs from the active DRM generation.
    ///
    /// Each descriptor is `(name, mode, identity)` where `identity` is the
    /// connector's EDID `(make, model)` when one was read; a missing identity
    /// keeps the placeholder make/model.
    pub fn publish_outputs(&mut self, descriptors: &[OutputDescriptor]) -> Result<usize, String> {
        let state = self;
        if !state.outputs.is_empty() {
            return Err("Wayland output globals have already been published".to_owned());
        }

        let mut position_x = 0_i32;
        for (name, mode, identity) in descriptors {
            if name.trim().is_empty() || state.outputs.iter().any(|output| output.name() == *name) {
                return Err(format!(
                    "invalid or duplicate Wayland output name: {name:?}"
                ));
            }
            if mode.size.w <= 0 || mode.size.h <= 0 || mode.refresh <= 0 {
                return Err(format!("invalid mode for Wayland output {name}: {mode:?}"));
            }

            let (make, model) = identity
                .clone()
                .unwrap_or_else(|| ("Unknown".to_owned(), "DRM output".to_owned()));
            let output = Output::new(
                name.clone(),
                PhysicalProperties {
                    size: (0, 0).into(),
                    subpixel: Subpixel::Unknown,
                    make,
                    model,
                },
            );
            output.set_preferred(*mode);
            output.change_current_state(
                Some(*mode),
                Some(Transform::Normal),
                Some(Scale::Integer(1)),
                Some((position_x, 0).into()),
            );
            let _global = output.create_global::<WaylandState>(&state.display_handle);
            position_x = position_x
                .checked_add(mode.size.w)
                .ok_or_else(|| "Wayland output layout width overflowed".to_owned())?;
            state.outputs.push(output);
        }

        println!(
            "Wayland wl_output globals published: {}",
            state.outputs.len()
        );
        Ok(state.outputs.len())
    }

    /// Associate callbacks accumulated on the rendered surface trees with a
    /// queued frame. They are completed only after that exact frame is retired.
    pub fn capture_frame_callbacks(
        &mut self,
        frame_id: u64,
        surfaces: &[MappedToplevel],
    ) -> Result<usize, String> {
        // Reject snapshots that outlived their native toplevel. The opaque
        // binding token is the compositor-local authority for this lookup.
        for toplevel in surfaces {
            let Some(bound_root) = self.surface_bindings.get(toplevel.binding_id) else {
                return Err(format!(
                    "stale or mismatched surface binding: {}",
                    toplevel.binding_id
                ));
            };
            let popup_root = if bound_root == &toplevel.surface {
                None
            } else {
                self.popup_manager
                    .find_popup(&toplevel.surface)
                    .and_then(|popup| find_popup_root_surface(&popup).ok())
            };
            if !surface_matches_binding(bound_root, &toplevel.surface, popup_root.as_ref()) {
                return Err(format!(
                    "stale or mismatched surface binding: {}",
                    toplevel.binding_id
                ));
            }
        }

        // Check before taking callbacks out of Smithay's committed surface
        // state. A duplicate frame ID must not consume callbacks and then fail.
        if self.frame_callbacks.contains_key(&frame_id) {
            return Err(format!(
                "frame callbacks already registered for frame {frame_id}"
            ));
        }

        let mut captured = Vec::new();
        for toplevel in surfaces {
            with_surface_tree_downward(
                &toplevel.surface,
                (),
                |_, _, _| TraversalAction::DoChildren(()),
                |_, states, _| {
                    let mut attributes = states.cached_state.get::<SurfaceAttributes>();
                    captured.extend(std::mem::take(&mut attributes.current().frame_callbacks));
                },
                |_, _, _| true,
            );
        }
        let count = captured.len();
        self.frame_callbacks.insert(frame_id, captured);
        Ok(count)
    }

    /// Send wl_callback.done only for callbacks associated with a frame that
    /// has actually completed presentation.
    pub fn complete_frame_callbacks(&mut self, frame_id: u64, time_ms: u32) -> usize {
        let callbacks = self.frame_callbacks.remove(&frame_id).unwrap_or_default();
        let count = callbacks.len();
        for callback in callbacks {
            callback.done(time_ms);
        }
        count
    }

    /// Snapshot mapped XDG toplevel roots for the compositor renderer.
    /// The returned protocol objects keep surfaces alive while a frame is built;
    /// scene geometry and workspace assignment are intentionally not implied.
    pub fn window_animations_active(&self) -> bool {
        self.fold_transition.is_some()
            || self
                .scene_toplevels
                .iter()
                .any(|toplevel| toplevel.animation.is_active())
    }

    fn fold_target_degrees(&self) -> f64 {
        self.fold_transition
            .map(|(transition, _)| transition.target_degrees())
            .unwrap_or_else(|| self.origami_workspace.fold_degrees())
    }

    /// Retarget from the currently displayed angle, never from a stale endpoint.
    fn begin_fold_transition(&mut self, target_degrees: f64, now: Instant) {
        if let Some(transition) =
            FoldTransition::new(self.origami_workspace.fold_degrees(), target_degrees)
        {
            self.fold_transition = Some((transition, now));
            self.render_requested = true;
        }
    }

    /// Sample the fold on the compositor's monotonic frame clock.
    fn advance_fold_transition(&mut self, now: Instant) -> bool {
        const FOLD_TRANSITION_DURATION: Duration = Duration::from_millis(420);
        let Some((transition, started_at)) = self.fold_transition else {
            return false;
        };
        let progress = now.saturating_duration_since(started_at).as_secs_f64()
            / FOLD_TRANSITION_DURATION.as_secs_f64();
        if let Some(angle) = transition.sample(progress) {
            self.origami_workspace.set_fold_degrees(angle);
        }
        self.render_requested = true;
        if progress >= 1.0 {
            self.fold_transition = None;
            false
        } else {
            true
        }
    }

    /// Advance compositor-owned map/unmap transitions and retire fully faded
    /// windows. Closing windows remain in the render snapshot but are excluded
    /// from hit testing and focus as soon as they unmap.
    pub fn advance_window_animations(&mut self, now: Instant) -> bool {
        let mut active = self.advance_fold_transition(now);
        let mut transition_completed = false;
        for toplevel in &mut self.scene_toplevels {
            let was_active = toplevel.animation.is_active();
            let remains_active = toplevel.animation.advance(now);
            active |= remains_active;
            if was_active {
                self.render_requested = true;
                transition_completed |= !remains_active;
            }
        }
        let expired_bindings = self
            .scene_toplevels
            .iter()
            .filter(|toplevel| toplevel.destroyed && toplevel.animation.is_hidden())
            .map(|toplevel| toplevel.binding_id)
            .collect::<Vec<_>>();
        if !expired_bindings.is_empty() {
            self.scene_toplevels
                .retain(|toplevel| !(toplevel.destroyed && toplevel.animation.is_hidden()));
            for binding in expired_bindings {
                let removed = self.surface_bindings.remove(binding);
                debug_assert!(removed.is_some());
            }
            self.render_requested = true;
        }
        if active {
            self.render_requested = true;
        }
        if transition_completed {
            self.repair_keyboard_focus();
        }
        active
    }

    /// Snapshot visible and exiting toplevels. Exiting entries retain their
    /// last compositor-imported render elements until opacity reaches zero.
    pub fn mapped_toplevels(&self) -> Vec<MappedToplevel> {
        let output_size = self
            .outputs
            .first()
            .and_then(|output| {
                let mode = output.current_mode()?;
                logical_output_size(mode, output.current_scale(), output.current_transform())
            })
            .unwrap_or((1920, 1080));
        let facet_size = (
            f64::from(output_size.0) * 0.62,
            f64::from(output_size.1) * 0.62,
        );
        let mut mapped = Vec::new();
        for toplevel in self
            .scene_toplevels
            .iter()
            .filter(|toplevel| toplevel.mapped || toplevel.animation.is_active())
        {
            let surface_size = if toplevel.mapped {
                with_renderer_surface_state(&toplevel.surface, |state| state.surface_size())
                    .flatten()
                    .map(|size| (size.w, size.h))
            } else {
                None
            };
            let projected_location = self.projected_location(toplevel);
            let facet_pose = self.origami_workspace.facet_pose_at(
                toplevel.facet_coordinate,
                facet_size.0,
                facet_size.1,
            );
            let facet_anchor = surface_size.map(|(width, height)| {
                (
                    f64::from(projected_location.0) + f64::from(width) * 0.5,
                    f64::from(projected_location.1) + f64::from(height) * 0.5,
                )
            });
            let (yaw, pitch, zoom) = self.origami_workspace.camera_pose();
            let workspace_pose = (self.origami_workspace.fold_degrees(), yaw, pitch, zoom);
            mapped.push(MappedToplevel {
                surface: toplevel.surface.clone(),
                binding_id: toplevel.binding_id,
                location: projected_location,
                workspace_pose,
                facet_pose,
                facet_size,
                facet_anchor,
                surface_size,
                surface_tree_bounds: None,
                surface_revision: toplevel.surface_revision,
                opacity: toplevel.animation.opacity(),
                closing: !toplevel.mapped,
            });

            // PopupManager yields each popup's position relative to the root
            // surface, including accumulated offsets for nested popup parents.
            // Flatten them immediately after their parent so they render above
            // that parent while preserving the surrounding toplevel stacking.
            if toplevel.mapped {
                for (popup, relative_location) in
                    PopupManager::popups_for_surface(&toplevel.surface)
                {
                    let popup_surface = popup.wl_surface().clone();
                    let popup_size =
                        with_renderer_surface_state(&popup_surface, |state| state.surface_size())
                            .flatten()
                            .map(|size| (size.w, size.h));
                    mapped.push(MappedToplevel {
                        surface: popup_surface,
                        binding_id: toplevel.binding_id,
                        // PopupManager's accumulated position already
                        // includes each popup's geometry origin. Use it directly
                        // as the popup surface-tree origin.
                        location: (
                            projected_location.0.saturating_add(relative_location.x),
                            projected_location.1.saturating_add(relative_location.y),
                        ),
                        workspace_pose,
                        facet_pose,
                        facet_size,
                        facet_anchor,
                        surface_size: popup_size,
                        surface_tree_bounds: None,
                        surface_revision: toplevel.surface_revision,
                        opacity: toplevel.animation.opacity(),
                        closing: false,
                    });
                }
            }
        }
        mapped
    }

    /// Reflect the currently connected physical input capabilities in wl_seat.
    pub fn update_input_capabilities(
        &mut self,
        has_keyboard: bool,
        has_pointer: bool,
    ) -> Result<(), String> {
        let state = self;
        if has_keyboard && state.keyboard.is_none() {
            let keyboard = state
                .seat
                .add_keyboard(XkbConfig::default(), 600, 25)
                .map_err(|error| format!("could not initialise XKB keyboard: {error}"))?;
            state.keyboard = Some(keyboard);
            // A keyboard may be discovered after a client has already mapped.
            // In that ordering, no later surface commit is guaranteed to repair
            // focus, so establish focus as soon as the seat gains a keyboard.
            state.repair_keyboard_focus();
            println!("Wayland seat: keyboard capability enabled");
        }

        if has_pointer && state.pointer.is_none() {
            let pointer = state.seat.add_pointer();
            state.pointer = Some(pointer);
            println!("Wayland seat: pointer capability enabled");
        }

        // Do not retract capabilities on individual DeviceAdded/DeviceRemoved
        // notifications. The wl_seat represents ORRERY's stable virtual input
        // contract; the aggregate device inventory can transiently be empty
        // while libinput enumerates or replaces devices. Input dispatch itself
        // remains gated by real libinput events.
        Ok(())
    }

    /// Deliver a keyboard event to the currently focused Wayland client.
    pub fn keyboard_input(&mut self, keycode: Keycode, key_state: KeyState, time: u32) {
        let state = self;
        // Recover focus before forwarding input. This covers the race where a
        // client maps before the physical keyboard capability is announced.
        state.repair_keyboard_focus();
        // Window shortcuts operate on the actual keyboard-focused toplevel,
        // not merely the last item in the stacking order.
        let focused_surface = state
            .keyboard
            .as_ref()
            .and_then(|keyboard| keyboard.current_focus())
            .filter(|surface| {
                state.scene_toplevels.iter().any(|window| {
                    window.mapped && !window.animation.is_active() && window.surface == *surface
                })
            });
        state.diagnostic_key_events = state.diagnostic_key_events.saturating_add(1);
        eprintln!(
            "Wayland keyboard dispatch: keycode={} state={:?} focused_surface={} keyboard_available={}",
            keycode.raw(),
            key_state,
            focused_surface.is_some(),
            state.keyboard.is_some()
        );

        // XKB keycodes (evdev + 8): Alt=64/108, Super=133/134, Enter=36, F4=70.
        // Track left/right modifiers independently so releasing one does not
        // cancel a modifier that remains physically held.
        match keycode.raw() {
            64 => state.left_alt_pressed = key_state == KeyState::Pressed,
            108 => state.right_alt_pressed = key_state == KeyState::Pressed,
            133 => state.left_super_pressed = key_state == KeyState::Pressed,
            134 => state.right_super_pressed = key_state == KeyState::Pressed,
            50 => state.left_shift_pressed = key_state == KeyState::Pressed,
            62 => state.right_shift_pressed = key_state == KeyState::Pressed,
            _ => {}
        }

        // Consume both edges of compositor shortcuts so clients never receive
        // an unmatched release after the compositor handles a key press.
        let alt_pressed = state.left_alt_pressed || state.right_alt_pressed;
        let super_pressed = state.left_super_pressed || state.right_super_pressed;
        // A key-repeat press must remain intercepted, but may not launch
        // another terminal. The consumed set distinguishes the initial edge.
        let launch_kitty =
            is_first_shortcut_press(&state.consumed_shortcut_keys, keycode, key_state);
        let intercept_shortcut = intercept_shortcut_key(
            &mut state.consumed_shortcut_keys,
            alt_pressed,
            super_pressed,
            state.left_shift_pressed || state.right_shift_pressed,
            keycode,
            key_state,
        );

        // Super+Shift+Q is the explicit compositor exit command. It is
        // intentionally distinct from Ctrl+C, which remains a client key.
        if keycode.raw() == 24
            && key_state == KeyState::Pressed
            && super_pressed
            && (state.left_shift_pressed || state.right_shift_pressed)
            && intercept_shortcut
            && launch_kitty
        {
            println!("Compositor shutdown requested by Super+Shift+Q");
            state.request_shutdown();
        }

        if key_state == KeyState::Pressed && super_pressed && intercept_shortcut && launch_kitty {
            match keycode.raw() {
                41 => {
                    let target = if state.fold_target_degrees().abs() < 0.5 {
                        22.0
                    } else {
                        0.0
                    };
                    state.begin_fold_transition(target, Instant::now());
                    println!("Origami fold transition requested: {target} degrees");
                }
                111 => {
                    let target = state.fold_target_degrees() + 6.0;
                    state.begin_fold_transition(target, Instant::now());
                }
                116 => {
                    let target = state.fold_target_degrees() - 6.0;
                    state.begin_fold_transition(target, Instant::now());
                }
                113 => {
                    state.origami_workspace.orbit_camera(-0.12, 0.0);
                    state.render_requested = true;
                }
                114 => {
                    state.origami_workspace.orbit_camera(0.12, 0.0);
                    state.render_requested = true;
                }
                _ => {}
            }
        }

        if keycode.raw() == 36
            && key_state == KeyState::Pressed
            && super_pressed
            && intercept_shortcut
            && launch_kitty
        {
            match kitty_command(&state.socket_name, state.x_display_number).spawn() {
                Ok(child) => println!("Launched Kitty (pid={})", child.id()),
                Err(error) => eprintln!("Could not launch Kitty: {error}"),
            }
        }

        if keycode.raw() == 70
            && key_state == KeyState::Pressed
            && (state.left_alt_pressed || state.right_alt_pressed)
        {
            if let Some(surface) = focused_surface.as_ref() {
                if let Some(toplevel) = state
                    .xdg_shell
                    .toplevel_surfaces()
                    .iter()
                    .find(|toplevel| toplevel.wl_surface() == surface)
                {
                    toplevel.send_close();
                    println!("Alt+F4 sent xdg_toplevel.close to focused surface");
                } else if let Some(x11_window) = state
                    .x11_toplevels
                    .iter()
                    .find(|window| window.wl_surface().as_ref() == Some(surface))
                {
                    match x11_window.close() {
                        Ok(()) => println!("Alt+F4 sent WM_DELETE_WINDOW to focused X11 window"),
                        Err(error) => {
                            eprintln!("Alt+F4 could not close focused X11 window: {error}")
                        }
                    }
                } else {
                    eprintln!(
                        "Alt+F4 ignored: focused surface has no supported toplevel close handle"
                    );
                }
            }
        } else if (state.left_alt_pressed || state.right_alt_pressed)
            && key_state == KeyState::Pressed
            && matches!(keycode.raw(), 111 | 113 | 114 | 116)
        {
            // Alt+arrow resizes the focused toplevel in 40 logical-pixel steps:
            // Up/Down change height; Left/Right change width.
            if let Some(surface) = focused_surface.as_ref() {
                let current_size = with_renderer_surface_state(surface, |surface_state| {
                    surface_state.surface_size()
                })
                .flatten();
                if let (Some(size), Some(toplevel)) = (
                    current_size,
                    state
                        .xdg_shell
                        .toplevel_surfaces()
                        .iter()
                        .find(|toplevel| toplevel.wl_surface() == surface),
                ) {
                    let mut width = size.w;
                    let mut height = size.h;
                    match keycode.raw() {
                        111 => height = height.saturating_sub(40),
                        116 => height = height.saturating_add(40),
                        113 => width = width.saturating_sub(40),
                        114 => width = width.saturating_add(40),
                        _ => {}
                    }
                    width = width.max(320);
                    height = height.max(200);
                    toplevel.with_pending_state(|pending| {
                        pending.size = Some((width, height).into());
                    });
                    toplevel.send_configure();
                }
            }
        }

        if let Some(keyboard) = state.keyboard.clone() {
            let _dispatch = keyboard.input(
                &mut *state,
                keycode,
                key_state,
                SERIAL_COUNTER.next_serial(),
                time,
                |_, _, _| {
                    if intercept_shortcut {
                        FilterResult::Intercept(())
                    } else {
                        FilterResult::Forward
                    }
                },
            );
            if intercept_shortcut {
                state.diagnostic_intercepted_keys =
                    state.diagnostic_intercepted_keys.saturating_add(1);
            } else {
                state.diagnostic_forwarded_keys = state.diagnostic_forwarded_keys.saturating_add(1);
            }
        } else {
            state.diagnostic_unavailable_keys = state.diagnostic_unavailable_keys.saturating_add(1);
        }
    }

    fn surface_under_pointer(
        state: &WaylandState,
        location: Point<f64, Logical>,
    ) -> Option<(WlSurface, Point<f64, Logical>)> {
        // X11 menu grabs are delivered through the menu surface even when the
        // pointer is outside its rectangle. Rootless XWayland otherwise never
        // sees clicks on other clients, so it cannot dismiss the grabbed menu.
        // Do not select a menu until its wl_surface association exists: XWayland
        // drops pointer motion after focus is assigned to an unassociated window.
        if let Some((surface, origin)) = state
            .x11_override_redirect_surfaces
            .iter()
            .rev()
            .filter(|window| state.x11_window_map_state.is_mapped(window.window_id()))
            .filter(|window| {
                matches!(
                    window.window_type(),
                    Some(WmWindowType::PopupMenu | WmWindowType::DropdownMenu | WmWindowType::Menu)
                )
            })
            .filter_map(|window| {
                let surface = window.wl_surface()?;
                let geometry = window.geometry();
                let (x, y) = state.x11_surface_location(window, (geometry.loc.x, geometry.loc.y));
                Some((surface, Point::from((f64::from(x), f64::from(y)))))
            })
            .next()
        {
            return Some((surface, origin));
        }

        // Other override-redirect popups are hit-tested against their actual
        // X11 geometry, including before the first Wayland buffer.
        if let Some((surface, origin)) = state
            .x11_override_redirect_surfaces
            .iter()
            .rev()
            .filter(|window| state.x11_window_map_state.is_mapped(window.window_id()))
            .filter_map(|window| {
                let surface = window.wl_surface()?;
                let geometry = window.geometry();
                // X11Surface::geometry().loc is not necessarily output-global:
                // transient popup geometry may be relative to its X11 parent.
                // Use the exact translated scene origin used when registering
                // and rendering this surface, or pointer hit-testing will
                // report the parent as the target and synthesize an outside
                // crossing even while the pointer is visibly over the menu.
                let (scene_x, scene_y) =
                    state.x11_surface_location(window, (geometry.loc.x, geometry.loc.y));
                let left = f64::from(scene_x);
                let top = f64::from(scene_y);
                x11_geometry_contains_point(
                    left,
                    top,
                    f64::from(geometry.size.w),
                    f64::from(geometry.size.h),
                    location,
                )
                .then(|| (surface, Point::from((left, top))))
            })
            .next()
        {
            return Some((surface, origin));
        }

        state.scene_toplevels.iter().rev().find_map(|toplevel| {
            if !toplevel.mapped || toplevel.animation.is_active() {
                return None;
            }

            // Popup surfaces are above their parent and must receive pointer
            // focus before the root surface. PopupManager supplies accumulated
            // root-relative offsets, including nested popup ancestry.
            let popups: Vec<_> = PopupManager::popups_for_surface(&toplevel.surface).collect();
            let popup_hit = popups
                .into_iter()
                .rev()
                .find_map(|(popup, relative_location)| {
                    let popup_surface = popup.wl_surface().clone();
                    let size = with_renderer_surface_state(&popup_surface, |surface_state| {
                        surface_state.surface_size()
                    })
                    .flatten()?;
                    // PopupManager's accumulated position includes the
                    // popup geometry origin; hit-test the same surface origin
                    // used by the renderer.
                    let projected = state.projected_location(toplevel);
                    let left = f64::from(projected.0 + relative_location.x);
                    let top = f64::from(projected.1 + relative_location.y);
                    let right = left + f64::from(size.w);
                    let bottom = top + f64::from(size.h);
                    (location.x >= left
                        && location.x < right
                        && location.y >= top
                        && location.y < bottom)
                        .then(|| (popup_surface, Point::from((left, top))))
                });
            if popup_hit.is_some() {
                return popup_hit;
            }

            let size = with_renderer_surface_state(&toplevel.surface, |surface_state| {
                surface_state.surface_size()
            })
            .flatten()?;
            let projected = state.projected_location(toplevel);
            let left = f64::from(projected.0);
            let top = f64::from(projected.1);
            let right = left + f64::from(size.w);
            let bottom = top + f64::from(size.h);
            if location.x >= left && location.x < right && location.y >= top && location.y < bottom
            {
                Some((toplevel.surface.clone(), Point::from((left, top))))
            } else {
                None
            }
        })
    }

    /// Route pointer motion through Smithay's pointer state and current scene hit test.
    pub fn pointer_motion(&mut self, location: Point<f64, Logical>, time: u32) {
        let state = self;

        // Middle-button drag is the deliberately small MVP move interaction.
        // It moves the compositor-owned toplevel, not the client's surface.
        if let Some((surface, previous)) = state.move_drag.clone() {
            let dx = (location.x - previous.x).round() as i32;
            let dy = (location.y - previous.y).round() as i32;
            if let Some(toplevel) = state
                .scene_toplevels
                .iter_mut()
                .find(|toplevel| toplevel.surface == surface)
            {
                toplevel.location.0 = toplevel.location.0.saturating_add(dx);
                toplevel.location.1 = toplevel.location.1.saturating_add(dy);
            }
            state.move_drag = Some((surface, location));
        }

        state.pointer_location = location;
        state.pointer_time = time;
        state.render_requested = true;
        let focus = Self::surface_under_pointer(state, location);
        if let Some(pointer) = state.pointer.clone() {
            pointer.motion(
                &mut *state,
                focus,
                &MotionEvent {
                    location,
                    serial: SERIAL_COUNTER.next_serial(),
                    time,
                },
            );
            pointer.frame(&mut *state);
        }
    }

    /// Focus and raise a toplevel on a primary-button press, then forward the button.
    pub fn pointer_button(&mut self, button: u32, button_state: ButtonState, time: u32) {
        let state = self;
        state.pointer_time = time;
        state.render_requested = true;

        // BTN_MIDDLE (0x112) starts/stops compositor-side window movement.
        if button == 0x112 {
            match button_state {
                ButtonState::Pressed => {
                    if let Some((surface, _)) =
                        Self::surface_under_pointer(state, state.pointer_location)
                    {
                        state.move_drag = Some((surface, state.pointer_location));
                    }
                }
                ButtonState::Released => {
                    if let Some((surface, _)) = state.move_drag.take() {
                        state.sync_x11_toplevel_position(&surface);
                    }
                }
            }
        }

        if button == 0x110 && button_state == ButtonState::Pressed {
            let location = state.pointer_location;
            if let Some((surface, _)) = Self::surface_under_pointer(state, location) {
                if let Some(index) = state
                    .scene_toplevels
                    .iter()
                    .position(|toplevel| toplevel.surface == surface)
                {
                    let toplevel = state.scene_toplevels.remove(index);
                    state.scene_toplevels.push(toplevel);
                }
                // Override-redirect menus remain pointer-interactive, but
                // a pointer press must not promote them to independent
                // keyboard-focused toplevels. Keep keyboard focus on the
                // owning application while the X11 popup handles pointer input.
                if pointer_press_changes_keyboard_focus(
                    state.is_x11_override_redirect_surface(&surface),
                ) {
                    if let Some(keyboard) = state.keyboard.clone() {
                        keyboard.set_focus(
                            &mut *state,
                            Some(surface.clone()),
                            SERIAL_COUNTER.next_serial(),
                        );
                    }
                }

                // Super held: turn the press into a compositor-side move
                // (Super+drag) and swallow it, so the client never starts its
                // own selection or drag while the operator drags the window.
                if state.left_super_pressed || state.right_super_pressed {
                    state.move_drag = Some((surface, location));
                    state.super_move_active = true;
                    eprintln!(
                        "Super+left press consumed as window move at=({:.1},{:.1})",
                        location.x, location.y
                    );
                    if let Some(pointer) = state.pointer.clone() {
                        let focus = Self::surface_under_pointer(state, location);
                        pointer.motion(
                            &mut *state,
                            focus,
                            &MotionEvent {
                                location,
                                serial: SERIAL_COUNTER.next_serial(),
                                time,
                            },
                        );
                        pointer.frame(&mut *state);
                    }
                    return;
                }
            }
        }

        // Consume the release matching a swallowed Super+left press: the client
        // never saw the press, so it must not receive an unmatched release.
        if button == 0x110 && button_state == ButtonState::Released && state.super_move_active {
            if let Some((surface, _)) = state.move_drag.take() {
                state.sync_x11_toplevel_position(&surface);
            }
            state.super_move_active = false;
            let location = state.pointer_location;
            if let Some(pointer) = state.pointer.clone() {
                let focus = Self::surface_under_pointer(state, location);
                pointer.motion(
                    &mut *state,
                    focus,
                    &MotionEvent {
                        location,
                        serial: SERIAL_COUNTER.next_serial(),
                        time,
                    },
                );
                pointer.frame(&mut *state);
            }
            return;
        }

        let button_focus =
            Self::surface_under_pointer(state, state.pointer_location).map(|(surface, _)| surface);
        eprintln!(
            "Wayland pointer button dispatch: button=0x{button:x} state={button_state:?} location=({:.1},{:.1}) hit_test_surface={:?} keyboard_focus={:?}",
            state.pointer_location.x,
            state.pointer_location.y,
            button_focus.as_ref().map(Resource::id),
            state.keyboard.as_ref().and_then(|keyboard| keyboard.current_focus()).map(|surface| surface.id())
        );

        if let Some(pointer) = state.pointer.clone() {
            // When an X11 menu appears beneath the still-held opening click,
            // release the parent's Wayland implicit grab if the menu belongs
            // to that same X11 client. This mirrors XWayland's owner-events
            // pointer-grab semantics: the menu receives the opening release
            // (and subsequent outside clicks) instead of the parent surface.
            let location = state.pointer_location;
            let focus = Self::surface_under_pointer(state, location);
            if button_state == ButtonState::Released {
                let menu_focus = focus.as_ref().and_then(|(surface, _)| {
                    state
                        .x11_override_redirect_surfaces
                        .iter()
                        .find(|window| window.wl_surface().as_ref() == Some(surface))
                        .filter(|window| {
                            matches!(
                                window.window_type(),
                                Some(
                                    WmWindowType::PopupMenu
                                        | WmWindowType::DropdownMenu
                                        | WmWindowType::Menu
                                )
                            )
                        })
                        .map(|_| surface)
                });
                let start_surface = pointer
                    .grab_start_data()
                    .and_then(|data| data.focus.map(|(surface, _)| surface));
                if let (Some(menu), Some(start)) = (menu_focus, start_surface) {
                    let same_client = menu.client().zip(start.client()).is_some_and(
                        |(menu_client, start_client)| menu_client.id() == start_client.id(),
                    );
                    if same_client {
                        // XWayland may already have changed Wayland pointer focus
                        // while its X11 active grab is being established. The
                        // grab-start surface, not current_focus(), is the stable
                        // owner-events anchor. Requiring current_focus == start
                        // can therefore leave the implicit grab attached to the
                        // parent and route the opening release away from the
                        // newly mapped menu.
                        eprintln!(
                            "XWayland menu release handoff: menu={:?} grab_start={:?} current_focus={:?} button=0x{button:x}",
                            menu.id(),
                            start.id(),
                            pointer.current_focus().as_ref().map(Resource::id)
                        );
                        pointer.unset_grab(&mut *state, SERIAL_COUNTER.next_serial(), time);
                        pointer.motion(
                            &mut *state,
                            focus.clone(),
                            &MotionEvent {
                                location,
                                serial: SERIAL_COUNTER.next_serial(),
                                time,
                            },
                        );
                    }
                }
            } else {
                // A press may need to pick up a surface mapped beneath a
                // stationary pointer. Releases are handled above so they
                // cannot synthesize an outside crossing before delivery.
                pointer.motion(
                    &mut *state,
                    focus,
                    &MotionEvent {
                        location,
                        serial: SERIAL_COUNTER.next_serial(),
                        time,
                    },
                );
            }
            pointer.button(
                &mut *state,
                &ButtonEvent {
                    serial: SERIAL_COUNTER.next_serial(),
                    time,
                    button,
                    state: button_state,
                },
            );
            pointer.frame(&mut *state);
        }
    }

    /// Return privacy-preserving aggregate keyboard delivery counters.
    pub fn keyboard_diagnostic_summary(&self) -> (u64, u64, u64, u64) {
        let state = self;
        (
            state.diagnostic_key_events,
            state.diagnostic_forwarded_keys,
            state.diagnostic_intercepted_keys,
            state.diagnostic_unavailable_keys,
        )
    }

    pub fn socket_name(&self) -> &str {
        &self.socket_name
    }
    /// Launch one diagnostic client without requiring a physical shortcut press.
    /// The child inherits the session environment and is directed to this server.
    pub fn launch_diagnostic_client(&self) -> Result<u32, Box<dyn Error>> {
        println!(
            "Kitty host EGL environment: inherited LD_LIBRARY_PATH removed; using host loader defaults"
        );
        let child = kitty_command(&self.socket_name, self.x_display_number)
            .spawn()
            .map_err(|error| format!("could not launch diagnostic Kitty client: {error}"))?;
        Ok(child.id())
    }

    pub fn shutdown_requested(&self) -> bool {
        self.shutdown_requested
    }

    pub fn shutdown_complete(&self) -> bool {
        self.shutdown_complete
    }

    pub fn request_shutdown(&mut self) {
        self.shutdown_requested = true;
    }

    pub fn complete_shutdown(&mut self) {
        self.shutdown_complete = true;
    }

    /// Consume the scene invalidation raised by input or a Wayland surface commit.
    pub fn take_render_request(&mut self) -> bool {
        std::mem::take(&mut self.render_requested)
    }

    /// Schedule a bounded retry after a transient GPU presentation deferral.
    pub fn request_render(&mut self) {
        self.render_requested = true;
    }

    pub fn dispatch_error(&self) -> Option<String> {
        self.dispatch_error.clone()
    }

    /// XWayland compatibility state for the runtime report.
    pub fn xwayland_status(&self) -> &XwaylandStatus {
        &self.xwayland_status
    }

    /// Push every queued compositor-to-client event onto the client sockets.
    ///
    /// wayland-backend buffers outbound events per client (4 KiB by default) and
    /// only writes them out from an explicit flush. The registered display
    /// source is polled for readability, so it wakes up solely when a client
    /// sends a request. An idle client that is waiting for a wl_callback.done, a
    /// wl_keyboard.key or a pointer event therefore never wakes the server, and
    /// the server never wakes it: keystrokes and frame callbacks would sit in
    /// the server write buffer indefinitely. Flush after every event-loop
    /// iteration so delivery never depends on the client talking first.
    pub fn flush_clients(&self) -> Result<(), String> {
        let mut handle = self.display_handle.clone();
        handle
            .flush_clients()
            .map_err(|error| format!("Wayland client flush failed: {error}"))
    }
}

pub fn run() -> Result<(), Box<dyn Error>> {
    let mut event_loop: EventLoop<'static, WaylandState> = EventLoop::try_new()?;
    let mut server = WaylandState::register(&mut event_loop)?;
    println!(
        "XWayland compatibility status: {}",
        server.xwayland_status().describe()
    );

    event_loop.handle().insert_source(
        Signals::new(&[Signal::SIGINT, Signal::SIGTERM])?,
        move |event, _, state: &mut WaylandState| {
            println!("Wayland server shutdown signal: {:?}", event.signal());
            state.request_shutdown();
        },
    )?;

    let mut diagnostic_key_sequence_sent = false;
    while !server.shutdown_requested() {
        let dispatch_interval = if server.window_animations_active() {
            Duration::from_millis(16)
        } else {
            Duration::from_millis(250)
        };
        event_loop.dispatch(Some(dispatch_interval), &mut server)?;
        server.advance_window_animations(Instant::now());

        // The protocol smoke loop has no client-driven flush trigger either:
        // deliver injected keys and focus changes before waiting again.
        if let Err(error) = server.flush_clients() {
            return Err(error.into());
        }

        // The protocol smoke mode has no physical input backend. Inject one
        // harmless A-key press/release only after the entering window is fully
        // visible and eligible for keyboard focus.
        let interactive_surface_ready = server
            .mapped_toplevels()
            .iter()
            .any(|toplevel| !toplevel.closing && toplevel.opacity >= 1.0);
        if !diagnostic_key_sequence_sent && interactive_surface_ready {
            server.keyboard_input(Keycode::new(38), KeyState::Pressed, 1);
            server.keyboard_input(Keycode::new(38), KeyState::Released, 2);
            diagnostic_key_sequence_sent = true;
            println!("Wayland smoke injected one focused-client key press/release");
            if let Err(error) = server.flush_clients() {
                return Err(error.into());
            }
        }
    }

    if let Some(error) = server.dispatch_error() {
        return Err(error.into());
    }

    println!(
        "Wayland core server stopped; XWayland compatibility status: {}",
        server.xwayland_status().describe()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::{collections::HashSet, ffi::OsStr};

    use super::{
        bounded_toplevel_location, initial_toplevel_location, initial_toplevel_size,
        logical_output_size, pointer_press_changes_keyboard_focus,
        scene_entry_holds_keyboard_focus, should_replace_override_redirect_handle,
        x11_geometry_contains_point, x11_surface_commit_owns_mapping, x11_surface_location,
        KeyState, Keycode, Mode, Scale, Transform, X11WindowMapState,
    };

    #[test]
    fn transient_x11_geometry_tracks_parent_scene_offset() {
        assert_eq!(
            x11_surface_location(Some(((903, 394), (0, 0))), (164, 9)),
            (1067, 403)
        );
        assert_eq!(
            x11_surface_location(Some(((903, 394), (903, 394))), (164, 9)),
            (164, 9)
        );
        assert_eq!(x11_surface_location(None, (164, 9)), (164, 9));
        assert_eq!(
            x11_surface_location(Some(((i32::MAX, i32::MAX), (0, 0))), (1, 1)),
            (i32::MAX, i32::MAX)
        );
    }

    #[test]
    fn frame_snapshot_accepts_popup_surface_with_its_registered_root_binding() {
        let root = 10_u64;
        let popup = 11_u64;
        assert!(super::surface_matches_binding(&root, &root, None));
        assert!(super::surface_matches_binding(&root, &popup, Some(&root)));
        assert!(!super::surface_matches_binding(&root, &popup, None));
        assert!(!super::surface_matches_binding(
            &root,
            &popup,
            Some(&12_u64)
        ));
    }

    #[test]
    fn lifecycle_pointer_focus_refresh_preserves_last_hardware_timestamp() {
        let mut event_loop =
            calloop::EventLoop::<super::WaylandState>::try_new().expect("event loop");
        let mut server = super::WaylandState::register_with_options(&mut event_loop, false)
            .expect("wayland server");

        let location = super::Point::from((1278.0, 70.0));
        server.pointer_motion(location, 4_294_967_000);
        server.pointer_button(0x110, super::ButtonState::Released, 4_294_967_100);
        server.refresh_pointer_focus();

        assert_eq!(server.pointer_location, location);
        assert_eq!(
            server.pointer_time, 4_294_967_100,
            "map/unmap focus refreshes must reuse the latest libinput event timestamp"
        );
    }

    #[test]
    fn x11_override_redirect_buffer_commits_never_own_popup_mapping() {
        assert!(x11_surface_commit_owns_mapping(true, false));
        assert!(!x11_surface_commit_owns_mapping(true, true));
        assert!(!x11_surface_commit_owns_mapping(false, true));
    }

    #[test]
    fn unassociated_override_redirect_handle_never_replaces_associated_handle() {
        // An unassociated callback handle must not replace a previously
        // associated retained handle.
        assert!(!should_replace_override_redirect_handle(false, true));
        // A handle that resolves a wl_surface replaces the retained handle.
        assert!(should_replace_override_redirect_handle(true, true));
        // A handle without a surface still replaces a retained handle that
        // never resolved one.
        assert!(should_replace_override_redirect_handle(false, false));
        assert!(should_replace_override_redirect_handle(true, false));
    }

    #[test]
    fn scene_entries_hold_keyboard_focus_only_when_mapped_animation_finished_and_not_override_redirect(
    ) {
        assert!(scene_entry_holds_keyboard_focus(true, false, false));
        assert!(!scene_entry_holds_keyboard_focus(false, false, false));
        assert!(!scene_entry_holds_keyboard_focus(true, true, false));
        assert!(!scene_entry_holds_keyboard_focus(true, false, true));
    }

    #[test]
    fn pointer_activation_preserves_parent_keyboard_focus_for_override_redirect_popups() {
        assert!(pointer_press_changes_keyboard_focus(false));
        assert!(
            !pointer_press_changes_keyboard_focus(true),
            "override-redirect popup clicks must not steal keyboard focus from the owner"
        );
    }

    #[test]
    fn x11_geometry_contains_point_uses_override_redirect_x11_geometry() {
        let location = super::Point::from((900.0, 100.0));
        // Popup geometry 864,68 454x760 contains (900,100) but not (100,100).
        assert!(x11_geometry_contains_point(
            864.0, 68.0, 454.0, 760.0, location
        ));
        let outside = super::Point::from((100.0, 100.0));
        assert!(!x11_geometry_contains_point(
            864.0, 68.0, 454.0, 760.0, outside
        ));
        // Boundary points are exclusive on the max edges.
        let right_edge = super::Point::from((864.0 + 454.0, 68.0));
        assert!(!x11_geometry_contains_point(
            864.0, 68.0, 454.0, 760.0, right_edge
        ));
    }

    #[test]
    fn x11_map_state_survives_surface_association_order_without_false_mapping() {
        let mut state = X11WindowMapState::default();
        let window_id = 0x400001;

        // A surface association by itself does not establish an X11 map.
        assert!(!state.is_mapped(window_id));

        // MapNotify may arrive before xwayland-shell surface association.
        state.set_mapped(window_id, true);
        assert!(state.is_mapped(window_id));

        // An UnmapNotify before association must override the earlier map.
        state.set_mapped(window_id, false);
        assert!(!state.is_mapped(window_id));

        // A later MapNotify is authoritative, regardless of association order.
        state.set_mapped(window_id, true);
        assert!(state.is_mapped(window_id));
        state.remove(window_id);
        assert!(!state.is_mapped(window_id));
    }

    #[test]
    fn host_kitty_does_not_inherit_nix_graphics_overrides() {
        let command = super::kitty_command("wayland-test", None);
        assert!(
            command.get_args().any(|arg| arg == "--debug-gl"),
            "diagnostic Kitty must emit its GL/EGL renderer diagnostics"
        );
        for name in [
            "LD_LIBRARY_PATH",
            "__EGL_VENDOR_LIBRARY_FILENAMES",
            "ORRERY_NVIDIA_EGL_RUNTIME_DIR",
            "LIBGL_DRIVERS_PATH",
            "GBM_BACKENDS_PATH",
        ] {
            let value = command
                .get_envs()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| value);
            assert_eq!(value, Some(None), "{name} must be removed for host Kitty");
        }
    }

    /// WAYLAND_DEBUG must not reach Kitty's terminals by default: it
    /// propagates into every child process and floods them with protocol
    /// traces. Protocol capture stays available via ORRERY_WAYLAND_DEBUG=1.
    #[test]
    fn wayland_debug_is_opt_in_for_host_kitty() {
        let command = super::kitty_command("wayland-test", None);
        let debug = command
            .get_envs()
            .find(|(key, _)| *key == "WAYLAND_DEBUG")
            .map(|(_, value)| value);
        assert_eq!(
            debug,
            Some(None),
            "WAYLAND_DEBUG must be removed unless ORRERY_WAYLAND_DEBUG=1"
        );
    }

    /// Without a reserved XWayland display the compositor must not export a
    /// DISPLAY; once spawn reserves the display number (and until a failure
    /// withdraws it), launched clients receive it.
    #[test]
    fn client_display_follows_xwayland_readiness() {
        let without_display = super::kitty_command("wayland-test", None);
        let display = without_display
            .get_envs()
            .find(|(key, _)| *key == "DISPLAY")
            .map(|(_, value)| value);
        assert_eq!(
            display,
            Some(None),
            "DISPLAY must be removed when XWayland is disabled or unavailable"
        );

        let with_display = super::kitty_command("wayland-test", Some(7));
        let display = with_display
            .get_envs()
            .find(|(key, _)| *key == "DISPLAY")
            .map(|(_, value)| value);
        assert_eq!(
            display,
            Some(Some(OsStr::new(":7"))),
            "the assigned X11 display must be exported to launched clients"
        );
        let wayland_display = with_display
            .get_envs()
            .find(|(key, _)| *key == "WAYLAND_DISPLAY")
            .map(|(_, value)| value);
        assert_eq!(
            wayland_display,
            Some(Some(OsStr::new("wayland-test"))),
            "clients keep the compositor's Wayland socket"
        );
    }

    /// A failed XWayland service must withdraw the reserved display so later
    /// clients never inherit a dead DISPLAY.
    #[test]
    fn xwayland_failure_withdraws_display() {
        let mut event_loop =
            calloop::EventLoop::<super::WaylandState>::try_new().expect("event loop");
        let mut server = super::WaylandState::register_with_options(&mut event_loop, false)
            .expect("wayland server");

        // Simulate the display number published when spawn reserves the X11
        // lock, before XWayland reports ready.
        server.x_display_number = Some(3);
        server.fail_xwayland(
            "XWayland exited during startup".to_owned(),
            super::XwaylandRequirement::Optional,
        );
        assert_eq!(
            server.x_display_number, None,
            "a failed XWayland must withdraw DISPLAY for later clients"
        );
        assert!(matches!(
            server.xwayland_status(),
            super::XwaylandStatus::Failed { .. }
        ));
    }

    /// A swallowed Super+left press consumes its matching release; other
    /// buttons and unmatched releases must not clear an active move.
    #[test]
    fn super_move_release_consumes_only_its_matching_press() {
        use smithay::backend::input::ButtonState;

        let mut event_loop =
            calloop::EventLoop::<super::WaylandState>::try_new().expect("event loop");
        let mut server = super::WaylandState::register_with_options(&mut event_loop, false)
            .expect("wayland server");
        assert!(
            !server.super_move_active,
            "no move may start without a Super+left press"
        );

        // A release without a swallowed press must not touch drag state.
        server.move_drag = None;
        server.pointer_button(0x110, ButtonState::Released, 0);
        assert!(
            !server.super_move_active,
            "an unmatched left release must not claim a swallowed press"
        );

        // While a Super+left move is active, other buttons keep their own
        // semantics and must not end it.
        server.super_move_active = true;
        server.pointer_button(0x112, ButtonState::Released, 0);
        assert!(
            server.super_move_active,
            "a middle-button release must not end the Super+left move"
        );

        // The matching left release ends the move exactly once.
        server.pointer_button(0x110, ButtonState::Released, 0);
        assert!(
            !server.super_move_active && server.move_drag.is_none(),
            "the matching left release must end the Super+left move"
        );
        server.pointer_button(0x110, ButtonState::Released, 0);
        assert!(
            !server.super_move_active,
            "a repeated release must remain harmless"
        );
    }

    #[test]
    fn xwayland_requirement_parsing_is_strict() {
        use super::XwaylandRequirement;
        use super::XwaylandRequirement::{Disabled, Optional, Required};

        assert_eq!(XwaylandRequirement::from_env_value(None), Ok(Optional));
        assert_eq!(XwaylandRequirement::from_env_value(Some("")), Ok(Optional));
        assert_eq!(
            XwaylandRequirement::from_env_value(Some("optional")),
            Ok(Optional)
        );
        assert_eq!(
            XwaylandRequirement::from_env_value(Some("required")),
            Ok(Required)
        );
        assert_eq!(
            XwaylandRequirement::from_env_value(Some("disabled")),
            Ok(Disabled)
        );
        let error = XwaylandRequirement::from_env_value(Some("on"))
            .expect_err("unknown values must be rejected");
        assert!(
            error.contains("ORRERY_XWAYLAND") && error.contains("optional"),
            "the error must name the variable and the accepted values: {error}"
        );
    }

    #[test]
    fn xwayland_binary_lookup_uses_path_entries() {
        let root =
            std::env::temp_dir().join(format!("orrery-xwayland-test-{}", std::process::id()));
        let bin = root.join("bin");
        std::fs::create_dir_all(&bin).expect("create fake PATH entry");
        std::fs::write(bin.join("Xwayland"), b"#! /bin/true\n").expect("fake Xwayland");

        let found =
            super::find_xwayland_binary(Some(bin.as_os_str())).expect("Xwayland on the fake PATH");
        assert_eq!(found, bin.join("Xwayland"));

        let missing = root.join("empty");
        std::fs::create_dir_all(&missing).expect("create empty PATH entry");
        assert_eq!(
            super::find_xwayland_binary(Some(missing.as_os_str())),
            None,
            "an empty PATH entry must not resolve Xwayland"
        );
        assert_eq!(super::find_xwayland_binary(None), None);

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn xwayland_status_describes_runtime_report_values() {
        use super::XwaylandStatus;

        assert_eq!(XwaylandStatus::Disabled.describe(), "disabled");
        assert_eq!(
            XwaylandStatus::Ready { display: 4 }.describe(),
            "ready DISPLAY=:4"
        );
        assert!(XwaylandStatus::Starting.describe().contains("starting"));
        assert!(XwaylandStatus::Unavailable {
            reason: "host `Xwayland` binary not found on PATH".to_owned()
        }
        .describe()
        .contains("unavailable"));
        assert!(XwaylandStatus::Failed {
            reason: "XWayland exited during startup".to_owned()
        }
        .describe()
        .contains("failed"));
    }

    #[test]
    fn compositor_shortcut_consumes_matching_press_and_release() {
        let mut consumed = HashSet::new();
        let f4 = Keycode::new(70);
        assert!(super::intercept_shortcut_key(
            &mut consumed,
            true,
            false,
            false,
            f4,
            KeyState::Pressed,
        ));
        assert!(super::intercept_shortcut_key(
            &mut consumed,
            false,
            false,
            false,
            f4,
            KeyState::Released,
        ));
        assert!(consumed.is_empty());
    }

    #[test]
    fn super_enter_consumes_both_edges_and_ordinary_enter_is_forwarded() {
        let mut consumed = HashSet::new();
        let enter = Keycode::new(36);
        assert!(super::is_first_shortcut_press(
            &consumed,
            enter,
            KeyState::Pressed
        ));
        assert!(super::intercept_shortcut_key(
            &mut consumed,
            false,
            true,
            false,
            enter,
            KeyState::Pressed
        ));
        assert!(!super::is_first_shortcut_press(
            &consumed,
            enter,
            KeyState::Pressed
        ));
        // Key repeat is still consumed, but is not a new launch edge.
        assert!(super::intercept_shortcut_key(
            &mut consumed,
            false,
            true,
            false,
            enter,
            KeyState::Pressed
        ));
        assert!(super::intercept_shortcut_key(
            &mut consumed,
            false,
            false,
            false,
            enter,
            KeyState::Released
        ));
        assert!(consumed.is_empty());
        assert!(!super::intercept_shortcut_key(
            &mut consumed,
            false,
            false,
            false,
            enter,
            KeyState::Pressed
        ));
    }

    #[test]
    fn super_shift_q_consumes_both_edges_for_compositor_shutdown() {
        let mut consumed = HashSet::new();
        let q = Keycode::new(24);
        assert!(super::intercept_shortcut_key(
            &mut consumed,
            false,
            true,
            true,
            q,
            KeyState::Pressed
        ));
        assert!(!super::is_first_shortcut_press(
            &consumed,
            q,
            KeyState::Pressed
        ));
        assert!(super::intercept_shortcut_key(
            &mut consumed,
            false,
            false,
            false,
            q,
            KeyState::Released
        ));
        assert!(consumed.is_empty());
    }

    #[test]
    fn ordinary_key_events_are_not_consumed_as_shortcuts() {
        let mut consumed = HashSet::new();
        let letter = Keycode::new(38);
        assert!(!super::intercept_shortcut_key(
            &mut consumed,
            true,
            false,
            false,
            letter,
            KeyState::Pressed,
        ));
        assert!(!super::intercept_shortcut_key(
            &mut consumed,
            true,
            false,
            false,
            letter,
            KeyState::Released,
        ));
        assert!(consumed.is_empty());
    }

    #[test]
    fn bounded_cascade_stays_inside_output_with_suggested_window_size() {
        assert_eq!(
            bounded_toplevel_location(4, (1920, 1080), (1536, 864)),
            (240, 48)
        );
        assert_eq!(
            bounded_toplevel_location(10, (800, 600), (640, 480)),
            (48, 72)
        );
        assert_eq!(
            bounded_toplevel_location(0, (320, 240), (256, 192)),
            (48, 48)
        );
    }

    #[test]
    fn logical_output_size_handles_scale_and_rotation() {
        let mode = Mode {
            size: (1920, 1080).into(),
            refresh: 60_000,
        };
        assert_eq!(
            logical_output_size(mode, Scale::Integer(2), Transform::_90),
            Some((540, 960))
        );
        assert_eq!(
            logical_output_size(mode, Scale::Fractional(1.5), Transform::Normal),
            Some((1280, 720))
        );
    }

    #[test]
    fn initial_size_respects_scale_and_rotation() {
        let mode = Mode {
            size: (1920, 1080).into(),
            refresh: 60_000,
        };
        assert_eq!(
            initial_toplevel_size(mode, Scale::Integer(1), Transform::Normal),
            Some((1536, 864))
        );
        assert_eq!(
            initial_toplevel_size(mode, Scale::Integer(2), Transform::_90),
            Some((432, 768))
        );
        assert_eq!(
            initial_toplevel_size(mode, Scale::Fractional(1.5), Transform::Normal),
            Some((1024, 576))
        );
    }

    #[test]
    fn initial_size_rejects_invalid_scale() {
        let mode = Mode {
            size: (1920, 1080).into(),
            refresh: 60_000,
        };
        assert_eq!(
            initial_toplevel_size(mode, Scale::Fractional(f64::NAN), Transform::Normal),
            None
        );
        assert_eq!(
            initial_toplevel_size(mode, Scale::Integer(0), Transform::Normal),
            None
        );
    }

    #[test]
    fn cascade_positions_are_deterministic_and_wrap_columns() {
        assert_eq!(initial_toplevel_location(0), (48, 48));
        assert_eq!(initial_toplevel_location(1), (96, 48));
        assert_eq!(initial_toplevel_location(4), (240, 48));
        assert_eq!(initial_toplevel_location(5), (48, 96));
        assert_eq!(initial_toplevel_location(10), (48, 144));
    }

    #[test]
    fn cascade_row_saturates_instead_of_overflowing() {
        assert_eq!(initial_toplevel_location(usize::MAX).1, i32::MAX);
    }

    /// The display source only wakes when a client sends a request, and it is
    /// the only place the server used to flush. Compositor-generated events -
    /// wl_callback.done after a page flip, wl_keyboard.key, focus changes,
    /// wl_output publication - therefore sat in wayland-backend's per-client
    /// 4 KiB write buffer until the client happened to talk first. An idle
    /// client waiting for a frame callback or a keystroke deadlocked against
    /// the server. This pins the compositor-driven flush.
    #[test]
    fn compositor_generated_events_are_held_until_the_server_flushes() {
        use std::{
            io::{ErrorKind, Read, Write},
            os::unix::net::UnixStream,
            time::Duration,
        };

        fn drain(client: &mut UnixStream) {
            let mut scratch = [0u8; 4096];
            loop {
                match client.read(&mut scratch) {
                    Ok(0) => panic!("client socket closed while draining"),
                    Ok(_) => {}
                    Err(error)
                        if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) =>
                    {
                        return;
                    }
                    Err(error) => panic!("unexpected read error while draining: {error}"),
                }
            }
        }

        let mut event_loop =
            calloop::EventLoop::<super::WaylandState>::try_new().expect("event loop");
        let mut server = super::WaylandState::register_with_options(&mut event_loop, false)
            .expect("wayland server");
        assert!(
            !matches!(
                server.xwayland_status(),
                super::XwaylandStatus::Ready { .. }
            ),
            "protocol-only registration must not start XWayland"
        );

        // The socket name is relative to XDG_RUNTIME_DIR, exactly as clients
        // resolve WAYLAND_DISPLAY.
        let socket_path = std::env::var_os("XDG_RUNTIME_DIR")
            .map(std::path::PathBuf::from)
            .expect("XDG_RUNTIME_DIR must be set")
            .join(server.socket_name());
        let mut client = UnixStream::connect(&socket_path).expect("connect to the ORRERY socket");
        client
            .set_read_timeout(Some(Duration::from_millis(250)))
            .expect("client read timeout");

        // Accept the connection on the server's event loop.
        event_loop
            .dispatch(Some(Duration::from_millis(100)), &mut server)
            .expect("accept dispatch");

        // wl_display.get_registry(new id wl_registry#2): object=1, opcode=1,
        // size=12, argument=2. wl_display request opcodes are sync=0,
        // get_registry=1, so opcode 0 would only allocate a wl_callback and
        // leave the client with no registry to announce globals to.
        let mut request = Vec::new();
        request.extend_from_slice(&1u32.to_ne_bytes());
        request.extend_from_slice(&1u16.to_ne_bytes());
        request.extend_from_slice(&12u16.to_ne_bytes());
        request.extend_from_slice(&2u32.to_ne_bytes());
        client.write_all(&request).expect("send get_registry");

        event_loop
            .dispatch(Some(Duration::from_millis(100)), &mut server)
            .expect("registry dispatch");

        // The client's own request woke the display source, which dispatches
        // and flushes; the initial globals must already have arrived.
        let mut buffer = [0u8; 4096];
        let initial = client.read(&mut buffer).expect("initial registry globals");
        assert!(
            initial >= 8,
            "expected wl_registry globals, got {initial} bytes"
        );
        drain(&mut client);

        // Publishing an output is purely compositor-generated: no client
        // request arrives to wake the display source.
        server
            .publish_outputs(&[(
                "ORRERY-TEST".to_owned(),
                Mode {
                    size: (1920, 1080).into(),
                    refresh: 60_000,
                },
                None,
            )])
            .expect("publish output");

        match client.read(&mut buffer) {
            Ok(0) => panic!("client socket closed before the flush"),
            Ok(_) => panic!("output globals reached the client without an explicit flush"),
            Err(error) if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {}
            Err(error) => panic!("unexpected read error before the flush: {error}"),
        }

        server.flush_clients().expect("flush queued events");

        let received = client.read(&mut buffer).expect("flushed events");
        assert!(
            received >= 8,
            "expected the wl_output global after the flush, received {received} bytes"
        );
    }
}
