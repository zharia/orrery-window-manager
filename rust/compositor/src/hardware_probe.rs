//! Opt-in native DRM/GBM hardware preflight.
//!
//! This deliberately stops before modesetting or changing connector state. It verifies
//! that libseat grants access to the selected DRM node and that Smithay can initialise
//! its DRM and GBM device abstractions.

use std::{error::Error, path::PathBuf, time::Duration};

use smithay::{
    backend::{
        allocator::gbm::GbmDevice,
        drm::{DrmDevice, DrmDeviceFd, DrmNode},
        session::{libseat::LibSeatSession, Session},
        udev::UdevBackend,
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

    let (mut session, _session_notifier) = LibSeatSession::new()?;
    let seat = session.seat();
    println!("libseat session acquired: {seat}");
    event_loop
        .handle()
        .insert_source(_session_notifier, |_event, _, _| {})?;

    // Keep the udev monitor alive for the duration of this preflight. Its initial
    // snapshot confirms that the selected node belongs to the active seat.
    let udev = UdevBackend::new(&seat)?;
    let discovered = udev
        .device_list()
        .any(|(_, path)| path == device_path.as_path());
    if !discovered {
        return Err(format!(
            "selected node {} was not discovered on seat {seat}",
            device_path.display()
        )
        .into());
    }
    event_loop
        .handle()
        .insert_source(udev, |_event, _, _| {})?;

    let node = DrmNode::from_path(&device_path)?;
    println!("selected DRM node: {node} ({})", device_path.display());

    let fd = session.open(
        &device_path,
        OFlags::RDWR | OFlags::CLOEXEC | OFlags::NOCTTY | OFlags::NONBLOCK,
    )?;
    let drm_fd = DrmDeviceFd::new(DeviceFd::from(fd));

    // Do not disable connectors in this diagnostic path. The probe must not
    // deliberately blank or modeset a display merely to report device access.
    let (drm, drm_notifier) = DrmDevice::new(drm_fd.clone(), false)?;
    event_loop
        .handle()
        .insert_source(drm_notifier, |_event, _, _| {})?;
    println!(
        "Smithay DRM device initialised: atomic_modesetting={}, crtcs={}",
        drm.is_atomic(),
        drm.crtcs().len()
    );

    let gbm = GbmDevice::new(drm_fd)?;
    println!("Smithay GBM device initialised successfully");
    // Exercise the registered libseat, udev and DRM event sources without
    // attempting a modeset or entering the long-running compositor loop.
    event_loop.dispatch(Some(Duration::from_millis(100)), &mut ())?;
    println!(
        "DRM/GBM preflight passed for {}. Event sources dispatched; no connector modeset or page flip was attempted.",
        device_path.display()
    );

    // Explicitly drop resources in reverse dependency order before the session.
    drop(gbm);
    drop(drm);
    drop(event_loop);
    drop(session);

    Ok(())
}
