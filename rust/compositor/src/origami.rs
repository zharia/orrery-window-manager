//! Native articulated workspace layout for the Smithay compositor.
//!
//! Native Wayland buffers remain rigid, axis-aligned rectangles. Folding changes
//! the projected placement of their owning facets; camera motion is independent
//! presentation state and never changes facet identity or fold topology.
use std::f64::consts::PI;

/// Integer coordinates on the persistent workspace sheet. Coordinates are
/// unbounded; viewport bounds are a camera concern, never topology boundaries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FacetCoordinate {
    pub x: i64,
    pub y: i64,
}

/// Deterministic square-spiral allocation for newly-created app facets.
/// Existing coordinates are stored on the scene toplevel and never recomputed
/// when the camera moves or another app is opened.
#[derive(Debug, Clone, Copy, Default)]
pub struct WorkspaceTopology;

impl WorkspaceTopology {
    pub fn coordinate_for_index(index: u64) -> FacetCoordinate {
        if index == 0 {
            return FacetCoordinate { x: 0, y: 0 };
        }
        let mut x = 0_i64;
        let mut y = 0_i64;
        let mut step = 1_u64;
        let mut remaining = index;
        loop {
            for (dx, dy) in [(1_i64, 0_i64), (0, 1), (-1, 0), (0, -1)] {
                let count = step;
                for _ in 0..count {
                    x += dx;
                    y += dy;
                    remaining -= 1;
                    if remaining == 0 {
                        return FacetCoordinate { x, y };
                    }
                }
                if dx == 0 {
                    step = step.saturating_add(1);
                }
            }
        }
    }

    /// A crease is shared exactly when two facets occupy edge-adjacent cells.
    pub fn shared_crease(a: FacetCoordinate, b: FacetCoordinate) -> bool {
        a.x.abs_diff(b.x) + a.y.abs_diff(b.y) == 1
    }
}

/// Three-dimensional point in workspace-local metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3 {
    fn subtract(self, other: Self) -> Self {
        Self {
            x: self.x - other.x,
            y: self.y - other.y,
            z: self.z - other.z,
        }
    }

    fn add(self, other: Self) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
            z: self.z + other.z,
        }
    }

    fn scale(self, factor: f64) -> Self {
        Self {
            x: self.x * factor,
            y: self.y * factor,
            z: self.z * factor,
        }
    }

    fn dot(self, other: Self) -> f64 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    fn cross(self, other: Self) -> Self {
        Self {
            x: self.y * other.z - self.z * other.y,
            y: self.z * other.x - self.x * other.z,
            z: self.x * other.y - self.y * other.x,
        }
    }

    fn normalized(self) -> Option<Self> {
        let length = self.dot(self).sqrt();
        (length.is_finite() && length > 1.0e-9).then(|| self.scale(1.0 / length))
    }
}

/// Rigid local frame for one application-bearing facet. Client content remains
/// in 2D local coordinates; this frame is the only transform applied to it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FacetPose {
    pub origin: Vec3,
    pub u: Vec3,
    pub v: Vec3,
    pub normal: Vec3,
}

impl FacetPose {
    pub fn flat(origin: Vec3) -> Self {
        Self {
            origin,
            u: Vec3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
            // Desk coordinates: X runs across the surface, -Z runs away
            // from the operator, and +Y is the visible surface normal.
            v: Vec3 {
                x: 0.0,
                y: 0.0,
                z: -1.0,
            },
            normal: Vec3 {
                x: 0.0,
                y: 1.0,
                z: 0.0,
            },
        }
    }

    pub fn transform_point(self, local: (f64, f64)) -> Vec3 {
        self.origin
            .add(self.u.scale(local.0))
            .add(self.v.scale(local.1))
    }
}

/// One vertex of an application-bearing facet mesh. Positions are in
/// workspace-local metres; UVs address the unmodified Wayland surface.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FacetVertex {
    pub position: Vec3,
    pub normal: Vec3,
    pub uv: [f32; 2],
}

/// Two-triangle representation of a rigid application facet. The mesh is a
/// rendering representation only: its corners derive from the canonical pose
/// and never become an independent source of kinematics.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FacetMesh {
    pub vertices: [FacetVertex; 4],
    pub indices: [u32; 6],
}

/// A vertex after camera projection into output-local physical pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProjectedFacetVertex {
    pub position: [f32; 2],
    /// Positive camera-space distance; smaller values are nearer.
    pub depth: f32,
    pub uv: [f32; 2],
}

/// Screen-space counterpart of a rigid facet mesh. The same projection is
/// intended for rendering and pointer-ray intersection, avoiding separate
/// camera approximations in the compositor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProjectedFacetMesh {
    pub vertices: [ProjectedFacetVertex; 4],
    pub indices: [u32; 6],
}

