use orrery_openvdb_bridge::OpenVdbLibrary;
use std::{env, path::Path};

#[test]
#[ignore = "requires the OpenVDB evaluation shared library and generated VDB fixture"]
fn loads_native_abi_and_inspects_a_real_grid() {
    let library_path = env::var("ORRERY_OPENVDB_NATIVE_LIBRARY")
        .expect("ORRERY_OPENVDB_NATIVE_LIBRARY must identify the built shared library");
    let fixture_path = env::var("ORRERY_OPENVDB_FIXTURE")
        .expect("ORRERY_OPENVDB_FIXTURE must identify the CTest-generated VDB file");

    let bridge = OpenVdbLibrary::load(library_path).expect("load compatible native ABI");
    assert_eq!(bridge.abi_version() >> 16, 1);

    let metadata = bridge
        .inspect_grid(Path::new(&fixture_path), "density")
        .expect("inspect density grid through Rust FFI");
    assert!(metadata.contains("\"record\":\"openvdb_grid_metadata\""));
    assert!(metadata.contains("\"gridName\":\"density\""));
    assert!(metadata.contains("\"activeVoxelCount\":1"));
}
