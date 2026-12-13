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

use orrery_compositor::{
    origami::OrigamiWorkspace,
    spatial::{SurfaceBindingId, SurfaceBindingRegistry},
};

use calloop::{
    generic::Generic,
    signals::{Signal, Signals},
    EventLoop, Interest, Mode as PollMode, PostAction,
};
use smithay::{
    backend::{
        input::{ButtonState, KeyState, Keycode},
        renderer::utils::{
            on_commit_buffer_handler, with_renderer_surface_state, RendererSurfaceStateUserData,
        },
    },
    delegate_compositor, delegate_seat, delegate_shm, delegate_xdg_shell,
    input::{
        keyboard::{FilterResult, KeyboardHandle, XkbConfig},
        pointer::{ButtonEvent, CursorImageStatus, MotionEvent, PointerHandle},
        Seat, SeatHandler, SeatState,
    },
    output::{Mode, Output, PhysicalProperties, Scale, Subpixel},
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
            PopupSurface, PositionerState, ToplevelSurface, XdgShellHandler, XdgShellState,
        },
        shm::{ShmHandler, ShmState},
        socket::ListeningSocketSource,
    },
};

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

/// Track compositor-owned shortcut keys so clients receive neither edge.
fn intercept_shortcut_key(
    consumed: &mut HashSet<Keycode>,
    alt_pressed: bool,
    super_pressed: bool,
    keycode: Keycode,
    key_state: KeyState,
) -> bool {
    let raw = keycode.raw();
    let alt_shortcut_key = matches!(raw, 62 | 103 | 105 | 106 | 108);
    let super_shortcut_key = matches!(raw, 28 | 33 | 103 | 105 | 106 | 108);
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

fn include_logical_rect(
    bounds: &mut Option<(i32, i32, i32, i32)>,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
) {
    let right = x.saturating_add(width);
    let bottom = y.saturating_add(height);
    *bounds = Some(match *bounds {
        None => (x, y, right, bottom),
        Some((left, top, old_right, old_bottom)) => (
            left.min(x),
            top.min(y),
            old_right.max(right),
            old_bottom.max(bottom),
        ),
    });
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

/// Conservative logical rectangle of the committed root+subsurface tree.
fn logical_surface_tree_bounds(surface: &WlSurface) -> Option<(i32, i32, i32, i32)> {
    let mut bounds: Option<(i32, i32, i32, i32)> = None;
    with_surface_tree_downward(
        surface,
        Point::<i32, Logical>::from((0, 0)),
        |_, states, location| {
            let view = states
                .data_map
                .get::<RendererSurfaceStateUserData>()
                .and_then(|data| data.lock().ok().and_then(|state| state.view()));
            match view {
                Some(view) => TraversalAction::DoChildren(*location + view.offset),
                None => TraversalAction::SkipChildren,
            }
        },
        |_, states, location| {
            let view = states
                .data_map
                .get::<RendererSurfaceStateUserData>()
                .and_then(|data| data.lock().ok().and_then(|state| state.view()));
            let Some(view) = view else {
                return;
            };
            let x = location.x.saturating_add(view.offset.x);
            let y = location.y.saturating_add(view.offset.y);
            include_logical_rect(&mut bounds, x, y, view.dst.w, view.dst.h);
        },
        |_, _, _| true,
    );
    bounds.map(|(left, top, right, bottom)| {
        (
            left,
            top,
            right.saturating_sub(left),
            bottom.saturating_sub(top),
        )
    })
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

fn workspace_toplevel_size(mode: Mode, scale: Scale, transform: Transform) -> Option<(i32, i32)> {
    let (width, height) = logical_output_size(mode, scale, transform)?;
    Some((
        ((i64::from(width) * 42) / 100) as i32,
        ((i64::from(height) * 38) / 100) as i32,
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
    facet_index: usize,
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
    /// Stable workspace facet identity; independent of camera pose.
    pub facet_index: usize,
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
    xdg_shell: XdgShellState,
    shm: ShmState,
    outputs: Vec<Output>,
    scene_toplevels: Vec<SceneToplevel>,
    workspace: OrigamiWorkspace,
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

    fn focus_changed(&mut self, _seat: &Seat<Self>, _focused: Option<&WlSurface>) {}

    fn cursor_image(&mut self, _seat: &Seat<Self>, _image: CursorImageStatus) {}
}

impl OutputHandler for WaylandState {}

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
        let wl_surface = surface.wl_surface().clone();
        // Assign each new native surface to a stable facet. Additional
        // surfaces on a facet receive a small local cascade offset.
        let index = self.next_toplevel_index;
        self.next_toplevel_index = self.next_toplevel_index.saturating_add(1);
        let slot = i32::try_from(index / OrigamiWorkspace::FACET_COUNT)
            .unwrap_or(i32::MAX / 28)
            .saturating_mul(28);
        let location = (slot, slot);
        let binding_id = self
            .surface_bindings
            .register(wl_surface.clone())
            .expect("surface binding sequence exhausted");
        self.scene_toplevels.push(SceneToplevel {
            surface: wl_surface.clone(),
            binding_id,
            location,
            facet_index: index % OrigamiWorkspace::FACET_COUNT,
            mapped: false,
            surface_revision: 0,
        });
        println!(
            "Scene toplevel created: {:?} facet={} local={location:?}",
            wl_surface.id(),
            index % OrigamiWorkspace::FACET_COUNT
        );

        // Suggest a compact client surface for one of the four workspace
        // facets. The compositor never scales or warps the client buffer.
        if let Some(output) = self.outputs.first() {
            if let Some(mode) = output.current_mode() {
                if let Some((width, height)) = workspace_toplevel_size(
                    mode,
                    output.current_scale(),
                    output.current_transform(),
                ) {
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
        let shm = ShmState::new::<WaylandState>(&display_handle, vec![]);
        let mut seat_state = SeatState::new();
        let seat = seat_state.new_wl_seat(&display_handle, "seat0");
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
            xdg_shell,
            shm,
            outputs: Vec::new(),
            scene_toplevels: Vec::new(),
            workspace: OrigamiWorkspace::default(),
            surface_bindings: SurfaceBindingRegistry::new(binding_generation),
            frame_callbacks: HashMap::new(),
            next_toplevel_index: 0,
            seat_state,
            seat,
            keyboard: None,
            pointer: None,
            pointer_location: Point::from((0.0, 0.0)),
            move_drag: None,
            left_alt_pressed: false,
            right_alt_pressed: false,
            left_super_pressed: false,
            right_super_pressed: false,
            consumed_shortcut_keys: HashSet::new(),
            shutdown_requested: false,
            dispatch_error: None,
        }));

        // The wl_seat global is present immediately; capabilities are added
        // only when libinput reports a real keyboard or pointer device.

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

        println!("Wayland core server registered: socket={socket_name}");
        println!("Initial globals: wl_compositor, wl_subcompositor, wl_shm, xdg_wm_base");
        println!(
            "KMS-backed wl_output globals are published only after initial DRM frame submission."
        );
        println!(
            "wl_seat global published; keyboard and pointer capabilities follow libinput device discovery."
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
        let state = self.state.borrow();
        let output_size = state
            .outputs
            .first()
            .and_then(|output| {
                let mode = output.current_mode()?;
                logical_output_size(mode, output.current_scale(), output.current_transform())
            })
            .unwrap_or((1920, 1080));
        let workspace = state.workspace;
        let mapped = state
            .scene_toplevels
            .iter()
            .filter(|toplevel| toplevel.mapped)
            .map(|toplevel| {
                (
                    toplevel.surface.clone(),
                    toplevel.binding_id,
                    toplevel.location,
                    toplevel.facet_index,
                    toplevel.surface_revision,
                )
            })
            .collect::<Vec<_>>();

        mapped
            .into_iter()
            .map(
                |(surface, binding_id, local_offset, facet_index, surface_revision)| {
                    // RendererSurfaceState exposes the current logical surface
                    // extent after Smithay has processed the committed buffer and
                    // viewporter state. Never derive it from output DPI or buffer
                    // pixels. None means no valid current geometry is available.
                    let surface_size =
                        with_renderer_surface_state(&surface, |state| state.surface_size())
                            .flatten()
                            .map(|size| (size.w, size.h));
                    let surface_tree_bounds = logical_surface_tree_bounds(&surface);
                    let surface_extent = surface_size.unwrap_or((640, 400));
                    let location = workspace.project_window(
                        facet_index,
                        local_offset,
                        surface_extent,
                        output_size,
                    );
                    MappedToplevel {
                        surface,
                        binding_id,
                        location,
                        facet_index,
                        surface_size,
                        surface_tree_bounds,
                        surface_revision,
                    }
                },
            )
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
            println!("Wayland seat: keyboard capability enabled");
        } else if !has_keyboard && state.keyboard.is_some() {
            state.left_alt_pressed = false;
            state.right_alt_pressed = false;
            state.left_super_pressed = false;
            state.right_super_pressed = false;
            state.consumed_shortcut_keys.clear();
            state.seat.remove_keyboard();
            state.keyboard = None;
            println!("Wayland seat: keyboard capability removed");
        }

        if has_pointer && state.pointer.is_none() {
            let pointer = state.seat.add_pointer();
            state.pointer = Some(pointer);
            println!("Wayland seat: pointer capability enabled");
        } else if !has_pointer && state.pointer.is_some() {
            state.seat.remove_pointer();
            state.pointer = None;
            println!("Wayland seat: pointer capability removed");
        }
        Ok(())
    }

    /// Deliver a keyboard event to the currently focused Wayland client.
    pub fn keyboard_input(&self, keycode: Keycode, key_state: KeyState, time: u32) {
        let mut state = self.state.borrow_mut();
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

        // Linux evdev: Alt=56/100, Super=125/126, Enter=28, F4=62.
        // Track left/right modifiers independently so releasing one does not
        // cancel a modifier that remains physically held.
        match keycode.raw() {
            56 => state.left_alt_pressed = key_state == KeyState::Pressed,
            100 => state.right_alt_pressed = key_state == KeyState::Pressed,
            125 => state.left_super_pressed = key_state == KeyState::Pressed,
            126 => state.right_super_pressed = key_state == KeyState::Pressed,
            _ => {}
        }

        // Consume both edges of compositor shortcuts so clients never receive
        // an unmatched release after the compositor handles a key press.
        let alt_pressed = state.left_alt_pressed || state.right_alt_pressed;
        let super_pressed = state.left_super_pressed || state.right_super_pressed;
        let intercept_shortcut = intercept_shortcut_key(
            &mut state.consumed_shortcut_keys,
            alt_pressed,
            super_pressed,
            keycode,
            key_state,
        );

        if key_state == KeyState::Pressed && super_pressed {
            match keycode.raw() {
                33 => state.workspace.toggle_fold(), // Super+F
                103 => {
                    state.workspace.adjust_fold(4.0);
                } // Super+Up
                108 => {
                    state.workspace.adjust_fold(-4.0);
                } // Super+Down
                105 => {
                    state.workspace.orbit_camera(-0.08, 0.0);
                } // Super+Left
                106 => {
                    state.workspace.orbit_camera(0.08, 0.0);
                } // Super+Right
                _ => {}
            }
            if matches!(keycode.raw(), 33 | 103 | 108 | 105 | 106) {
                println!(
                    "Workspace: fold={:.1}° camera={:?} revision={}",
                    state.workspace.fold_degrees(),
                    state.workspace.camera_pose(),
                    state.workspace.revision()
                );
            }
        }

        if keycode.raw() == 28 && key_state == KeyState::Pressed && super_pressed {
            match Command::new("kitty")
                .env("WAYLAND_DISPLAY", &self.socket_name)
                .spawn()
            {
                Ok(child) => println!("Launched Kitty (pid={})", child.id()),
                Err(error) => eprintln!("Could not launch Kitty: {error}"),
            }
        }

        if keycode.raw() == 62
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
            && matches!(keycode.raw(), 103 | 105 | 106 | 108)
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
                        103 => height = height.saturating_sub(40),
                        108 => height = height.saturating_add(40),
                        105 => width = width.saturating_sub(40),
                        106 => width = width.saturating_add(40),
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
            keyboard.input(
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
            let output_size = state
                .outputs
                .first()
                .and_then(|output| {
                    let mode = output.current_mode()?;
                    logical_output_size(mode, output.current_scale(), output.current_transform())
                })
                .unwrap_or((1920, 1080));
            let projected = state.workspace.project_window(
                toplevel.facet_index,
                toplevel.location,
                (size.w, size.h),
                output_size,
            );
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

    pub fn socket_name(&self) -> &str {
        &self.socket_name
    }

    pub fn shutdown_requested(&self) -> bool {
        self.state.borrow().shutdown_requested
    }

    pub fn request_shutdown(&self) {
        self.state.borrow_mut().shutdown_requested = true;
    }

    pub fn dispatch_error(&self) -> Option<String> {
        self.state.borrow().dispatch_error.clone()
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

    while !server.shutdown_requested() {
        event_loop.dispatch(Some(Duration::from_millis(250)), &mut ())?;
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
    fn compositor_shortcut_consumes_matching_press_and_release() {
        let mut consumed = HashSet::new();
        let f4 = Keycode::new(62);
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
        let enter = Keycode::new(28);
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
    fn native_workspace_controls_consume_both_key_edges() {
        let mut consumed = HashSet::new();
        for raw in [33, 103, 108, 105, 106] {
            let key = Keycode::new(raw);
            assert!(super::intercept_shortcut_key(
                &mut consumed,
                false,
                true,
                key,
                KeyState::Pressed
            ));
            assert!(super::intercept_shortcut_key(
                &mut consumed,
                false,
                false,
                key,
                KeyState::Released
            ));
        }
        assert!(consumed.is_empty());
    }

    #[test]
    fn ordinary_key_events_are_not_consumed_as_shortcuts() {
        let mut consumed = HashSet::new();
        let letter = Keycode::new(30);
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
    fn surface_tree_bounds_include_negative_and_overflowing_child_offsets() {
        let mut bounds = None;
        super::include_logical_rect(&mut bounds, 0, 0, 800, 600);
        super::include_logical_rect(&mut bounds, -50, 20, 200, 100);
        super::include_logical_rect(&mut bounds, 700, 550, 200, 100);
        assert_eq!(bounds, Some((-50, 0, 900, 650)));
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
}
