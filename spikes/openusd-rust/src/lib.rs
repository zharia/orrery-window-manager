//! Evaluation-only Rust OpenUSD adapter experiments.
//!
//! This crate is deliberately isolated from the production Rust workspace:
//! upstream OpenUSD currently requires Rust 1.96, while the compositor's
//! pinned toolchain remains independently governed by M001.

use openusd::{Result, usd};

/// Construct a minimal ORRERY-shaped stage and return its composed prim paths.
///
/// This exercises stage creation, typed prim authoring, stable identity
/// attributes and composed traversal. It does not claim full USD parity.
pub fn author_minimal_scene() -> Result<Vec<String>> {
    let stage = usd::Stage::builder().in_memory("orrery-evaluation.usda")?;

    stage.define_typed_prim("/ORRERY", "Xform")?;
    stage.define_typed_prim("/ORRERY/Workspaces", "Scope")?;
    let workspace = stage.define_typed_prim("/ORRERY/Workspaces/Main", "Xform")?;
    workspace
        .attribute_builder("orrery:stableId", "string")
        .set("workspace-main".to_owned())
        .build()?;

    stage.define_typed_prim("/ORRERY/Runtime", "Scope")?;
    let window = stage.define_typed_prim("/ORRERY/Runtime/Window-1", "Xform")?;
    window
        .attribute_builder("orrery:stableId", "string")
        .set("window-1".to_owned())
        .build()?;
    window
        .attribute_builder("orrery:workspaceId", "string")
        .set("workspace-main".to_owned())
        .build()?;

    let mut paths = Vec::new();
    stage.traverse(usd::PrimPredicate::DEFAULT, |path| {
        paths.push(path.to_string());
    })?;

    Ok(paths)
}

/// Save a file-backed stage, reopen it, and verify stable identity attributes.
pub fn round_trip_scene(path: &std::path::Path) -> Result<(String, String)> {
    std::fs::write(path, "#usda 1.0\\n")?;
    let stage = usd::Stage::open(path.to_string_lossy().as_ref())?;
    stage.define_typed_prim("/ORRERY", "Xform")?;
    let workspace = stage.define_typed_prim("/ORRERY/Workspace", "Xform")?;
    workspace
        .attribute_builder("orrery:stableId", "string")
        .set("workspace-main".to_owned())
        .build()?;
    let window = stage.define_typed_prim("/ORRERY/Window", "Xform")?;
    window
        .attribute_builder("orrery:stableId", "string")
        .set("window-1".to_owned())
        .build()?;
    stage.root_layer().save()?;

    let reopened = usd::Stage::open(path.to_string_lossy().as_ref())?;
    let workspace_id = reopened
        .prim("/ORRERY/Workspace")?
        .attribute("orrery:stableId")
        .get::<String>()?
        .ok_or_else(|| {
            openusd::Error::from(std::io::Error::other("missing Workspace stable ID"))
        })?;
    let window_id = reopened
        .prim("/ORRERY/Window")?
        .attribute("orrery:stableId")
        .get::<String>()?
        .ok_or_else(|| openusd::Error::from(std::io::Error::other("missing Window stable ID")))?;

    Ok((workspace_id, window_id))
}
