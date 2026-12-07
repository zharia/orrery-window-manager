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
}
