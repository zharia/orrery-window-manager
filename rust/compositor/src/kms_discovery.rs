//! Read-only KMS discovery and deterministic output-assignment planning.
//!
//! This module never applies a KMS configuration. Connector queries are
//! non-forced and may therefore reflect cached kernel connector metadata.

use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
};

use smithay::{
    backend::{
        allocator::{
            dmabuf::{Dmabuf, DmabufFlags},
            Buffer,
        },
        drm::{DrmDevice, DrmNode},
    },
    reexports::drm::control::Device as DrmControlDevice,
};

use crate::drm_resources::DrmResourceOwner;


/// Metadata used by the initial deterministic mode-selection heuristic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModeCandidate {
    pub name: String,
    pub width: u16,
    pub height: u16,
    pub refresh_hz: u32,
    pub preferred: bool,
}

/// Select a preferred mode, otherwise the largest pixel area, then highest
/// refresh rate. Remaining ties are resolved by dimensions and mode name.
/// This is a baseline heuristic, not a user-configurable display policy.
pub fn select_mode(modes: &[ModeCandidate]) -> Option<ModeCandidate> {
    let mut ordered: Vec<&ModeCandidate> = modes.iter().collect();
    ordered.sort_by(|left, right| {
        right
            .preferred
            .cmp(&left.preferred)
            .then_with(|| {
                (u64::from(right.width) * u64::from(right.height))
                    .cmp(&(u64::from(left.width) * u64::from(left.height)))
            })
            .then_with(|| right.refresh_hz.cmp(&left.refresh_hz))
            .then_with(|| right.width.cmp(&left.width))
            .then_with(|| right.height.cmp(&left.height))
            .then_with(|| left.name.cmp(&right.name))
    });
    ordered.first().map(|mode| (*mode).clone())
}

/// Hardware facts required by the deterministic, hardware-independent planner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncoderCandidate {
    pub encoder_id: u32,
    pub current_crtc_id: Option<u32>,
    pub possible_crtc_ids: Vec<u32>,
}

/// A connected connector with at least one advertised mode.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputCandidate {
    pub connector_id: u32,
    pub mode_count: usize,
    pub encoders: Vec<EncoderCandidate>,
}

/// A proposed independent connector/encoder/CRTC assignment.
///
/// This is a plan only. It does not reserve kernel resources or change KMS state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutputAssignment {
    pub connector_id: u32,
    pub encoder_id: u32,
    pub crtc_id: u32,
    pub mode_count: usize,
}

/// Choose at most one CRTC per connector and at most one connector per CRTC.
///
/// Selection is deterministic regardless of discovery order:
/// - connectors and encoders are considered by ascending kernel handle;
/// - an encoder's current CRTC is preferred when it remains compatible;
/// - otherwise the lowest compatible unassigned CRTC is selected;
/// - connectors without modes or a compatible free CRTC are omitted.
///
/// Mirroring/clone groups and policy-driven output ordering are intentionally
/// outside this first independent-output planner.
pub fn plan_independent_outputs(
    candidates: &[OutputCandidate],
    available_crtc_ids: &[u32],
) -> Vec<OutputAssignment> {
    let available: BTreeSet<u32> = available_crtc_ids.iter().copied().collect();
    let mut used = BTreeSet::new();
    let mut ordered: Vec<&OutputCandidate> = candidates.iter().collect();
    ordered.sort_by_key(|candidate| candidate.connector_id);

    // Reserve every compatible existing assignment before considering any
    // fallback. Otherwise an earlier connector could steal a later connector's
    // current CRTC merely because its own fallback handle sorts lower.
    let mut reserved_current_crtcs = BTreeMap::new();
    for candidate in &ordered {
        if candidate.mode_count == 0 {
            continue;
        }
        let mut encoders: Vec<&EncoderCandidate> = candidate.encoders.iter().collect();
        encoders.sort_by_key(|encoder| encoder.encoder_id);
        for encoder in encoders {
            if let Some(crtc_id) = encoder.current_crtc_id {
                if available.contains(&crtc_id) && encoder.possible_crtc_ids.contains(&crtc_id) {
                    reserved_current_crtcs
                        .entry(crtc_id)
                        .or_insert(candidate.connector_id);
                }
            }
        }
    }

    let mut assignments = Vec::new();
    for candidate in ordered {
        if candidate.mode_count == 0 {
            continue;
        }

        let mut encoders: Vec<&EncoderCandidate> = candidate.encoders.iter().collect();
        encoders.sort_by_key(|encoder| encoder.encoder_id);

        let current_assignment = encoders.iter().find_map(|encoder| {
            let crtc_id = encoder.current_crtc_id?;
            (available.contains(&crtc_id)
                && !used.contains(&crtc_id)
                && encoder.possible_crtc_ids.contains(&crtc_id))
            .then_some((encoder.encoder_id, crtc_id))
        });

        let fallback_assignment = || {
            encoders.iter().find_map(|encoder| {
                encoder
                    .possible_crtc_ids
                    .iter()
                    .copied()
                    .filter(|crtc| {
                        available.contains(crtc)
                            && !used.contains(crtc)
                            && reserved_current_crtcs
                                .get(crtc)
                                .is_none_or(|owner| *owner == candidate.connector_id)
                    })
                    .min()
                    .map(|crtc_id| (encoder.encoder_id, crtc_id))
            })
        };

        let selected = current_assignment.or_else(fallback_assignment);

        if let Some((encoder_id, crtc_id)) = selected {
            used.insert(crtc_id);
            assignments.push(OutputAssignment {
                connector_id: candidate.connector_id,
                encoder_id,
                crtc_id,
                mode_count: candidate.mode_count,
            });
        }
    }

    assignments
}