/// Perspective camera shared by facet rendering and input geometry.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraProjection {
    output_size: (f64, f64),
    yaw: f64,
    pitch: f64,
    zoom: f64,
    focal_length: f64,
    camera_distance: f64,
}

impl CameraProjection {
    pub fn new(output_size: (i32, i32), yaw: f64, pitch: f64, zoom: f64) -> Option<Self> {
        let (width, height) = (f64::from(output_size.0), f64::from(output_size.1));
        if !width.is_finite()
            || !height.is_finite()
            || width <= 0.0
            || height <= 0.0
            || !yaw.is_finite()
            || !pitch.is_finite()
            || !zoom.is_finite()
            || zoom <= 0.0
        {
            return None;
        }
        let extent = width.max(height);
        Some(Self {
            output_size: (width, height),
            yaw,
            pitch,
            zoom,
            focal_length: extent * 1.35,
            camera_distance: extent * 2.5,
        })
    }

    /// Project a workspace point. Points on or behind the camera plane are
    /// rejected rather than producing infinities or mirrored geometry.
    pub fn project_point(self, point: Vec3) -> Option<ProjectedFacetVertex> {
        if !point.x.is_finite() || !point.y.is_finite() || !point.z.is_finite() {
            return None;
        }
        let (sin_yaw, cos_yaw) = self.yaw.sin_cos();
        let (sin_pitch, cos_pitch) = self.pitch.sin_cos();
        let camera_x = point.x * cos_yaw - point.z * sin_yaw;
        let yaw_depth = point.x * sin_yaw + point.z * cos_yaw;
        let camera_y = point.y * cos_pitch - yaw_depth * sin_pitch;
        let camera_depth_axis = point.y * sin_pitch + yaw_depth * cos_pitch;
        let depth = self.camera_distance - camera_depth_axis;
        if !depth.is_finite() || depth <= 1.0e-6 {
            return None;
        }
        let perspective = self.focal_length * self.zoom / depth;
        let screen_x = self.output_size.0 * 0.5 + camera_x * perspective;
        let screen_y = self.output_size.1 * 0.5 - camera_y * perspective;
        let position = [screen_x as f32, screen_y as f32];
        let depth = depth as f32;
        if !screen_x.is_finite()
            || !screen_y.is_finite()
            || !position[0].is_finite()
            || !position[1].is_finite()
            || !depth.is_finite()
            || depth <= 0.0
        {
            return None;
        }
        Some(ProjectedFacetVertex {
            position,
            depth,
            uv: [0.0, 0.0],
        })
    }

    /// Intersect an output-space pointer ray with a rigid workspace facet.
    /// This is the inverse of project_point for a plane and is used by input
    /// hit-testing so pointer coordinates follow the same perspective camera
    /// as the rendered application surface.
    pub fn unproject_point_on_plane(
        self,
        screen: (f64, f64),
        plane_origin: Vec3,
        u: Vec3,
        v: Vec3,
    ) -> Option<(f64, f64)> {
        if !screen.0.is_finite()
            || !screen.1.is_finite()
            || ![
                plane_origin.x,
                plane_origin.y,
                plane_origin.z,
                u.x,
                u.y,
                u.z,
                v.x,
                v.y,
                v.z,
            ]
            .iter()
            .all(|value| value.is_finite())
        {
            return None;
        }
        let u = u.normalized()?;
        let v = v.normalized()?;
        let normal = u.cross(v).normalized()?;
        let scale = self.focal_length * self.zoom;
        if !scale.is_finite() || scale <= 0.0 {
            return None;
        }
        let ray_x = (screen.0 - self.output_size.0 * 0.5) / scale;
        let ray_y = -(screen.1 - self.output_size.1 * 0.5) / scale;
        let (sin_yaw, cos_yaw) = self.yaw.sin_cos();
        let (sin_pitch, cos_pitch) = self.pitch.sin_cos();

        // Invert the same yaw-then-pitch camera rotation used by project_point.
        let camera_origin = Vec3 {
            x: self.camera_distance * cos_pitch * sin_yaw,
            y: self.camera_distance * sin_pitch,
            z: self.camera_distance * cos_pitch * cos_yaw,
        };
        let yaw_depth = -ray_y * sin_pitch - cos_pitch;
        let ray_direction = Vec3 {
            x: ray_x * cos_yaw + yaw_depth * sin_yaw,
            y: ray_y * cos_pitch - sin_pitch,
            z: -ray_x * sin_yaw + yaw_depth * cos_yaw,
        };
        let denominator = ray_direction.dot(normal);
        if !denominator.is_finite() || denominator.abs() < 1.0e-9 {
            return None;
        }
        let distance = plane_origin.subtract(camera_origin).dot(normal) / denominator;
        if !distance.is_finite() || distance <= 0.0 {
            return None;
        }
        let intersection = camera_origin.add(ray_direction.scale(distance));
        let relative = intersection.subtract(plane_origin);
        let local = (relative.dot(u), relative.dot(v));
        (local.0.is_finite() && local.1.is_finite()).then_some(local)
    }

