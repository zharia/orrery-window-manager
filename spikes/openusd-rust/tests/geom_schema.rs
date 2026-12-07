#[test]
fn usdgeom_xformable_authors_and_composes_standard_transform_ops() {
    use openusd::{gf, usd};
    use openusd_schemas::geom::{self, XformableExt};

    let stage = usd::Stage::builder()
        .schema_registry(openusd_schemas::schema_registry())
        .in_memory("orrery-geom-evaluation.usda")
        .expect("schema-aware stage should be created");
    let workspace =
        geom::Xform::define(&stage, "/ORRERY/Workspace").expect("UsdGeom Xform should be defined");

    let workspace = workspace
        .set_translate(gf::vec3d(2.0, 3.0, 4.0))
        .expect("standard UsdGeom translate op should be authored");
    let matrix = workspace
        .local_transform(None)
        .expect("UsdGeom xform stack should compose");

    assert_eq!(matrix, gf::Mat4d::translation([2.0, 3.0, 4.0]));

    let window = geom::Xform::define(&stage, "/ORRERY/Workspace/Window")
        .expect("nested Window Xform should be defined")
        .set_translate(gf::vec3d(5.0, 0.0, 0.0))
        .expect("Window translate op should be authored");
    let window_prim = stage
        .prim("/ORRERY/Workspace/Window")
        .expect("Window prim should be available");
    let mut cache = geom::XformCache::new(None);
    let world = cache
        .local_to_world_transform(&window_prim)
        .expect("UsdGeom XformCache should compose parent and child transforms");

    assert_eq!(world, gf::Mat4d::translation([7.0, 3.0, 4.0]));
    let _ = window;
}
