//! Renderer-independent volume-pass frame admission.
//!
//! This is the native counterpart to the TypeScript volume render-pass
//! descriptor. It owns no GPU resources; the renderer must bind depth and
//! allocate/retire attachments only after frame identity has been checked.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VolumePassDescriptor<'a> {
    pub scene_id: &'a str,
    pub scene_revision: u64,
    pub output_id: &'a str,
    pub viewport: [u32; 2],
    /// OpenUSD Gf row-major, row-vector world-to-clip transform.
    pub world_to_clip: [f64; 16],
    /// Canonical ORRERY world position in metres.
    pub camera_world_meters: [f64; 3],
    pub opaque_depth_far_meters: f64,
    pub step_size_meters: f64,
    pub extinction_per_meter: f64,
    pub max_steps: u32,
    pub termination_transmittance: f64,
    /// Linear-light RGB; values above 1 are valid HDR input.
    pub color_linear: [f64; 3],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VolumePassValidationError {
    EmptySceneId,
    EmptyOutputId,
    InvalidViewport,
    NonFiniteTransform,
    NonFiniteCamera,
    InvalidOpaqueDepth,
    InvalidStepSize,
    InvalidExtinction,
    InvalidStepLimit,
    InvalidTermination,
    InvalidRadiance,
    StaleScene,
    WrongOutput,
}

/// Validate intrinsic descriptor constraints before a renderer prepares work.
pub fn validate_volume_pass(
    descriptor: &VolumePassDescriptor<'_>,
) -> Result<(), VolumePassValidationError> {
    if descriptor.scene_id.is_empty() {
        return Err(VolumePassValidationError::EmptySceneId);
    }
    if descriptor.output_id.is_empty() {
        return Err(VolumePassValidationError::EmptyOutputId);
    }
    if descriptor
        .viewport
        .iter()
        .any(|dimension| *dimension == 0 || *dimension > 16_384)
    {
        return Err(VolumePassValidationError::InvalidViewport);
    }
    if !descriptor
        .world_to_clip
        .iter()
        .all(|value| value.is_finite())
    {
        return Err(VolumePassValidationError::NonFiniteTransform);
    }
    if !descriptor
        .camera_world_meters
        .iter()
        .all(|value| value.is_finite())
    {
        return Err(VolumePassValidationError::NonFiniteCamera);
    }
    if !descriptor.opaque_depth_far_meters.is_finite() || descriptor.opaque_depth_far_meters <= 0.0
    {
        return Err(VolumePassValidationError::InvalidOpaqueDepth);
    }
    if !descriptor.step_size_meters.is_finite() || descriptor.step_size_meters <= 0.0 {
        return Err(VolumePassValidationError::InvalidStepSize);
    }
    if !descriptor.extinction_per_meter.is_finite() || descriptor.extinction_per_meter < 0.0 {
        return Err(VolumePassValidationError::InvalidExtinction);
    }
    if descriptor.max_steps == 0 || descriptor.max_steps > 4_096 {
        return Err(VolumePassValidationError::InvalidStepLimit);
    }
    if !descriptor.termination_transmittance.is_finite()
        || descriptor.termination_transmittance <= 0.0
        || descriptor.termination_transmittance > 1.0
    {
        return Err(VolumePassValidationError::InvalidTermination);
    }
    if !descriptor
        .color_linear
        .iter()
        .all(|value| value.is_finite() && *value >= 0.0)
    {
        return Err(VolumePassValidationError::InvalidRadiance);
    }
    Ok(())
}

/// Bind a validated pass to the live frame identity. This prevents delayed
/// volume work from being rendered into a replaced scene or output.
pub fn validate_volume_pass_for_frame(
    descriptor: &VolumePassDescriptor<'_>,
    scene_id: &str,
    scene_revision: u64,
    output_id: &str,
) -> Result<(), VolumePassValidationError> {
    validate_volume_pass(descriptor)?;
    if descriptor.scene_id != scene_id || descriptor.scene_revision != scene_revision {
        return Err(VolumePassValidationError::StaleScene);
    }
    if descriptor.output_id != output_id {
        return Err(VolumePassValidationError::WrongOutput);
    }
    Ok(())
}


/// Per-ray work budget after clipping against opaque depth.
///
/// The returned step covers the entire clipped segment. If the nominal
/// step count exceeds the descriptor's ceiling, sampling becomes coarser
/// rather than silently truncating the ray.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VolumeMarchBudget {
    pub segment_length_meters: f64,
    pub sample_count: u32,
    pub sample_step_meters: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VolumeMarchBudgetError {
    InvalidSegmentLength,
}

