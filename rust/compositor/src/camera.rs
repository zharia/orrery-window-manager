//! Camera pose interpolation for continuous spatial Workspace navigation.
//!
//! The module is deterministic and clock-agnostic: callers provide monotonic
//! elapsed time. It owns transient presentation state only. Durable Workspace
//! camera views remain in OpenUSD and are supplied as navigation destinations.
//!
//! Camera orientation is a unit quaternion mapping camera-local axes into the
//! canonical world frame. The default camera looks along local -Z with +Y up.

use std::time::Duration;

use crate::spatial::Vec3;

const QUATERNION_EPSILON: f64 = 1.0e-12;

/// Unit quaternion describing camera-local orientation in world space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quaternion {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub w: f64,
}

impl Quaternion {
    pub const IDENTITY: Self = Self::new(0.0, 0.0, 0.0, 1.0);

    pub const fn new(x: f64, y: f64, z: f64, w: f64) -> Self {
        Self { x, y, z, w }
    }

    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite() && self.w.is_finite()
    }

    pub fn dot(self, other: Self) -> f64 {
        self.x * other.x + self.y * other.y + self.z * other.z + self.w * other.w
    }

    pub fn normalized(self) -> Option<Self> {
        if !self.is_finite() {
            return None;
        }
        let norm = self.dot(self).sqrt();
        if !norm.is_finite() || norm <= QUATERNION_EPSILON {
            return None;
        }
        Some(Self::new(
            self.x / norm,
            self.y / norm,
            self.z / norm,
            self.w / norm,
        ))
    }

    /// Shortest-arc spherical interpolation, with a normalized linear fallback
    /// for nearly parallel orientations.
    pub fn slerp(self, mut target: Self, amount: f64) -> Option<Self> {
        if !amount.is_finite() {
            return None;
        }
        let start = self.normalized()?;
        target = target.normalized()?;
        let amount = amount.clamp(0.0, 1.0);
        let mut cosine = start.dot(target);

        // q and -q encode the same rotation. Flip the destination to ensure
        // interpolation follows the shorter arc on the unit quaternion sphere.
        if cosine < 0.0 {
            target = Self::new(-target.x, -target.y, -target.z, -target.w);
            cosine = -cosine;
        }

        if cosine > 0.9995 {
            return Self::new(
                start.x + amount * (target.x - start.x),
                start.y + amount * (target.y - start.y),
                start.z + amount * (target.z - start.z),
                start.w + amount * (target.w - start.w),
            )
            .normalized();
        }

        let theta = cosine.clamp(-1.0, 1.0).acos();
        let sine = theta.sin();
        if sine.abs() <= QUATERNION_EPSILON {
            return Some(start);
        }
        let start_weight = ((1.0 - amount) * theta).sin() / sine;
        let target_weight = (amount * theta).sin() / sine;
        Self::new(
            start.x * start_weight + target.x * target_weight,
            start.y * start_weight + target.y * target_weight,
            start.z * start_weight + target.z * target_weight,
            start.w * start_weight + target.w * target_weight,
        )
        .normalized()
    }
}

/// A camera pose in canonical ORRERY world coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraPose {
    pub position: Vec3,
    pub orientation: Quaternion,
}

impl CameraPose {
    pub fn new(position: Vec3, orientation: Quaternion) -> Option<Self> {
        if !position.is_finite() {
            return None;
        }
        Some(Self {
            position,
            orientation: orientation.normalized()?,
        })
    }

    pub const fn identity_at_origin() -> Self {
        Self {
            position: Vec3::ZERO,
            orientation: Quaternion::IDENTITY,
        }
    }

    pub fn interpolate(self, target: Self, amount: f64) -> Option<Self> {
        if !amount.is_finite() || !self.position.is_finite() || !target.position.is_finite() {
            return None;
        }
        let amount = amount.clamp(0.0, 1.0);
        Self::new(
            self.position + (target.position - self.position) * amount,
            self.orientation.slerp(target.orientation, amount)?,
        )
    }
}

/// One bounded camera movement between two world-space poses.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraTransition {
    pub start: CameraPose,
    pub target: CameraPose,
    pub started_at: Duration,
    pub duration: Duration,
}

impl CameraTransition {
    pub fn new(
        start: CameraPose,
        target: CameraPose,
        started_at: Duration,
        duration: Duration,
    ) -> Option<Self> {
        let start = CameraPose::new(start.position, start.orientation)?;
        let target = CameraPose::new(target.position, target.orientation)?;
        Some(Self {
            start,
            target,
            started_at,
            duration,
        })
    }

    /// Evaluate the transition using cubic smoothstep easing.
    ///
    /// Smoothstep has zero velocity at both endpoints. Retargeting still begins
    /// at the exact currently evaluated pose, avoiding positional/orientational
    /// discontinuity even though velocity continuity is not yet guaranteed.
    pub fn sample(self, now: Duration) -> CameraNavigationSample {
        if self.duration.is_zero() {
            return CameraNavigationSample {
                pose: self.target,
                transitioning: false,
            };
        }
        let elapsed = now.saturating_sub(self.started_at);
        let linear = (elapsed.as_secs_f64() / self.duration.as_secs_f64()).clamp(0.0, 1.0);
        let eased = linear * linear * (3.0 - 2.0 * linear);
        let pose = self
            .start
            .interpolate(self.target, eased)
            .unwrap_or(self.target);
        CameraNavigationSample {
            pose,
            transitioning: linear < 1.0,
        }
    }
}