    pub fn project_mesh(self, mesh: FacetMesh) -> Option<ProjectedFacetMesh> {
        if mesh.indices.iter().any(|index| *index >= 4)
            || mesh
                .vertices
                .iter()
                .any(|vertex| vertex.uv.iter().any(|coordinate| !coordinate.is_finite()))
        {
            return None;
        }
        let vertices = mesh.vertices;
        let projected = [
            self.project_point(vertices[0].position)?,
            self.project_point(vertices[1].position)?,
            self.project_point(vertices[2].position)?,
            self.project_point(vertices[3].position)?,
        ];
        Some(ProjectedFacetMesh {
            vertices: [
                ProjectedFacetVertex {
                    uv: vertices[0].uv,
                    ..projected[0]
                },
                ProjectedFacetVertex {
                    uv: vertices[1].uv,
                    ..projected[1]
                },
                ProjectedFacetVertex {
                    uv: vertices[2].uv,
                    ..projected[2]
                },
                ProjectedFacetVertex {
                    uv: vertices[3].uv,
                    ..projected[3]
                },
            ],
            indices: mesh.indices,
        })
    }
}

impl FacetMesh {
    /// Construct a planar quad with stable top-left-origin surface UVs.
    /// Invalid dimensions or a degenerate pose are rejected before upload.
    pub fn from_pose(pose: FacetPose, width: f64, height: f64) -> Option<Self> {
        if !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 {
            return None;
        }
        let normal = pose.normal.normalized()?;
        let u = pose.u.normalized()?;
        let v = pose.v.normalized()?;
        if u.dot(v).abs() > 1.0e-6
            || u.dot(normal).abs() > 1.0e-6
            || v.dot(normal).abs() > 1.0e-6
            || u.cross(v).dot(normal) < 0.999
        {
            return None;
        }
        let point = |x, y| pose.transform_point((x, y));
        let vertices = [
            FacetVertex {
                position: point(0.0, 0.0),
                normal,
                uv: [0.0, 0.0],
            },
            FacetVertex {
                position: point(width, 0.0),
                normal,
                uv: [1.0, 0.0],
            },
            FacetVertex {
                position: point(width, height),
                normal,
                uv: [1.0, 1.0],
            },
            FacetVertex {
                position: point(0.0, height),
                normal,
                uv: [0.0, 1.0],
            },
        ];
        if vertices.iter().any(|vertex| {
            let p = vertex.position;
            !p.x.is_finite() || !p.y.is_finite() || !p.z.is_finite()
        }) {
            return None;
        }
        Some(Self {
            vertices,
            indices: [0, 1, 2, 0, 2, 3],
        })
    }
}

/// Deterministic, interruptible fold interpolation. The compositor samples
/// this with its frame clock; retargeting starts from the currently displayed
/// angle, so reversing direction never jumps back to an obsolete endpoint.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FoldTransition {
    from_degrees: f64,
    to_degrees: f64,
}

impl FoldTransition {
    pub fn new(from_degrees: f64, to_degrees: f64) -> Option<Self> {
        (from_degrees.is_finite() && to_degrees.is_finite()).then_some(Self {
            from_degrees: from_degrees.clamp(
                -OrigamiWorkspace::MAX_FOLD_DEGREES,
                OrigamiWorkspace::MAX_FOLD_DEGREES,
            ),
            to_degrees: to_degrees.clamp(
                -OrigamiWorkspace::MAX_FOLD_DEGREES,
                OrigamiWorkspace::MAX_FOLD_DEGREES,
            ),
        })
    }

    pub fn retarget(self, current_degrees: f64, target_degrees: f64) -> Option<Self> {
        Self::new(current_degrees, target_degrees)
    }

    /// Smoothstep sampling is deterministic for a given normalized time.
    /// Values outside [0, 1] clamp to the exact endpoints.
    pub fn sample(self, progress: f64) -> Option<f64> {
        if !progress.is_finite() {
            return None;
        }
        let t = progress.clamp(0.0, 1.0);
        let eased = t * t * (3.0 - 2.0 * t);
        Some(self.from_degrees + (self.to_degrees - self.from_degrees) * eased)
    }

    pub fn target_degrees(self) -> f64 {
        self.to_degrees
    }
}

/// A revolute connection between two rigid facets. The axis endpoints are
/// expressed in workspace-local coordinates and must be shared by both poses.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FacetHinge {
    pub a: FacetCoordinate,
    pub b: FacetCoordinate,
    pub axis_start: Vec3,
    pub axis_end: Vec3,
    pub angle_radians: f64,
}

impl FacetHinge {
    pub fn is_valid(self) -> bool {
        WorkspaceTopology::shared_crease(self.a, self.b)
            && self.angle_radians.is_finite()
            && self
                .axis_end
                .subtract(self.axis_start)
                .normalized()
                .is_some()
    }

