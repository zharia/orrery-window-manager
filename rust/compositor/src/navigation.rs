//! Deterministic Workspace camera-pose composition and navigation.
//!
//! Camera transforms arrive in OpenUSD Gf row-vector form. Navigation itself
//! operates on world-space poses and is clock-agnostic: the renderer supplies
//! frame deltas, while this module supplies deterministic interpolation.

use crate::spatial::Vec3;

const EPSILON: f64 = 1.0e-6;

/// A normalised quaternion mapping a camera-local orientation into its parent frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UnitQuaternion {
    x: f64,
    y: f64,
    z: f64,
    w: f64,
}

impl UnitQuaternion {
    pub const IDENTITY: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 0.0,
        w: 1.0,
    };

    pub fn new(x: f64, y: f64, z: f64, w: f64) -> Option<Self> {
        if !x.is_finite() || !y.is_finite() || !z.is_finite() || !w.is_finite() {
            return None;
        }
        let length = (x * x + y * y + z * z + w * w).sqrt();
        if !length.is_finite() || length <= f64::EPSILON {
            return None;
        }
        Some(Self {
            x: x / length,
            y: y / length,
            z: z / length,
            w: w / length,
        })
    }

    pub const fn components(self) -> [f64; 4] {
        [self.x, self.y, self.z, self.w]
    }

    fn dot(self, other: Self) -> f64 {
        self.x * other.x + self.y * other.y + self.z * other.z + self.w * other.w
    }

    fn negated(self) -> Self {
        Self {
            x: -self.x,
            y: -self.y,
            z: -self.z,
            w: -self.w,
        }
    }

    pub fn multiply(self, other: Self) -> Self {
        Self::new(
            self.w * other.x + self.x * other.w + self.y * other.z - self.z * other.y,
            self.w * other.y - self.x * other.z + self.y * other.w + self.z * other.x,
            self.w * other.z + self.x * other.y - self.y * other.x + self.z * other.w,
            self.w * other.w - self.x * other.x - self.y * other.y - self.z * other.z,
        )
        .unwrap_or(Self::IDENTITY)
    }

    /// Rotate a vector from camera-local coordinates into the parent frame.
    pub fn rotate_vector(self, vector: Vec3) -> Vec3 {
        let q = Vec3::new(self.x, self.y, self.z);
        let twice_cross = q.cross(vector) * 2.0;
        vector + twice_cross * self.w + q.cross(twice_cross)
    }

    /// Shortest-arc spherical interpolation between two unit orientations.
    pub fn slerp(self, mut other: Self, amount: f64) -> Self {
        let amount = if amount.is_finite() {
            amount.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let mut cosine = self.dot(other);

        // q and -q encode the same orientation. Choose the shorter arc.
        if cosine < 0.0 {
            other = other.negated();
            cosine = -cosine;
        }

        if cosine > 0.9995 {
            return Self::new(
                self.x + (other.x - self.x) * amount,
                self.y + (other.y - self.y) * amount,
                self.z + (other.z - self.z) * amount,
                self.w + (other.w - self.w) * amount,
            )
            .unwrap_or(self);
        }

        let angle = cosine.clamp(-1.0, 1.0).acos();
        let sine = angle.sin();
        if sine.abs() <= f64::EPSILON {
            return self;
        }
        let from_weight = ((1.0 - amount) * angle).sin() / sine;
        let to_weight = (amount * angle).sin() / sine;
        Self::new(
            self.x * from_weight + other.x * to_weight,
            self.y * from_weight + other.y * to_weight,
            self.z * from_weight + other.z * to_weight,
            self.w * from_weight + other.w * to_weight,
        )
        .unwrap_or(self)
    }

    /// Decode the rotational part of an OpenUSD Gf row-vector affine matrix.
    pub fn from_openusd_matrix(matrix: [f64; 16]) -> Option<Self> {
        if !matrix.iter().all(|value| value.is_finite())
            || matrix[3].abs() > EPSILON
            || matrix[7].abs() > EPSILON
            || matrix[11].abs() > EPSILON
            || (matrix[15] - 1.0).abs() > EPSILON
        {
            return None;
        }

        // Gf uses row vectors; transpose its 3x3 basis to the conventional
        // column-vector rotation matrix used by quaternion extraction.
        let r00 = matrix[0];
        let r01 = matrix[4];
        let r02 = matrix[8];
        let r10 = matrix[1];
        let r11 = matrix[5];
        let r12 = matrix[9];
        let r20 = matrix[2];
        let r21 = matrix[6];
        let r22 = matrix[10];

        let x_axis = Vec3::new(matrix[0], matrix[1], matrix[2]);
        let y_axis = Vec3::new(matrix[4], matrix[5], matrix[6]);
        let z_axis = Vec3::new(matrix[8], matrix[9], matrix[10]);
        if (x_axis.length() - 1.0).abs() > EPSILON
            || (y_axis.length() - 1.0).abs() > EPSILON
            || (z_axis.length() - 1.0).abs() > EPSILON
            || x_axis.dot(y_axis).abs() > EPSILON
            || x_axis.dot(z_axis).abs() > EPSILON
            || y_axis.dot(z_axis).abs() > EPSILON
            || (x_axis.dot(y_axis.cross(z_axis)) - 1.0).abs() > EPSILON
        {
            return None;
        }

        let trace = r00 + r11 + r22;
        if trace > 0.0 {
            let scale = (trace + 1.0).sqrt() * 2.0;
            Self::new(
                (r21 - r12) / scale,
                (r02 - r20) / scale,
                (r10 - r01) / scale,
                0.25 * scale,
            )
        } else if r00 > r11 && r00 > r22 {
            let scale = (1.0 + r00 - r11 - r22).sqrt() * 2.0;
            Self::new(
                0.25 * scale,
                (r01 + r10) / scale,
                (r02 + r20) / scale,
                (r21 - r12) / scale,
            )
        } else if r11 > r22 {
            let scale = (1.0 + r11 - r00 - r22).sqrt() * 2.0;
            Self::new(
                (r01 + r10) / scale,
                0.25 * scale,
                (r12 + r21) / scale,
                (r02 - r20) / scale,
            )
        } else {
            let scale = (1.0 + r22 - r00 - r11).sqrt() * 2.0;
            Self::new(
                (r02 + r20) / scale,
                (r12 + r21) / scale,
                0.25 * scale,
                (r10 - r01) / scale,
            )
        }
    }
}

