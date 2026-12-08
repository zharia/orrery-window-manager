//! Spatial input primitives shared by 2D Wayland planes and native 3D targets.
//!
//! World-space convention: metres, right-handed, Y-up. A surface plane is
//! described by its top-left world-space origin and orthonormal world-space
//! U/V axes. U points toward the surface's right edge; V points toward its
//! bottom edge (surface-local coordinates are top-left-origin, Y-down).
//! Device adapters are responsible for transforming rays into this world frame.

use std::sync::{
    mpsc::{self, Receiver, SyncSender, TrySendError},
    Arc, Condvar, Mutex, RwLock,
};
use std::thread::{self, JoinHandle};

const EPSILON: f64 = 1.0e-9;

/// A finite three-dimensional vector in the ORRERY world frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3 {
    pub const ZERO: Self = Self::new(0.0, 0.0, 0.0);

    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }

    pub fn dot(self, other: Self) -> f64 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    pub fn cross(self, other: Self) -> Self {
        Self::new(
            self.y * other.z - self.z * other.y,
            self.z * other.x - self.x * other.z,
            self.x * other.y - self.y * other.x,
        )
    }

    pub fn length(self) -> f64 {
        self.dot(self).sqrt()
    }

    pub fn normalized(self) -> Option<Self> {
        let length = self.length();
        if !length.is_finite() || length <= EPSILON {
            return None;
        }
        Some(self / length)
    }
}

impl std::ops::Add for Vec3 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self::new(self.x + rhs.x, self.y + rhs.y, self.z + rhs.z)
    }
}

impl std::ops::Sub for Vec3 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(self.x - rhs.x, self.y - rhs.y, self.z - rhs.z)
    }
}

impl std::ops::Mul<f64> for Vec3 {
    type Output = Self;

    fn mul(self, rhs: f64) -> Self::Output {
        Self::new(self.x * rhs, self.y * rhs, self.z * rhs)
    }
}

impl std::ops::Div<f64> for Vec3 {
    type Output = Self;

    fn div(self, rhs: f64) -> Self::Output {
        Self::new(self.x / rhs, self.y / rhs, self.z / rhs)
    }
}

/// A half-line in world space. Direction is normalised at construction.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpatialRay {
    pub origin: Vec3,
    pub direction: Vec3,
}

impl SpatialRay {
    pub fn new(origin: Vec3, direction: Vec3) -> Option<Self> {
        if !origin.is_finite() || !direction.is_finite() {
            return None;
        }
        Some(Self {
            origin,
            direction: direction.normalized()?,
        })
    }

    pub fn point_at(self, distance: f64) -> Vec3 {
        self.origin + self.direction * distance
    }
}

/// Geometry and logical extent for a rectangular Wayland presentation plane.
///
/// u_axis and v_axis are unit, orthogonal world-space directions. Physical
/// dimensions are in metres; logical dimensions are Wayland surface coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SurfacePlane {
    pub origin: Vec3,
    pub u_axis: Vec3,
    pub v_axis: Vec3,
    pub width_metres: f64,
    pub height_metres: f64,
    pub logical_width: u32,
    pub logical_height: u32,
}

impl SurfacePlane {
    pub fn new(
        origin: Vec3,
        u_axis: Vec3,
        v_axis: Vec3,
        width_metres: f64,
        height_metres: f64,
        logical_width: u32,
        logical_height: u32,
    ) -> Option<Self> {
        if !origin.is_finite()
            || !u_axis.is_finite()
            || !v_axis.is_finite()
            || !width_metres.is_finite()
            || !height_metres.is_finite()
            || width_metres <= 0.0
            || height_metres <= 0.0
            || logical_width == 0
            || logical_height == 0
        {
            return None;
        }

        let u_axis = u_axis.normalized()?;
        let v_axis = v_axis.normalized()?;
        if u_axis.dot(v_axis).abs() > 1.0e-6 {
            return None;
        }

        Some(Self {
            origin,
            u_axis,
            v_axis,
            width_metres,
            height_metres,
            logical_width,
            logical_height,
        })
    }

    /// Build a physical surface plane from an explicit logical-pixel-to-world
    /// affine mapping. The mapping owner must be the expected live surface
    /// owner; no global DPI or implicit output calibration is inferred.
    ///
    /// Matrix layout follows OpenUSD Gf row-vector convention. The first two
    /// rows are the logical X/Y basis vectors and the final row is translation.
    /// Sheared or non-uniformly calibrated surface frames are rejected.
    pub fn from_frame_mapping(
        owner_id: &str,
        expected_owner_id: &str,
        source_units_per_meter: f64,
        source_to_world: [f64; 16],
        logical_width: u32,
        logical_height: u32,
    ) -> Option<Self> {
        if owner_id.is_empty()
            || owner_id != expected_owner_id
            || !source_units_per_meter.is_finite()
            || source_units_per_meter <= 0.0
            || !source_to_world.iter().all(|value| value.is_finite())
            || logical_width == 0
            || logical_height == 0
        {
            return None;
        }

        // Affine row-vector matrix: the final column is [0, 0, 0, 1].
        if source_to_world[3].abs() > EPSILON
            || source_to_world[7].abs() > EPSILON
            || source_to_world[11].abs() > EPSILON
            || (source_to_world[15] - 1.0).abs() > EPSILON
        {
            return None;
        }

        let expected_scale = 1.0 / source_units_per_meter;
        let u_axis = Vec3::new(source_to_world[0], source_to_world[1], source_to_world[2]);
        let v_axis = Vec3::new(source_to_world[4], source_to_world[5], source_to_world[6]);
        let tolerance = (expected_scale * 1.0e-6).max(1.0e-12);
        if (u_axis.length() - expected_scale).abs() > tolerance
            || (v_axis.length() - expected_scale).abs() > tolerance
            || u_axis.dot(v_axis).abs() > tolerance * expected_scale
        {
            return None;
        }

        Self::new(
            Vec3::new(
                source_to_world[12],
                source_to_world[13],
                source_to_world[14],
            ),
            u_axis,
            v_axis,
            f64::from(logical_width) / source_units_per_meter,
            f64::from(logical_height) / source_units_per_meter,
            logical_width,
            logical_height,
        )
    }

    /// Intersect a world-space ray with the finite surface rectangle.
    ///
    /// Returns None for parallel rays, intersections behind the origin, or
    /// intersections outside the plane bounds.
    pub fn intersect(&self, ray: SpatialRay) -> Option<SurfaceHit> {
        let normal = self.u_axis.cross(self.v_axis).normalized()?;
        let denominator = normal.dot(ray.direction);
        if !denominator.is_finite() || denominator.abs() <= EPSILON {
            return None;
        }

        let distance = normal.dot(self.origin - ray.origin) / denominator;
        if !distance.is_finite() || distance < 0.0 {
            return None;
        }

        let world_position = ray.point_at(distance);
        let relative = world_position - self.origin;
        let u_metres = relative.dot(self.u_axis);
        let v_metres = relative.dot(self.v_axis);
        let edge_epsilon = 1.0e-9;

        if u_metres < -edge_epsilon
            || v_metres < -edge_epsilon
            || u_metres > self.width_metres + edge_epsilon
            || v_metres > self.height_metres + edge_epsilon
        {
            return None;
        }

        let u = (u_metres / self.width_metres).clamp(0.0, 1.0);
        let v = (v_metres / self.height_metres).clamp(0.0, 1.0);
        Some(SurfaceHit {
            world_position,
            distance,
            logical_x: u * f64::from(self.logical_width),
            logical_y: v * f64::from(self.logical_height),
            u,
            v,
        })
    }
    /// Conservative world-space AABB of the calibrated rectangular surface.
    /// The four corners use the calibrated origin and orthonormal U/V axes;
    /// zero thickness is valid for a plane.
    pub fn bounds(self) -> SpatialAabb {
        let corners = [
            self.origin,
            self.origin + self.u_axis * self.width_metres,
            self.origin + self.v_axis * self.height_metres,
            self.origin + self.u_axis * self.width_metres + self.v_axis * self.height_metres,
        ];
        let mut min = corners[0];
        let mut max = corners[0];
        for corner in corners.iter().skip(1) {
            min.x = min.x.min(corner.x);
            min.y = min.y.min(corner.y);
            min.z = min.z.min(corner.z);
            max.x = max.x.max(corner.x);
            max.y = max.y.max(corner.y);
            max.z = max.z.max(corner.z);
        }
        SpatialAabb::new(min, max).expect("validated surface plane yields finite bounds")
    }
}

/// Geometric intersection shared by rectangular surfaces and native 3D targets.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpatialIntersection {
    pub world_position: Vec3,
    pub local_position: Vec3,
    pub distance: f64,
}

/// One geometric target considered by spatial input arbitration.
///
/// Visible non-interactive geometry may still occlude targets behind it.
/// Invisible or non-occluding, non-interactive candidates are ignored.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpatialTargetCandidate<T> {
    pub target: T,
    pub intersection: SpatialIntersection,
    pub stacking_order: i64,
    pub visible: bool,
    pub interactive: bool,
    pub occludes_input: bool,
}

/// Resolve the nearest visible target, using stacking order and target identity
/// as deterministic tie-breakers. A non-interactive occluder deliberately
/// returns None rather than allowing input to pass through it.
pub fn resolve_spatial_target<T: Ord>(
    candidates: &[SpatialTargetCandidate<T>],
) -> Option<&SpatialTargetCandidate<T>> {
    let nearest = candidates
        .iter()
        .filter(|candidate| {
            candidate.visible
                && (candidate.interactive || candidate.occludes_input)
                && candidate.intersection.distance.is_finite()
                && candidate.intersection.distance >= 0.0
        })
        .min_by(|left, right| {
            left.intersection
                .distance
                .total_cmp(&right.intersection.distance)
                .then_with(|| right.stacking_order.cmp(&left.stacking_order))
                .then_with(|| left.target.cmp(&right.target))
        })?;

    nearest.interactive.then_some(nearest)
}

impl SurfaceHit {
    /// Convert a rectangular surface hit into the common spatial intersection
    /// representation used by modality-independent target arbitration.
    pub fn intersection(self) -> SpatialIntersection {
        SpatialIntersection {
            world_position: self.world_position,
            local_position: Vec3::new(self.logical_x, self.logical_y, 0.0),
            distance: self.distance,
        }
    }
}