    /// Rotate a point using Rodrigues' formula about the shared hinge axis.
    /// Points on the hinge are invariant; all other points undergo a rigid
    /// rotation, preserving distances and facet shape.
    pub fn rotate_point(self, point: Vec3) -> Option<Vec3> {
        if !self.is_valid() {
            return None;
        }
        let axis = self.axis_end.subtract(self.axis_start).normalized()?;
        let relative = point.subtract(self.axis_start);
        let cosine = self.angle_radians.cos();
        let sine = self.angle_radians.sin();
        Some(
            self.axis_start
                .add(relative.scale(cosine))
                .add(axis.cross(relative).scale(sine))
                .add(axis.scale(axis.dot(relative) * (1.0 - cosine))),
        )
    }

    pub fn rotate_pose(self, pose: FacetPose) -> Option<FacetPose> {
        Some(FacetPose {
            origin: self.rotate_point(pose.origin)?,
            u: self
                .rotate_point(pose.origin.add(pose.u))?
                .subtract(self.rotate_point(pose.origin)?)
                .normalized()?,
            v: self
                .rotate_point(pose.origin.add(pose.v))?
                .subtract(self.rotate_point(pose.origin)?)
                .normalized()?,
            normal: self
                .rotate_point(pose.origin.add(pose.normal))?
                .subtract(self.rotate_point(pose.origin)?)
                .normalized()?,
        })
    }
}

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
            camera_pitch: 0.72,
            zoom: 1.0,
            revision: 1,
        }
    }
}

impl OrigamiWorkspace {
    pub const FACET_COUNT: usize = 4;
    /// Native toplevel configure size and its owning facet use the same extent,
    /// so adjacent application surfaces meet at shared workspace creases.
    pub const FACET_EXTENT_RATIO: f64 = 0.80;

    pub fn facet_dimensions(output_size: (i32, i32)) -> (f64, f64) {
        (
            f64::from(output_size.0.max(1)) * Self::FACET_EXTENT_RATIO,
            f64::from(output_size.1.max(1)) * Self::FACET_EXTENT_RATIO,
        )
    }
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
        let coordinate = WorkspaceTopology::coordinate_for_index(facet_index as u64);
        self.project_window_at(coordinate, local_offset, window_size, output_size)
    }

    /// Build a rigid accordion-sheet facet frame from its persistent grid
    /// coordinate. Every vertical crease is shared by its two neighbouring
    /// facets; alternating hinge signs keep the sheet connected without
    /// accumulating arbitrary per-window offsets.
    pub fn facet_pose_at(
        &self,
        coordinate: FacetCoordinate,
        facet_width: f64,
        facet_height: f64,
    ) -> FacetPose {
        let steps = coordinate.x.unsigned_abs();
        let direction = if coordinate.x < 0 { -1.0 } else { 1.0 };
        let angle = self.fold_degrees.to_radians() * direction;
        let pairs = (steps / 2) as f64;
        let remainder = (steps % 2) as f64;
        let cosine = angle.cos();
        let sine = angle.sin();
        // Build the sheet outward from the origin. Positive facets extend
        // from their left hinge; negative facets extend leftward, so their
        // right edge must coincide with the preceding facet's left edge.
        // The negative side therefore needs the half-facet cosine offset that
        // a simple sign flip omits.
        let origin_x = if direction > 0.0 {
            pairs * facet_width * (1.0 + cosine) + remainder * facet_width
        } else {
            -(pairs * facet_width * (1.0 + cosine) + remainder * facet_width * cosine)
        };
        let orientation = if steps % 2 == 1 { angle } else { 0.0 };
        let (sin_orientation, cos_orientation) = orientation.sin_cos();
        // Fold adjacent desk panels about their shared depth-axis hinge.
        // U tilts in the X-Y plane, while V remains the common depth axis;
        // this preserves every hinge across all workspace rows.
        let origin_y = if direction > 0.0 {
            pairs * facet_width * sine
        } else {
            -(pairs + remainder) * facet_width * sine
        };
        let origin = Vec3 {
            x: origin_x,
            y: origin_y,
            z: -(coordinate.y as f64) * facet_height,
        };
        FacetPose {
            origin,
            u: Vec3 {
                x: cos_orientation,
                y: sin_orientation,
                z: 0.0,
            },
            v: Vec3 {
                x: 0.0,
                y: 0.0,
                z: -1.0,
            },
            normal: Vec3 {
                x: -sin_orientation,
                y: cos_orientation,
                z: 0.0,
            },
        }
    }

    pub fn camera_projection(&self, output_size: (i32, i32)) -> Option<CameraProjection> {
        CameraProjection::new(output_size, self.camera_yaw, self.camera_pitch, self.zoom)
    }

    /// Project a persistent facet coordinate. There is deliberately no output
    /// clamp: the sheet continues beyond the viewport and camera motion reveals
    /// neighbouring coordinates rather than compressing them onto the screen.
    pub fn project_window_at(
        &self,
        coordinate: FacetCoordinate,
        local_offset: (i32, i32),
        window_size: (i32, i32),
        output_size: (i32, i32),
    ) -> (i32, i32) {
        let (width, height) = (
            f64::from(output_size.0.max(1)),
            f64::from(output_size.1.max(1)),
        );
        let (window_width, window_height) = (
            f64::from(window_size.0.max(1)),
            f64::from(window_size.1.max(1)),
        );
        // Each workspace cell is an articulated facet. The app remains a
        // crisp axis-aligned rectangle; only its owning facet anchor is
        // projected through the 3D accordion geometry.
        let (facet_width, facet_height) = Self::facet_dimensions(output_size);
        let pose = self.facet_pose_at(coordinate, facet_width, facet_height);
        let facet_centre = pose.transform_point((facet_width * 0.5, facet_height * 0.5));
        let camera_relative_centre = facet_centre;
        let projected = self
            .camera_projection(output_size)
            .and_then(|camera| camera.project_point(camera_relative_centre));
        let (centre_x, centre_y) = projected
            .map(|point| (f64::from(point.position[0]), f64::from(point.position[1])))
            .unwrap_or((width * 0.5, height * 0.5));
        let left = centre_x - window_width * 0.5 + f64::from(local_offset.0);
        let top = centre_y - window_height * 0.5 + f64::from(local_offset.1);
        (left.round() as i32, top.round() as i32)
    }

    fn bump_revision(&mut self) {
        self.revision = self.revision.saturating_add(1);
    }
}