/// Inspect primary-plane availability for each proposed CRTC.
///
/// This queries plane resources only; it does not claim planes, create surfaces,
/// allocate buffers or commit KMS state.
fn report_primary_plane_compatibility(
    drm: &DrmDevice,
    resources: &smithay::reexports::drm::control::ResourceHandles,
    assignments: &[OutputAssignment],
) -> Result<(), Box<dyn Error>> {
    println!("KMS primary-plane compatibility:");
    for assignment in assignments {
        let Some(crtc) = resources
            .crtcs()
            .iter()
            .copied()
            .find(|crtc| u32::from(*crtc) == assignment.crtc_id)
        else {
            println!(
                "  connector={} crtc={} unavailable in current resource snapshot",
                assignment.connector_id, assignment.crtc_id
            );
            continue;
        };

        let planes = drm.planes(&crtc)?;
        let compatible = !planes.primary.is_empty();
        println!(
            "  connector={} crtc={} primary_planes={} cursor_planes={} overlay_planes={} usable_primary={}",
            assignment.connector_id,
            assignment.crtc_id,
            planes.primary.len(),
            planes.cursor.len(),
            planes.overlay.len(),
            compatible
        );
        for (plane_kind, plane_list) in [("primary", &planes.primary), ("cursor", &planes.cursor)] {
            for plane in plane_list {
                let properties = drm.get_properties(plane.handle)?;
                let mut has_in_fence = false;
                let mut property_names = Vec::new();
                for (property, value) in properties.iter() {
                    let info = drm.get_property(*property)?;
                    let name = info.name().to_string_lossy().into_owned();
                    if name == "IN_FENCE_FD" {
                        has_in_fence = true;
                    }
                    property_names.push(format!("{name}={value}"));
                }
                println!(
                    "    {plane_kind}_plane={:?} formats={} in_fence_fd={} properties=[{}]",
                    plane.handle,
                    plane.formats.iter().count(),
                    has_in_fence,
                    property_names.join(", ")
                );
            }
        }
    }
    Ok(())
}