/// A rigid camera pose in canonical ORRERY world coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraPose {
    position: Vec3,
    orientation: UnitQuaternion,
}

impl CameraPose {
    pub fn new(position: Vec3, orientation: UnitQuaternion) -> Option<Self> {
        if !position.is_finite() {
            return None;
        }
        let orientation =
            UnitQuaternion::new(orientation.x, orientation.y, orientation.z, orientation.w)?;
        Some(Self {
            position,
            orientation,
        })
    }

    pub const fn position(self) -> Vec3 {
        self.position
    }

    pub const fn orientation(self) -> UnitQuaternion {
        self.orientation
    }

    /// Decode a rigid OpenUSD Gf row-vector transform into a camera pose.
    pub fn from_openusd_matrix(matrix: [f64; 16]) -> Option<Self> {
        let orientation = UnitQuaternion::from_openusd_matrix(matrix)?;
        let position = Vec3::new(matrix[12], matrix[13], matrix[14]);
        Self::new(position, orientation)
    }

    /// Compose this child-local pose with its Workspace-to-world parent pose.
    pub fn compose_with_parent(self, parent: Self) -> Option<Self> {
        Self::new(
            parent.position + parent.orientation.rotate_vector(self.position),
            parent.orientation.multiply(self.orientation),
        )
    }

    pub fn interpolate(self, target: Self, amount: f64) -> Self {
        let amount = if amount.is_finite() {
            amount.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let eased = amount * amount * (3.0 - 2.0 * amount);
        Self {
            position: self.position + (target.position - self.position) * eased,
            orientation: self.orientation.slerp(target.orientation, eased),
        }
    }
}

/// Clock-agnostic, interruptible camera transition with smoothstep easing.
///
/// The renderer advances this state using its frame delta. Retargeting samples
/// the current interpolated pose and uses it as the next transition's origin.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraTransition {
    start: CameraPose,
    target: CameraPose,
    duration_seconds: f64,
    elapsed_seconds: f64,
}