/// Opaque identity for one live Wayland surface binding.
///
/// The generation scopes the token to one compositor-server lifetime. The
/// sequence distinguishes bindings created within that lifetime. This is an
/// identity/routing token, not an authorization credential or durable ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SurfaceBindingId {
    generation: u128,
    sequence: u128,
}

impl SurfaceBindingId {
    pub const fn generation(self) -> u128 {
        self.generation
    }

    pub const fn sequence(self) -> u128 {
        self.sequence
    }
}

impl std::fmt::Display for SurfaceBindingId {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "surface-{:032x}-{:032x}",
            self.generation, self.sequence
        )
    }
}

/// Registry of live native surfaces under generation-scoped opaque identities.
///
/// Native Wayland objects never cross the runtime boundary. Consumers exchange
/// the serializable ID; only the compositor resolves it to the live object.
pub struct SurfaceBindingRegistry<T> {
    generation: u128,
    next_sequence: u128,
    entries: std::collections::HashMap<SurfaceBindingId, T>,
}

impl<T> SurfaceBindingRegistry<T> {
    pub fn new(generation: u128) -> Self {
        Self {
            generation,
            next_sequence: 1,
            entries: std::collections::HashMap::new(),
        }
    }

    /// Register a new live surface. Returns None only if the sequence space is
    /// exhausted; IDs are never reused within a generation.
    pub fn register(&mut self, surface: T) -> Option<SurfaceBindingId> {
        let id = SurfaceBindingId {
            generation: self.generation,
            sequence: self.next_sequence,
        };
        self.next_sequence = self.next_sequence.checked_add(1)?;
        self.entries.insert(id, surface);
        Some(id)
    }

    pub fn get(&self, id: SurfaceBindingId) -> Option<&T> {
        if id.generation != self.generation {
            return None;
        }
        self.entries.get(&id)
    }

    pub fn get_mut(&mut self, id: SurfaceBindingId) -> Option<&mut T> {
        if id.generation != self.generation {
            return None;
        }
        self.entries.get_mut(&id)
    }

    pub fn remove(&mut self, id: SurfaceBindingId) -> Option<T> {
        if id.generation != self.generation {
            return None;
        }
        self.entries.remove(&id)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// A successful finite-plane intersection and its surface-local coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SurfaceHit {
    pub world_position: Vec3,
    /// Distance from the ray origin; ray direction is unit length.
    pub distance: f64,
    /// Wayland logical coordinates, origin at top-left and positive Y downward.
    pub logical_x: f64,
    pub logical_y: f64,
    /// Normalised surface coordinates in the inclusive range [0, 1].
    pub u: f64,
    pub v: f64,
}

/// Axis-aligned bounds in canonical ORRERY world space (metres).
///
/// Bounds are deliberately independent of OpenUSD and OpenVDB types so they
/// can be used as a stable query contract and as the reference implementation
/// for later acceleration-structure benchmarks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpatialAabb {
    min: Vec3,
    max: Vec3,
}

impl SpatialAabb {
    pub fn new(min: Vec3, max: Vec3) -> Option<Self> {
        if !min.is_finite() || !max.is_finite() || min.x > max.x || min.y > max.y || min.z > max.z {
            return None;
        }
        Some(Self { min, max })
    }

    pub const fn min(self) -> Vec3 {
        self.min
    }

    pub const fn max(self) -> Vec3 {
        self.max
    }

    fn union(self, other: Self) -> Self {
        Self {
            min: Vec3::new(
                self.min.x.min(other.min.x),
                self.min.y.min(other.min.y),
                self.min.z.min(other.min.z),
            ),
            max: Vec3::new(
                self.max.x.max(other.max.x),
                self.max.y.max(other.max.y),
                self.max.z.max(other.max.z),
            ),
        }
    }

    pub fn intersects(self, other: Self) -> bool {
        self.min.x <= other.max.x
            && self.max.x >= other.min.x
            && self.min.y <= other.max.y
            && self.max.y >= other.min.y
            && self.min.z <= other.max.z
            && self.max.z >= other.min.z
    }

    /// Return the first non-negative ray distance within the supplied limit.
    /// The ray direction is expected to be normalised by SpatialRay::new.
    pub fn ray_entry_distance(self, ray: SpatialRay, max_distance: f64) -> Option<f64> {
        if !ray.origin.is_finite()
            || !ray.direction.is_finite()
            || (ray.direction.length() - 1.0).abs() > 1.0e-6
            || !max_distance.is_finite()
            || max_distance < 0.0
        {
            return None;
        }

        let mut near = 0.0_f64;
        let mut far = max_distance;
        for (origin, direction, min, max) in [
            (ray.origin.x, ray.direction.x, self.min.x, self.max.x),
            (ray.origin.y, ray.direction.y, self.min.y, self.max.y),
            (ray.origin.z, ray.direction.z, self.min.z, self.max.z),
        ] {
            if direction.abs() <= EPSILON {
                if origin < min || origin > max {
                    return None;
                }
                continue;
            }

            let inverse = 1.0 / direction;
            let mut first = (min - origin) * inverse;
            let mut second = (max - origin) * inverse;
            if first > second {
                std::mem::swap(&mut first, &mut second);
            }
            near = near.max(first);
            far = far.min(second);
            if near > far {
                return None;
            }
        }
        (far >= 0.0 && near <= max_distance).then_some(near.max(0.0))
    }

    pub fn contains(self, point: Vec3) -> bool {
        point.is_finite()
            && point.x >= self.min.x
            && point.x <= self.max.x
            && point.y >= self.min.y
            && point.y <= self.max.y
            && point.z >= self.min.z
            && point.z <= self.max.z
    }
}

/// Stable ORRERY entity identity paired with its derived world-space bounds.
///
/// This is a derived index record, not an entity registry or ownership claim.
/// The ID is intentionally opaque to this compositor primitive.
#[derive(Debug, Clone, PartialEq)]
pub struct SpatialBoundsRecord {
    pub entity_id: String,
    pub bounds: SpatialAabb,
}

/// Stable entity identity paired with one point in canonical world metres.
#[derive(Debug, Clone, PartialEq)]
pub struct SpatialPointRecord {
    entity_id: String,
    position: Vec3,
}

impl SpatialPointRecord {
    pub fn new(entity_id: impl Into<String>, position: Vec3) -> Option<Self> {
        let entity_id = entity_id.into();
        if entity_id.trim().is_empty()
            || entity_id.trim() != entity_id
            || entity_id.len() > 256
            || !position.is_finite()
        {
            return None;
        }
        Some(Self {
            entity_id,
            position,
        })
    }

    pub fn entity_id(&self) -> &str {
        &self.entity_id
    }

    pub const fn position(&self) -> Vec3 {
        self.position
    }
}

/// One wire-format AABB record from the Node spatial build envelope.
#[derive(Debug, Clone, PartialEq)]
pub struct SpatialSceneIndexBuildRecord {
    pub entity_id: String,
    pub min: [f64; 3],
    pub max: [f64; 3],
}

/// Validated, scene-scoped native build request.
///
/// A future Hyrx language binding decodes the transport payload into this
/// type; this is the typed native admission model, not a wire decoder.
#[derive(Debug, Clone, PartialEq)]
pub struct SpatialSceneIndexBuildRequest {
    scene_id: String,
    scene_revision: u64,
    index_generation: u64,
    records: Vec<SpatialBoundsRecord>,
}

impl SpatialSceneIndexBuildRequest {
    pub const MAX_RECORDS: usize = 1_000_000;

    pub fn new(
        scene_id: impl Into<String>,
        scene_revision: u64,
        index_generation: u64,
        records: Vec<SpatialSceneIndexBuildRecord>,
    ) -> Result<Self, SpatialIndexError> {
        let scene_id = scene_id.into();
        if scene_id.trim().is_empty() || scene_id.trim() != scene_id {
            return Err(SpatialIndexError::EmptySceneId);
        }
        if scene_id.len() > 256 {
            return Err(SpatialIndexError::SceneIdTooLong);
        }
        if !is_stable_spatial_id(&scene_id) {
            return Err(SpatialIndexError::InvalidSceneId);
        }
        if index_generation == 0 {
            return Err(SpatialIndexError::InvalidIndexGeneration);
        }
        if records.len() > Self::MAX_RECORDS {
            return Err(SpatialIndexError::BuildRequestTooLarge);
        }
        let mut native_records = Vec::with_capacity(records.len());
        for record in records {
            if record.entity_id.trim().is_empty() || record.entity_id.trim() != record.entity_id {
                return Err(SpatialIndexError::EmptyEntityId);
            }
            if record.entity_id.len() > 256 {
                return Err(SpatialIndexError::EntityIdTooLong);
            }
            if !is_stable_spatial_id(&record.entity_id) {
                return Err(SpatialIndexError::InvalidEntityId);
            }
            let min = Vec3::new(record.min[0], record.min[1], record.min[2]);
            let max = Vec3::new(record.max[0], record.max[1], record.max[2]);
            let bounds =
                SpatialAabb::new(min, max).ok_or(SpatialIndexError::InvalidBuildRequestBounds)?;
            native_records.push(SpatialBoundsRecord {
                entity_id: record.entity_id,
                bounds,
            });
        }
        native_records.sort_by(|left, right| left.entity_id.cmp(&right.entity_id));
        if native_records
            .windows(2)
            .any(|pair| pair[0].entity_id == pair[1].entity_id)
        {
            return Err(SpatialIndexError::DuplicateEntityId);
        }
        Ok(Self {
            scene_id,
            scene_revision,
            index_generation,
            records: native_records,
        })
    }

    pub fn scene_id(&self) -> &str {
        &self.scene_id
    }

    pub const fn scene_revision(&self) -> u64 {
        self.scene_revision
    }

    pub const fn index_generation(&self) -> u64 {
        self.index_generation
    }

    pub fn len(&self) -> usize {
        self.records.len()
    }

    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    fn into_worker_parts(self) -> (String, u64, u64, Vec<SpatialBoundsRecord>) {
        (
            self.scene_id,
            self.scene_revision,
            self.index_generation,
            self.records,
        )
    }
}

/// Immutable linear-scan point-query baseline for landmarks and spatial anchors.
#[derive(Debug, Clone, PartialEq)]
pub struct SpatialPointSnapshot {
    scene_revision: u64,
    index_generation: u64,
    records: Vec<SpatialPointRecord>,
}

