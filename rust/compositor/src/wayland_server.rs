//! Smithay Wayland protocol server bootstrap and reusable calloop registration.
//!
//! The server exposes compositor, subcompositor, SHM and XDG Shell globals.
//! Its sources can be registered into the DRM backend's event loop so protocol
//! dispatch and device/session events share one compositor-owned dispatch domain.

use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    error::Error,
    process::Command,
    rc::Rc,
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
    time::{Duration, SystemTime, UNIX_EPOCH},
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
    input::{
        keyboard::{FilterResult, KeyboardHandle, XkbConfig},
        pointer::{ButtonEvent, CursorImageStatus, MotionEvent, PointerHandle},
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
        xwayland_shell::{XWaylandShellHandler, XWaylandShellState},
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
    },
    xwayland::{XWayland, XWaylandEvent, X11Wm, X11Surface, XwmHandler, xwm::{XwmId, Reorder, ResizeEdge}},
};

/// Build a host Kitty client environment without leaking Nix's runtime
/// library path. Kitty is a host executable: it must resolve libEGL, GLVND,
/// NVIDIA's EGL ICD and all driver dependencies from the host loader paths.
/// Injecting even a filtered NVIDIA-only LD_LIBRARY_PATH can make GLVND load a
/// mixed host/Nix EGL stack; the compositor's Nix runtime path is not suitable
/// for this separate host process.
fn kitty_command(socket_name: &str) -> Command {
    let mut command = Command::new("kitty");
    command
        // Capture the client's actual GL/EGL renderer and GLFW diagnostics in
        // the unified launch log. Mapping alone does not prove Kitty rendered.
        .arg("--debug-gl")
        // Capture the actual wl_keyboard.enter/key protocol messages. A compositor-side
        // call to KeyboardHandle::input is not proof that the client received them.
        .env("WAYLAND_DEBUG", "client")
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

    command
}