impl CameraTransition {
    pub fn new(start: CameraPose, target: CameraPose, duration_seconds: f64) -> Option<Self> {
        if !duration_seconds.is_finite() || duration_seconds <= 0.0 {
            return None;
        }
        let start = CameraPose::new(start.position, start.orientation)?;
        let target = CameraPose::new(target.position, target.orientation)?;
        Some(Self {
            start,
            target,
            duration_seconds,
            elapsed_seconds: 0.0,
        })
    }

    pub fn sample(&self) -> CameraPose {
        self.start.interpolate(self.target, self.progress())
    }

    pub fn advance(&mut self, delta_seconds: f64) -> Option<CameraPose> {
        if !delta_seconds.is_finite() || delta_seconds < 0.0 {
            return None;
        }
        self.elapsed_seconds = (self.elapsed_seconds + delta_seconds).min(self.duration_seconds);
        Some(self.sample())
    }

    pub fn retarget(&self, target: CameraPose, duration_seconds: f64) -> Option<Self> {
        Self::new(self.sample(), target, duration_seconds)
    }

    pub fn is_complete(&self) -> bool {
        self.elapsed_seconds >= self.duration_seconds
    }

    pub fn progress(&self) -> f64 {
        (self.elapsed_seconds / self.duration_seconds).clamp(0.0, 1.0)
    }
}

/// Transient presentation state for navigation between authoritative Workspaces.
#[derive(Debug, Clone, PartialEq)]
pub struct WorkspaceNavigationSnapshot {
    pub active_workspace_id: Option<String>,
    pub navigation_revision: u64,
    pub camera_pose: CameraPose,
    pub transitioning: bool,
}

fn is_workspace_id(value: &str) -> bool {
    if value.is_empty() || value.len() > 128 {
        return false;
    }
    let mut bytes = value.bytes();
    let Some(first) = bytes.next() else {
        return false;
    };
    let is_alphanumeric = |byte: u8| byte.is_ascii_alphanumeric();
    is_alphanumeric(first)
        && bytes.all(|byte| is_alphanumeric(byte) || matches!(byte, b'.' | b'_' | b':' | b'-'))
}

/// A Workspace navigation request rejected before changing presentation state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceNavigationError {
    InvalidWorkspaceId,
    StaleRevision,
    InvalidRevision,
    InvalidDuration,
}

/// Bridges Node-owned Workspace navigation intent to the compositor camera.
///
/// The caller supplies a destination camera pose already composed from the
/// Workspace-local default view and the Workspace-to-world transform. This
/// controller owns only transient camera movement: it does not mutate scene
/// membership, Window assignment, Context membership or durable USD opinions.
#[derive(Debug, Clone, PartialEq)]
pub struct WorkspaceNavigationController {
    active_workspace_id: Option<String>,
    navigation_revision: u64,
    settled_pose: CameraPose,
    transition: Option<CameraTransition>,
}

impl WorkspaceNavigationController {
    pub fn new(initial_pose: CameraPose) -> Self {
        Self {
            active_workspace_id: None,
            navigation_revision: 0,
            settled_pose: initial_pose,
            transition: None,
        }
    }

    /// Accept a newer Workspace switch and begin moving to its default view.
    ///
    /// A zero duration is the explicit reduced-motion/immediate path. When a
    /// transition is already active, the next one starts at its current
    /// interpolated pose rather than either previous endpoint.
    pub fn request(
        &mut self,
        workspace_id: &str,
        navigation_revision: u64,
        target_pose: CameraPose,
        duration_seconds: f64,
    ) -> Result<WorkspaceNavigationSnapshot, WorkspaceNavigationError> {
        if !is_workspace_id(workspace_id) {
            return Err(WorkspaceNavigationError::InvalidWorkspaceId);
        }
        if navigation_revision > 9_007_199_254_740_991 {
            return Err(WorkspaceNavigationError::InvalidRevision);
        }
        if navigation_revision <= self.navigation_revision {
            return Err(WorkspaceNavigationError::StaleRevision);
        }
        if !duration_seconds.is_finite() || duration_seconds < 0.0 {
            return Err(WorkspaceNavigationError::InvalidDuration);
        }

        let target_pose = CameraPose::new(target_pose.position(), target_pose.orientation())
            .ok_or(WorkspaceNavigationError::InvalidDuration)?;
        let start_pose = self.camera_pose();
        let next_transition = if duration_seconds == 0.0 {
            None
        } else {
            Some(
                CameraTransition::new(start_pose, target_pose, duration_seconds)
                    .ok_or(WorkspaceNavigationError::InvalidDuration)?,
            )
        };

        if duration_seconds == 0.0 {
            self.settled_pose = target_pose;
        }
        self.transition = next_transition;
        self.active_workspace_id = Some(workspace_id.to_owned());
        self.navigation_revision = navigation_revision;
        Ok(self.snapshot())
    }

