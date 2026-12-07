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
