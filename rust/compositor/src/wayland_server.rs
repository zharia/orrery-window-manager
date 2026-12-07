//! Smithay Wayland protocol server bootstrap and reusable calloop registration.
//!
//! The server exposes compositor, subcompositor, SHM and XDG Shell globals.
//! Its sources can be registered into the DRM backend's event loop so protocol
//! dispatch and device/session events share one compositor-owned dispatch domain.

use std::{cell::RefCell, error::Error, rc::Rc, sync::Arc, time::Duration};

use calloop::{
    generic::Generic,
    signals::{Signal, Signals},
    EventLoop, Interest, Mode, PostAction,
};
use smithay::{
    backend::renderer::utils::on_commit_buffer_handler,
    delegate_compositor, delegate_shm, delegate_xdg_shell,
    input::{pointer::CursorImageStatus, Seat, SeatHandler, SeatState},
    reexports::wayland_server::{
        backend::{ClientData, ClientId, DisconnectReason},
        protocol::{wl_buffer, wl_seat, wl_surface::WlSurface},
        Client, Display,
    },
    utils::Serial,
    wayland::{
        buffer::BufferHandler,
        compositor::{CompositorClientState, CompositorHandler, CompositorState},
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

struct WaylandState {
    compositor: CompositorState,
    xdg_shell: XdgShellState,
    shm: ShmState,
    seat_state: SeatState<Self>,
    shutdown_requested: bool,
    dispatch_error: Option<String>,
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
        // Let Smithay validate and track attached wl_buffer objects. Actual
        // rendering/import remains the responsibility of the compositor backend.
        on_commit_buffer_handler::<Self>(surface);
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
        // Send the initial configure. Mapping, placement, activation and
        // lifecycle ownership are intentionally deferred to the scene layer.
        surface.send_configure();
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
delegate_shm!(WaylandState);
delegate_xdg_shell!(WaylandState);

/// A Wayland server whose socket and display sources are registered on a calloop
/// event loop owned by the caller. This permits DRM, libseat, udev and Wayland
/// events to share one dispatch loop without making Wayland own the loop.
#[derive(Clone)]
pub struct WaylandServer {
    state: Rc<RefCell<WaylandState>>,
    socket_name: String,
}

impl WaylandServer {
    pub fn register(event_loop: &mut EventLoop<()>) -> Result<Self, Box<dyn Error>> {
        let display = Display::<WaylandState>::new()?;
        let display_handle = display.handle();

        let compositor = CompositorState::new::<WaylandState>(&display_handle);
        let xdg_shell = XdgShellState::new::<WaylandState>(&display_handle);
        let shm = ShmState::new::<WaylandState>(&display_handle, vec![]);
        let seat_state = SeatState::new();
        let state = Rc::new(RefCell::new(WaylandState {
            compositor,
            xdg_shell,
            shm,
            seat_state,
            shutdown_requested: false,
            dispatch_error: None,
        }));

        let socket = ListeningSocketSource::new_auto()?;
        let socket_name = socket.socket_name().to_string_lossy().into_owned();
        let mut client_display = display_handle.clone();
        event_loop
            .handle()
            .insert_source(socket, move |stream, _, _| {
                match client_display.insert_client(
                    stream,
                    Arc::new(WaylandClientState::default()),
                ) {
                    Ok(_client) => println!("Wayland client accepted"),
                    Err(error) => eprintln!("Wayland client insertion failed: {error}"),
                }
            })?;

        // The Display's poll fd is the backend's readiness descriptor. Dispatch
        // protocol requests only when readable, then flush client replies. The
        // Display remains owned by this registered Generic source.
        let display_source = Generic::new(display, Interest::READ, Mode::Level);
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
                    state.dispatch_error =
                        Some(format!("Wayland client dispatch failed: {error}"));
                    state.shutdown_requested = true;
                    return Ok(PostAction::Remove);
                }
                if let Err(error) = display.flush_clients() {
                    state.dispatch_error =
                        Some(format!("Wayland client flush failed: {error}"));
                    state.shutdown_requested = true;
                    return Ok(PostAction::Remove);
                }
                Ok(PostAction::Continue)
            })?;

        println!("Wayland core server registered: socket={socket_name}");
        println!("Globals: wl_compositor, wl_subcompositor, wl_shm, xdg_wm_base");
        println!("No seat, outputs, scene placement, renderer import or client presentation are enabled yet.");

        Ok(Self { state, socket_name })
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