impl SpatialPointSnapshot {
    pub fn new(
        scene_revision: u64,
        index_generation: u64,
        mut records: Vec<SpatialPointRecord>,
    ) -> Result<Self, SpatialIndexError> {
        if index_generation == 0 {
            return Err(SpatialIndexError::InvalidIndexGeneration);
        }
        records.sort_by(|left, right| left.entity_id.cmp(&right.entity_id));
        if records
            .windows(2)
            .any(|pair| pair[0].entity_id == pair[1].entity_id)
        {
            return Err(SpatialIndexError::DuplicateEntityId);
        }
        Ok(Self {
            scene_revision,
            index_generation,
            records,
        })
    }

    pub const fn scene_revision(&self) -> u64 {
        self.scene_revision
    }

    pub const fn index_generation(&self) -> u64 {
        self.index_generation
    }

    /// Return up to limit points within radius, ordered by distance then ID.
    /// A scene-revision mismatch or invalid query parameters fail closed.
    pub fn nearest(
        &self,
        expected_scene_revision: u64,
        center: Vec3,
        radius: f64,
        limit: usize,
    ) -> Option<Vec<(&SpatialPointRecord, f64)>> {
        if expected_scene_revision != self.scene_revision
            || !center.is_finite()
            || !radius.is_finite()
            || radius < 0.0
        {
            return None;
        }
        if limit == 0 {
            return Some(Vec::new());
        }

        let radius_squared = radius * radius;
        if !radius_squared.is_finite() {
            return None;
        }
        let mut hits: Vec<_> = self
            .records
            .iter()
            .filter_map(|record| {
                let distance_squared = (record.position - center).dot(record.position - center);
                (distance_squared <= radius_squared).then_some((record, distance_squared))
            })
            .collect();
        hits.sort_by(|left, right| {
            left.1
                .total_cmp(&right.1)
                .then_with(|| left.0.entity_id.cmp(&right.0.entity_id))
        });
        hits.truncate(limit);
        Some(
            hits.into_iter()
                .map(|(record, distance_squared)| (record, distance_squared.sqrt()))
                .collect(),
        )
    }
}

/// Normalised plane for frustum broad-phase tests.
///
/// The inside half-space is dot(normal, point) + distance >= 0.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrustumPlane {
    normal: Vec3,
    distance: f64,
}

impl FrustumPlane {
    pub fn new(normal: Vec3, distance: f64) -> Option<Self> {
        if !normal.is_finite() || !distance.is_finite() {
            return None;
        }
        let length = normal.length();
        if !length.is_finite() || length <= EPSILON {
            return None;
        }
        Some(Self {
            normal: normal / length,
            distance: distance / length,
        })
    }

    fn intersects_aabb(self, bounds: SpatialAabb) -> bool {
        let positive = Vec3::new(
            if self.normal.x >= 0.0 {
                bounds.max.x
            } else {
                bounds.min.x
            },
            if self.normal.y >= 0.0 {
                bounds.max.y
            } else {
                bounds.min.y
            },
            if self.normal.z >= 0.0 {
                bounds.max.z
            } else {
                bounds.min.z
            },
        );
        self.normal.dot(positive) + self.distance >= 0.0
    }
}

/// Six inward-facing clipping planes in canonical ORRERY world space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpatialFrustum {
    planes: [FrustumPlane; 6],
}

impl SpatialFrustum {
    pub const fn new(planes: [FrustumPlane; 6]) -> Self {
        Self { planes }
    }

    pub fn intersects_aabb(self, bounds: SpatialAabb) -> bool {
        self.planes
            .iter()
            .all(|plane| plane.intersects_aabb(bounds))
    }
}

fn is_stable_spatial_id(value: &str) -> bool {
    let bytes = value.as_bytes();
    !bytes.is_empty()
        && bytes.len() <= 256
        && bytes[0].is_ascii_alphanumeric()
        && bytes
            .iter()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._:-".contains(byte))
}

/// Failure while validating a derived spatial-index snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpatialIndexError {
    InvalidIndexGeneration,
    EmptySceneId,
    InvalidSceneId,
    SceneIdTooLong,
    EmptyEntityId,
    InvalidEntityId,
    EntityIdTooLong,
    DuplicateEntityId,
    BuildRequestTooLarge,
    InvalidBuildRequestBounds,
}

/// Immutable, revisioned CPU reference snapshot for discrete object bounds.
///
/// This initial implementation uses a linear scan. It establishes the query
/// contract and correctness oracle against which BVH/R-tree/OpenVDB candidates
/// can be benchmarked. It is not advertised as an acceleration structure.
#[derive(Debug, Clone, PartialEq)]
pub struct SpatialIndexSnapshot {
    scene_revision: u64,
    index_generation: u64,
    records: Vec<SpatialBoundsRecord>,
}

impl SpatialIndexSnapshot {
    pub fn new(
        scene_revision: u64,
        index_generation: u64,
        mut records: Vec<SpatialBoundsRecord>,
    ) -> Result<Self, SpatialIndexError> {
        if index_generation == 0 {
            return Err(SpatialIndexError::InvalidIndexGeneration);
        }

        for record in &records {
            if record.entity_id.trim().is_empty() || record.entity_id.trim() != record.entity_id {
                return Err(SpatialIndexError::EmptyEntityId);
            }
            if record.entity_id.len() > 256 {
                return Err(SpatialIndexError::EntityIdTooLong);
            }
            if !is_stable_spatial_id(&record.entity_id) {
                return Err(SpatialIndexError::InvalidEntityId);
            }
        }

        records.sort_by(|left, right| left.entity_id.cmp(&right.entity_id));
        if records
            .windows(2)
            .any(|pair| pair[0].entity_id == pair[1].entity_id)
        {
            return Err(SpatialIndexError::DuplicateEntityId);
        }

        Ok(Self {
            scene_revision,
            index_generation,
            records,
        })
    }

    pub const fn scene_revision(&self) -> u64 {
        self.scene_revision
    }

    pub const fn index_generation(&self) -> u64 {
        self.index_generation
    }

    pub fn len(&self) -> usize {
        self.records.len()
    }

    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    /// Return intersecting entities only when the caller's expected scene
    /// revision matches this snapshot. Results are deterministic by entity ID.
    pub fn query_aabb(
        &self,
        expected_scene_revision: u64,
        query: SpatialAabb,
    ) -> Option<Vec<&SpatialBoundsRecord>> {
        if expected_scene_revision != self.scene_revision {
            return None;
        }
        Some(
            self.records
                .iter()
                .filter(|record| record.bounds.intersects(query))
                .collect(),
        )
    }

    /// Return bounds intersecting a view frustum, ordered by stable entity ID.
    pub fn query_frustum(
        &self,
        expected_scene_revision: u64,
        frustum: SpatialFrustum,
    ) -> Option<Vec<&SpatialBoundsRecord>> {
        if expected_scene_revision != self.scene_revision {
            return None;
        }
        Some(
            self.records
                .iter()
                .filter(|record| frustum.intersects_aabb(record.bounds))
                .collect(),
        )
    }

    /// Return ray-intersected bounds, ordered by entry distance then stable ID.
    pub fn query_ray(
        &self,
        expected_scene_revision: u64,
        ray: SpatialRay,
        max_distance: f64,
    ) -> Option<Vec<(&SpatialBoundsRecord, f64)>> {
        if expected_scene_revision != self.scene_revision
            || !max_distance.is_finite()
            || max_distance < 0.0
        {
            return None;
        }
        let mut hits: Vec<_> = self
            .records
            .iter()
            .filter_map(|record| {
                record
                    .bounds
                    .ray_entry_distance(ray, max_distance)
                    .map(|distance| (record, distance))
            })
            .collect();
        hits.sort_by(|left, right| {
            left.1
                .total_cmp(&right.1)
                .then_with(|| left.0.entity_id.cmp(&right.0.entity_id))
        });
        Some(hits)
    }

    /// Resolve one stable entity ID in this snapshot.
    pub fn get(&self, entity_id: &str) -> Option<&SpatialBoundsRecord> {
        self.records
            .binary_search_by(|record| record.entity_id.as_str().cmp(entity_id))
            .ok()
            .map(|index| &self.records[index])
    }
}

/// Publication errors for complete immutable spatial generations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpatialSnapshotPublishError {
    /// A candidate generation must strictly advance the published generation.
    NonIncreasingGeneration,
    /// Published generations belong to exactly one scene identity.
    SceneIdentityMismatch,
    /// A candidate may not regress the source scene revision.
    RegressedSceneRevision,
    /// The publisher lock was poisoned by a panic while holding it.
    Poisoned,
}

/// Median-split BVH over stable-ID bounds, built as an immutable generation.

#[derive(Debug, Clone, PartialEq)]
struct SpatialBvhNode {
    bounds: SpatialAabb,
    left: Option<usize>,
    right: Option<usize>,
    start: usize,
    end: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SpatialBvhSnapshot {
    scene_id: Option<String>,
    scene_revision: u64,
    index_generation: u64,
    records: Vec<SpatialBoundsRecord>,
    order: Vec<usize>,
    nodes: Vec<SpatialBvhNode>,
}

impl SpatialBvhSnapshot {
    const LEAF_SIZE: usize = 8;

    pub fn new(
        scene_revision: u64,
        index_generation: u64,
        records: Vec<SpatialBoundsRecord>,
    ) -> Result<Self, SpatialIndexError> {
        Self::new_scoped(None, scene_revision, index_generation, records)
    }

    /// Build a snapshot bound to one stable scene identity. Scoped snapshots
    /// cannot be published over another scene's generation.
    pub fn new_for_scene(
        scene_id: impl Into<String>,
        scene_revision: u64,
        index_generation: u64,
        records: Vec<SpatialBoundsRecord>,
    ) -> Result<Self, SpatialIndexError> {
        let scene_id = scene_id.into();
        if scene_id.trim().is_empty() || scene_id.trim() != scene_id {
            return Err(SpatialIndexError::EmptySceneId);
        }
        if scene_id.len() > 256 {
            return Err(SpatialIndexError::SceneIdTooLong);
        }
        if !is_stable_spatial_id(&scene_id) {
            return Err(SpatialIndexError::InvalidSceneId);
        }
        Self::new_scoped(Some(scene_id), scene_revision, index_generation, records)
    }

    fn new_scoped(
        scene_id: Option<String>,
        scene_revision: u64,
        index_generation: u64,
        records: Vec<SpatialBoundsRecord>,
    ) -> Result<Self, SpatialIndexError> {
        let linear = SpatialIndexSnapshot::new(scene_revision, index_generation, records)?;
        let records = linear.records;
        let mut snapshot = Self {
            scene_id,
            scene_revision,
            index_generation,
            order: (0..records.len()).collect(),
            records,
            nodes: Vec::new(),
        };
        if !snapshot.records.is_empty() {
            let count = snapshot.records.len();
            Self::build_node(
                &snapshot.records,
                &mut snapshot.order,
                &mut snapshot.nodes,
                0,
                count,
            );
        }
        Ok(snapshot)
    }

