//! Read-only KMS connector discovery for the DRM/GBM preflight.
//!
//! This deliberately does not force-probe connectors, create DRM surfaces,
//! alter connector/CRTC state, or perform a modeset. The inventory is therefore
//! a non-mutating snapshot and may reflect cached kernel connector metadata.

use std::error::Error;

use smithay::{
    backend::drm::DrmDevice,
    reexports::drm::control::Device as DrmControlDevice,
};

/// Report the connector resources visible through an already master-verified
/// DRM device. This is discovery evidence, not an output-selection decision.
pub fn report_connector_inventory(drm: &DrmDevice) -> Result<(), Box<dyn Error>> {
    let resources = drm.resource_handles()?;
    let connectors = resources.connectors();

    println!("KMS connector inventory: {} connector(s)", connectors.len());

    let mut connected = 0usize;
    let mut disconnected = 0usize;
    let mut unknown = 0usize;

    for handle in connectors {
        // force_probe=false is intentional: forced probing can block and may
        // cause display flicker. Hotplug/startup refresh policy is a later stage.
        let connector = drm.get_connector(*handle, false)?;
        match connector.state() {
            smithay::reexports::drm::control::connector::State::Connected => connected += 1,
            smithay::reexports::drm::control::connector::State::Disconnected => disconnected += 1,
            _ => unknown += 1,
        }

        println!(
            "  connector={:?} interface={:?}-{} state={:?} modes={} encoders={} current_encoder={:?}",
            connector.handle(),
            connector.interface(),
            connector.interface_id(),
            connector.state(),
            connector.modes().len(),
            connector.encoders().len(),
            connector.current_encoder()
        );
    }

    println!(
        "KMS connector summary: connected={connected}, disconnected={disconnected}, other={unknown}; no output configuration changed"
    );
    Ok(())
}