    /// Advance camera motion by one renderer frame delta.
    pub fn advance(
        &mut self,
        delta_seconds: f64,
    ) -> Result<WorkspaceNavigationSnapshot, WorkspaceNavigationError> {
        if !delta_seconds.is_finite() || delta_seconds < 0.0 {
            return Err(WorkspaceNavigationError::InvalidDuration);
        }
        let completed_pose = if let Some(transition) = self.transition.as_mut() {
            let pose = transition
                .advance(delta_seconds)
                .ok_or(WorkspaceNavigationError::InvalidDuration)?;
            transition.is_complete().then_some(pose)
        } else {
            None
        };
        if let Some(pose) = completed_pose {
            self.settled_pose = pose;
            self.transition = None;
        }
        Ok(self.snapshot())
    }

    /// Read the current evaluated pose without advancing transition time.
    pub fn snapshot(&self) -> WorkspaceNavigationSnapshot {
        WorkspaceNavigationSnapshot {
            active_workspace_id: self.active_workspace_id.clone(),
            navigation_revision: self.navigation_revision,
            camera_pose: self.camera_pose(),
            transitioning: self.transition.is_some(),
        }
    }

    fn camera_pose(&self) -> CameraPose {
        self.transition
            .as_ref()
            .map(CameraTransition::sample)
            .unwrap_or(self.settled_pose)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        CameraPose, CameraTransition, UnitQuaternion, WorkspaceNavigationController,
        WorkspaceNavigationError,
    };
    use crate::spatial::Vec3;

    fn pose(x: f64, orientation: UnitQuaternion) -> CameraPose {
        CameraPose::new(Vec3::new(x, 0.0, 0.0), orientation).expect("finite camera pose")
    }

    fn close(left: f64, right: f64) {
        assert!((left - right).abs() < 1.0e-6, "{left} != {right}");
    }

    #[test]
    fn transition_uses_smoothstep_and_reaches_both_endpoints() {
        let start = pose(0.0, UnitQuaternion::IDENTITY);
        let target = pose(10.0, UnitQuaternion::IDENTITY);
        let mut transition = CameraTransition::new(start, target, 2.0).expect("valid transition");

        assert_eq!(transition.sample(), start);
        let middle = transition.advance(1.0).expect("valid frame delta");
        close(middle.position().x, 5.0);
        assert!(!transition.is_complete());

        let end = transition.advance(1.0).expect("valid frame delta");
        assert_eq!(end, target);
        assert!(transition.is_complete());
        assert_eq!(transition.advance(1.0), Some(target));
    }

    #[test]
    fn retargeting_starts_at_the_current_interpolated_pose() {
        let start = pose(0.0, UnitQuaternion::IDENTITY);
        let first_target = pose(10.0, UnitQuaternion::IDENTITY);
        let second_target = pose(20.0, UnitQuaternion::IDENTITY);
        let mut first = CameraTransition::new(start, first_target, 2.0).expect("valid transition");
        first.advance(1.0).expect("valid frame delta");
        let current = first.sample();

        let second = first.retarget(second_target, 3.0).expect("valid retarget");
        assert_eq!(second.sample(), current);
        close(second.sample().position().x, 5.0);
    }

    #[test]
    fn quaternion_slerp_uses_the_shortest_equivalent_orientation() {
        let identity = UnitQuaternion::IDENTITY;
        let antipodal = UnitQuaternion::new(0.0, 0.0, 0.0, -1.0).expect("valid quaternion");
        let middle = identity.slerp(antipodal, 0.5);
        let components = middle.components();
        close(components[0], 0.0);
        close(components[1], 0.0);
        close(components[2], 0.0);
        close(components[3], 1.0);
    }