    fn build_node(
        records: &[SpatialBoundsRecord],
        order: &mut [usize],
        nodes: &mut Vec<SpatialBvhNode>,
        start: usize,
        end: usize,
    ) -> usize {
        let mut node_bounds = records[order[start]].bounds;
        for index in order[start + 1..end].iter().copied() {
            node_bounds = node_bounds.union(records[index].bounds);
        }
        let node_index = nodes.len();
        nodes.push(SpatialBvhNode {
            bounds: node_bounds,
            left: None,
            right: None,
            start,
            end,
        });
        if end - start <= Self::LEAF_SIZE {
            return node_index;
        }

        let min = node_bounds.min;
        let max = node_bounds.max;
        let extents = [max.x - min.x, max.y - min.y, max.z - min.z];
        let axis = if extents[0] >= extents[1] && extents[0] >= extents[2] {
            0
        } else if extents[1] >= extents[2] {
            1
        } else {
            2
        };
        let center = |bounds: SpatialAabb| {
            let low = [bounds.min.x, bounds.min.y, bounds.min.z][axis];
            let high = [bounds.max.x, bounds.max.y, bounds.max.z][axis];
            (low + high) * 0.5
        };
        order[start..end].sort_by(|left, right| {
            center(records[*left].bounds)
                .total_cmp(&center(records[*right].bounds))
                .then_with(|| records[*left].entity_id.cmp(&records[*right].entity_id))
        });
        let middle = start + (end - start) / 2;
        let left = Self::build_node(records, order, nodes, start, middle);
        let right = Self::build_node(records, order, nodes, middle, end);
        nodes[node_index].left = Some(left);
        nodes[node_index].right = Some(right);
        node_index
    }

    pub fn scene_id(&self) -> Option<&str> {
        self.scene_id.as_deref()
    }

    pub const fn scene_revision(&self) -> u64 {
        self.scene_revision
    }

    pub const fn index_generation(&self) -> u64 {
        self.index_generation
    }

    pub fn len(&self) -> usize {
        self.records.len()
    }

    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// Query only when both stable scene identity and revision match.
    pub fn query_aabb_for_scene(
        &self,
        expected_scene_id: &str,
        expected_scene_revision: u64,
        query: SpatialAabb,
    ) -> Option<Vec<&SpatialBoundsRecord>> {
        if self.scene_id.as_deref() != Some(expected_scene_id) {
            return None;
        }
        self.query_aabb(expected_scene_revision, query)
    }

    /// Query only when both stable scene identity and revision match.
    pub fn query_frustum_for_scene(
        &self,
        expected_scene_id: &str,
        expected_scene_revision: u64,
        frustum: SpatialFrustum,
    ) -> Option<Vec<&SpatialBoundsRecord>> {
        if self.scene_id.as_deref() != Some(expected_scene_id) {
            return None;
        }
        self.query_frustum(expected_scene_revision, frustum)
    }

    /// Query only when both stable scene identity and revision match.
    pub fn query_ray_for_scene(
        &self,
        expected_scene_id: &str,
        expected_scene_revision: u64,
        ray: SpatialRay,
        max_distance: f64,
    ) -> Option<Vec<(&SpatialBoundsRecord, f64)>> {
        if self.scene_id.as_deref() != Some(expected_scene_id) {
            return None;
        }
        self.query_ray(expected_scene_revision, ray, max_distance)
    }

    pub fn query_aabb(
        &self,
        expected_scene_revision: u64,
        query: SpatialAabb,
    ) -> Option<Vec<&SpatialBoundsRecord>> {
        if expected_scene_revision != self.scene_revision {
            return None;
        }
        let mut hits = Vec::new();
        let mut stack = Vec::new();
        if !self.nodes.is_empty() {
            stack.push(0);
        }
        while let Some(index) = stack.pop() {
            let node = &self.nodes[index];
            if !node.bounds.intersects(query) {
                continue;
            }
            if let (Some(left), Some(right)) = (node.left, node.right) {
                stack.push(right);
                stack.push(left);
            } else {
                hits.extend(
                    self.order[node.start..node.end]
                        .iter()
                        .filter_map(|record_index| {
                            let record = &self.records[*record_index];
                            record.bounds.intersects(query).then_some(record)
                        }),
                );
            }
        }
        hits.sort_by(|left, right| left.entity_id.cmp(&right.entity_id));
        Some(hits)
    }

    pub fn query_frustum(
        &self,
        expected_scene_revision: u64,
        frustum: SpatialFrustum,
    ) -> Option<Vec<&SpatialBoundsRecord>> {
        if expected_scene_revision != self.scene_revision {
            return None;
        }
        let mut hits = Vec::new();
        let mut stack = Vec::new();
        if !self.nodes.is_empty() {
            stack.push(0);
        }
        while let Some(index) = stack.pop() {
            let node = &self.nodes[index];
            if !frustum.intersects_aabb(node.bounds) {
                continue;
            }
            if let (Some(left), Some(right)) = (node.left, node.right) {
                stack.push(right);
                stack.push(left);
            } else {
                hits.extend(
                    self.order[node.start..node.end]
                        .iter()
                        .filter_map(|record_index| {
                            let record = &self.records[*record_index];
                            frustum.intersects_aabb(record.bounds).then_some(record)
                        }),
                );
            }
        }
        hits.sort_by(|left, right| left.entity_id.cmp(&right.entity_id));
        Some(hits)
    }

    pub fn query_ray(
        &self,
        expected_scene_revision: u64,
        ray: SpatialRay,
        max_distance: f64,
    ) -> Option<Vec<(&SpatialBoundsRecord, f64)>> {
        if expected_scene_revision != self.scene_revision
            || !max_distance.is_finite()
            || max_distance < 0.0
        {
            return None;
        }
        let mut hits = Vec::new();
        let mut stack = Vec::new();
        if !self.nodes.is_empty() {
            stack.push(0);
        }
        while let Some(index) = stack.pop() {
            let node = &self.nodes[index];
            if node.bounds.ray_entry_distance(ray, max_distance).is_none() {
                continue;
            }
            if let (Some(left), Some(right)) = (node.left, node.right) {
                stack.push(right);
                stack.push(left);
            } else {
                hits.extend(
                    self.order[node.start..node.end]
                        .iter()
                        .filter_map(|record_index| {
                            let record = &self.records[*record_index];
                            record
                                .bounds
                                .ray_entry_distance(ray, max_distance)
                                .map(|distance| (record, distance))
                        }),
                );
            }
        }
        hits.sort_by(|left, right| {
            left.1
                .total_cmp(&right.1)
                .then_with(|| left.0.entity_id.cmp(&right.0.entity_id))
        });
        Some(hits)
    }
}

/// Bounded background builder errors. Queue submission never waits for capacity.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpatialBvhBuildError {
    InvalidQueueCapacity,
    QueueFull,
    WorkerStopped,
    InvalidSnapshot(SpatialIndexError),
    Publication(SpatialSnapshotPublishError),
}

struct SpatialBvhBuildRequest {
    scene_id: Option<String>,
    scene_revision: u64,
    index_generation: u64,
    records: Vec<SpatialBoundsRecord>,
    reply: SyncSender<Result<Arc<SpatialBvhSnapshot>, SpatialBvhBuildError>>,
}

/// Bounded worker that builds complete BVH generations away from compositor
/// input/frame paths, then atomically publishes the finished snapshot.
///
/// submit() is non-blocking and rejects overload rather than stalling the
/// caller. The worker owns the build; readers acquire immutable Arc snapshots.
pub(super) type SpatialBuildGate = Arc<(Mutex<(bool, bool)>, Condvar)>;

pub struct SpatialBvhBuildWorker {
    sender: Option<SyncSender<SpatialBvhBuildRequest>>,
    publisher: Arc<SpatialSnapshotPublisher<SpatialBvhSnapshot>>,
    join: Option<JoinHandle<()>>,
}

impl SpatialBvhBuildWorker {
    pub fn new(queue_capacity: usize) -> Result<Self, SpatialBvhBuildError> {
        Self::new_inner(queue_capacity, None)
    }

    #[cfg(test)]
    pub(super) fn new_with_gate(
        queue_capacity: usize,
        gate: SpatialBuildGate,
    ) -> Result<Self, SpatialBvhBuildError> {
        Self::new_inner(queue_capacity, Some(gate))
    }

    fn new_inner(
        queue_capacity: usize,
        gate: Option<SpatialBuildGate>,
    ) -> Result<Self, SpatialBvhBuildError> {
        if queue_capacity == 0 {
            return Err(SpatialBvhBuildError::InvalidQueueCapacity);
        }
        let (sender, receiver) = mpsc::sync_channel::<SpatialBvhBuildRequest>(queue_capacity);
        let publisher = Arc::new(SpatialSnapshotPublisher::<SpatialBvhSnapshot>::new());
        let worker_publisher = Arc::clone(&publisher);
        let join = thread::Builder::new()
            .name("orrery-spatial-bvh-builder".to_owned())
            .spawn(move || Self::run(receiver, worker_publisher, gate))
            .map_err(|_| SpatialBvhBuildError::WorkerStopped)?;
        Ok(Self {
            sender: Some(sender),
            publisher,
            join: Some(join),
        })
    }

    fn run(
        receiver: Receiver<SpatialBvhBuildRequest>,
        publisher: Arc<SpatialSnapshotPublisher<SpatialBvhSnapshot>>,
        gate: Option<SpatialBuildGate>,
    ) {
        while let Ok(request) = receiver.recv() {
            if let Some(gate) = &gate {
                let (state, changed) = &**gate;
                let mut state = state.lock().expect("test build gate lock");
                state.0 = true;
                changed.notify_all();
                while !state.1 {
                    state = changed.wait(state).expect("test build gate wait");
                }
            }
            let snapshot = match request.scene_id {
                Some(scene_id) => SpatialBvhSnapshot::new_for_scene(
                    scene_id,
                    request.scene_revision,
                    request.index_generation,
                    request.records,
                ),
                None => SpatialBvhSnapshot::new(
                    request.scene_revision,
                    request.index_generation,
                    request.records,
                ),
            };
            let result = snapshot
                .map_err(SpatialBvhBuildError::InvalidSnapshot)
                .and_then(|candidate| {
                    publisher
                        .publish(candidate)
                        .map_err(SpatialBvhBuildError::Publication)
                });
            let _ = request.reply.send(result);
        }
    }