#[cfg(test)]
mod tests {
    use super::{FacetCoordinate, OrigamiWorkspace, WorkspaceTopology};

    #[test]
    fn desk_facets_keep_depth_hinges_aligned_across_rows() {
        use super::{FacetCoordinate, OrigamiWorkspace};
        let mut workspace = OrigamiWorkspace::default();
        let (width, height) = (2.0, 1.0);
        for fold_degrees in [-22.0, 22.0] {
            workspace.set_fold_degrees(fold_degrees);
            for y in -3..=3 {
                for x in -8..8 {
                    let left = workspace.facet_pose_at(FacetCoordinate { x, y }, width, height);
                    let right =
                        workspace.facet_pose_at(FacetCoordinate { x: x + 1, y }, width, height);
                    let left_hinge = left.transform_point((width, 0.0));
                    let right_hinge = right.transform_point((0.0, 0.0));
                    let error = left_hinge.subtract(right_hinge);
                    assert!(
                        error.dot(error).sqrt() < 1.0e-8,
                        "desk hinge opened at ({x},{y}) for fold {fold_degrees}: {error:?}"
                    );
                    assert!(left.normal.y > 0.0, "facet normal must face above the desk");
                    assert!((left.v.z + 1.0).abs() < 1.0e-12);
                    assert!(left.v.x.abs() < 1.0e-12 && left.v.y.abs() < 1.0e-12);
                }
            }
            for x in -3..=3 {
                let near = workspace.facet_pose_at(FacetCoordinate { x, y: 0 }, width, height);
                let far = workspace.facet_pose_at(FacetCoordinate { x, y: 1 }, width, height);
                let actual = far.origin.subtract(near.origin);
                assert!((actual.z + height).abs() < 1.0e-12);
                assert!(actual.x.abs() < 1.0e-12 && actual.y.abs() < 1.0e-12);
            }
        }
    }

    #[test]
    fn facet_dimensions_match_the_initial_native_surface_extent() {
        let dimensions = OrigamiWorkspace::facet_dimensions((1920, 1080));
        assert_eq!(dimensions, (1536.0, 864.0));
        assert_eq!(
            OrigamiWorkspace::FACET_EXTENT_RATIO,
            0.80,
            "surface and facet dimensions must share one layout contract"
        );
    }

    #[test]
    fn accordion_facets_share_hinges_on_both_sides_of_origin() {
        use super::{FacetCoordinate, OrigamiWorkspace};

        let facet_width = 1536.0;
        let facet_height = 864.0;
        for fold_degrees in [-22.0, 22.0] {
            let mut workspace = OrigamiWorkspace::default();
            workspace.set_fold_degrees(fold_degrees);
            for x in -8..8 {
                let left =
                    workspace.facet_pose_at(FacetCoordinate { x, y: 0 }, facet_width, facet_height);
                let right = workspace.facet_pose_at(
                    FacetCoordinate { x: x + 1, y: 0 },
                    facet_width,
                    facet_height,
                );
                let left_edge = left.transform_point((facet_width, 0.0));
                let right_edge = right.transform_point((0.0, 0.0));
                let error = left_edge.subtract(right_edge);
                assert!(
                    error.dot(error).sqrt() < 1.0e-8,
                    "crease between x={x} and x={} is open at fold {fold_degrees}: {error:?}",
                    x + 1,
                );
            }
        }
    }

