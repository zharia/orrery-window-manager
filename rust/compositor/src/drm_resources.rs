//! Ownership boundary for the initial DRM/GBM resource graph.
//!
//! The owner deliberately does not implement recovery yet. Its field order ensures
//! GBM is dropped before DRM and both are dropped before the libseat session handle.

use std::{error::Error, path::PathBuf};

use smithay::{
    backend::{
        allocator::gbm::GbmDevice,
        drm::{DrmDevice, DrmDeviceFd, DrmDeviceNotifier},
        session::{libseat::LibSeatSession, Session},
    },
    reexports::{drm::Device as DrmDeviceTrait, rustix::fs::OFlags},
    utils::DeviceFd,
};

/// Stable configured selector and transient identities for one resource generation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectedDrmDevice {
    configured_path: PathBuf,
    resolved_node_path: PathBuf,
    discovered_device_id: libc::dev_t,
    generation: u64,
}

impl SelectedDrmDevice {
    pub fn new(
        configured_path: PathBuf,
        resolved_node_path: PathBuf,
        discovered_device_id: libc::dev_t,
        generation: u64,
    ) -> Self {
        Self {
            configured_path,
            resolved_node_path,
            discovered_device_id,
            generation,
        }
    }

    pub fn configured_path(&self) -> &std::path::Path {
        &self.configured_path
    }

    pub fn resolved_node_path(&self) -> &std::path::Path {
        &self.resolved_node_path
    }

    pub fn discovered_device_id(&self) -> libc::dev_t {
        self.discovered_device_id
    }

    pub fn generation(&self) -> u64 {
        self.generation
    }
}

/// Owns one initialised DRM/GBM resource generation.
///
/// Fields are declared allocator → DRM → libseat weak handle. The calloop
/// libseat notifier retains the strong session implementation and must outlive
/// this owner during orderly teardown.
pub struct DrmResourceOwner {
    gbm: GbmDevice<DrmDeviceFd>,
    drm: DrmDevice,
    session: LibSeatSession,
    identity: SelectedDrmDevice,
}

impl DrmResourceOwner {
    pub fn acquire(
        mut session: LibSeatSession,
        identity: SelectedDrmDevice,
    ) -> Result<(Self, DrmDeviceNotifier), Box<dyn Error>> {
        if !session.is_active() {
            return Err("libseat session became inactive before DRM acquisition".into());
        }

        let fd = session.open(
            &identity.resolved_node_path,
            OFlags::RDWR | OFlags::CLOEXEC | OFlags::NOCTTY | OFlags::NONBLOCK,
        )?;
        let drm_fd = DrmDeviceFd::new(DeviceFd::from(fd));
        // Do not disable connectors in the diagnostic path.
        let (drm, notifier) = DrmDevice::new(drm_fd.clone(), false)?;

        // Smithay 0.4.4's DrmDeviceFd::new records whether its initial
        // SET_MASTER attempt succeeded, but keeps that classification private.
        // Repeating the public drm-rs operation is safe: the kernel treats
        // SET_MASTER on the current master as success. An error therefore
        // prevents this resource generation from being considered ready.
        drm.acquire_master_lock().map_err(|error| {
            std::io::Error::new(
                error.kind(),
                format!("DRM master acquisition/verification failed: {error}"),
            )
        })?;

        let gbm = GbmDevice::new(drm_fd)?;

        Ok((
            Self {
                gbm,
                drm,
                session,
                identity,
            },
            notifier,
        ))
    }

    pub fn drm(&self) -> &DrmDevice {
        &self.drm
    }

    pub fn identity(&self) -> &SelectedDrmDevice {
        &self.identity
    }

    /// Clone the weak session handle while the registered libseat notifier
    /// continues to own the strong session implementation.
    pub fn session_handle(&self) -> LibSeatSession {
        self.session.clone()
    }

    pub fn pause(&mut self) {
        self.drm.pause();
    }

    pub fn session_is_active(&self) -> bool {
        self.session.is_active()
    }

    pub fn gbm_device(&self) -> &GbmDevice<DrmDeviceFd> {
        &self.gbm
    }
}

#[cfg(test)]
mod tests {
    use super::SelectedDrmDevice;
    use std::path::PathBuf;

    #[test]
    fn configured_selector_is_preserved_separately_from_resolved_node() {
        let identity = SelectedDrmDevice::new(
            PathBuf::from("/dev/dri/by-path/pci-0000:01:00.0-card"),
            PathBuf::from("/dev/dri/card1"),
            0x1234,
            7,
        );

        assert_eq!(
            identity.configured_path(),
            std::path::Path::new("/dev/dri/by-path/pci-0000:01:00.0-card")
        );
        assert_eq!(
            identity.resolved_node_path(),
            std::path::Path::new("/dev/dri/card1")
        );
        assert_eq!(identity.discovered_device_id(), 0x1234);
        assert_eq!(identity.generation(), 7);
    }
}