    /// Admit a validated scene-scoped request without blocking the caller.
    pub fn submit_request(
        &self,
        request: SpatialSceneIndexBuildRequest,
    ) -> Result<Receiver<Result<Arc<SpatialBvhSnapshot>, SpatialBvhBuildError>>, SpatialBvhBuildError>
    {
        let (scene_id, scene_revision, index_generation, records) = request.into_worker_parts();
        self.submit_for_scene(Some(scene_id), scene_revision, index_generation, records)
    }

    pub fn submit(
        &self,
        scene_revision: u64,
        index_generation: u64,
        records: Vec<SpatialBoundsRecord>,
    ) -> Result<Receiver<Result<Arc<SpatialBvhSnapshot>, SpatialBvhBuildError>>, SpatialBvhBuildError>
    {
        self.submit_for_scene(None, scene_revision, index_generation, records)
    }

    /// Submit a generation bound to one scene identity.
    pub fn submit_for_scene(
        &self,
        scene_id: Option<String>,
        scene_revision: u64,
        index_generation: u64,
        records: Vec<SpatialBoundsRecord>,
    ) -> Result<Receiver<Result<Arc<SpatialBvhSnapshot>, SpatialBvhBuildError>>, SpatialBvhBuildError>
    {
        let sender = self
            .sender
            .as_ref()
            .ok_or(SpatialBvhBuildError::WorkerStopped)?;
        let (reply, response) = mpsc::sync_channel(1);
        let request = SpatialBvhBuildRequest {
            scene_id,
            scene_revision,
            index_generation,
            records,
            reply,
        };
        match sender.try_send(request) {
            Ok(()) => Ok(response),
            Err(TrySendError::Full(_)) => Err(SpatialBvhBuildError::QueueFull),
            Err(TrySendError::Disconnected(_)) => Err(SpatialBvhBuildError::WorkerStopped),
        }
    }

    pub fn published(
        &self,
    ) -> Result<Option<Arc<SpatialBvhSnapshot>>, SpatialSnapshotPublishError> {
        self.publisher.load()
    }
}

impl Drop for SpatialBvhBuildWorker {
    fn drop(&mut self) {
        self.sender.take();
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}

/// Metadata required by the atomic spatial-generation publisher.
pub trait SpatialSnapshotMetadata {
    fn scene_id(&self) -> Option<&str> {
        None
    }
    fn scene_revision(&self) -> u64;
    fn index_generation(&self) -> u64;
}

impl SpatialSnapshotMetadata for SpatialIndexSnapshot {
    fn scene_revision(&self) -> u64 {
        self.scene_revision
    }

    fn index_generation(&self) -> u64 {
        self.index_generation
    }
}

impl SpatialSnapshotMetadata for SpatialBvhSnapshot {
    fn scene_id(&self) -> Option<&str> {
        self.scene_id()
    }

    fn scene_revision(&self) -> u64 {
        self.scene_revision
    }

    fn index_generation(&self) -> u64 {
        self.index_generation
    }
}

/// Thread-safe publication point for immutable, fully-built spatial snapshots.
///
/// Build the selected representation (linear oracle or BVH candidate) before
/// publish(). Readers clone one Arc under a short read lock and then query
/// without holding the publication lock. The store never exposes partial data.
#[derive(Debug, Default)]
pub struct SpatialSnapshotPublisher<T = SpatialIndexSnapshot> {
    current: RwLock<Option<Arc<T>>>,
}

impl<T: SpatialSnapshotMetadata> SpatialSnapshotPublisher<T> {
    pub fn new() -> Self {
        Self {
            current: RwLock::new(None),
        }
    }

    pub fn load(&self) -> Result<Option<Arc<T>>, SpatialSnapshotPublishError> {
        self.current
            .read()
            .map(|guard| guard.as_ref().map(Arc::clone))
            .map_err(|_| SpatialSnapshotPublishError::Poisoned)
    }

    pub fn publish(&self, candidate: T) -> Result<Arc<T>, SpatialSnapshotPublishError> {
        let mut guard = self
            .current
            .write()
            .map_err(|_| SpatialSnapshotPublishError::Poisoned)?;
        if let Some(current) = guard.as_ref() {
            if candidate.scene_id() != current.scene_id() {
                return Err(SpatialSnapshotPublishError::SceneIdentityMismatch);
            }
            if candidate.index_generation() <= current.index_generation() {
                return Err(SpatialSnapshotPublishError::NonIncreasingGeneration);
            }
            if candidate.scene_revision() < current.scene_revision() {
                return Err(SpatialSnapshotPublishError::RegressedSceneRevision);
            }
        }
        let candidate = Arc::new(candidate);
        *guard = Some(Arc::clone(&candidate));
        Ok(candidate)
    }
}

#[cfg(test)]
mod tests {
    use super::{SpatialRay, SurfacePlane, Vec3};

    fn bounds(min: Vec3, max: Vec3) -> super::SpatialAabb {
        super::SpatialAabb::new(min, max).expect("valid bounds")
    }

    #[test]
    fn scene_scoped_snapshots_reject_cross_scene_publication() {
        use super::{SpatialBoundsRecord, SpatialSnapshotPublishError, SpatialSnapshotPublisher};
        let record = SpatialBoundsRecord {
            entity_id: "entity-1".into(),
            bounds: bounds(Vec3::ZERO, Vec3::new(1.0, 1.0, 1.0)),
        };
        let publisher = SpatialSnapshotPublisher::<super::SpatialBvhSnapshot>::new();
        let first =
            super::SpatialBvhSnapshot::new_for_scene("scene-alpha", 10, 1, vec![record.clone()])
                .unwrap();
        publisher.publish(first).unwrap();
        let other_scene =
            super::SpatialBvhSnapshot::new_for_scene("scene-beta", 1, 2, vec![record.clone()])
                .unwrap();
        assert_eq!(
            publisher.publish(other_scene).unwrap_err(),
            SpatialSnapshotPublishError::SceneIdentityMismatch,
        );
        let same_scene =
            super::SpatialBvhSnapshot::new_for_scene("scene-alpha", 11, 2, vec![record]).unwrap();
        assert_eq!(
            publisher.publish(same_scene).unwrap().scene_id(),
            Some("scene-alpha")
        );
    }

    #[test]
    fn scene_scoped_queries_reject_identity_mismatch_even_at_same_revision() {
        use super::{SpatialBoundsRecord, SpatialBvhSnapshot};
        let snapshot = SpatialBvhSnapshot::new_for_scene(
            "scene-a",
            5,
            1,
            vec![SpatialBoundsRecord {
                entity_id: "entity-a".into(),
                bounds: bounds(Vec3::ZERO, Vec3::new(1.0, 1.0, 1.0)),
            }],
        )
        .unwrap();
        let query = bounds(Vec3::ZERO, Vec3::new(1.0, 1.0, 1.0));
        assert_eq!(
            snapshot
                .query_aabb_for_scene("scene-a", 5, query)
                .unwrap()
                .len(),
            1
        );
        assert!(snapshot.query_aabb_for_scene("scene-b", 5, query).is_none());
        assert!(snapshot.query_aabb_for_scene("scene-a", 6, query).is_none());
    }

    #[test]
    fn native_build_request_validates_and_converts_wire_bounds() {
        use super::{
            SpatialIndexError, SpatialSceneIndexBuildRecord, SpatialSceneIndexBuildRequest,
        };
        let request = SpatialSceneIndexBuildRequest::new(
            "scene-wire",
            12,
            4,
            vec![SpatialSceneIndexBuildRecord {
                entity_id: "window-1".into(),
                min: [0.0, 0.0, 0.0],
                max: [1.2, 0.8, 0.01],
            }],
        )
        .unwrap();
        assert_eq!(request.scene_id(), "scene-wire");
        assert_eq!(request.scene_revision(), 12);
        assert_eq!(request.index_generation(), 4);
        assert_eq!(request.len(), 1);
        assert_eq!(
            SpatialSceneIndexBuildRequest::new(
                "scene-wire",
                12,
                4,
                vec![
                    SpatialSceneIndexBuildRecord {
                        entity_id: "duplicate".into(),
                        min: [0.0; 3],
                        max: [1.0; 3],
                    },
                    SpatialSceneIndexBuildRecord {
                        entity_id: "duplicate".into(),
                        min: [0.0; 3],
                        max: [1.0; 3],
                    },
                ],
            )
            .unwrap_err(),
            SpatialIndexError::DuplicateEntityId,
        );
        assert_eq!(
            SpatialSceneIndexBuildRequest::new(
                "scene-wire",
                12,
                4,
                vec![SpatialSceneIndexBuildRecord {
                    entity_id: "bad-bounds".into(),
                    min: [2.0, 0.0, 0.0],
                    max: [1.0, 1.0, 1.0],
                }],
            )
            .unwrap_err(),
            SpatialIndexError::InvalidBuildRequestBounds,
        );
        assert_eq!(
            SpatialSceneIndexBuildRequest::new("scene-wire", 12, 0, vec![]).unwrap_err(),
            SpatialIndexError::InvalidIndexGeneration,
        );
        assert_eq!(
            SpatialSceneIndexBuildRequest::new("scene/invalid", 12, 1, vec![]).unwrap_err(),
            SpatialIndexError::InvalidSceneId,
        );
        assert_eq!(
            SpatialSceneIndexBuildRequest::new(
                "scene-wire",
                12,
                1,
                vec![SpatialSceneIndexBuildRecord {
                    entity_id: "entity with spaces".into(),
                    min: [0.0; 3],
                    max: [1.0; 3],
                }],
            )
            .unwrap_err(),
            SpatialIndexError::InvalidEntityId,
        );
    }