/// Submit a DRM_MODE_ATOMIC_TEST_ONLY request that replays the current
/// mutable atomic properties of one discovered connector, its planned CRTC,
/// and a compatible primary plane. The kernel validates the request without
/// applying it; this tests the atomic ioctl/authority path, not a new mode or
/// framebuffer configuration.
pub fn probe_atomic_test_only(owner: &DrmResourceOwner) -> Result<(), Box<dyn Error>> {
    use smithay::reexports::drm::control::{
        atomic::AtomicModeReq, AtomicCommitFlags, ResourceHandle,
    };

    fn append_current_properties<H: ResourceHandle>(
        drm: &DrmDevice,
        request: &mut AtomicModeReq,
        object: H,
    ) -> Result<usize, Box<dyn Error>> {
        let properties = drm.get_properties(object)?;
        let mut added = 0usize;
        for (property, value) in properties.iter() {
            let info = drm.get_property(*property)?;
            if info.mutable() && info.atomic() {
                request.add_raw_property(object.into(), *property, *value);
                added += 1;
            }
        }
        Ok(added)
    }

    let output = owner
        .output_surfaces()
        .iter()
        .next()
        .ok_or("KMS TEST_ONLY probe requires at least one retained output surface")?;
    let drm = owner.drm();
    let crtc = output.crtc();
    let connector = output.connector();
    let planes = drm.planes(&crtc)?;
    let primary = planes
        .primary
        .first()
        .ok_or("KMS TEST_ONLY probe found no compatible primary plane")?
        .handle;

    let mut request = AtomicModeReq::new();
    let connector_properties = append_current_properties(drm, &mut request, connector)?;
    let crtc_properties = append_current_properties(drm, &mut request, crtc)?;
    let plane_properties = append_current_properties(drm, &mut request, primary)?;
    let property_count = connector_properties + crtc_properties + plane_properties;
    if property_count == 0 {
        return Err("KMS TEST_ONLY probe found no mutable atomic properties to validate".into());
    }

    println!(
        "KMS atomic TEST_ONLY: connector={} crtc={} primary_plane={} properties={} (current-state replay; no framebuffer or mode change)",
        u32::from(connector),
        u32::from(crtc),
        u32::from(primary),
        property_count
    );
    drm.atomic_commit(
        AtomicCommitFlags::TEST_ONLY | AtomicCommitFlags::ALLOW_MODESET,
        request,
    )
    .map_err(|error| format!("DRM_MODE_ATOMIC_TEST_ONLY rejected: {error}"))?;
    println!(
        "KMS atomic TEST_ONLY passed: connector={} crtc={} primary_plane={} properties={}; kernel applied no display-state changes",
        u32::from(connector),
        u32::from(crtc),
        u32::from(primary),
        property_count
    );
    Ok(())
}

/// Export the first active CRTC scanout as a single-plane Smithay DMA-BUF.
///
/// The returned object owns the PRIME FD and preserves the kernel-reported
/// dimensions, fourcc, modifier, stride and offset. The caller must retain it
/// for at least as long as any imported renderer texture.
pub fn export_current_scanout_dmabuf(
    owner: &DrmResourceOwner,
) -> Result<Option<Dmabuf>, Box<dyn Error>> {
    let drm = owner.drm();
    let resources = drm.resource_handles()?;

    for crtc_handle in resources.crtcs() {
        let crtc = drm.get_crtc(*crtc_handle)?;
        let Some(framebuffer_handle) = crtc.framebuffer() else {
            continue;
        };
        let info = drm.get_planar_framebuffer(framebuffer_handle)?;
        let buffers = info.buffers();
        let planes: Vec<_> = buffers
            .iter()
            .enumerate()
            .filter_map(|(index, handle)| handle.map(|handle| (index, handle)))
            .collect();

        if planes.len() != 1 {
            // GETFB2 returns fresh GEM handles even when this format cannot be
            // imported. Close every unique handle before failing closed.
            let mut closed = BTreeSet::new();
            for handle in buffers.into_iter().flatten() {
                if closed.insert(u32::from(handle)) {
                    drm.close_buffer(handle)?;
                }
            }
            return Err(format!(
                "current scanout framebuffer {} has {} GEM planes; import probe requires exactly one",
                u32::from(framebuffer_handle),
                planes.len()
            )
            .into());
        }

        let (plane_index, handle) = planes
            .into_iter()
            .next()
            .ok_or("scanout framebuffer plane disappeared during export")?;
        let raw_handle = u32::from(handle);
        // Always close the temporary GETFB2 GEM handle, even when PRIME
        // export fails. Preserve both results so neither error is hidden.
        let export_result = drm.buffer_to_prime_fd(handle, 0);
        let close_result = drm.close_buffer(handle);
        let fd = export_result?;
        close_result?;

        let (width, height) = info.size();
        let stride = info.pitches()[plane_index];
        let offset = info.offsets()[plane_index];
        let modifier = info
            .modifier()
            .unwrap_or(smithay::backend::allocator::Modifier::Invalid);
        let mut builder = Dmabuf::builder(
            (i32::try_from(width)?, i32::try_from(height)?),
            info.pixel_format(),
            modifier,
            DmabufFlags::empty(),
        );
        if !builder.add_plane(fd, plane_index as u32, offset, stride) {
            return Err("could not add the scanout DMA-BUF plane to Smithay's builder".into());
        }
        builder.set_node(DrmNode::from_path(owner.identity().resolved_node_path())?);
        let dmabuf = builder
            .build()
            .ok_or("scanout DMA-BUF builder produced no planes")?;

        println!(
            "Scanout DMA-BUF exported for Smithay import: crtc={} framebuffer={} size={}x{} fourcc={:?} modifier={:?} planes={} stride={} offset={} gem_handle={}",
            u32::from(*crtc_handle),
            u32::from(framebuffer_handle),
            width,
            height,
            dmabuf.format().code,
            dmabuf.format().modifier,
            dmabuf.num_planes(),
            stride,
            offset,
            raw_handle
        );
        return Ok(Some(dmabuf));
    }

    Ok(None)
}

