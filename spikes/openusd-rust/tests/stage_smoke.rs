use orrery_openusd_rust_spike::{author_minimal_scene, round_trip_scene};

#[test]
fn authors_and_traverses_minimal_orrery_scene() {
    let paths = author_minimal_scene().expect("stage authoring and traversal should succeed");

    assert!(paths.iter().any(|path| path == "/ORRERY/Workspaces/Main"));
    assert!(paths.iter().any(|path| path == "/ORRERY/Runtime/Window_1"));
}

#[test]
fn stable_ids_survive_usda_save_and_reopen() {
    let directory = tempfile::tempdir().expect("temporary directory should be created");
    let path = directory.path().join("scene.usda");

    let identities = round_trip_scene(&path).expect("USD stage should round-trip");

    assert_eq!(identities.0, "workspace-main");
    assert_eq!(identities.1, "window-1");
}

#[test]
fn stronger_root_layer_opinion_composes_over_sublayer() {
    use openusd::usd;

    let directory = tempfile::tempdir().expect("temporary directory should be created");
    let base = directory.path().join("base.usda");
    let root = directory.path().join("root.usda");

    std::fs::write(
        &base,
        "#usda 1.0\ndef Xform \"ORRERY\" {\n    def Xform \"Workspace\" {\n        custom string orrery:label = \"base\"\n    }\n}\n",
    )
    .expect("base layer should be written");
    std::fs::write(
        &root,
        "#usda 1.0\n(\n    subLayers = [\n        @base.usda@\n    ]\n)\nover \"ORRERY\" {\n    over \"Workspace\" {\n        custom string orrery:label = \"strong\"\n    }\n}\n",
    )
    .expect("root layer should be written");

    let stage = usd::Stage::open(root.to_string_lossy().as_ref())
        .expect("composed stage should open");
    let label = stage
        .prim("/ORRERY/Workspace")
        .expect("Workspace prim should compose")
        .attribute("orrery:label")
        .get::<String>()
        .expect("label should resolve")
        .expect("label should be authored");

    assert_eq!(label, "strong");
    assert_eq!(stage.layer_count(), 2);
}
