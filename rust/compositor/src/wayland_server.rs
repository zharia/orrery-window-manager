//! Minimal Smithay Wayland protocol server bootstrap.
//!
//! This diagnostic server exposes only wl_compositor/wl_subcompositor. It is
//! deliberately separate from the DRM monitor until both are integrated into
//! one compositor-owned event loop and backend state.

use std::{error::Error, sync::Arc, time::Duration};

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
    clients: Vec<Client>,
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

pub fn run() -> Result<(), Box<dyn Error>> {
    let mut event_loop = EventLoop::<WaylandState>::try_new()?;
    let display = Display::<WaylandState>::new()?;
    let display_handle = display.handle();

    let compositor = CompositorState::new::<WaylandState>(&display_handle);
    let xdg_shell = XdgShellState::new::<WaylandState>(&display_handle);
    let shm = ShmState::new::<WaylandState>(&display_handle, vec![]);
    let seat_state = SeatState::new();
    let mut state = WaylandState {
        compositor,
        xdg_shell,
        shm,
        seat_state,
        clients: Vec::new(),
        shutdown_requested: false,
        dispatch_error: None,
    };

    let socket = ListeningSocketSource::new_auto()?;
    let socket_name = socket.socket_name().to_string_lossy().into_owned();
    let mut client_display = display_handle.clone();
    event_loop
        .handle()
        .insert_source(socket, move |stream, _, state| {
            match client_display.insert_client(stream, Arc::new(WaylandClientState::default())) {
                Ok(client) => {
                    println!("Wayland client accepted: {client:?}");
                    state.clients.push(client);
                }
                Err(error) => {
                    eprintln!("Wayland client insertion failed: {error}");
                }
            }
        })?;

    // The Display's poll fd is the backend's readiness descriptor. Dispatch
    // protocol requests only when it becomes readable; flush replies directly
    // after each dispatch. The Display itself remains owned by this source.
    let display_source = Generic::new(display, Interest::READ, Mode::Level);
    event_loop
        .handle()
        .insert_source(display_source, |_, display, state| {
            // SAFETY: the Display remains owned by this registered Generic source;
            // this callback only dispatches/flushes it and never moves or drops it.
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
        })?;

    event_loop.handle().insert_source(
        Signals::new(&[Signal::SIGINT, Signal::SIGTERM])?,
        |event, _, state| {
            println!("Wayland server shutdown signal: {:?}", event.signal());
            state.shutdown_requested = true;
        },
    )?;

    println!("Wayland core server ready: socket={socket_name}");
    println!("Globals: wl_compositor, wl_subcompositor, wl_shm, xdg_wm_base");
    println!("No seat, outputs, scene placement, renderer import or client presentation are enabled yet.");

    while !state.shutdown_requested {
        event_loop.dispatch(Some(Duration::from_millis(250)), &mut state)?;
    }

    if let Some(error) = state.dispatch_error.take() {
        return Err(error.into());
    }

    println!(
        "Wayland core server stopped: clients={}",
        state.clients.len()
    );
    Ok(())
}