/// Inspect and attempt to export the framebuffer currently attached to each
/// CRTC. This runs immediately after libseat DRM acquisition and before
/// ORRERY creates output surfaces or submits its first modeset. It performs
/// read-only KMS queries; it never changes the active display state.
pub fn probe_current_scanout(owner: &DrmResourceOwner) -> Result<(), Box<dyn Error>> {
    use std::collections::HashSet;

    let drm = owner.drm();
    let resources = drm.resource_handles()?;
    let mut exported_fds = Vec::new();
    let mut active_crtcs = 0usize;
    let mut exported_planes = 0usize;

    println!(
        "Current scanout probe: selected_drm={} generation={} (read-only; no modeset)",
        owner.identity().resolved_node_path().display(),
        owner.identity().generation()
    );

    for crtc_handle in resources.crtcs() {
        let crtc = drm.get_crtc(*crtc_handle)?;
        let Some(framebuffer_handle) = crtc.framebuffer() else {
            println!(
                "  crtc={} has no legacy-reported framebuffer",
                u32::from(*crtc_handle)
            );
            continue;
        };

        active_crtcs += 1;
        println!(
            "  crtc={} framebuffer={}",
            u32::from(*crtc_handle),
            u32::from(framebuffer_handle)
        );

        let info = match drm.get_planar_framebuffer(framebuffer_handle) {
            Ok(info) => info,
            Err(error) => {
                println!(
                    "    framebuffer metadata/export handles unavailable: {error}; likely no DRM-master handle access or unsupported GETFB2"
                );
                continue;
            }
        };

        println!(
            "    framebuffer size={:?} fourcc={:?} modifier={:?} flags={:?} pitches={:?} offsets={:?}",
            info.size(),
            info.pixel_format(),
            info.modifier(),
            info.flags(),
            info.pitches(),
            info.offsets()
        );

        // GETFB2 returns fresh GEM handles. Export each unique underlying
        // object, then close those temporary handles exactly once. Keep the
        // DMA-BUF FDs alive until the probe report has completed.
        let mut closed_handles = HashSet::new();
        for (plane, handle) in info.buffers().into_iter().enumerate() {
            let Some(handle) = handle else {
                continue;
            };
            let raw_handle = u32::from(handle);
            if !closed_handles.insert(raw_handle) {
                continue;
            }

            match drm.buffer_to_prime_fd(handle, 0) {
                Ok(fd) => {
                    println!(
                        "    plane={} gem_handle={} dma_buf_export=success",
                        plane, raw_handle
                    );
                    exported_fds.push(fd);
                    exported_planes += 1;
                }
                Err(error) => {
                    println!(
                        "    plane={} gem_handle={} dma_buf_export=unavailable error={error}",
                        plane, raw_handle
                    );
                }
            }

            drm.close_buffer(handle)?;
        }
    }

    println!(
        "Current scanout probe result: active_crtcs={} exported_dma_buf_objects={} retained_fds={} (FDs retained only until probe exit; no import or rendering attempted)",
        active_crtcs,
        exported_planes,
        exported_fds.len()
    );
    Ok(())
}