    #[test]
    fn facet_mesh_preserves_rigid_dimensions_and_surface_uvs() {
        use super::{FacetCoordinate, FacetMesh, OrigamiWorkspace};
        let mut workspace = OrigamiWorkspace::default();
        workspace.set_fold_degrees(22.0);
        let pose = workspace.facet_pose_at(FacetCoordinate { x: 1, y: 0 }, 2.0, 1.0);
        let mesh = FacetMesh::from_pose(pose, 2.0, 1.0).unwrap();
        let distance = |a: super::Vec3, b: super::Vec3| {
            let delta = a.subtract(b);
            delta.dot(delta).sqrt()
        };
        assert!(
            (distance(mesh.vertices[0].position, mesh.vertices[1].position) - 2.0).abs() < 1.0e-9
        );
        assert!(
            (distance(mesh.vertices[1].position, mesh.vertices[2].position) - 1.0).abs() < 1.0e-9
        );
        assert_eq!(mesh.vertices[0].uv, [0.0, 0.0]);
        assert_eq!(mesh.vertices[2].uv, [1.0, 1.0]);
        assert_eq!(mesh.indices, [0, 1, 2, 0, 2, 3]);
    }

    #[test]
    fn camera_projection_preserves_uvs_and_orders_depth() {
        use super::{CameraProjection, FacetCoordinate, FacetMesh, OrigamiWorkspace};
        let mut workspace = OrigamiWorkspace::default();
        workspace.set_fold_degrees(22.0);
        let pose = workspace.facet_pose_at(FacetCoordinate { x: 1, y: 0 }, 2.0, 1.0);
        let mesh = FacetMesh::from_pose(pose, 2.0, 1.0).unwrap();
        let camera = CameraProjection::new((1920, 1080), -0.38, 0.32, 1.0).unwrap();
        let projected = camera.project_mesh(mesh).unwrap();
        assert_eq!(projected.indices, mesh.indices);
        assert_eq!(projected.vertices[0].uv, [0.0, 0.0]);
        assert_eq!(projected.vertices[2].uv, [1.0, 1.0]);
        assert!(projected.vertices.iter().all(|vertex| {
            vertex.position[0].is_finite()
                && vertex.position[1].is_finite()
                && vertex.depth.is_finite()
                && vertex.depth > 0.0
        }));
    }

    #[test]
    fn inverse_camera_projection_recovers_facet_local_pointer_coordinates() {
        use super::{FacetCoordinate, OrigamiWorkspace};
        let mut workspace = OrigamiWorkspace::default();
        workspace.set_fold_degrees(22.0);
        let output = (1920, 1080);
        let facet_size = OrigamiWorkspace::facet_dimensions(output);
        let pose =
            workspace.facet_pose_at(FacetCoordinate { x: 1, y: 0 }, facet_size.0, facet_size.1);
        let camera = workspace.camera_projection(output).unwrap();
        let expected = (173.25, 291.75);
        let world = pose.transform_point((
            facet_size.0 * 0.5 + expected.0,
            facet_size.1 * 0.5 + expected.1,
        ));
        let plane_origin = pose.transform_point((facet_size.0 * 0.5, facet_size.1 * 0.5));
        let projected = camera.project_point(world).unwrap();
        let actual = camera
            .unproject_point_on_plane(
                (
                    f64::from(projected.position[0]),
                    f64::from(projected.position[1]),
                ),
                plane_origin,
                pose.u,
                pose.v,
            )
            .unwrap();
        assert!((actual.0 - expected.0).abs() < 0.02, "x: {actual:?}");
        assert!((actual.1 - expected.1).abs() < 0.02, "y: {actual:?}");
    }

    #[test]
    fn embedded_surface_pointer_mapping_preserves_upright_client_coordinates() {
        use super::{FacetCoordinate, OrigamiWorkspace};

        let mut workspace = OrigamiWorkspace::default();
        workspace.set_fold_degrees(22.0);
        let output = (1920, 1080);
        let facet_size = OrigamiWorkspace::facet_dimensions(output);
        let pose =
            workspace.facet_pose_at(FacetCoordinate { x: 1, y: 0 }, facet_size.0, facet_size.1);
        let camera = workspace.camera_projection(output).unwrap();
        let expected = (173.25, 291.75);
        let world = pose.transform_point((
            facet_size.0 * 0.5 + expected.0,
            facet_size.1 * 0.5 - expected.1,
        ));
        let projected = camera.project_point(world).unwrap();
        let facet_local = camera
            .unproject_point_on_plane(
                (
                    f64::from(projected.position[0]),
                    f64::from(projected.position[1]),
                ),
                pose.origin,
                pose.u,
                pose.v,
            )
            .unwrap();
        let actual = (
            facet_local.0,
            facet_size.1 - facet_local.1,
        );
        assert!((actual.0 - expected.0).abs() < 0.02, "x: {actual:?}");
        assert!((actual.1 - expected.1).abs() < 0.02, "y: {actual:?}");
    }