    #[test]
    fn camera_orientation_uses_shortest_arc_slerp_during_transition() {
        let start = pose(0.0, UnitQuaternion::IDENTITY);
        let quarter_turn = UnitQuaternion::new(
            0.0,
            std::f64::consts::FRAC_1_SQRT_2,
            0.0,
            std::f64::consts::FRAC_1_SQRT_2,
        )
        .expect("valid quarter-turn");
        let target = pose(10.0, quarter_turn);
        let halfway = start.interpolate(target, 0.5);
        let forward = halfway
            .orientation()
            .rotate_vector(Vec3::new(0.0, 0.0, -1.0));
        close(forward.x, -std::f64::consts::FRAC_1_SQRT_2);
        close(forward.y, 0.0);
        close(forward.z, -std::f64::consts::FRAC_1_SQRT_2);
    }

    #[test]
    fn camera_pose_decodes_openusd_row_vector_transform() {
        let matrix = [
            0.0, 0.0, -1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 3.0, 4.0, 5.0, 1.0,
        ];
        let camera = CameraPose::from_openusd_matrix(matrix).expect("rigid camera matrix");
        close(camera.position().x, 3.0);
        close(camera.position().y, 4.0);
        close(camera.position().z, 5.0);
        let forward = camera
            .orientation()
            .rotate_vector(Vec3::new(0.0, 0.0, -1.0));
        close(forward.x, -1.0);
        close(forward.y, 0.0);
        close(forward.z, 0.0);
    }

    #[test]
    fn camera_pose_composes_workspace_local_view_into_world() {
        let local_view = CameraPose::new(Vec3::new(0.0, 0.0, 5.0), UnitQuaternion::IDENTITY)
            .expect("local view");
        let quarter_turn = UnitQuaternion::new(
            0.0,
            std::f64::consts::FRAC_1_SQRT_2,
            0.0,
            std::f64::consts::FRAC_1_SQRT_2,
        )
            .expect("workspace rotation");
        let workspace =
            CameraPose::new(Vec3::new(10.0, 0.0, 0.0), quarter_turn).expect("workspace pose");
        let world = local_view
            .compose_with_parent(workspace)
            .expect("composed world pose");
        close(world.position().x, 15.0);
        close(world.position().y, 0.0);
        close(world.position().z, 0.0);
    }

    #[test]
    fn workspace_navigation_advances_to_the_destination_view() {
        let initial = pose(0.0, UnitQuaternion::IDENTITY);
        let target = pose(10.0, UnitQuaternion::IDENTITY);
        let mut navigation = WorkspaceNavigationController::new(initial);

        let accepted = navigation.request("workspace-b", 1, target, 2.0).unwrap();
        assert_eq!(accepted.active_workspace_id.as_deref(), Some("workspace-b"));
        assert_eq!(accepted.navigation_revision, 1);
        assert!(accepted.transitioning);
        assert_eq!(accepted.camera_pose, initial);

        let middle = navigation.advance(1.0).unwrap();
        close(middle.camera_pose.position().x, 5.0);
        assert!(middle.transitioning);

        let complete = navigation.advance(1.0).unwrap();
        assert_eq!(complete.camera_pose, target);
        assert!(!complete.transitioning);
    }

    #[test]
    fn workspace_navigation_retargeting_preserves_pose_and_rejects_stale_revision() {
        let initial = pose(0.0, UnitQuaternion::IDENTITY);
        let first_target = pose(10.0, UnitQuaternion::IDENTITY);
        let second_target = pose(-4.0, UnitQuaternion::IDENTITY);
        let mut navigation = WorkspaceNavigationController::new(initial);

        navigation
            .request("workspace-b", 1, first_target, 4.0)
            .unwrap();
        navigation.advance(2.0).unwrap();
        let before = navigation.snapshot().camera_pose;

        let retargeted = navigation
            .request("workspace-c", 2, second_target, 2.0)
            .unwrap();
        assert_eq!(retargeted.camera_pose, before);
        assert_eq!(
            retargeted.active_workspace_id.as_deref(),
            Some("workspace-c")
        );
        assert_eq!(
            navigation.request("workspace-old", 1, initial, 1.0),
            Err(WorkspaceNavigationError::StaleRevision),
        );
    }

