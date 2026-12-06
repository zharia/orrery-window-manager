use std::{
    fs::File,
    os::fd::{AsFd, OwnedFd},
    path::Path,
};

use smithay::{
    backend::{
        allocator::gbm::GbmDevice,
        drm::{DrmDevice, DrmDeviceFd, DrmNode},
        session::{libseat::LibSeatSession, Session},
        udev::UdevBackend,
    },
    reexports::drm::control::Device as DrmControlDevice,
};