    #[test]
    fn bounded_worker_queue_rejects_overload_deterministically() {
        use super::{
            SpatialBvhBuildError, SpatialBvhBuildWorker, SpatialSceneIndexBuildRecord,
            SpatialSceneIndexBuildRequest,
        };
        use std::sync::{Arc, Condvar, Mutex};
        use std::time::Duration;

        const QUEUE_CAPACITY: u64 = 4;
        let gate = Arc::new((Mutex::new((false, false)), Condvar::new()));
        let worker =
            SpatialBvhBuildWorker::new_with_gate(QUEUE_CAPACITY as usize, Arc::clone(&gate))
                .unwrap();
        let make_request = |generation| {
            SpatialSceneIndexBuildRequest::new(
                "scene-backpressure",
                generation,
                generation,
                vec![SpatialSceneIndexBuildRecord {
                    entity_id: format!("entity-{generation}"),
                    min: [0.0, 0.0, 0.0],
                    max: [1.0, 1.0, 1.0],
                }],
            )
            .unwrap()
        };

        let active = worker.submit_request(make_request(1)).unwrap();
        {
            let (state, changed) = &*gate;
            let mut state = state.lock().unwrap();
            while !state.0 {
                state = changed.wait(state).unwrap();
            }
        }

        // The gate proves generation 1 is active and cannot leave the worker.
        // Exactly four further requests must fit in the bounded sync_channel.
        let queued = (2..=QUEUE_CAPACITY + 1)
            .map(|generation| worker.submit_request(make_request(generation)).unwrap())
            .collect::<Vec<_>>();
        let overloaded_result = worker.submit_request(make_request(QUEUE_CAPACITY + 2));

        // Always release the worker before asserting, so a failed admission
        // assertion cannot strand the test thread in worker destruction.
        {
            let (state, changed) = &*gate;
            let mut state = state.lock().unwrap();
            state.1 = true;
            changed.notify_all();
        }

        assert!(matches!(
            overloaded_result,
            Err(SpatialBvhBuildError::QueueFull),
        ));
        assert_eq!(
            active
                .recv_timeout(Duration::from_secs(5))
                .unwrap()
                .unwrap()
                .index_generation(),
            1,
        );
        for (offset, completion) in queued.into_iter().enumerate() {
            assert_eq!(
                completion
                    .recv_timeout(Duration::from_secs(5))
                    .unwrap()
                    .unwrap()
                    .index_generation(),
                offset as u64 + 2,
            );
        }
    }

    #[test]
    fn worker_accepts_validated_native_build_request() {
        use super::{
            SpatialBvhBuildWorker, SpatialSceneIndexBuildRecord, SpatialSceneIndexBuildRequest,
        };
        use std::time::Duration;
        let worker = SpatialBvhBuildWorker::new(1).unwrap();
        let request = SpatialSceneIndexBuildRequest::new(
            "scene-native",
            3,
            1,
            vec![SpatialSceneIndexBuildRecord {
                entity_id: "entity-native".into(),
                min: [0.0, 0.0, 0.0],
                max: [1.0, 1.0, 1.0],
            }],
        )
        .unwrap();
        let response = worker.submit_request(request).unwrap();
        let snapshot = response
            .recv_timeout(Duration::from_secs(5))
            .unwrap()
            .unwrap();
        assert_eq!(snapshot.scene_id(), Some("scene-native"));
        assert_eq!(snapshot.scene_revision(), 3);
        assert_eq!(snapshot.index_generation(), 1);
        assert_eq!(snapshot.len(), 1);
    }

    #[test]
    fn scene_scoped_snapshot_rejects_invalid_identity() {
        assert_eq!(
            super::SpatialBvhSnapshot::new_for_scene(" ", 1, 1, vec![]).unwrap_err(),
            super::SpatialIndexError::EmptySceneId,
        );
        assert_eq!(
            super::SpatialBvhSnapshot::new_for_scene("x".repeat(257), 1, 1, vec![]).unwrap_err(),
            super::SpatialIndexError::SceneIdTooLong,
        );
    }

    #[test]
    fn aabb_intersection_is_inclusive_and_rejects_disjoint_bounds() {
        let left = bounds(Vec3::ZERO, Vec3::new(1.0, 1.0, 1.0));
        let touching = bounds(Vec3::new(1.0, 0.0, 0.0), Vec3::new(2.0, 1.0, 1.0));
        let separate = bounds(Vec3::new(1.01, 0.0, 0.0), Vec3::new(2.0, 1.0, 1.0));
        assert!(left.intersects(touching));
        assert!(!left.intersects(separate));
    }

    #[test]
    fn aabb_rejects_non_finite_or_inverted_bounds() {
        assert!(super::SpatialAabb::new(Vec3::ZERO, Vec3::new(f64::INFINITY, 1.0, 1.0)).is_none());
        assert!(
            super::SpatialAabb::new(Vec3::new(2.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)).is_none()
        );
    }

    #[test]
    fn spatial_snapshot_queries_are_revision_checked_and_deterministic() {
        let snapshot = super::SpatialIndexSnapshot::new(
            7,
            3,
            vec![
                super::SpatialBoundsRecord {
                    entity_id: "window-b".into(),
                    bounds: bounds(Vec3::ZERO, Vec3::new(2.0, 2.0, 2.0)),
                },
                super::SpatialBoundsRecord {
                    entity_id: "window-a".into(),
                    bounds: bounds(Vec3::new(1.0, 1.0, 1.0), Vec3::new(3.0, 3.0, 3.0)),
                },
                super::SpatialBoundsRecord {
                    entity_id: "window-c".into(),
                    bounds: bounds(Vec3::new(5.0, 5.0, 5.0), Vec3::new(6.0, 6.0, 6.0)),
                },
            ],
        )
        .expect("valid snapshot");
        let query = bounds(Vec3::new(1.5, 1.5, 1.5), Vec3::new(2.5, 2.5, 2.5));
        let hits = snapshot.query_aabb(7, query).expect("matching revision");
        assert_eq!(
            hits.iter()
                .map(|record| record.entity_id.as_str())
                .collect::<Vec<_>>(),
            vec!["window-a", "window-b"]
        );
        assert!(snapshot.query_aabb(8, query).is_none());
        assert_eq!(snapshot.scene_revision(), 7);
        assert_eq!(snapshot.index_generation(), 3);
    }

    #[test]
    fn spatial_snapshot_rejects_invalid_identity_and_duplicate_ids() {
        use super::SpatialIndexError as Error;
        use super::{SpatialBoundsRecord, SpatialIndexSnapshot};
        let unit = bounds(Vec3::ZERO, Vec3::new(1.0, 1.0, 1.0));
        let record = |entity_id: &str| SpatialBoundsRecord {
            entity_id: entity_id.into(),
            bounds: unit,
        };
        assert_eq!(
            SpatialIndexSnapshot::new(1, 0, vec![]).unwrap_err(),
            Error::InvalidIndexGeneration
        );
        assert_eq!(
            SpatialIndexSnapshot::new(1, 1, vec![record("  ")]).unwrap_err(),
            Error::EmptyEntityId
        );
        assert_eq!(
            SpatialIndexSnapshot::new(1, 1, vec![record(" padded ")]).unwrap_err(),
            Error::EmptyEntityId
        );
        assert_eq!(
            SpatialIndexSnapshot::new(1, 1, vec![record("same"), record("same")]).unwrap_err(),
            Error::DuplicateEntityId
        );
        assert_eq!(
            SpatialIndexSnapshot::new(1, 1, vec![record(&"x".repeat(257))]).unwrap_err(),
            Error::EntityIdTooLong
        );
    }

    #[test]
    fn point_snapshot_returns_nearest_points_with_stable_ties_and_limit() {
        use super::{SpatialPointRecord, SpatialPointSnapshot};
        let snapshot = SpatialPointSnapshot::new(
            12,
            4,
            vec![
                SpatialPointRecord::new("landmark-b", Vec3::new(1.0, 0.0, 0.0)).unwrap(),
                SpatialPointRecord::new("landmark-c", Vec3::new(4.0, 0.0, 0.0)).unwrap(),
                SpatialPointRecord::new("landmark-a", Vec3::new(-1.0, 0.0, 0.0)).unwrap(),
            ],
        )
        .unwrap();
        let hits = snapshot.nearest(12, Vec3::ZERO, 2.0, 2).unwrap();
        assert_eq!(
            hits.iter()
                .map(|(record, _)| record.entity_id())
                .collect::<Vec<_>>(),
            vec!["landmark-a", "landmark-b"]
        );
        assert_eq!(hits[0].1, 1.0);
        assert!(snapshot.nearest(13, Vec3::ZERO, 2.0, 2).is_none());
    }

    #[test]
    fn point_snapshot_rejects_invalid_points_and_query_parameters() {
        use super::{SpatialPointRecord, SpatialPointSnapshot};
        assert!(SpatialPointRecord::new("bad", Vec3::new(f64::NAN, 0.0, 0.0)).is_none());
        assert!(SpatialPointRecord::new(" padded ", Vec3::ZERO).is_none());
        let snapshot = SpatialPointSnapshot::new(
            1,
            1,
            vec![SpatialPointRecord::new("origin", Vec3::ZERO).unwrap()],
        )
        .unwrap();
        assert!(snapshot.nearest(1, Vec3::ZERO, -1.0, 1).is_none());
        assert!(snapshot.nearest(1, Vec3::ZERO, f64::INFINITY, 1).is_none());
        assert_eq!(snapshot.nearest(1, Vec3::ZERO, 0.0, 0).unwrap().len(), 0);
    }