    #[test]
    fn zero_duration_navigation_is_immediate_for_reduced_motion() {
        let initial = pose(0.0, UnitQuaternion::IDENTITY);
        let target = pose(3.0, UnitQuaternion::IDENTITY);
        let mut navigation = WorkspaceNavigationController::new(initial);

        let result = navigation.request("workspace-b", 1, target, 0.0).unwrap();
        assert_eq!(result.camera_pose, target);
        assert!(!result.transitioning);
    }

    #[test]
    fn reduced_motion_request_supersedes_an_in_flight_transition_immediately() {
        let initial = pose(0.0, UnitQuaternion::IDENTITY);
        let first_target = pose(10.0, UnitQuaternion::IDENTITY);
        let reduced_motion_target = pose(-2.0, UnitQuaternion::IDENTITY);
        let mut navigation = WorkspaceNavigationController::new(initial);

        navigation
            .request("workspace-b", 1, first_target, 4.0)
            .unwrap();
        navigation.advance(1.0).unwrap();
        let result = navigation
            .request("workspace-c", 2, reduced_motion_target, 0.0)
            .unwrap();

        assert_eq!(result.camera_pose, reduced_motion_target);
        assert_eq!(result.active_workspace_id.as_deref(), Some("workspace-c"));
        assert!(!result.transitioning);
    }

    #[test]
    fn invalid_frame_delta_does_not_advance_workspace_navigation() {
        let initial = pose(0.0, UnitQuaternion::IDENTITY);
        let target = pose(10.0, UnitQuaternion::IDENTITY);
        let mut navigation = WorkspaceNavigationController::new(initial);
        navigation.request("workspace-b", 1, target, 2.0).unwrap();
        let before = navigation.snapshot();

        assert_eq!(
            navigation.advance(f64::NAN),
            Err(WorkspaceNavigationError::InvalidDuration),
        );
        assert_eq!(navigation.snapshot(), before);
    }

    #[test]
    fn invalid_navigation_request_does_not_mutate_presentation_state() {
        let initial = pose(0.0, UnitQuaternion::IDENTITY);
        let target = pose(3.0, UnitQuaternion::IDENTITY);
        let mut navigation = WorkspaceNavigationController::new(initial);

        assert_eq!(
            navigation.request(" ", 1, target, 1.0),
            Err(WorkspaceNavigationError::InvalidWorkspaceId),
        );
        assert_eq!(
            navigation.request("!workspace", 1, target, 1.0),
            Err(WorkspaceNavigationError::InvalidWorkspaceId),
        );
        assert_eq!(
            navigation.request(&"w".repeat(129), 1, target, 1.0),
            Err(WorkspaceNavigationError::InvalidWorkspaceId),
        );
        assert_eq!(
            navigation.request("workspace-b", 9_007_199_254_740_992, target, 1.0),
            Err(WorkspaceNavigationError::InvalidRevision),
        );
        assert_eq!(
            navigation.request("workspace-b", 1, target, f64::NAN),
            Err(WorkspaceNavigationError::InvalidDuration),
        );
        assert_eq!(navigation.snapshot().camera_pose, initial);
        assert_eq!(navigation.snapshot().navigation_revision, 0);
    }

    #[test]
    fn camera_pose_constructor_normalises_quaternion() {
        let invalid = UnitQuaternion {
            x: f64::NAN,
            y: 0.0,
            z: 0.0,
            w: 1.0,
        };
        assert!(CameraPose::new(Vec3::ZERO, invalid).is_none());

        let unnormalised = UnitQuaternion {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 2.0,
        };
        let pose = CameraPose::new(Vec3::ZERO, unnormalised).expect("normalised pose");
        close(pose.orientation().components()[3], 1.0);
    }

    #[test]
    fn invalid_camera_matrices_and_transition_durations_are_rejected() {
        let mut scaled = [
            1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 5.0, 1.0,
        ];
        scaled[0] = 2.0;
        assert!(CameraPose::from_openusd_matrix(scaled).is_none());
        assert!(CameraTransition::new(
            pose(0.0, UnitQuaternion::IDENTITY),
            pose(1.0, UnitQuaternion::IDENTITY),
            0.0,
        )
        .is_none());
        assert!(CameraTransition::new(
            pose(0.0, UnitQuaternion::IDENTITY),
            pose(1.0, UnitQuaternion::IDENTITY),
            f64::NAN,
        )
        .is_none());
    }
}
