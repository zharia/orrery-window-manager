//! Reproducible, dependency-free baseline for linear spatial queries.
//!
//! Run with:
//! cargo bench --manifest-path rust/Cargo.toml -p orrery-compositor --bench spatial_baseline

use std::hint::black_box;
use std::time::Instant;

use orrery_compositor::spatial::{
    FrustumPlane, SpatialAabb, SpatialBoundsRecord, SpatialFrustum, SpatialIndexSnapshot,
    SpatialPointRecord, SpatialPointSnapshot, SpatialRay, Vec3,
};

const ITERATIONS: usize = 500;

fn bounds(min: Vec3, max: Vec3) -> SpatialAabb {
    SpatialAabb::new(min, max).expect("benchmark bounds are valid")
}

fn measure(mut operation: impl FnMut() -> usize) -> (u128, usize) {
    let started = Instant::now();
    let mut observed: usize = 0;
    for _ in 0..ITERATIONS {
        observed = observed.wrapping_add(black_box(operation()));
    }
    (started.elapsed().as_nanos() / ITERATIONS as u128, observed)
}

fn main() {
    println!("spatial_baseline,iterations={ITERATIONS},unit=ns_per_query");
    for count in [100_usize, 1_000, 10_000] {
        let side = (count as f64).sqrt().ceil() as usize;
        let spacing = 100.0 / side as f64;
        let center_offset = (side as f64 - 1.0) * 0.5;
        let center_coordinate = if side % 2 == 0 { -0.5 * spacing } else { 0.0 };
        let mut bounds_records = Vec::with_capacity(count);
        let mut point_records = Vec::with_capacity(count);
        for index in 0..count {
            let x = (index % side) as f64 - center_offset;
            let y = (index / side) as f64 - center_offset;
            let x = x * spacing;
            let y = y * spacing;
            let z = 0.0;
            let position = Vec3::new(x, y, z);
            bounds_records.push(SpatialBoundsRecord {
                entity_id: format!("entity-{index:08}"),
                bounds: bounds(
                    position - Vec3::new(0.25, 0.25, 0.25),
                    position + Vec3::new(0.25, 0.25, 0.25),
                ),
            });
            point_records.push(
                SpatialPointRecord::new(format!("point-{index:08}"), position)
                    .expect("benchmark point is valid"),
            );
        }

        let bounds_index =
            SpatialIndexSnapshot::new(1, 1, bounds_records).expect("valid bounds snapshot");
        let point_index =
            SpatialPointSnapshot::new(1, 1, point_records).expect("valid point snapshot");

        let region = bounds(Vec3::new(-10.0, -10.0, -1.0), Vec3::new(10.0, 10.0, 1.0));
        let (nanos, hits) = measure(|| {
            bounds_index
                .query_aabb(1, region)
                .expect("matching revision")
                .len()
        });
        println!("query=aabb,entities={count},ns={nanos},aggregate_hits={hits}");

        let ray = SpatialRay::new(
            Vec3::new(center_coordinate, center_coordinate, 100.0),
            Vec3::new(0.0, 0.0, -1.0),
        )
            .expect("valid benchmark ray");
        let (nanos, hits) = measure(|| {
            bounds_index
                .query_ray(1, ray, 200.0)
                .expect("matching revision")
                .len()
        });
        println!("query=ray,entities={count},ns={nanos},aggregate_hits={hits}");

        let frustum = SpatialFrustum::new([
            FrustumPlane::new(Vec3::new(1.0, 0.0, 0.0), 25.0).unwrap(),
            FrustumPlane::new(Vec3::new(-1.0, 0.0, 0.0), 25.0).unwrap(),
            FrustumPlane::new(Vec3::new(0.0, 1.0, 0.0), 25.0).unwrap(),
            FrustumPlane::new(Vec3::new(0.0, -1.0, 0.0), 25.0).unwrap(),
            FrustumPlane::new(Vec3::new(0.0, 0.0, 1.0), 25.0).unwrap(),
            FrustumPlane::new(Vec3::new(0.0, 0.0, -1.0), 25.0).unwrap(),
        ]);
        let (nanos, hits) = measure(|| {
            bounds_index
                .query_frustum(1, frustum)
                .expect("matching revision")
                .len()
        });
        println!("query=frustum,entities={count},ns={nanos},aggregate_hits={hits}");

        let (nanos, hits) = measure(|| {
            point_index
                .nearest(1, Vec3::ZERO, 100.0, 16)
                .expect("matching revision")
                .len()
        });
        println!("query=nearest_points,entities={count},ns={nanos},aggregate_hits={hits}");
    }
}