    #[test]
    fn camera_projection_rejects_values_outside_f32_render_range() {
        use super::{CameraProjection, FacetCoordinate, FacetMesh, OrigamiWorkspace, Vec3};
        let camera = CameraProjection::new((1920, 1080), 0.0, 0.0, 1.0).unwrap();
        assert!(camera
            .project_point(Vec3 {
                x: f64::MAX,
                y: 0.0,
                z: 0.0,
            })
            .is_none());

        let pose =
            OrigamiWorkspace::default().facet_pose_at(FacetCoordinate { x: 0, y: 0 }, 2.0, 1.0);
        let mut mesh = FacetMesh::from_pose(pose, 2.0, 1.0).unwrap();
        mesh.vertices[0].uv = [f32::NAN, 0.0];
        assert!(camera.project_mesh(mesh).is_none());

        let mut mesh = FacetMesh::from_pose(pose, 2.0, 1.0).unwrap();
        mesh.indices[5] = 4;
        assert!(camera.project_mesh(mesh).is_none());
    }

    #[test]
    fn camera_projection_rejects_invalid_and_behind_camera_points() {
        use super::{CameraProjection, Vec3};
        assert!(CameraProjection::new((0, 1080), 0.0, 0.0, 1.0).is_none());
        let camera = CameraProjection::new((1920, 1080), 0.0, 0.0, 1.0).unwrap();
        assert!(camera
            .project_point(Vec3 {
                x: 0.0,
                y: 0.0,
                z: 10_000.0,
            })
            .is_none());
    }