    #[test]
    fn frustum_query_rejects_outside_bounds_and_checks_scene_revision() {
        use super::{FrustumPlane, SpatialFrustum};
        let frustum = SpatialFrustum::new([
            FrustumPlane::new(Vec3::new(1.0, 0.0, 0.0), 2.0).unwrap(),
            FrustumPlane::new(Vec3::new(-1.0, 0.0, 0.0), 2.0).unwrap(),
            FrustumPlane::new(Vec3::new(0.0, 1.0, 0.0), 2.0).unwrap(),
            FrustumPlane::new(Vec3::new(0.0, -1.0, 0.0), 2.0).unwrap(),
            FrustumPlane::new(Vec3::new(0.0, 0.0, 1.0), 2.0).unwrap(),
            FrustumPlane::new(Vec3::new(0.0, 0.0, -1.0), 2.0).unwrap(),
        ]);
        let snapshot = super::SpatialIndexSnapshot::new(
            9,
            1,
            vec![
                super::SpatialBoundsRecord {
                    entity_id: "inside".into(),
                    bounds: bounds(Vec3::new(-0.5, -0.5, -0.5), Vec3::new(0.5, 0.5, 0.5)),
                },
                super::SpatialBoundsRecord {
                    entity_id: "outside".into(),
                    bounds: bounds(Vec3::new(3.0, 3.0, 3.0), Vec3::new(4.0, 4.0, 4.0)),
                },
            ],
        )
        .unwrap();
        let hits = snapshot.query_frustum(9, frustum).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].entity_id, "inside");
        assert!(snapshot.query_frustum(10, frustum).is_none());
    }

    #[test]
    fn frustum_plane_rejects_degenerate_and_non_finite_inputs() {
        use super::FrustumPlane;
        assert!(FrustumPlane::new(Vec3::ZERO, 1.0).is_none());
        assert!(FrustumPlane::new(Vec3::new(1.0, 0.0, 0.0), f64::NAN).is_none());
    }

    #[test]
    fn ray_query_returns_nearest_bounds_in_deterministic_order() {
        let snapshot = super::SpatialIndexSnapshot::new(
            4,
            2,
            vec![
                super::SpatialBoundsRecord {
                    entity_id: "far".into(),
                    bounds: bounds(Vec3::new(-1.0, -1.0, -6.0), Vec3::new(1.0, 1.0, -5.0)),
                },
                super::SpatialBoundsRecord {
                    entity_id: "near-b".into(),
                    bounds: bounds(Vec3::new(-1.0, -1.0, -3.0), Vec3::new(1.0, 1.0, -2.0)),
                },
                super::SpatialBoundsRecord {
                    entity_id: "near-a".into(),
                    bounds: bounds(Vec3::new(-1.0, -1.0, -3.0), Vec3::new(1.0, 1.0, -2.0)),
                },
            ],
        )
        .expect("valid snapshot");
        let ray = SpatialRay::new(Vec3::ZERO, Vec3::new(0.0, 0.0, -1.0)).unwrap();
        let hits = snapshot.query_ray(4, ray, 10.0).unwrap();
        assert_eq!(
            hits.iter()
                .map(|(record, _)| record.entity_id.as_str())
                .collect::<Vec<_>>(),
            vec!["near-a", "near-b", "far"]
        );
        assert!((hits[0].1 - 2.0).abs() < 1.0e-9);
        assert!(snapshot.query_ray(5, ray, 10.0).is_none());
        assert!(snapshot.query_ray(4, ray, f64::INFINITY).is_none());
    }

    #[test]
    fn ray_aabb_query_handles_parallel_axes_and_inside_origins() {
        let box_bounds = bounds(Vec3::new(-1.0, -1.0, -3.0), Vec3::new(1.0, 1.0, -2.0));
        let parallel_outside =
            SpatialRay::new(Vec3::new(2.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0)).unwrap();
        let inside = SpatialRay::new(Vec3::new(0.0, 0.0, -2.5), Vec3::new(1.0, 0.0, 0.0)).unwrap();
        assert!(box_bounds
            .ray_entry_distance(parallel_outside, 10.0)
            .is_none());
        assert_eq!(box_bounds.ray_entry_distance(inside, 10.0), Some(0.0));
    }

    #[test]
    fn snapshot_lookup_uses_stable_ids_not_insertion_order() {
        let snapshot = super::SpatialIndexSnapshot::new(
            1,
            1,
            vec![
                super::SpatialBoundsRecord {
                    entity_id: "b".into(),
                    bounds: bounds(Vec3::ZERO, Vec3::new(1.0, 1.0, 1.0)),
                },
                super::SpatialBoundsRecord {
                    entity_id: "a".into(),
                    bounds: bounds(Vec3::ZERO, Vec3::new(1.0, 1.0, 1.0)),
                },
            ],
        )
        .expect("valid snapshot");
        assert_eq!(snapshot.get("a").unwrap().entity_id, "a");
        assert!(snapshot.get("missing").is_none());
    }

    fn front_facing_plane() -> SurfacePlane {
        SurfacePlane::new(
            Vec3::ZERO,
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, -1.0, 0.0),
            2.0,
            1.0,
            1200,
            600,
        )
        .expect("valid test plane")
    }

    #[test]
    fn explicit_frame_mapping_produces_calibrated_world_plane() {
        let matrix = [
            0.001, 0.0, 0.0, 0.0, 0.0, -0.001, 0.0, 0.0, 0.0, 0.0, 0.001, 0.0, 2.0, 3.0, 4.0, 1.0,
        ];
        let plane = SurfacePlane::from_frame_mapping(
            "surface-owner-a",
            "surface-owner-a",
            1000.0,
            matrix,
            1600,
            900,
        )
        .expect("valid explicit calibration");
        assert_eq!(plane.origin, Vec3::new(2.0, 3.0, 4.0));
        assert!((plane.width_metres - 1.6).abs() < 1.0e-9);
        assert!((plane.height_metres - 0.9).abs() < 1.0e-9);
        assert_eq!(plane.u_axis, Vec3::new(1.0, 0.0, 0.0));
        assert_eq!(plane.v_axis, Vec3::new(0.0, -1.0, 0.0));
    }

    #[test]
    fn frame_mapping_rejects_wrong_owner_shear_and_scale_mismatch() {
        let identity = [
            0.001, 0.0, 0.0, 0.0, 0.0, -0.001, 0.0, 0.0, 0.0, 0.0, 0.001, 0.0, 0.0, 0.0, 0.0, 1.0,
        ];
        assert!(SurfacePlane::from_frame_mapping(
            "surface-a",
            "surface-b",
            1000.0,
            identity,
            1000,
            500
        )
        .is_none());

        let mut sheared = identity;
        sheared[4] = 0.0001;
        assert!(SurfacePlane::from_frame_mapping(
            "surface-a",
            "surface-a",
            1000.0,
            sheared,
            1000,
            500
        )
        .is_none());

        assert!(SurfacePlane::from_frame_mapping(
            "surface-a",
            "surface-a",
            500.0,
            identity,
            1000,
            500
        )
        .is_none());
    }

    fn candidate(
        target: u8,
        distance: f64,
        stacking_order: i64,
        visible: bool,
        interactive: bool,
        occludes_input: bool,
    ) -> super::SpatialTargetCandidate<u8> {
        super::SpatialTargetCandidate {
            target,
            intersection: super::SpatialIntersection {
                world_position: Vec3::ZERO,
                local_position: Vec3::ZERO,
                distance,
            },
            stacking_order,
            visible,
            interactive,
            occludes_input,
        }
    }

    #[test]
    fn spatial_arbitration_selects_nearest_visible_interactive_target() {
        let candidates = [
            candidate(1, 4.0, 0, true, true, true),
            candidate(2, 2.0, 0, true, true, true),
            candidate(3, 1.0, 0, false, true, true),
        ];
        assert_eq!(
            super::resolve_spatial_target(&candidates).map(|hit| hit.target),
            Some(2)
        );
    }

    #[test]
    fn non_interactive_occluder_blocks_targets_behind_it() {
        let candidates = [
            candidate(1, 1.0, 0, true, false, true),
            candidate(2, 2.0, 0, true, true, true),
        ];
        assert!(super::resolve_spatial_target(&candidates).is_none());
    }

    #[test]
    fn equal_distance_uses_stacking_order_then_stable_target_id() {
        let candidates = [
            candidate(9, 1.0, 2, true, true, true),
            candidate(7, 1.0, 3, true, true, true),
            candidate(5, 1.0, 3, true, true, true),
        ];
        assert_eq!(
            super::resolve_spatial_target(&candidates).map(|hit| hit.target),
            Some(5)
        );
    }

    #[test]
    fn invalid_distances_and_non_occluding_non_interactive_targets_are_ignored() {
        let candidates = [
            candidate(1, f64::NAN, 10, true, true, true),
            candidate(2, -1.0, 10, true, true, true),
            candidate(3, 1.0, 10, true, false, false),
            candidate(4, 2.0, 0, true, true, true),
        ];
        assert_eq!(
            super::resolve_spatial_target(&candidates).map(|hit| hit.target),
            Some(4)
        );
    }

    #[test]
    fn surface_bindings_are_generation_scoped_and_never_reused() {
        let mut first = super::SurfaceBindingRegistry::new(41);
        let first_id = first.register("surface-a").expect("first binding");
        assert_eq!(first.get(first_id), Some(&"surface-a"));
        assert_eq!(
            first_id.to_string(),
            format!("surface-{:032x}-{:032x}", 41, 1)
        );

        assert_eq!(first.remove(first_id), Some("surface-a"));
        assert!(first.get(first_id).is_none());

        let second_id = first.register("surface-b").expect("second binding");
        assert_ne!(first_id, second_id);
        assert_eq!(second_id.sequence(), 2);

        let other_generation = super::SurfaceBindingRegistry::<&str>::new(42);
        assert!(other_generation.get(first_id).is_none());
    }

    #[test]
    fn ray_hits_surface_and_maps_to_top_left_logical_coordinates() {
        let ray = SpatialRay::new(Vec3::new(1.0, -0.5, 3.0), Vec3::new(0.0, 0.0, -4.0))
            .expect("valid ray");
        let hit = front_facing_plane().intersect(ray).expect("ray should hit");
        assert!((hit.distance - 3.0).abs() < 1.0e-9);
        assert!((hit.logical_x - 600.0).abs() < 1.0e-9);
        assert!((hit.logical_y - 300.0).abs() < 1.0e-9);
        assert!((hit.u - 0.5).abs() < 1.0e-9);
        assert!((hit.v - 0.5).abs() < 1.0e-9);
    }

    #[test]
    fn surface_edges_are_inclusive_and_clamped() {
        let ray = SpatialRay::new(Vec3::new(2.0, -1.0, 1.0), Vec3::new(0.0, 0.0, -1.0))
            .expect("valid ray");
        let hit = front_facing_plane()
            .intersect(ray)
            .expect("bottom-right edge should hit");
        assert_eq!((hit.logical_x, hit.logical_y), (1200.0, 600.0));
    }

    #[test]
    fn parallel_behind_and_out_of_bounds_rays_do_not_hit() {
        let plane = front_facing_plane();
        let parallel = SpatialRay::new(Vec3::new(1.0, -0.5, 1.0), Vec3::new(1.0, 0.0, 0.0))
            .expect("valid ray");
        let behind = SpatialRay::new(Vec3::new(1.0, -0.5, -1.0), Vec3::new(0.0, 0.0, -1.0))
            .expect("valid ray");
        let outside = SpatialRay::new(Vec3::new(2.01, -0.5, 1.0), Vec3::new(0.0, 0.0, -1.0))
            .expect("valid ray");

        assert!(plane.intersect(parallel).is_none());
        assert!(plane.intersect(behind).is_none());
        assert!(plane.intersect(outside).is_none());
    }

    #[test]
    fn rotated_surface_uses_its_world_basis_not_screen_axes() {
        let plane = SurfacePlane::new(
            Vec3::new(4.0, 2.0, 1.0),
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(0.0, -1.0, 0.0),
            2.0,
            1.0,
            800,
            400,
        )
        .expect("valid rotated plane");
        let ray =
            SpatialRay::new(Vec3::new(3.0, 1.5, 0.0), Vec3::new(1.0, 0.0, 0.0)).expect("valid ray");
        let hit = plane.intersect(ray).expect("ray should hit rotated plane");
        assert!((hit.logical_x - 400.0).abs() < 1.0e-9);
        assert!((hit.logical_y - 200.0).abs() < 1.0e-9);
    }

    #[test]
    fn constructors_reject_non_finite_degenerate_and_non_orthogonal_geometry() {
        assert!(SpatialRay::new(Vec3::ZERO, Vec3::ZERO).is_none());
        assert!(SpatialRay::new(Vec3::new(f64::NAN, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0)).is_none());
        assert!(SurfacePlane::new(
            Vec3::ZERO,
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(1.0, 1.0, 0.0),
            1.0,
            1.0,
            100,
            100,
        )
        .is_none());
        assert!(SurfacePlane::new(
            Vec3::ZERO,
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            f64::INFINITY,
            1.0,
            100,
            100,
        )
        .is_none());
    }
    #[test]
    fn surface_plane_bounds_cover_all_corners_after_rotation() {
        let plane = SurfacePlane::new(
            Vec3::new(2.0, 3.0, 4.0),
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(0.0, -1.0, 0.0),
            2.0,
            1.0,
            800,
            400,
        )
        .unwrap();
        let aabb = plane.bounds();
        assert_eq!(aabb.min(), Vec3::new(2.0, 2.0, 2.0));
        assert_eq!(aabb.max(), Vec3::new(2.0, 3.0, 4.0));
    }

    #[test]
    fn snapshot_publisher_exposes_only_complete_monotonic_generations() {
        use super::{
            SpatialBoundsRecord, SpatialIndexSnapshot, SpatialSnapshotPublishError,
            SpatialSnapshotPublisher,
        };
        let publisher = SpatialSnapshotPublisher::new();
        assert!(publisher.load().unwrap().is_none());
        let make = |revision, generation, id: &str| {
            SpatialIndexSnapshot::new(
                revision,
                generation,
                vec![SpatialBoundsRecord {
                    entity_id: id.to_owned(),
                    bounds: bounds(Vec3::ZERO, Vec3::new(1.0, 1.0, 1.0)),
                }],
            )
            .unwrap()
        };
        let first = publisher.publish(make(5, 1, "generation-one")).unwrap();
        assert_eq!(first.scene_revision(), 5);
        let held_reader = publisher.load().unwrap().unwrap();
        let second = publisher.publish(make(6, 2, "generation-two")).unwrap();
        assert_eq!(second.scene_revision(), 6);
        assert_eq!(held_reader.index_generation(), 1);
        assert_eq!(publisher.load().unwrap().unwrap().index_generation(), 2);
        assert_eq!(
            publisher
                .publish(make(6, 2, "duplicate-generation"))
                .unwrap_err(),
            SpatialSnapshotPublishError::NonIncreasingGeneration
        );
        assert_eq!(
            publisher
                .publish(make(4, 3, "regressed-scene"))
                .unwrap_err(),
            SpatialSnapshotPublishError::RegressedSceneRevision
        );
        assert_eq!(publisher.load().unwrap().unwrap().index_generation(), 2);
    }

    #[test]
    fn bvh_queries_match_linear_reference_for_aabb_frustum_and_ray() {
        use super::{
            FrustumPlane, SpatialBoundsRecord, SpatialBvhSnapshot, SpatialFrustum,
            SpatialIndexSnapshot,
        };
        let records = (0..257)
            .map(|index| {
                let x = (index % 17) as f64 - 8.0;
                let y = (index / 17) as f64 - 7.0;
                SpatialBoundsRecord {
                    entity_id: format!("entity-{index:04}"),
                    bounds: bounds(
                        Vec3::new(x - 0.2, y - 0.2, -0.2),
                        Vec3::new(x + 0.2, y + 0.2, 0.2),
                    ),
                }
            })
            .collect::<Vec<_>>();
        let linear = SpatialIndexSnapshot::new(12, 4, records.clone()).unwrap();
        let bvh = SpatialBvhSnapshot::new(12, 4, records).unwrap();
        let region = bounds(Vec3::new(-3.0, -2.0, -1.0), Vec3::new(4.0, 5.0, 1.0));
        let linear_ids = linear
            .query_aabb(12, region)
            .unwrap()
            .iter()
            .map(|record| record.entity_id.as_str())
            .collect::<Vec<_>>();
        let bvh_ids = bvh
            .query_aabb(12, region)
            .unwrap()
            .iter()
            .map(|record| record.entity_id.as_str())
            .collect::<Vec<_>>();
        assert_eq!(bvh_ids, linear_ids);

        let frustum = SpatialFrustum::new([
            FrustumPlane::new(Vec3::new(1.0, 0.0, 0.0), 4.0).unwrap(),
            FrustumPlane::new(Vec3::new(-1.0, 0.0, 0.0), 4.0).unwrap(),
            FrustumPlane::new(Vec3::new(0.0, 1.0, 0.0), 3.0).unwrap(),
            FrustumPlane::new(Vec3::new(0.0, -1.0, 0.0), 3.0).unwrap(),
            FrustumPlane::new(Vec3::new(0.0, 0.0, 1.0), 1.0).unwrap(),
            FrustumPlane::new(Vec3::new(0.0, 0.0, -1.0), 1.0).unwrap(),
        ]);
        let linear_ids = linear
            .query_frustum(12, frustum)
            .unwrap()
            .iter()
            .map(|record| record.entity_id.as_str())
            .collect::<Vec<_>>();
        let bvh_ids = bvh
            .query_frustum(12, frustum)
            .unwrap()
            .iter()
            .map(|record| record.entity_id.as_str())
            .collect::<Vec<_>>();
        assert_eq!(bvh_ids, linear_ids);

        let ray = SpatialRay::new(Vec3::new(0.0, 0.0, 10.0), Vec3::new(0.0, 0.0, -1.0)).unwrap();
        let linear_hits = linear.query_ray(12, ray, 20.0).unwrap();
        let bvh_hits = bvh.query_ray(12, ray, 20.0).unwrap();
        assert_eq!(
            bvh_hits
                .iter()
                .map(|(record, distance)| (record.entity_id.as_str(), *distance))
                .collect::<Vec<_>>(),
            linear_hits
                .iter()
                .map(|(record, distance)| (record.entity_id.as_str(), *distance))
                .collect::<Vec<_>>(),
        );
        assert!(bvh.query_aabb(13, region).is_none());
    }

    #[test]
    fn bvh_handles_empty_and_single_record_snapshots() {
        use super::{SpatialBoundsRecord, SpatialBvhSnapshot};
        let empty = SpatialBvhSnapshot::new(0, 1, vec![]).unwrap();
        assert_eq!(empty.len(), 0);
        assert_eq!(empty.node_count(), 0);
        let single = SpatialBvhSnapshot::new(
            0,
            2,
            vec![SpatialBoundsRecord {
                entity_id: "only".into(),
                bounds: bounds(Vec3::ZERO, Vec3::new(1.0, 1.0, 1.0)),
            }],
        )
        .unwrap();
        assert_eq!(single.node_count(), 1);
        assert_eq!(
            single
                .query_aabb(0, bounds(Vec3::ZERO, Vec3::ZERO))
                .unwrap()
                .len(),
            1
        );
    }
    #[test]
    fn background_bvh_builder_publishes_complete_generations_and_rejects_stale() {
        use super::{
            SpatialBoundsRecord, SpatialBvhBuildError, SpatialBvhBuildWorker,
            SpatialSnapshotPublishError,
        };
        use std::time::Duration;

        let worker = SpatialBvhBuildWorker::new(2).unwrap();
        let records = vec![SpatialBoundsRecord {
            entity_id: "async-entity".into(),
            bounds: bounds(Vec3::ZERO, Vec3::new(1.0, 1.0, 1.0)),
        }];
        let response = worker.submit(7, 1, records.clone()).unwrap();
        let published = response
            .recv_timeout(Duration::from_secs(5))
            .unwrap()
            .unwrap();
        assert_eq!(published.scene_revision(), 7);
        assert_eq!(published.index_generation(), 1);
        assert_eq!(published.len(), 1);
        assert_eq!(worker.published().unwrap().unwrap().index_generation(), 1);

        let stale = worker.submit(7, 1, records).unwrap();
        assert_eq!(
            stale.recv_timeout(Duration::from_secs(5)).unwrap(),
            Err(SpatialBvhBuildError::Publication(
                SpatialSnapshotPublishError::NonIncreasingGeneration,
            )),
        );
        assert_eq!(worker.published().unwrap().unwrap().index_generation(), 1);
    }

    #[test]
    fn background_bvh_builder_keeps_publication_bound_to_one_scene() {
        use super::{
            SpatialBoundsRecord, SpatialBvhBuildError, SpatialBvhBuildWorker,
            SpatialSnapshotPublishError,
        };
        use std::time::Duration;

        let worker = SpatialBvhBuildWorker::new(2).unwrap();
        let records = vec![SpatialBoundsRecord {
            entity_id: "scene-entity".into(),
            bounds: bounds(Vec3::ZERO, Vec3::new(1.0, 1.0, 1.0)),
        }];
        let first = worker
            .submit_for_scene(Some("scene-one".into()), 8, 1, records.clone())
            .unwrap();
        let first = first.recv_timeout(Duration::from_secs(5)).unwrap().unwrap();
        assert_eq!(first.scene_id(), Some("scene-one"));

        let cross_scene = worker
            .submit_for_scene(Some("scene-two".into()), 1, 2, records)
            .unwrap();
        assert_eq!(
            cross_scene.recv_timeout(Duration::from_secs(5)).unwrap(),
            Err(SpatialBvhBuildError::Publication(
                SpatialSnapshotPublishError::SceneIdentityMismatch,
            )),
        );
        assert_eq!(
            worker.published().unwrap().unwrap().scene_id(),
            Some("scene-one")
        );
    }

    #[test]
    fn background_bvh_builder_requires_a_bounded_positive_queue() {
        use super::{SpatialBvhBuildError, SpatialBvhBuildWorker};
        assert!(matches!(
            SpatialBvhBuildWorker::new(0),
            Err(SpatialBvhBuildError::InvalidQueueCapacity)
        ));
    }
}
