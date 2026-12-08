//! Compare the dependency-free linear reference with the median-split BVH.
//!
//! Run with:
//! cargo bench --manifest-path rust/Cargo.toml -p orrery-compositor --bench spatial_baseline

use std::hint::black_box;
use std::time::Instant;

use orrery_compositor::spatial::{
    FrustumPlane, SpatialAabb, SpatialBoundsRecord, SpatialBvhSnapshot, SpatialFrustum,
    SpatialIndexSnapshot, SpatialPointRecord, SpatialPointSnapshot, SpatialRay, Vec3,
};

const SMALL_ITERATIONS: usize = 500; // benchmark deterministic small datasets
const LARGE_ITERATIONS: usize = 50;

fn bounds(min: Vec3, max: Vec3) -> SpatialAabb {
    SpatialAabb::new(min, max).expect("benchmark bounds are valid")
}

fn measure(iterations: usize, mut operation: impl FnMut() -> usize) -> (u128, usize) {
    let started = Instant::now();
    let mut observed: usize = 0;
    for _ in 0..iterations {
        observed = observed.wrapping_add(black_box(operation()));
    }
    (started.elapsed().as_nanos() / iterations as u128, observed)
}

fn main() {
    println!("spatial_baseline,unit=ns_per_query");
    for count in [100_usize, 1_000, 10_000, 100_000] {
        let iterations = if count <= 10_000 {
            SMALL_ITERATIONS
        } else {
            LARGE_ITERATIONS
        };
        println!("dataset,entities={count},iterations={iterations}");
        let side = (count as f64).sqrt().ceil() as usize;
        let spacing = 100.0 / side as f64;
        let center_offset = (side as f64 - 1.0) * 0.5;
        let center_coordinate = if side % 2 == 0 { -0.5 * spacing } else { 0.0 };
        let mut bounds_records = Vec::with_capacity(count);
        let mut point_records = Vec::with_capacity(count);
        for index in 0..count {
            let x = ((index % side) as f64 - center_offset) * spacing;
            let y = ((index / side) as f64 - center_offset) * spacing;
            let position = Vec3::new(x, y, 0.0);
            bounds_records.push(SpatialBoundsRecord {
                entity_id: format!("entity-{index:08}"),
                bounds: bounds(
                    position - Vec3::new(0.25, 0.25, 0.25),
                    position + Vec3::new(0.25, 0.25, 0.25),
                ),
            });
            if count <= 10_000 {
                point_records.push(
                    SpatialPointRecord::new(format!("point-{index:08}"), position)
                        .expect("benchmark point is valid"),
                );
            }
        }

        let linear_build_started = Instant::now();
        let bounds_index = SpatialIndexSnapshot::new(1, 1, bounds_records.clone())
            .expect("valid linear bounds snapshot");
        let linear_build_ns = linear_build_started.elapsed().as_nanos();
        let bvh_build_started = Instant::now();
        let bvh_index =
            SpatialBvhSnapshot::new(1, 1, bounds_records).expect("valid BVH bounds snapshot");
        let bvh_build_ns = bvh_build_started.elapsed().as_nanos();
        println!(
            "build,entities={count},linear_ns={linear_build_ns},bvh_ns={bvh_build_ns},bvh_nodes={}",
            bvh_index.node_count()
        );
        let point_index = if count <= 10_000 {
            Some(SpatialPointSnapshot::new(1, 1, point_records).expect("valid point snapshot"))
        } else {
            None
        };

        let region = bounds(Vec3::new(-10.0, -10.0, -1.0), Vec3::new(10.0, 10.0, 1.0));
        let (nanos, hits) = measure(iterations, || {
            bounds_index
                .query_aabb(1, region)
                .expect("matching revision")
                .len()
        });
        println!("query=aabb_linear,entities={count},ns={nanos},aggregate_hits={hits}");
        let (nanos, bvh_hits) = measure(iterations, || {
            bvh_index
                .query_aabb(1, region)
                .expect("matching revision")
                .len()
        });
        assert_eq!(hits, bvh_hits);
        println!("query=aabb_bvh,entities={count},ns={nanos},aggregate_hits={bvh_hits}");

        let ray = SpatialRay::new(
            Vec3::new(center_coordinate, center_coordinate, 100.0),
            Vec3::new(0.0, 0.0, -1.0),
        )
        .expect("valid benchmark ray");
        let (nanos, hits) = measure(iterations, || {
            bounds_index
                .query_ray(1, ray, 200.0)
                .expect("matching revision")
                .len()
        });
        println!("query=ray_linear,entities={count},ns={nanos},aggregate_hits={hits}");
        let (nanos, bvh_hits) = measure(iterations, || {
            bvh_index
                .query_ray(1, ray, 200.0)
                .expect("matching revision")
                .len()
        });
        assert_eq!(hits, bvh_hits);
        println!("query=ray_bvh,entities={count},ns={nanos},aggregate_hits={bvh_hits}");

        let frustum = SpatialFrustum::new([
            FrustumPlane::new(Vec3::new(1.0, 0.0, 0.0), 25.0).unwrap(),
            FrustumPlane::new(Vec3::new(-1.0, 0.0, 0.0), 25.0).unwrap(),
            FrustumPlane::new(Vec3::new(0.0, 1.0, 0.0), 25.0).unwrap(),
            FrustumPlane::new(Vec3::new(0.0, -1.0, 0.0), 25.0).unwrap(),
            FrustumPlane::new(Vec3::new(0.0, 0.0, 1.0), 25.0).unwrap(),
            FrustumPlane::new(Vec3::new(0.0, 0.0, -1.0), 25.0).unwrap(),
        ]);
        let (nanos, hits) = measure(iterations, || {
            bounds_index
                .query_frustum(1, frustum)
                .expect("matching revision")
                .len()
        });
        println!("query=frustum_linear,entities={count},ns={nanos},aggregate_hits={hits}");
        let (nanos, bvh_hits) = measure(iterations, || {
            bvh_index
                .query_frustum(1, frustum)
                .expect("matching revision")
                .len()
        });
        assert_eq!(hits, bvh_hits);
        println!("query=frustum_bvh,entities={count},ns={nanos},aggregate_hits={bvh_hits}");

        if let Some(point_index) = point_index.as_ref() {
            let (nanos, hits) = measure(iterations, || {
                point_index
                    .nearest(1, Vec3::ZERO, 100.0, 16)
                    .expect("matching revision")
                    .len()
            });
            println!("query=nearest_points,entities={count},ns={nanos},aggregate_hits={hits}");
        }
    }
}
