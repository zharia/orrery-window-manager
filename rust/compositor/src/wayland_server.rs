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
    delegate_compositor,
    reexports::wayland_server::{
        backend::{ClientData, ClientId, DisconnectReason},
        protocol::wl_surface::WlSurface,
        Client, Display,
    },
    wayland::{
        compositor::{CompositorClientState, CompositorHandler, CompositorState},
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

    fn commit(&mut self, _surface: &WlSurface) {
        // Core surface commits are observed, but there is not yet a shell,
        // output, buffer-import or scene policy in this bootstrap.
    }
}

impl AsMut<CompositorState> for WaylandState {
    fn as_mut(&mut self) -> &mut CompositorState {
        &mut self.compositor
    }
}

delegate_compositor!(WaylandState);

pub fn run() -> Result<(), Box<dyn Error>> {
    let mut event_loop = EventLoop::<WaylandState>::try_new()?;
    let display = Display::<WaylandState>::new()?;
    let display_handle = display.handle();

    let compositor = CompositorState::new::<WaylandState>(&display_handle);
    let mut state = WaylandState {
        compositor,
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
    println!("Globals: wl_compositor, wl_subcompositor");
    println!("No XDG Shell, wl_shm, seat, outputs or client presentation are enabled yet.");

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