#[derive(Default)]
struct WaylandClientState {
    compositor: CompositorClientState,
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
    keycode: Keycode,
    key_state: KeyState,
) -> bool {
    let raw = keycode.raw();
    // Libinput's Smithay backend converts evdev keycodes to XKB by adding 8.
    let alt_shortcut_key = matches!(raw, 70 | 111 | 113 | 114 | 116);
    let super_shortcut_key = raw == 36;
    match key_state {
        KeyState::Pressed => {
            let intercept =
                (alt_shortcut_key && alt_pressed) || (super_shortcut_key && super_pressed);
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
}

/// Mapped XDG toplevel and its compositor-owned physical position.
#[derive(Clone)]
pub struct MappedToplevel {
    pub surface: WlSurface,
    /// Generation-scoped identity used to join this native surface to the scene projection.
    pub binding_id: SurfaceBindingId,
    pub location: (i32, i32),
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
}

struct WaylandState {
    compositor: CompositorState,
    xwayland_shell: XWaylandShellState,
    xwm: Option<X11Wm>,
    xdisplay: Option<u32>,
    xdg_shell: XdgShellState,
    _xdg_decoration: XdgDecorationState,
    shm: ShmState,
    outputs: Vec<Output>,
    scene_toplevels: Vec<SceneToplevel>,
    surface_bindings: SurfaceBindingRegistry<WlSurface>,
    frame_callbacks: HashMap<u64, Vec<wl_callback::WlCallback>>,
    next_toplevel_index: usize,
    seat_state: SeatState<Self>,
    seat: Seat<Self>,
    keyboard: Option<KeyboardHandle<Self>>,
    pointer: Option<PointerHandle<Self>>,
    pointer_location: Point<f64, Logical>,
    /// Active middle-button drag; the compositor owns top-level placement.
    move_drag: Option<(WlSurface, Point<f64, Logical>)>,
    /// Tracks physical Alt state for the minimal Alt+F4/window-resize bindings.
    left_alt_pressed: bool,
    right_alt_pressed: bool,
    /// Tracks both Super keys for the Super+Enter terminal binding.
    left_super_pressed: bool,
    right_super_pressed: bool,
    /// Shortcut key presses consumed by the compositor; retain until matching release.
    consumed_shortcut_keys: HashSet<Keycode>,
    shutdown_requested: bool,
    dispatch_error: Option<String>,
    render_requested: bool,
    diagnostic_key_events: u64,
    diagnostic_forwarded_keys: u64,
    diagnostic_intercepted_keys: u64,
    diagnostic_unavailable_keys: u64,
}

impl WaylandState {
    /// Keep keyboard focus on a mapped toplevel after unmap or destruction.
    /// If the current focus is no longer eligible, fall back to the topmost
    /// mapped toplevel; an empty scene receives no keyboard focus.
    fn repair_keyboard_focus(&mut self) {
        let focused_is_mapped = self
            .keyboard
            .as_ref()
            .and_then(|keyboard| keyboard.current_focus())
            .is_some_and(|focused| {
                self.scene_toplevels
                    .iter()
                    .any(|window| window.mapped && window.surface == focused)
            });
        if focused_is_mapped {
            return;
        }

        let next_focus = self
            .scene_toplevels
            .iter()
            .rev()
            .find(|window| window.mapped)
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
        &client
            .get_data::<WaylandClientState>()
            .expect("Wayland client data installed at insertion")
            .compositor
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

        // Let Smithay validate and track attached wl_buffer objects. The DRM
        // backend imports committed surface trees when constructing GLES elements.
        on_commit_buffer_handler::<Self>(surface);

        let mut mapping_changed = false;
        if let Some(root) = root_surface(surface) {
            if let Some(toplevel) = self
                .scene_toplevels
                .iter_mut()
                .find(|toplevel| toplevel.surface == root)
            {
                // A descendant commit can alter the aggregate surface-tree
                // extent. Advance the owning root revision for every commit.
                toplevel.surface_revision = toplevel.surface_revision.saturating_add(1);
                // Mapping lifecycle is owned only by the XDG root surface.
                if root == *surface {
                    if let Some(mapped) = buffer_update {
                        if toplevel.mapped != mapped {
                            toplevel.mapped = mapped;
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
        let index = self.next_toplevel_index;
        self.next_toplevel_index = self.next_toplevel_index.saturating_add(1);
        let output_geometry = self.outputs.first().and_then(|output| {
            let mode = output.current_mode()?;
            let scale = output.current_scale();
            let transform = output.current_transform();
            let logical_size = logical_output_size(mode, scale, transform)?;
            let suggested_size = initial_toplevel_size(mode, scale, transform)?;
            Some((logical_size, suggested_size))
        });
        let location = output_geometry.map_or_else(
            || initial_toplevel_location(index),
            |(output_size, window_size)| bounded_toplevel_location(index, output_size, window_size),
        );
        let binding_id = self
            .surface_bindings
            .register(wl_surface.clone())
            .expect("surface binding sequence exhausted");
        self.scene_toplevels.push(SceneToplevel {
            surface: wl_surface.clone(),
            binding_id,
            location,
            mapped: false,
            surface_revision: 0,
        });
        println!(
            "Scene toplevel created: {:?} location={location:?}",
            wl_surface.id()
        );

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
        if let Some(index) = self
            .scene_toplevels
            .iter()
            .position(|toplevel| toplevel.surface == wl_surface)
        {
            let toplevel = self.scene_toplevels.remove(index);
            if self
                .move_drag
                .as_ref()
                .is_some_and(|(dragged, _)| dragged == &wl_surface)
            {
                self.move_drag = None;
            }
            let removed_binding = self.surface_bindings.remove(toplevel.binding_id);
            debug_assert!(removed_binding.is_some());
            println!(
                "Scene toplevel destroyed: {:?}, was_mapped={}",
                wl_surface.id(),
                toplevel.mapped
            );
            self.repair_keyboard_focus();
        }
    }

    fn new_popup(&mut self, _surface: PopupSurface, _positioner: PositionerState) {
        // Popup protocol objects are tracked by XdgShellState; placement is
        // not implemented until the workspace/scene policy exists.
    }

    fn grab(&mut self, _surface: PopupSurface, _seat: wl_seat::WlSeat, _serial: Serial) {
        // No wl_seat is advertised by this bootstrap, so popup grabs are not
        // currently available to clients.
    }

    fn reposition_request(
        &mut self,
        _surface: PopupSurface,
        _positioner: PositionerState,
        _token: u32,
    ) {
        // Positioner updates are retained by Smithay; no scene placement yet.
    }
}


impl XWaylandShellHandler for WaylandState {
    fn xwayland_shell_state(&mut self) -> &mut XWaylandShellState {
        &mut self.xwayland_shell
    }

    fn surface_associated(&mut self, _xwm: XwmId, surface: WlSurface, _window: X11Surface) {
        if self.scene_toplevels.iter().any(|entry| entry.surface == surface) {
            return;
        }
        let index = self.next_toplevel_index;
        self.next_toplevel_index = self.next_toplevel_index.saturating_add(1);
        let output_geometry = self.outputs.first().and_then(|output| {
            let mode = output.current_mode()?;
            Some((
                logical_output_size(mode, output.current_scale(), output.current_transform())?,
                initial_toplevel_size(mode, output.current_scale(), output.current_transform())?,
            ))
        });
        let location = output_geometry.map_or_else(
            || initial_toplevel_location(index),
            |(output_size, window_size)| bounded_toplevel_location(index, output_size, window_size),
        );
        let binding_id = match self.surface_bindings.register(surface.clone()) {
            Ok(id) => id,
            Err(error) => {
                eprintln!("XWayland surface association rejected: {error}");
                return;
            }
        };
        self.scene_toplevels.push(SceneToplevel {
            surface: surface.clone(),
            binding_id,
            location,
            mapped: false,
            surface_revision: 0,
        });
        self.render_requested = true;
        println!("XWayland surface associated: {:?} location={location:?}", surface.id());
    }
}

impl XwmHandler for WaylandState {
    fn xwm_state(&mut self, _xwm: XwmId) -> &mut X11Wm {
        self.xwm.as_mut().expect("XWayland XWM requested before readiness")
    }

    fn new_window(&mut self, _xwm: XwmId, _window: X11Surface) {}
    fn new_override_redirect_window(&mut self, _xwm: XwmId, _window: X11Surface) {}

    fn map_window_request(&mut self, _xwm: XwmId, window: X11Surface) {
        if let Err(error) = window.set_mapped(true) {
            eprintln!("XWayland map request failed: {error}");
            return;
        }
        if let Some(surface) = window.wl_surface() {
            if let Some(entry) = self.scene_toplevels.iter_mut().find(|entry| entry.surface == surface) {
                entry.mapped = true;
                self.render_requested = true;
                if let Some(keyboard) = self.keyboard.clone() {
                    keyboard.set_focus(self, Some(surface), SERIAL_COUNTER.next_serial());
                }
            } else {
                eprintln!("XWayland mapped window has no associated wl_surface: {:?}", window.window_id());
            }
        }
    }

    fn mapped_override_redirect_window(&mut self, _xwm: XwmId, window: X11Surface) {
        if let Some(surface) = window.wl_surface() {
            if let Some(entry) = self.scene_toplevels.iter_mut().find(|entry| entry.surface == surface) {
                entry.mapped = true;
                self.render_requested = true;
            }
        }
    }

    fn unmapped_window(&mut self, _xwm: XwmId, window: X11Surface) {
        if let Some(surface) = window.wl_surface() {
            if let Some(entry) = self.scene_toplevels.iter_mut().find(|entry| entry.surface == surface) {
                entry.mapped = false;
                self.render_requested = true;
                self.repair_keyboard_focus();
            }
        }
        if !window.is_override_redirect() {
            let _ = window.set_mapped(false);
        }
    }

    fn destroyed_window(&mut self, _xwm: XwmId, window: X11Surface) {
        if let Some(surface) = window.wl_surface() {
            if let Some(index) = self.scene_toplevels.iter().position(|entry| entry.surface == surface) {
                let entry = self.scene_toplevels.remove(index);
                let _ = self.surface_bindings.remove(entry.binding_id);
                self.render_requested = true;
                self.repair_keyboard_focus();
            }
        }
    }

    fn configure_request(&mut self, _xwm: XwmId, window: X11Surface, x: Option<i32>, y: Option<i32>, w: Option<u32>, h: Option<u32>, _reorder: Option<Reorder>) {
        if window.is_override_redirect() { return; }
        let mut geometry = window.last_configure();
        if let Some(x) = x { geometry.loc.x = x; }
        if let Some(y) = y { geometry.loc.y = y; }
        if let Some(w) = w { geometry.size.w = i32::try_from(w).unwrap_or(i32::MAX).max(1); }
        if let Some(h) = h { geometry.size.h = i32::try_from(h).unwrap_or(i32::MAX).max(1); }
        if let Err(error) = window.configure(geometry) {
            eprintln!("XWayland configure request failed: {error}");
        }
    }

    fn configure_notify(&mut self, _xwm: XwmId, window: X11Surface, geometry: smithay::utils::Rectangle<i32, Logical>, _above: Option<u32>) {
        if let Some(surface) = window.wl_surface() {
            if let Some(entry) = self.scene_toplevels.iter_mut().find(|entry| entry.surface == surface) {
                entry.location = (geometry.loc.x, geometry.loc.y);
                entry.surface_revision = entry.surface_revision.saturating_add(1);
                self.render_requested = true;
            }
        }
    }

    fn resize_request(&mut self, _xwm: XwmId, _window: X11Surface, _button: u32, _edge: ResizeEdge) {}
    fn move_request(&mut self, _xwm: XwmId, _window: X11Surface, _button: u32) {}
    fn allow_selection_access(&mut self, _xwm: XwmId, _selection: smithay::wayland::selection::SelectionTarget) -> bool { false }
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

/// A Wayland server whose socket and display sources are registered on a calloop
/// event loop owned by the caller. This permits DRM, libseat, udev and Wayland
/// events to share one dispatch loop without making Wayland own the loop.
#[derive(Clone)]
pub struct WaylandServer {
    state: Rc<RefCell<WaylandState>>,
    display_handle: DisplayHandle,
    socket_name: String,
}

impl WaylandServer {
    pub fn register(event_loop: &mut EventLoop<()>) -> Result<Self, Box<dyn Error>> {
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
        let state = Rc::new(RefCell::new(WaylandState {
            compositor,
            xwayland_shell,
            xwm: None,
            xdisplay: None,
            xdg_shell,
            _xdg_decoration: xdg_decoration,
            shm,
            outputs: Vec::new(),
            scene_toplevels: Vec::new(),
            surface_bindings: SurfaceBindingRegistry::new(binding_generation),
            frame_callbacks: HashMap::new(),
            next_toplevel_index: 0,
            seat_state,
            seat,
            keyboard: Some(keyboard),
            pointer: Some(pointer),
            pointer_location: Point::from((0.0, 0.0)),
            move_drag: None,
            left_alt_pressed: false,
            right_alt_pressed: false,
            left_super_pressed: false,
            right_super_pressed: false,
            consumed_shortcut_keys: HashSet::new(),
            shutdown_requested: false,
            dispatch_error: None,
            render_requested: true,
            diagnostic_key_events: 0,
            diagnostic_forwarded_keys: 0,
            diagnostic_intercepted_keys: 0,
            diagnostic_unavailable_keys: 0,
        }));

        // The wl_seat global and its stable keyboard/pointer capabilities are
        // published before the first client can bind. libinput supplies events,
        // not the lifetime of the compositor's advertised seat contract.

        let socket = ListeningSocketSource::new_auto()?;
        let socket_name = socket.socket_name().to_string_lossy().into_owned();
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
        // Display remains owned by this registered Generic source.
        let display_source = Generic::new(display, Interest::READ, PollMode::Level);
        let callback_state = Rc::clone(&state);
        event_loop
            .handle()
            .insert_source(display_source, move |_, display, _| {
                // SAFETY: the Display remains owned by this registered Generic
                // source; this callback only dispatches/flushes it and never moves
                // or drops it.
                let display = unsafe { display.get_mut() };
                let mut state = callback_state.borrow_mut();
                if let Err(error) = display.dispatch_clients(&mut *state) {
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
            })?;


        // XWayland is a managed compatibility service. Native Wayland remains
        // available if the host Xwayland executable is not installed.
        let xwayland_result = XWayland::spawn(
            &display_handle,
            None,
            std::iter::empty::<(String, String)>(),
            std::iter::empty::<String>(),
            true,
            std::process::Stdio::null(),
            std::process::Stdio::null(),
            |_| (),
        );
        match xwayland_result {
            Ok((xwayland, xwayland_client)) => {
                let wm_display_handle = display_handle.clone();
                let xwm_state = Rc::clone(&state);
                let xwm_loop = event_loop.handle().clone();
                event_loop.handle().insert_source(xwayland, move |event, _, _| {
                    match event {
                        XWaylandEvent::Ready { x11_socket, display_number } => {
                            match X11Wm::start_wm(xwm_loop.clone(), &wm_display_handle, x11_socket, xwayland_client.clone()) {
                                Ok(wm) => {
                                    let mut state = xwm_state.borrow_mut();
                                    state.xwm = Some(wm);
                                    state.xdisplay = Some(display_number);
                                    println!("XWayland ready: DISPLAY=:{display_number}; X11 window manager attached");
                                }
                                Err(error) => {
                                    eprintln!("XWayland window-manager attachment failed: {error}");
                                    xwm_state.borrow_mut().dispatch_error = Some(format!("XWayland XWM attach failed: {error}"));
                                }
                            }
                        }
                        XWaylandEvent::Error => {
                            eprintln!("XWayland exited during startup; native Wayland remains available");
                        }
                    }
                })?;
            }
            Err(error) => {
                eprintln!("XWayland unavailable ({error}); native Wayland remains available");
            }
        }

        println!("Wayland core server registered: socket={socket_name}");
        println!("Initial globals: wl_compositor, wl_subcompositor, wl_shm, xdg_wm_base, zxdg_decoration_manager_v1");
        println!(
            "KMS-backed wl_output globals are published only after initial DRM frame submission."
        );
        println!(
            "wl_seat global published with keyboard and pointer capabilities; physical events follow libinput."
        );
        println!("Client presentation is supplied by the DRM compositor backend; this server owns protocol and input state.");

        Ok(Self {
            state,
            display_handle,
            socket_name,
        })
    }

    /// Publish KMS outputs after their initial buffered frame has been queued.
    /// The caller supplies only outputs from the active DRM generation.
    pub fn publish_outputs(&self, descriptors: &[(String, Mode)]) -> Result<usize, String> {
        let mut state = self.state.borrow_mut();
        if !state.outputs.is_empty() {
            return Err("Wayland output globals have already been published".to_owned());
        }

        let mut position_x = 0_i32;
        for (name, mode) in descriptors {
            if name.trim().is_empty() || state.outputs.iter().any(|output| output.name() == *name) {
                return Err(format!(
                    "invalid or duplicate Wayland output name: {name:?}"
                ));
            }
            if mode.size.w <= 0 || mode.size.h <= 0 || mode.refresh <= 0 {
                return Err(format!("invalid mode for Wayland output {name}: {mode:?}"));
            }

            let output = Output::new(
                name.clone(),
                PhysicalProperties {
                    size: (0, 0).into(),
                    subpixel: Subpixel::Unknown,
                    make: "Unknown".to_owned(),
                    model: "DRM output".to_owned(),
                },
            );
            output.set_preferred(*mode);
            output.change_current_state(
                Some(*mode),
                Some(Transform::Normal),
                Some(Scale::Integer(1)),
                Some((position_x, 0).into()),
            );
            let _global = output.create_global::<WaylandState>(&self.display_handle);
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
        &self,
        frame_id: u64,
        surfaces: &[MappedToplevel],
    ) -> Result<usize, String> {
        // Reject snapshots that outlived their native toplevel. The opaque
        // binding token is the compositor-local authority for this lookup.
        {
            let state = self.state.borrow();
            for toplevel in surfaces {
                match state.surface_bindings.get(toplevel.binding_id) {
                    Some(surface) if surface == &toplevel.surface => {}
                    _ => {
                        return Err(format!(
                            "stale or mismatched surface binding: {}",
                            toplevel.binding_id
                        ));
                    }
                }
            }
        }

        // Check before taking callbacks out of Smithay's committed surface
        // state. A duplicate frame ID must not consume callbacks and then fail.
        if self.state.borrow().frame_callbacks.contains_key(&frame_id) {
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
        self.state
            .borrow_mut()
            .frame_callbacks
            .insert(frame_id, captured);
        Ok(count)
    }

    /// Send wl_callback.done only for callbacks associated with a frame that
    /// has actually completed presentation.
    pub fn complete_frame_callbacks(&self, frame_id: u64, time_ms: u32) -> usize {
        let callbacks = self
            .state
            .borrow_mut()
            .frame_callbacks
            .remove(&frame_id)
            .unwrap_or_default();
        let count = callbacks.len();
        for callback in callbacks {
            callback.done(time_ms);
        }
        count
    }

    /// Snapshot mapped XDG toplevel roots for the compositor renderer.
    /// The returned protocol objects keep surfaces alive while a frame is built;
    /// scene geometry and workspace assignment are intentionally not implied.
    pub fn mapped_toplevels(&self) -> Vec<MappedToplevel> {
        let mapped = self
            .state
            .borrow()
            .scene_toplevels
            .iter()
            .filter(|toplevel| toplevel.mapped)
            .map(|toplevel| {
                (
                    toplevel.surface.clone(),
                    toplevel.binding_id,
                    toplevel.location,
                    toplevel.surface_revision,
                )
            })
            .collect::<Vec<_>>();

        mapped
            .into_iter()
            .map(|(surface, binding_id, location, surface_revision)| {
                // RendererSurfaceState exposes the current logical surface
                // extent after Smithay has processed the committed buffer and
                // viewporter state. Never derive it from output DPI or buffer
                // pixels. None means no valid current geometry is available.
                let surface_size =
                    with_renderer_surface_state(&surface, |state| state.surface_size())
                        .flatten()
                        .map(|size| (size.w, size.h));
                // Geometry is not consumed by the renderer or current scene
                // policy. Computing aggregate bounds here walked every subsurface
                // tree on every frame, duplicating Smithay's own render-tree walk
                // and making client commits (notably terminal redraws) expensive.
                // Keep the snapshot fields inert until a layout consumer exists.
                MappedToplevel {
                    surface,
                    binding_id,
                    location,
                    surface_size,
                    surface_tree_bounds: None,
                    surface_revision,
                }
            })
            .collect()
    }

    /// Reflect the currently connected physical input capabilities in wl_seat.
    pub fn update_input_capabilities(
        &self,
        has_keyboard: bool,
        has_pointer: bool,
    ) -> Result<(), String> {
        let mut state = self.state.borrow_mut();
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
    pub fn keyboard_input(&self, keycode: Keycode, key_state: KeyState, time: u32) {
        let mut state = self.state.borrow_mut();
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
                state
                    .scene_toplevels
                    .iter()
                    .any(|window| window.mapped && window.surface == *surface)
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
            keycode,
            key_state,
        );

        if keycode.raw() == 36
            && key_state == KeyState::Pressed
            && super_pressed
            && intercept_shortcut
            && launch_kitty
        {
            match kitty_command(&self.socket_name).spawn() {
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
        state.scene_toplevels.iter().rev().find_map(|toplevel| {
            if !toplevel.mapped {
                return None;
            }
            let size = with_renderer_surface_state(&toplevel.surface, |surface_state| {
                surface_state.surface_size()
            })
            .flatten()?;
            let left = f64::from(toplevel.location.0);
            let top = f64::from(toplevel.location.1);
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
    pub fn pointer_motion(&self, location: Point<f64, Logical>, time: u32) {
        let mut state = self.state.borrow_mut();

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
        state.render_requested = true;
        let focus = Self::surface_under_pointer(&state, location);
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
    pub fn pointer_button(&self, button: u32, button_state: ButtonState, time: u32) {
        let mut state = self.state.borrow_mut();
        state.render_requested = true;

        // BTN_MIDDLE (0x112) starts/stops compositor-side window movement.
        if button == 0x112 {
            match button_state {
                ButtonState::Pressed => {
                    if let Some((surface, _)) =
                        Self::surface_under_pointer(&state, state.pointer_location)
                    {
                        state.move_drag = Some((surface, state.pointer_location));
                    }
                }
                ButtonState::Released => state.move_drag = None,
            }
        }

        if button == 0x110 && button_state == ButtonState::Pressed {
            let location = state.pointer_location;
            if let Some((surface, _)) = Self::surface_under_pointer(&state, location) {
                if let Some(index) = state
                    .scene_toplevels
                    .iter()
                    .position(|toplevel| toplevel.surface == surface)
                {
                    let toplevel = state.scene_toplevels.remove(index);
                    state.scene_toplevels.push(toplevel);
                }
                if let Some(keyboard) = state.keyboard.clone() {
                    keyboard.set_focus(&mut *state, Some(surface), SERIAL_COUNTER.next_serial());
                }
            }
        }

        let button_focus =
            Self::surface_under_pointer(&state, state.pointer_location).map(|(surface, _)| surface);
        eprintln!(
            "Wayland pointer button dispatch: button=0x{button:x} state={button_state:?} location=({:.1},{:.1}) focused_surface={:?} keyboard_focus={:?}",
            state.pointer_location.x,
            state.pointer_location.y,
            button_focus.as_ref().map(Resource::id),
            state.keyboard.as_ref().and_then(|keyboard| keyboard.current_focus()).map(|surface| surface.id())
        );

        if let Some(pointer) = state.pointer.clone() {
            // Refresh pointer focus before dispatching the button. This matters
            // when a window was mapped beneath a stationary pointer.
            let location = state.pointer_location;
            let focus = Self::surface_under_pointer(&state, location);
            pointer.motion(
                &mut *state,
                focus,
                &MotionEvent {
                    location,
                    serial: SERIAL_COUNTER.next_serial(),
                    time,
                },
            );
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
        let state = self.state.borrow();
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
        let child = kitty_command(&self.socket_name)
            .spawn()
            .map_err(|error| format!("could not launch diagnostic Kitty client: {error}"))?;
        Ok(child.id())
    }

    pub fn shutdown_requested(&self) -> bool {
        self.state.borrow().shutdown_requested
    }

    pub fn request_shutdown(&self) {
        self.state.borrow_mut().shutdown_requested = true;
    }

    /// Consume the scene invalidation raised by input or a Wayland surface commit.
    pub fn take_render_request(&self) -> bool {
        let mut state = self.state.borrow_mut();
        std::mem::take(&mut state.render_requested)
    }

    pub fn dispatch_error(&self) -> Option<String> {
        self.state.borrow().dispatch_error.clone()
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
    let mut event_loop = EventLoop::<()>::try_new()?;
    let server = WaylandServer::register(&mut event_loop)?;

    let signal_server = server.clone();
    event_loop.handle().insert_source(
        Signals::new(&[Signal::SIGINT, Signal::SIGTERM])?,
        move |event, _, _| {
            println!("Wayland server shutdown signal: {:?}", event.signal());
            signal_server.request_shutdown();
        },
    )?;

    let mut diagnostic_key_sequence_sent = false;
    while !server.shutdown_requested() {
        event_loop.dispatch(Some(Duration::from_millis(250)), &mut ())?;
        // The protocol smoke loop has no client-driven flush trigger either:
        // deliver injected keys and focus changes before waiting again.
        if let Err(error) = server.flush_clients() {
            return Err(error.into());
        }

        // The protocol smoke mode has no physical input backend. Inject one
        // harmless A-key press/release after a client surface maps so the
        // integration client can verify actual wl_keyboard.key delivery.
        if !diagnostic_key_sequence_sent && !server.mapped_toplevels().is_empty() {
            server.keyboard_input(Keycode::new(38), KeyState::Pressed, 1);
            server.keyboard_input(Keycode::new(38), KeyState::Released, 2);
            diagnostic_key_sequence_sent = true;
            println!("Wayland smoke injected one focused-client key press/release");
        }
    }

    if let Some(error) = server.dispatch_error() {
        return Err(error.into());
    }

    println!("Wayland core server stopped.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::{
        bounded_toplevel_location, initial_toplevel_location, initial_toplevel_size,
        logical_output_size, KeyState, Keycode, Mode, Scale, Transform,
    };

    #[test]
    fn host_kitty_does_not_inherit_nix_graphics_overrides() {
        let command = super::kitty_command("wayland-test");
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

    #[test]
    fn compositor_shortcut_consumes_matching_press_and_release() {
        let mut consumed = HashSet::new();
        let f4 = Keycode::new(70);
        assert!(super::intercept_shortcut_key(
            &mut consumed,
            true,
            false,
            f4,
            KeyState::Pressed,
        ));
        assert!(super::intercept_shortcut_key(
            &mut consumed,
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
            enter,
            KeyState::Pressed
        ));
        assert!(super::intercept_shortcut_key(
            &mut consumed,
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
            enter,
            KeyState::Pressed
        ));
    }

    #[test]
    fn ordinary_key_events_are_not_consumed_as_shortcuts() {
        let mut consumed = HashSet::new();
        let letter = Keycode::new(38);
        assert!(!super::intercept_shortcut_key(
            &mut consumed,
            true,
            false,
            letter,
            KeyState::Pressed,
        ));
        assert!(!super::intercept_shortcut_key(
            &mut consumed,
            true,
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

        let mut event_loop = calloop::EventLoop::<()>::try_new().expect("event loop");
        let server = super::WaylandServer::register(&mut event_loop).expect("wayland server");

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
            .dispatch(Some(Duration::from_millis(100)), &mut ())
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
            .dispatch(Some(Duration::from_millis(100)), &mut ())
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
