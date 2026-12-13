//! Native articulated workspace layout for the Smithay compositor.
//!
//! Native Wayland buffers remain rigid, axis-aligned rectangles. Folding changes
//! the projected placement of their owning facets; camera motion is independent
//! presentation state and never changes facet identity or fold topology.
use std::f64::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OrigamiWorkspace {
    fold_degrees: f64,
    camera_yaw: f64,
    camera_pitch: f64,
    zoom: f64,
    revision: u64,
}

impl Default for OrigamiWorkspace {
    fn default() -> Self {
        Self {
            fold_degrees: 0.0,
            camera_yaw: -0.38,
            camera_pitch: 0.32,
            zoom: 1.0,
            revision: 1,
        }
    }
}

impl OrigamiWorkspace {
    pub const FACET_COUNT: usize = 4;
    pub const MAX_FOLD_DEGREES: f64 = 32.0;

    pub fn fold_degrees(&self) -> f64 {
        self.fold_degrees
    }
    pub fn camera_pose(&self) -> (f64, f64, f64) {
        (self.camera_yaw, self.camera_pitch, self.zoom)
    }
    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn set_fold_degrees(&mut self, degrees: f64) -> bool {
        if !degrees.is_finite() {
            return false;
        }
        let next = degrees.clamp(-Self::MAX_FOLD_DEGREES, Self::MAX_FOLD_DEGREES);
        if (next - self.fold_degrees).abs() <= f64::EPSILON {
            return true;
        }
        self.fold_degrees = next;
        self.bump_revision();
        true
    }

    pub fn adjust_fold(&mut self, delta: f64) -> bool {
        self.set_fold_degrees(self.fold_degrees + delta)
    }

    pub fn toggle_fold(&mut self) {
        self.set_fold_degrees(if self.fold_degrees.abs() < 0.5 {
            22.0
        } else {
            0.0
        });
    }

    /// Camera navigation changes projection only; it does not alter topology.
    pub fn orbit_camera(&mut self, yaw_delta: f64, pitch_delta: f64) -> bool {
        if !yaw_delta.is_finite() || !pitch_delta.is_finite() {
            return false;
        }
        self.camera_yaw = (self.camera_yaw + yaw_delta).rem_euclid(2.0 * PI);
        self.camera_pitch = (self.camera_pitch + pitch_delta).clamp(-0.35, 0.8);
        self.bump_revision();
        true
    }

    pub fn dolly_camera(&mut self, zoom_delta: f64) -> bool {
        if !zoom_delta.is_finite() {
            return false;
        }
        self.zoom = (self.zoom + zoom_delta).clamp(0.65, 1.45);
        self.bump_revision();
        true
    }

    /// Project a facet's local window placement into output logical pixels.
    /// The client extent is not scaled or rotated: client content stays crisp
    /// and rectangular at every fold angle.
    pub fn project_window(
        &self,
        facet_index: usize,
        local_offset: (i32, i32),
        window_size: (i32, i32),
        output_size: (i32, i32),
    ) -> (i32, i32) {
        let facet = facet_index % Self::FACET_COUNT;
        let (width, height) = (
            f64::from(output_size.0.max(1)),
            f64::from(output_size.1.max(1)),
        );
        let (window_width, window_height) = (
            f64::from(window_size.0.max(1)),
            f64::from(window_size.1.max(1)),
        );
        let column = if facet % 2 == 0 { -1.0 } else { 1.0 };
        let row = if facet < 2 { -1.0 } else { 1.0 };
        let fold = self.fold_degrees.to_radians();
        let x = column * width * 0.235 * fold.cos();
        let y = row * height * 0.225 * fold.cos();
        // A cross-crease raises opposite corners of the folded sheet. The
        // stronger depth term makes the initial fold legible at desktop scale.
        let z = column * row * width.min(height) * 0.32 * fold.sin();
        let cy = self.camera_yaw.cos();
        let sy = self.camera_yaw.sin();
        let cp = self.camera_pitch.cos();
        let sp = self.camera_pitch.sin();
        let camera_x = x * cy - z * sy;
        let camera_z = x * sy + z * cy;
        let camera_y = y * cp - camera_z * sp;
        let centre_x = width * 0.5 + camera_x * self.zoom;
        let centre_y = height * 0.5 + camera_y * self.zoom;
        let left = centre_x - window_width * 0.5 + f64::from(local_offset.0);
        let top = centre_y - window_height * 0.5 + f64::from(local_offset.1);
        let max_x = (width - window_width).max(0.0);
        let max_y = (height - window_height).max(0.0);
        (
            left.round().clamp(0.0, max_x) as i32,
            top.round().clamp(0.0, max_y) as i32,
        )
    }

    fn bump_revision(&mut self) {
        self.revision = self.revision.saturating_add(1);
    }
}

#[cfg(test)]
mod tests {
    use super::OrigamiWorkspace;

    #[test]
    fn folding_repositions_a_facet_without_changing_its_native_extent() {
        let mut workspace = OrigamiWorkspace::default();
        let flat = workspace.project_window(0, (0, 0), (640, 400), (1920, 1080));
        workspace.set_fold_degrees(24.0);
        let folded = workspace.project_window(0, (0, 0), (640, 400), (1920, 1080));
        assert_ne!(flat, folded);
        // Extents are not an output of this layout transform: Smithay receives
        // the client's original surface tree and only this projected location.
    }

    #[test]
    fn default_fold_has_a_desktop_visible_projection_delta() {
        let mut workspace = OrigamiWorkspace::default();
        let flat = workspace.project_window(0, (0, 0), (640, 400), (1920, 1080));
        workspace.set_fold_degrees(22.0);
        let folded = workspace.project_window(0, (0, 0), (640, 400), (1920, 1080));
        let delta_x = (folded.0 - flat.0).abs();
        let delta_y = (folded.1 - flat.1).abs();
        assert!(
            delta_x + delta_y >= 40,
            "fold displacement too subtle: {delta_x}, {delta_y}"
        );
    }

    #[test]
    fn camera_orbit_does_not_change_fold_topology() {
        let mut workspace = OrigamiWorkspace::default();
        workspace.set_fold_degrees(18.0);
        let angle = workspace.fold_degrees();
        let before = workspace.project_window(2, (0, 0), (500, 350), (1920, 1080));
        workspace.orbit_camera(0.3, 0.1);
        let after = workspace.project_window(2, (0, 0), (500, 350), (1920, 1080));
        assert_eq!(workspace.fold_degrees(), angle);
        assert_ne!(before, after);
    }

    #[test]
    fn fold_angle_is_bounded_and_non_finite_input_is_rejected() {
        let mut workspace = OrigamiWorkspace::default();
        assert!(!workspace.set_fold_degrees(f64::NAN));
        assert!(workspace.set_fold_degrees(100.0));
        assert_eq!(workspace.fold_degrees(), OrigamiWorkspace::MAX_FOLD_DEGREES);
        assert!(workspace.set_fold_degrees(-100.0));
        assert_eq!(
            workspace.fold_degrees(),
            -OrigamiWorkspace::MAX_FOLD_DEGREES
        );
    }

    #[test]
    fn facet_windows_stay_inside_output_bounds() {
        let workspace = OrigamiWorkspace::default();
        for facet in 0..4 {
            let (x, y) = workspace.project_window(facet, (0, 0), (700, 500), (1920, 1080));
            assert!((0..=1220).contains(&x));
            assert!((0..=580).contains(&y));
        }
    }
}