/// Evaluated camera state at one monotonic instant.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraNavigationSample {
    pub pose: CameraPose,
    pub transitioning: bool,
}

/// Presentation-side navigation controller.
///
/// A new request samples the in-flight transition at the request timestamp and
/// uses that exact pose as the next transition's origin. This guarantees
/// positional and orientational continuity on interruption. The controller
/// never mutates a Workspace's durable default view.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraNavigator {
    settled_pose: CameraPose,
    transition: Option<CameraTransition>,
}

impl CameraNavigator {
    pub fn new(initial_pose: CameraPose) -> Option<Self> {
        Some(Self {
            settled_pose: CameraPose::new(initial_pose.position, initial_pose.orientation)?,
            transition: None,
        })
    }

    pub fn request(
        &mut self,
        target: CameraPose,
        now: Duration,
        duration: Duration,
    ) -> bool {
        let Some(target) = CameraPose::new(target.position, target.orientation) else {
            return false;
        };
        let start = self.pose_at(now);
        if duration.is_zero() {
            self.settled_pose = target;
            self.transition = None;
            return true;
        }
        self.transition = CameraTransition::new(start, target, now, duration);
        self.transition.is_some()
    }

    pub fn sample(&mut self, now: Duration) -> CameraNavigationSample {
        let Some(transition) = self.transition else {
            return CameraNavigationSample {
                pose: self.settled_pose,
                transitioning: false,
            };
        };
        let sample = transition.sample(now);
        if !sample.transitioning {
            self.settled_pose = sample.pose;
            self.transition = None;
        }
        sample
    }

    pub fn pose_at(&self, now: Duration) -> CameraPose {
        self.transition
            .map(|transition| transition.sample(now).pose)
            .unwrap_or(self.settled_pose)
    }

    pub fn is_transitioning(&self) -> bool {
        self.transition.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::{CameraNavigator, CameraPose, CameraTransition, Quaternion};
    use crate::spatial::Vec3;
    use std::time::Duration;

    fn pose(x: f64, orientation: Quaternion) -> CameraPose {
        CameraPose::new(Vec3::new(x, 0.0, 0.0), orientation).unwrap()
    }

    fn yaw_180() -> Quaternion {
        Quaternion::new(0.0, 1.0, 0.0, 0.0)
    }

    #[test]
    fn transition_is_stationary_at_start_and_reaches_exact_destination() {
        let start = pose(0.0, Quaternion::IDENTITY);
        let target = pose(10.0, yaw_180());
        let transition = CameraTransition::new(
            start,
            target,
            Duration::ZERO,
            Duration::from_secs(2),
        )
        .unwrap();

        assert_eq!(transition.sample(Duration::ZERO).pose, start);
        assert!(transition.sample(Duration::ZERO).transitioning);
        let end = transition.sample(Duration::from_secs(2));
        assert_eq!(end.pose, target);
        assert!(!end.transitioning);
    }

    #[test]
    fn interrupted_transition_starts_at_current_interpolated_pose() {
        let start = pose(0.0, Quaternion::IDENTITY);
        let first_target = pose(10.0, yaw_180());
        let second_target = pose(-5.0, Quaternion::IDENTITY);
        let mut navigator = CameraNavigator::new(start).unwrap();

        assert!(navigator.request(
            first_target,
            Duration::ZERO,
            Duration::from_secs(4),
        ));
        let interruption_time = Duration::from_secs(2);
        let before = navigator.pose_at(interruption_time);
        assert!(before.position.x > 0.0 && before.position.x < 10.0);

        assert!(navigator.request(
            second_target,
            interruption_time,
            Duration::from_secs(2),
        ));
        let after = navigator.pose_at(interruption_time);
        assert_eq!(after, before);
        assert!(navigator.is_transitioning());
    }

    #[test]
    fn zero_duration_request_commits_destination_immediately() {
        let mut navigator = CameraNavigator::new(pose(0.0, Quaternion::IDENTITY)).unwrap();
        let target = pose(4.0, yaw_180());

        assert!(navigator.request(target, Duration::from_secs(5), Duration::ZERO));
        assert_eq!(navigator.sample(Duration::from_secs(5)).pose, target);
        assert!(!navigator.is_transitioning());
    }

    #[test]
    fn quaternion_sign_equivalence_uses_shortest_arc() {
        let start = Quaternion::IDENTITY;
        let equivalent = Quaternion::new(0.0, 0.0, 0.0, -1.0);
        let halfway = start.slerp(equivalent, 0.5).unwrap();
        assert!(halfway.dot(start).abs() > 0.999999);
    }

    #[test]
    fn invalid_camera_pose_is_rejected() {
        assert!(CameraPose::new(
            Vec3::new(f64::NAN, 0.0, 0.0),
            Quaternion::IDENTITY,
        ).is_none());
        assert!(CameraPose::new(
            Vec3::ZERO,
            Quaternion::new(0.0, 0.0, 0.0, 0.0),
        ).is_none());
    }

    #[test]
    fn request_before_transition_start_does_not_rewind_camera() {
        let mut navigator = CameraNavigator::new(pose(0.0, Quaternion::IDENTITY)).unwrap();
        let target = pose(8.0, yaw_180());
        assert!(navigator.request(
            target,
            Duration::from_secs(10),
            Duration::from_secs(2),
        ));
        assert_eq!(navigator.pose_at(Duration::from_secs(9)), pose(0.0, Quaternion::IDENTITY));
    }
}