    #[test]
    fn facet_mesh_rejects_invalid_dimensions_and_degenerate_frames() {
        use super::{FacetMesh, FacetPose, Vec3};
        let pose = FacetPose::flat(Vec3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        });
        assert!(FacetMesh::from_pose(pose, 0.0, 1.0).is_none());
        let mut invalid = pose;
        invalid.normal = Vec3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        };
        assert!(FacetMesh::from_pose(invalid, 1.0, 1.0).is_none());
    }

    #[test]
    fn fold_transition_is_continuous_when_retargeted_or_reversed() {
        use super::FoldTransition;
        let first = FoldTransition::new(0.0, 30.0).unwrap();
        let displayed = first.sample(0.4).unwrap();
        let reversed = first.retarget(displayed, -18.0).unwrap();
        assert_eq!(reversed.sample(0.0), Some(displayed));
        assert_eq!(reversed.sample(1.0), Some(-18.0));
        assert!(reversed.sample(f64::NAN).is_none());
    }

    #[test]
    fn fold_transition_clamps_to_the_supported_articulation_range() {
        use super::{FoldTransition, OrigamiWorkspace};
        let transition = FoldTransition::new(-90.0, 90.0).unwrap();
        assert_eq!(
            transition.sample(0.0),
            Some(-OrigamiWorkspace::MAX_FOLD_DEGREES)
        );
        assert_eq!(
            transition.sample(1.0),
            Some(OrigamiWorkspace::MAX_FOLD_DEGREES)
        );
    }

    #[test]
    fn hinge_rotation_keeps_both_axis_endpoints_fixed() {
        use super::{FacetHinge, Vec3};
        let hinge = FacetHinge {
            a: FacetCoordinate { x: 0, y: 0 },
            b: FacetCoordinate { x: 1, y: 0 },
            axis_start: Vec3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            axis_end: Vec3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
            angle_radians: std::f64::consts::FRAC_PI_2,
        };
        assert!(hinge.is_valid());
        assert_eq!(hinge.rotate_point(hinge.axis_start), Some(hinge.axis_start));
        assert_eq!(hinge.rotate_point(hinge.axis_end), Some(hinge.axis_end));
    }

    #[test]
    fn hinge_rotation_preserves_rigid_distances() {
        use super::{FacetHinge, Vec3};
        let hinge = FacetHinge {
            a: FacetCoordinate { x: 0, y: 0 },
            b: FacetCoordinate { x: 1, y: 0 },
            axis_start: Vec3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            axis_end: Vec3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
            angle_radians: 0.7,
        };
        let p = Vec3 {
            x: 0.3,
            y: 2.0,
            z: 0.0,
        };
        let q = Vec3 {
            x: 0.8,
            y: -1.0,
            z: 0.5,
        };
        let before = p.subtract(q);
        let after = hinge
            .rotate_point(p)
            .unwrap()
            .subtract(hinge.rotate_point(q).unwrap());
        assert!((before.dot(before) - after.dot(after)).abs() < 1.0e-9);
    }

    #[test]
    fn non_adjacent_facets_cannot_form_a_hinge() {
        use super::{FacetHinge, Vec3};
        let hinge = FacetHinge {
            a: FacetCoordinate { x: 0, y: 0 },
            b: FacetCoordinate { x: 1, y: 1 },
            axis_start: Vec3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            axis_end: Vec3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
            angle_radians: 0.4,
        };
        assert!(!hinge.is_valid());
        assert!(hinge
            .rotate_point(Vec3 {
                x: 0.0,
                y: 1.0,
                z: 0.0,
            })
            .is_none());
    }

    #[test]
    fn adjacent_facet_origins_share_their_hinge_edge() {
        let workspace = OrigamiWorkspace {
            fold_degrees: 28.0,
            ..OrigamiWorkspace::default()
        };
        let first = workspace.facet_pose_at(FacetCoordinate { x: 0, y: 0 }, 100.0, 80.0);
        let second = workspace.facet_pose_at(FacetCoordinate { x: 1, y: 0 }, 100.0, 80.0);
        let hinge = first.transform_point((100.0, 0.0));
        let delta = hinge.subtract(second.origin);
        assert!(delta.dot(delta).sqrt() < 1.0e-9);
        let first_far = first.transform_point((100.0, 80.0));
        let second_far = second.transform_point((0.0, 80.0));
        let edge_delta = first_far.subtract(second_far);
        assert!(edge_delta.dot(edge_delta).sqrt() < 1.0e-9);
    }

    #[test]
    fn accordion_facet_frames_remain_rigid_and_alternate_orientation() {
        let workspace = OrigamiWorkspace {
            fold_degrees: 28.0,
            ..OrigamiWorkspace::default()
        };
        let flat = workspace.facet_pose_at(FacetCoordinate { x: 0, y: 0 }, 100.0, 80.0);
        let folded = workspace.facet_pose_at(FacetCoordinate { x: 1, y: 0 }, 100.0, 80.0);
        let next = workspace.facet_pose_at(FacetCoordinate { x: 2, y: 0 }, 100.0, 80.0);
        assert!((folded.u.dot(folded.v)).abs() < 1.0e-9);
        assert!((folded.u.dot(folded.u) - 1.0).abs() < 1.0e-9);
        assert!((flat.u.dot(next.u) - 1.0).abs() < 1.0e-9);
        assert!(folded.normal.x < flat.normal.x);
        assert!(folded.normal.y < flat.normal.y);
    }

    #[test]
    fn workspace_sheet_has_unbounded_stable_coordinates() {
        let distant = WorkspaceTopology::coordinate_for_index(10_000);
        assert!(distant.x.abs() > 0 || distant.y.abs() > 0);
        let before = WorkspaceTopology::coordinate_for_index(10_000);
        let mut workspace = OrigamiWorkspace::default();
        workspace.orbit_camera(1.2, 0.1);
        assert_eq!(before, WorkspaceTopology::coordinate_for_index(10_000));
        assert!(distant.x.abs() + distant.y.abs() > 20);
    }

    #[test]
    fn adjacent_facets_share_a_crease_but_diagonal_facets_do_not() {
        let origin = FacetCoordinate { x: 0, y: 0 };
        assert!(WorkspaceTopology::shared_crease(
            origin,
            FacetCoordinate { x: 1, y: 0 }
        ));
        assert!(!WorkspaceTopology::shared_crease(
            origin,
            FacetCoordinate { x: 1, y: 1 }
        ));
    }

    #[test]
    fn distant_facet_projection_is_not_clamped_to_the_output() {
        let workspace = OrigamiWorkspace::default();
        let distant = FacetCoordinate { x: 8, y: -5 };
        let position = workspace.project_window_at(distant, (0, 0), (640, 400), (1920, 1080));
        assert!(position.0 > 1920 || position.1 < 0);
    }

    #[test]
    fn folding_repositions_a_facet_without_changing_its_native_extent() {
        let mut workspace = OrigamiWorkspace::default();
        let flat = workspace.project_window(1, (0, 0), (640, 400), (1920, 1080));
        workspace.set_fold_degrees(24.0);
        let folded = workspace.project_window(1, (0, 0), (640, 400), (1920, 1080));
        assert_ne!(flat, folded);
        // Extents are not an output of this layout transform: Smithay receives
        // the client's original surface tree and only this projected location.
    }

    #[test]
    fn default_fold_has_a_desktop_visible_projection_delta() {
        let mut workspace = OrigamiWorkspace::default();
        let flat = workspace.project_window(1, (0, 0), (640, 400), (1920, 1080));
        workspace.set_fold_degrees(22.0);
        let folded = workspace.project_window(1, (0, 0), (640, 400), (1920, 1080));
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
    fn primary_facet_window_stays_inside_output_bounds() {
        let workspace = OrigamiWorkspace::default();
        let (x, y) = workspace.project_window(0, (0, 0), (700, 500), (1920, 1080));
        assert!((0..=1220).contains(&x));
        assert!((0..=580).contains(&y));
    }
}
