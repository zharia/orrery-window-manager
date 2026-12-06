//! Opt-in native DRM/GBM hardware preflight.
//!
//! This deliberately stops before modesetting or changing connector state. It verifies
//! that libseat grants access to the selected DRM node and that Smithay can initialise
//! its DRM and GBM device abstractions. The bounded dispatch exercises real session,
//! udev and DRM event callbacks, but is not the long-running compositor backend.

use std::{error::Error, path::PathBuf, time::Duration};

use smithay::{
    backend::{
        allocator::gbm::GbmDevice,
        drm::{DrmDevice, DrmDeviceFd, DrmEvent, DrmNode},
        session::{libseat::LibSeatSession, Event as SessionEvent, Session},
        udev::{UdevBackend, UdevEvent},
    },
    reexports::{calloop::EventLoop, rustix::fs::OFlags},
    utils::DeviceFd,
};

pub fn run() -> Result<(), Box<dyn Error>> {
    let mut event_loop = EventLoop::<()>::try_new()?;

    let configured_path = std::env::var_os("ORRERY_DRM_DEVICE")
        .map(PathBuf::from)
        .ok_or("ORRERY_DRM_DEVICE must name the DRM primary node (for example /dev/dri/by-path/pci-0000:26:00.0-card)")?;
    let device_path = configured_path.canonicalize()?;

    let (mut session, session_notifier) = LibSeatSession::new()?;
    let seat = session.seat();
    println!(
        "libseat session acquired: {seat}; active={}",
        session.is_active()
    );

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

    let fd = session.open(
        &device_path,
        OFlags::RDWR | OFlags::CLOEXEC | OFlags::NOCTTY | OFlags::NONBLOCK,
    )?;
    let drm_fd = DrmDeviceFd::new(DeviceFd::from(fd));

    // Do not disable connectors in this diagnostic path. The probe must not
    // deliberately blank or modeset a display merely to report device access.
    let (mut drm, drm_notifier) = DrmDevice::new(drm_fd.clone(), false)?;
    println!(
        "Smithay DRM device initialised: atomic_modesetting={}, crtcs={}",
        drm.is_atomic(),
        drm.crtcs().len()
    );

    let gbm = GbmDevice::new(drm_fd)?;
    println!("Smithay GBM device initialised successfully");

    let mut session_events = 0_u64;
    let mut udev_events = 0_u64;
    let mut drm_events = 0_u64;
    let mut selected_device_removed = false;
    let mut session_callback_error: Option<String> = None;

    event_loop
        .handle()
        .insert_source(session_notifier, move |event, _, _| {
            session_events += 1;
            match event {
                SessionEvent::PauseSession => {
                    println!("libseat event: session paused; suspending DRM device access");
                    drm.pause();
                }
                SessionEvent::ActivateSession => {
                    println!("libseat event: session activated; attempting DRM reactivation");
                    if let Err(error) = drm.activate(false) {
                        session_callback_error = Some(error.to_string());
                    }
                }
            }
        })?;

    event_loop
        .handle()
        .insert_source(udev, move |event, _, _| {
            udev_events += 1;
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
                        selected_device_removed = true;
                    }
                }
            }
        })?;

    event_loop
        .handle()
        .insert_source(drm_notifier, move |event, _, _| {
            drm_events += 1;
            match event {
                DrmEvent::VBlank(crtc) => {
                    println!("DRM: vblank observed for CRTC {crtc:?}");
                }
                DrmEvent::Error(error) => {
                    eprintln!("DRM notifier reported an error: {error}");
                }
            }
        })?;

    // This is deliberately bounded: it verifies that the registered sources can
    // dispatch and that pause/resume events have explicit handling. It does not
    // claim to validate a persistent compositor lifecycle or frame presentation.
    event_loop.dispatch(Some(Duration::from_millis(100)), &mut ())?;

    println!(
        "DRM/GBM preflight passed: session_events={session_events}, udev_events={udev_events}, drm_events={drm_events}, selected_device_removed={selected_device_removed}, drm_active={}",
        drm.is_active()
    );

    if let Some(error) = session_callback_error {
        return Err(format!("DRM reactivation failed during session callback: {error}").into());
    }
    if selected_device_removed {
        return Err("selected DRM device was removed during the preflight".into());
    }

    // Explicitly drop resources in reverse dependency order before the session.
    drop(gbm);
    drop(drm);
    drop(event_loop);
    drop(session);

    Ok(())
}