/// Derive a bounded midpoint-integration budget for one camera ray.
///
/// `segment_length_meters` must already be clipped to the nearest opaque
/// depth and must not exceed the pass's configured far distance.
pub fn volume_march_budget(
    descriptor: &VolumePassDescriptor<'_>,
    segment_length_meters: f64,
) -> Result<VolumeMarchBudget, VolumeMarchBudgetError> {
    if validate_volume_pass(descriptor).is_err()
        || !segment_length_meters.is_finite()
        || segment_length_meters < 0.0
        || segment_length_meters > descriptor.opaque_depth_far_meters
    {
        return Err(VolumeMarchBudgetError::InvalidSegmentLength);
    }

    if segment_length_meters == 0.0 {
        return Ok(VolumeMarchBudget {
            segment_length_meters,
            sample_count: 0,
            sample_step_meters: 0.0,
        });
    }

    let nominal_count =
        (segment_length_meters / descriptor.step_size_meters).ceil();
    let sample_count = if nominal_count >= f64::from(descriptor.max_steps) {
        descriptor.max_steps
    } else {
        nominal_count.max(1.0) as u32
    };

    Ok(VolumeMarchBudget {
        segment_length_meters,
        sample_count,
        sample_step_meters: segment_length_meters / f64::from(sample_count),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_descriptor() -> VolumePassDescriptor<'static> {
        VolumePassDescriptor {
            scene_id: "scene:main",
            scene_revision: 7,
            output_id: "output:0",
            viewport: [1920, 1080],
            world_to_clip: [
                1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
            ],
            camera_world_meters: [0.0, 1.0, 2.0],
            opaque_depth_far_meters: 100.0,
            step_size_meters: 0.02,
            extinction_per_meter: 0.4,
            max_steps: 2048,
            termination_transmittance: 0.01,
            color_linear: [1.2, 0.5, 0.25],
        }
    }


    #[test]
    fn march_budget_covers_clipped_segment_with_bounded_samples() {
        let mut descriptor = valid_descriptor();
        descriptor.step_size_meters = 0.01;
        descriptor.max_steps = 100;
        let budget = volume_march_budget(&descriptor, 8.0).unwrap();
        assert_eq!(budget.sample_count, 100);
        assert!((budget.sample_step_meters - 0.08).abs() < 1e-12);
        assert!((budget.sample_step_meters * f64::from(budget.sample_count) - 8.0).abs()
            < 1e-12);
    }

    #[test]
    fn march_budget_handles_empty_segment_and_rejects_invalid_depth() {
        let descriptor = valid_descriptor();
        let empty = volume_march_budget(&descriptor, 0.0).unwrap();
        assert_eq!(empty.sample_count, 0);
        assert_eq!(empty.sample_step_meters, 0.0);
        assert_eq!(
            volume_march_budget(&descriptor, f64::INFINITY),
            Err(VolumeMarchBudgetError::InvalidSegmentLength)
        );
        assert_eq!(
            volume_march_budget(&descriptor, 101.0),
            Err(VolumeMarchBudgetError::InvalidSegmentLength)
        );
    }

    #[test]
    fn accepts_bounded_hdr_pass_and_matching_frame() {
        let descriptor = valid_descriptor();
        assert_eq!(validate_volume_pass(&descriptor), Ok(()));
        assert_eq!(
            validate_volume_pass_for_frame(&descriptor, "scene:main", 7, "output:0"),
            Ok(())
        );
    }

    #[test]
    fn rejects_unbounded_or_non_finite_inputs() {
        let mut descriptor = valid_descriptor();
        descriptor.max_steps = 4097;
        assert_eq!(
            validate_volume_pass(&descriptor),
            Err(VolumePassValidationError::InvalidStepLimit)
        );

        descriptor = valid_descriptor();
        descriptor.world_to_clip[4] = f64::NAN;
        assert_eq!(
            validate_volume_pass(&descriptor),
            Err(VolumePassValidationError::NonFiniteTransform)
        );

        descriptor = valid_descriptor();
        descriptor.color_linear[1] = -0.1;
        assert_eq!(
            validate_volume_pass(&descriptor),
            Err(VolumePassValidationError::InvalidRadiance)
        );
    }

    #[test]
    fn rejects_stale_scene_and_replaced_output() {
        let descriptor = valid_descriptor();
        assert_eq!(
            validate_volume_pass_for_frame(&descriptor, "scene:main", 8, "output:0"),
            Err(VolumePassValidationError::StaleScene)
        );
        assert_eq!(
            validate_volume_pass_for_frame(&descriptor, "scene:main", 7, "output:1"),
            Err(VolumePassValidationError::WrongOutput)
        );
    }
}
