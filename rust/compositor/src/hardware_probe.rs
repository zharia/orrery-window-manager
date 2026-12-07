//! Opt-in native DRM/GBM hardware preflight.
//!
//! These diagnostics deliberately stop before modesetting or changing connector state.
//! They verify libseat access and Smithay DRM/GBM initialisation. The bounded probe
//! dispatches briefly; the persistent monitor runs until shutdown or a fatal device event.
//! Neither mode is an interactive compositor or presents Wayland client buffers.

use std::{cell::RefCell, error::Error, path::PathBuf, rc::Rc, time::Duration};

use crate::drm_resources::{DrmResourceOwner, SelectedDrmDevice};

use smithay::{
    backend::{
        drm::{DrmEvent, DrmNode},
        session::{libseat::LibSeatSession, Event as SessionEvent, Session},
        udev::{UdevBackend, UdevEvent},
    },
    reexports::calloop::EventLoop,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum BackendLifecycle {
    #[default]
    Acquiring,
    Active,
    Paused,
    Stopping,
    Failed,
}

impl BackendLifecycle {
    fn pause(&mut self) {
        if matches!(self, Self::Active) {
            *self = Self::Paused;
        }
    }

    fn stop(&mut self) {
        if !matches!(self, Self::Failed) {
            *self = Self::Stopping;
        }
    }

    fn fail(&mut self) {
        *self = Self::Failed;
    }
}

#[derive(Default)]
struct ProbeEventState {
    lifecycle: BackendLifecycle,
    session_events: u64,
    udev_events: u64,
    drm_events: u64,
    selected_device_removed: bool,
    session_callback_error: Option<String>,
    drm_callback_error: Option<String>,
    shutdown_requested: bool,
    resource_generation: u64,
}

impl ProbeEventState {
    fn accepts_generation(&self, generation: u64) -> bool {
        self.resource_generation == generation
    }
}

pub fn run(persistent: bool) -> Result<(), Box<dyn Error>> {
    let mut event_loop = EventLoop::<()>::try_new()?;

    if persistent {
        println!("Starting persistent DRM event monitor; press Ctrl-C to stop.");
    }

    let configured_path = std::env::var_os("ORRERY_DRM_DEVICE")
        .map(PathBuf::from)
        .ok_or("ORRERY_DRM_DEVICE must name the DRM primary node (for example /dev/dri/by-path/pci-0000:26:00.0-card)")?;
    let device_path = configured_path.canonicalize()?;

    let (session, session_notifier) = LibSeatSession::new()?;
    let seat = session.seat();
    let session_active = session.is_active();
    println!("libseat session acquired: {seat}; active={session_active}");
    if !session_active {
        return Err("libseat session is not active; refusing DRM device acquisition".into());
    }

    // UdevBackend supplies only subsequent changes after registration. Its initial
    // device snapshot must be inspected before insertion into calloop.
    let udev = UdevBackend::new(&seat)?;
    let selected_device = udev
        .device_list()
        .find(|(_, path)| path == &device_path)
        .map(|(device_id, _)| device_id);
    let Some(selected_device) = selected_device else {
        return Err(format!(
            "selected node {} was not discovered on seat {seat}",
            device_path.display()
        )
        .into());
    };

    let node = DrmNode::from_path(&device_path)?;
    println!("selected DRM node: {node} ({})", device_path.display());

    let (resources, drm_notifier) = DrmResourceOwner::acquire(
        session,
        SelectedDrmDevice::new(configured_path, device_path, selected_device, 1),
    )?;
    println!(
        "Smithay DRM device initialised: atomic_modesetting={}, crtcs={}, generation={}, selector={}, resolved_node={}, dev_t={}",
        resources.drm().is_atomic(),
        resources.drm().crtcs().len(),
        resources.identity().generation(),
        resources.identity().configured_path().display(),
        resources.identity().resolved_node_path().display(),
        resources.identity().discovered_device_id()
    );
    let resource_generation = resources.identity().generation();
    let resources = Rc::new(RefCell::new(resources));
    let session_active = {
        let owner = resources.borrow();
        let _gbm = owner.gbm_device();
        owner.session_is_active()
    };
    println!("Smithay GBM device initialised successfully; libseat_active={session_active}");

    // Event-source callbacks outlive the insertion call. Shared, narrowly scoped
    // state makes their observations available after dispatch without moving the
    // device out of the monitor's ownership.
    let event_state = Rc::new(RefCell::new(ProbeEventState {
        lifecycle: BackendLifecycle::Active,
        resource_generation,
        ..ProbeEventState::default()
    }));

    let session_state = Rc::clone(&event_state);
    let session_resources = Rc::downgrade(&resources);
    event_loop
        .handle()
        .insert_source(session_notifier, move |event, _, _| {
            let mut state = session_state.borrow_mut();
            if !state.accepts_generation(resource_generation) {
                return;
            }
            state.session_events += 1;
            match event {
                SessionEvent::PauseSession => {
                    println!("libseat event: session paused; suspending DRM device access");
                    if let Some(resources) = session_resources.upgrade() {
                        resources.borrow_mut().pause();
                    }
                    state.lifecycle.pause();
                }
                SessionEvent::ActivateSession => {
                    println!(
                        "libseat event: session activated; stopping because DRM/GBM resources require reacquisition"
                    );
                    // Smithay 0.4.4's DrmDevice::activate(false) logs and suppresses
                    // DRM-master reacquisition errors, then marks the device active.
                    // Reusing this DrmDevice/GBM pair would therefore claim readiness
                    // without proving access. Rebuild the complete device resource graph
                    // from a fresh libseat-opened FD before resuming compositor work.
                    state.session_callback_error = Some(
                        "session resumed; DRM/GBM reacquisition is not implemented".to_owned(),
                    );
                    state.lifecycle.fail();
                    state.shutdown_requested = true;
                }
            }
        })?;

    let udev_state = Rc::clone(&event_state);
    let udev_generation = resource_generation;
    event_loop
        .handle()
        .insert_source(udev, move |event, _, _| {
            let mut state = udev_state.borrow_mut();
            if !state.accepts_generation(udev_generation) {
                return;
            }
            state.udev_events += 1;
            match event {
                UdevEvent::Added { device_id, path } => {
                    println!("udev: DRM device added: {device_id} at {}", path.display());
                }
                UdevEvent::Changed { device_id } => {
                    println!("udev: DRM device changed: {device_id}");
                }
                UdevEvent::Removed { device_id } => {
                    println!("udev: DRM device removed: {device_id}");
                    if device_id == selected_device {
                        state.selected_device_removed = true;
                        state.lifecycle.fail();
                        state.shutdown_requested = true;
                    }
                }
            }
        })?;

    // This notifier belongs exclusively to resource generation 1. Any future
    // replacement must remove this source before publishing a newer generation.
    let drm_state = Rc::clone(&event_state);
    let drm_generation = resource_generation;
    event_loop
        .handle()
        .insert_source(drm_notifier, move |event, _, _| {
            let mut state = drm_state.borrow_mut();
            if !state.accepts_generation(drm_generation) {
                return;
            }
            state.drm_events += 1;
            match event {
                DrmEvent::VBlank(crtc) => {
                    println!("DRM: vblank observed for CRTC {crtc:?}");
                }
                DrmEvent::Error(error) => {
                    eprintln!("DRM notifier reported a fatal event-processing error: {error}");
                    state.drm_callback_error = Some(error.to_string());
                    state.lifecycle.fail();
                    state.shutdown_requested = true;
                }
            }
        })?;

    let dispatch_error = if persistent {
        use calloop::signals::{Signal, Signals};

        // calloop's signalfd source integrates shutdown into the same event loop.
        // Signals are blocked on this thread and unblocked when the source is dropped.
        let signal_state = Rc::clone(&event_state);
        event_loop.handle().insert_source(
            Signals::new(&[Signal::SIGINT, Signal::SIGTERM])?,
            move |event, _, _| {
                println!("Shutdown signal received: {:?}", event.signal());
                let mut state = signal_state.borrow_mut();
                state.lifecycle.stop();
                state.shutdown_requested = true;
            },
        )?;

        let mut dispatch_error = None;
        while !event_state.borrow().shutdown_requested {
            if let Err(error) = event_loop.dispatch(None, &mut ()) {
                dispatch_error = Some(error.to_string());
                break;
            }
        }
        dispatch_error
    } else {
        // Bounded source-registration smoke; not a persistent lifecycle test.
        event_loop
            .dispatch(Some(Duration::from_millis(100)), &mut ())
            .err()
            .map(|error| error.to_string())
    };

    let state = event_state.borrow();
    let session_callback_error = state.session_callback_error.clone();
    let drm_callback_error = state.drm_callback_error.clone();
    let selected_device_removed = state.selected_device_removed;
    println!(
        "DRM/GBM monitor stopped: lifecycle={:?}, session_events={}, udev_events={}, drm_events={}, selected_device_removed={}, drm_active={}",
        state.lifecycle,
        state.session_events,
        state.udev_events,
        state.drm_events,
        selected_device_removed,
        resources.borrow().drm().is_active()
    );
    drop(state);

    // Stop dispatching before teardown. The owner releases GBM first; the DRM
    // notifier and libseat notifier remain in calloop until the event loop drops.
    // This matters because Smithay's LibSeatSession is a Weak handle while its
    // notifier owns the strong session implementation.
    drop(resources);
    drop(event_loop);

    if let Some(error) = dispatch_error {
        return Err(format!("calloop dispatch failed: {error}").into());
    }
    if let Some(error) = session_callback_error {
        return Err(format!("DRM reactivation failed during session callback: {error}").into());
    }
    if let Some(error) = drm_callback_error {
        return Err(format!("DRM event processing failed: {error}").into());
    }
    if selected_device_removed {
        return Err("selected DRM device was removed during the preflight".into());
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{BackendLifecycle, ProbeEventState};

    #[test]
    fn stale_resource_generation_callbacks_are_rejected() {
        let state = ProbeEventState {
            resource_generation: 2,
            ..ProbeEventState::default()
        };

        assert!(state.accepts_generation(2));
        assert!(!state.accepts_generation(1));
    }

    #[test]
    fn session_resume_requires_resource_reacquisition() {
        let mut lifecycle = BackendLifecycle::Active;
        lifecycle.pause();
        assert_eq!(lifecycle, BackendLifecycle::Paused);

        // A resumed seat is not proof that the old DRM FD, DRM master state,
        // GBM device or renderer are usable. Until reacquisition exists, fail closed.
        lifecycle.fail();
        assert_eq!(lifecycle, BackendLifecycle::Failed);
    }

    #[test]
    fn session_resume_failure_is_terminal() {
        let mut lifecycle = BackendLifecycle::Active;
        lifecycle.pause();
        lifecycle.fail();
        assert_eq!(lifecycle, BackendLifecycle::Failed);

        lifecycle.stop();
        assert_eq!(lifecycle, BackendLifecycle::Failed);
    }

    #[test]
    fn selected_device_failure_is_terminal() {
        let mut lifecycle = BackendLifecycle::Active;
        lifecycle.fail();
        assert_eq!(lifecycle, BackendLifecycle::Failed);
    }

    #[test]
    fn orderly_shutdown_transitions_active_or_paused_state() {
        let mut lifecycle = BackendLifecycle::Active;
        lifecycle.stop();
        assert_eq!(lifecycle, BackendLifecycle::Stopping);

        lifecycle = BackendLifecycle::Paused;
        lifecycle.stop();
        assert_eq!(lifecycle, BackendLifecycle::Stopping);
    }

    #[test]
    fn invalid_or_repeated_transitions_do_not_resurrect_failed_state() {
        let mut lifecycle = BackendLifecycle::Failed;
        lifecycle.pause();
        lifecycle.stop();
        assert_eq!(lifecycle, BackendLifecycle::Failed);
    }
}