/// Report connector inventory and a proposed independent-output assignment.
///
/// Connector queries use force_probe=false. This is a read-only snapshot and
/// may reflect cached metadata; it is not hotplug reconciliation.
pub fn report_connector_inventory(owner: &mut DrmResourceOwner) -> Result<(), Box<dyn Error>> {
    let drm = owner.drm();
    let resources = drm.resource_handles()?;
    let connectors = resources.connectors();
    let available_crtcs: Vec<u32> = resources.crtcs().iter().copied().map(u32::from).collect();

    println!("KMS connector inventory: {} connector(s)", connectors.len());

    let mut connected = 0usize;
    let mut disconnected = 0usize;
    let mut unknown = 0usize;
    let mut candidates = Vec::new();

    for handle in connectors {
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

        let mode_candidates: Vec<ModeCandidate> = connector
            .modes()
            .iter()
            .map(|mode| {
                let (width, height) = mode.size();
                ModeCandidate {
                    name: mode.name().to_string_lossy().into_owned(),
                    width,
                    height,
                    refresh_hz: mode.vrefresh(),
                    preferred: mode
                        .mode_type()
                        .contains(smithay::reexports::drm::control::ModeTypeFlags::PREFERRED),
                }
            })
            .collect();
        if let Some(mode) = select_mode(&mode_candidates) {
            println!(
                "  proposed mode={} {}x{}@{}Hz preferred={}",
                mode.name, mode.width, mode.height, mode.refresh_hz, mode.preferred
            );
        }

        if connector.state() != smithay::reexports::drm::control::connector::State::Connected
            || connector.modes().is_empty()
        {
            continue;
        }

        let mut encoders = Vec::new();
        for encoder_handle in connector.encoders() {
            let encoder = drm.get_encoder(*encoder_handle)?;
            let possible_crtc_ids = resources
                .filter_crtcs(encoder.possible_crtcs())
                .iter()
                .copied()
                .map(u32::from)
                .collect();
            encoders.push(EncoderCandidate {
                encoder_id: u32::from(*encoder_handle),
                current_crtc_id: encoder.crtc().map(u32::from),
                possible_crtc_ids,
            });
        }

        candidates.push(OutputCandidate {
            connector_id: u32::from(connector.handle()),
            mode_count: connector.modes().len(),
            encoders,
        });
    }

    let assignments = plan_independent_outputs(&candidates, &available_crtcs);
    println!(
        "KMS independent-output plan: {} assignment(s); proposal only, no KMS state changed",
        assignments.len()
    );
    for assignment in &assignments {
        println!(
            "  proposed connector={} encoder={} crtc={} advertised_modes={}",
            assignment.connector_id,
            assignment.encoder_id,
            assignment.crtc_id,
            assignment.mode_count
        );
    }
    report_primary_plane_compatibility(drm, &resources, &assignments)?;

    // Resolve the complete plan while the DRM owner is immutably borrowed.
    // The resolved handles/modes are owned values, so surface construction can
    // begin after this discovery borrow has ended.
    let mut planned_surfaces = Vec::with_capacity(assignments.len());
    for assignment in &assignments {
        let connector_handle = resources
            .connectors()
            .iter()
            .copied()
            .find(|handle| u32::from(*handle) == assignment.connector_id)
            .ok_or("planned connector disappeared from resource snapshot")?;
        let connector = drm.get_connector(connector_handle, false)?;
        let encoder_handle = connector
            .encoders()
            .iter()
            .copied()
            .find(|handle| u32::from(*handle) == assignment.encoder_id)
            .ok_or("planned encoder disappeared from connector")?;
        let crtc_handle = resources
            .crtcs()
            .iter()
            .copied()
            .find(|handle| u32::from(*handle) == assignment.crtc_id)
            .ok_or("planned CRTC disappeared from resource snapshot")?;

        let candidates: Vec<ModeCandidate> = connector
            .modes()
            .iter()
            .map(|mode| {
                let (width, height) = mode.size();
                ModeCandidate {
                    name: mode.name().to_string_lossy().into_owned(),
                    width,
                    height,
                    refresh_hz: mode.vrefresh(),
                    preferred: mode
                        .mode_type()
                        .contains(smithay::reexports::drm::control::ModeTypeFlags::PREFERRED),
                }
            })
            .collect();
        let selected =
            select_mode(&candidates).ok_or("planned connector has no selectable mode")?;
        let mode = connector
            .modes()
            .iter()
            .copied()
            .find(|mode| {
                let (width, height) = mode.size();
                mode.name().to_string_lossy() == selected.name
                    && width == selected.width
                    && height == selected.height
                    && mode.vrefresh() == selected.refresh_hz
            })
            .ok_or("selected mode could not be resolved to kernel mode object")?;

        planned_surfaces.push((
            connector_handle,
            encoder_handle,
            crtc_handle,
            mode,
            assignment.connector_id,
            assignment.encoder_id,
            assignment.crtc_id,
            selected.name,
        ));
    }

    // All DRM snapshot reads are complete. The owner can now be mutably
    // borrowed to claim Smithay primary planes and retain the surfaces.
    for (connector, encoder, crtc, mode, connector_id, encoder_id, crtc_id, mode_name) in
        planned_surfaces
    {
        owner.create_output_surface(connector, encoder, crtc, mode)?;
        println!(
            "  retained output surface: connector={connector_id} encoder={encoder_id} crtc={crtc_id} mode={mode_name} generation={}",
            owner.identity().generation()
        );
    }

    // Report the retained registry rather than merely the temporary plan.
    // This exercises the owned surface handles that the renderer will consume.
    for output in owner.output_surfaces() {
        println!(
            "  output registry: connector={} encoder={} crtc={} mode={} legacy={} primary_plane={:?}",
            u32::from(output.connector()),
            u32::from(output.encoder()),
            u32::from(output.crtc()),
            output.mode().name().to_string_lossy(),
            output.surface().is_legacy(),
            output.surface().plane()
        );
        println!(
            "    output buffer pipeline: gbm_buffered_surface={}",
            output.is_buffered()
        );
    }

    println!(
        "KMS connector summary: connected={connected}, disconnected={disconnected}, other={unknown}; output surfaces retained, no KMS modeset committed"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encoder(id: u32, current: Option<u32>, possible: &[u32]) -> EncoderCandidate {
        EncoderCandidate {
            encoder_id: id,
            current_crtc_id: current,
            possible_crtc_ids: possible.to_vec(),
        }
    }

    fn mode(
        name: &str,
        width: u16,
        height: u16,
        refresh_hz: u32,
        preferred: bool,
    ) -> ModeCandidate {
        ModeCandidate {
            name: name.to_owned(),
            width,
            height,
            refresh_hz,
            preferred,
        }
    }

    #[test]
    fn mode_selection_prefers_explicitly_preferred_mode() {
        let modes = vec![
            mode("3840x2160", 3840, 2160, 60, false),
            mode("1920x1080", 1920, 1080, 60, true),
        ];
        assert_eq!(select_mode(&modes).unwrap().name, "1920x1080");
    }

    #[test]
    fn mode_selection_uses_resolution_then_refresh_when_no_preferred_mode_exists() {
        let modes = vec![
            mode("1920x1080@144", 1920, 1080, 144, false),
            mode("2560x1440@60", 2560, 1440, 60, false),
            mode("1920x1080@60", 1920, 1080, 60, false),
        ];
        assert_eq!(select_mode(&modes).unwrap().name, "2560x1440@60");
    }

    #[test]
    fn mode_selection_is_deterministic_for_equal_timing_candidates() {
        let modes = vec![
            mode("z-mode", 1920, 1080, 60, false),
            mode("a-mode", 1920, 1080, 60, false),
        ];
        assert_eq!(select_mode(&modes).unwrap().name, "a-mode");
    }

    #[test]
    fn mode_selection_returns_none_for_empty_inventory() {
        assert!(select_mode(&[]).is_none());
    }

    #[test]
    fn planner_prefers_current_compatible_crtc_then_lowest_free_crtc() {
        let candidates = vec![
            OutputCandidate {
                connector_id: 20,
                mode_count: 2,
                encoders: vec![encoder(8, Some(3), &[2, 3])],
            },
            OutputCandidate {
                connector_id: 10,
                mode_count: 1,
                encoders: vec![encoder(4, Some(2), &[1, 2])],
            },
        ];

        let assignments = plan_independent_outputs(&candidates, &[1, 2, 3]);
        assert_eq!(
            assignments,
            vec![
                OutputAssignment {
                    connector_id: 10,
                    encoder_id: 4,
                    crtc_id: 2,
                    mode_count: 1,
                },
                OutputAssignment {
                    connector_id: 20,
                    encoder_id: 8,
                    crtc_id: 3,
                    mode_count: 2,
                },
            ]
        );
    }

    #[test]
    fn planner_does_not_steal_a_later_connectors_current_crtc() {
        let candidates = vec![
            OutputCandidate {
                connector_id: 10,
                mode_count: 1,
                encoders: vec![encoder(1, None, &[2, 3])],
            },
            OutputCandidate {
                connector_id: 20,
                mode_count: 1,
                encoders: vec![encoder(2, Some(2), &[2])],
            },
        ];

        let assignments = plan_independent_outputs(&candidates, &[2, 3]);
        assert_eq!(assignments.len(), 2);
        assert_eq!(assignments[0].connector_id, 10);
        assert_eq!(assignments[0].crtc_id, 3);
        assert_eq!(assignments[1].connector_id, 20);
        assert_eq!(assignments[1].crtc_id, 2);
    }

    #[test]
    fn planner_is_independent_of_discovery_order() {
        let first = OutputCandidate {
            connector_id: 9,
            mode_count: 1,
            encoders: vec![encoder(7, None, &[4, 2])],
        };
        let second = OutputCandidate {
            connector_id: 3,
            mode_count: 1,
            encoders: vec![encoder(5, None, &[3, 1])],
        };

        let forward = plan_independent_outputs(&[first.clone(), second.clone()], &[4, 3, 2, 1]);
        let reverse = plan_independent_outputs(&[second, first], &[1, 2, 3, 4]);
        assert_eq!(forward, reverse);
        assert_eq!(forward[0].connector_id, 3);
        assert_eq!(forward[0].crtc_id, 1);
        assert_eq!(forward[1].connector_id, 9);
        assert_eq!(forward[1].crtc_id, 2);
    }

    #[test]
    fn planner_prefers_any_existing_compatible_assignment_before_fallback() {
        let candidates = vec![OutputCandidate {
            connector_id: 1,
            mode_count: 1,
            encoders: vec![encoder(1, None, &[2]), encoder(2, Some(3), &[3])],
        }];

        let assignments = plan_independent_outputs(&candidates, &[2, 3]);
        assert_eq!(assignments[0].encoder_id, 2);
        assert_eq!(assignments[0].crtc_id, 3);
    }

    #[test]
    fn planner_never_assigns_one_crtc_to_two_independent_outputs() {
        let candidates = vec![
            OutputCandidate {
                connector_id: 1,
                mode_count: 1,
                encoders: vec![encoder(1, None, &[7])],
            },
            OutputCandidate {
                connector_id: 2,
                mode_count: 1,
                encoders: vec![encoder(2, None, &[7])],
            },
        ];

        let assignments = plan_independent_outputs(&candidates, &[7]);
        assert_eq!(assignments.len(), 1);
        assert_eq!(assignments[0].connector_id, 1);
    }

    #[test]
    fn planner_skips_connectors_without_modes_or_compatible_crtcs() {
        let candidates = vec![
            OutputCandidate {
                connector_id: 1,
                mode_count: 0,
                encoders: vec![encoder(1, None, &[1])],
            },
            OutputCandidate {
                connector_id: 2,
                mode_count: 1,
                encoders: vec![encoder(2, None, &[9])],
            },
        ];

        assert!(plan_independent_outputs(&candidates, &[1]).is_empty());
    }

    #[test]
    fn planner_uses_next_encoder_when_first_encoder_has_no_free_crtc() {
        let candidates = vec![OutputCandidate {
            connector_id: 1,
            mode_count: 1,
            encoders: vec![encoder(1, None, &[2]), encoder(2, None, &[3])],
        }];

        let assignments = plan_independent_outputs(&candidates, &[3]);
        assert_eq!(assignments[0].encoder_id, 2);
        assert_eq!(assignments[0].crtc_id, 3);
    }
}
