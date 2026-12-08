use orrery_openvdb_bridge::OpenVdbLibrary;
use std::{env, path::Path};

#[test]
#[ignore = "requires the OpenVDB evaluation shared library and generated VDB fixture"]
fn loads_native_abi_and_samples_a_real_grid() {
    let library_path = env::var("ORRERY_OPENVDB_NATIVE_LIBRARY")
        .expect("ORRERY_OPENVDB_NATIVE_LIBRARY must identify the built shared library");
    let fixture_path = env::var("ORRERY_OPENVDB_FIXTURE")
        .expect("ORRERY_OPENVDB_FIXTURE must identify the CTest-generated VDB file");

    let bridge = OpenVdbLibrary::load(library_path).expect("load compatible native ABI");
    assert_eq!(bridge.abi_version() >> 16, 1);
    assert_eq!(bridge.abi_version() & 0xffff, 1);

    let metadata = bridge
        .inspect_grid(Path::new(&fixture_path), "density")
        .expect("inspect density metadata through Rust FFI");
    assert!(metadata.contains("\"record\":\"openvdb_grid_metadata\""));
    assert!(metadata.contains("\"gridName\":\"density\""));
    assert!(metadata.contains("\"activeVoxelCount\":1"));

    let grid = bridge
        .load_grid(Path::new(&fixture_path), "density")
        .expect("load native grid handle");
    assert!(grid.metadata_json().contains("\"gridName\":\"density\""));
    let center = grid
        .sample_world([0.0, 0.0, 0.0])
        .expect("sample active voxel");
    assert!(center.active);
    assert!((center.value - 0.75).abs() < 1e-6);
    let background = grid
        .sample_world([100.0, 0.0, 0.0])
        .expect("sample background");
    assert!(!background.active);
    assert_eq!(background.value, 0.0);

    let batch = grid
        .sample_world_batch(&[[0.0, 0.0, 0.0], [100.0, 0.0, 0.0], [0.5, 0.0, 0.0]])
        .expect("batch sample world positions");
    assert_eq!(batch.len(), 3);
    assert!(batch[0].active);
    assert!((batch[0].value - 0.75).abs() < 1e-6);
    assert!(!batch[1].active);
    assert_eq!(batch[1].value, 0.0);
    assert!(!batch[2].active);
    assert!((batch[2].value - 0.375).abs() < 1e-6);

    // Independent readers must not be serialized by a Rust-side global lock.
    let positions = [[0.0, 0.0, 0.0], [100.0, 0.0, 0.0], [0.5, 0.0, 0.0]];
    std::thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| {
                for _ in 0..32 {
                    let samples = grid
                        .sample_world_batch(&positions)
                        .expect("concurrent batch sampling");
                    assert_eq!(samples.len(), 3);
                    assert!(samples[0].active);
                    assert!((samples[0].value - 0.75).abs() < 1e-6);
                    assert!(!samples[1].active);
                    assert_eq!(samples[1].value, 0.0);
                    assert!(!samples[2].active);
                    assert!((samples[2].value - 0.375).abs() < 1e-6);
                }
            });
        }
    });
}
