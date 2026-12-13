# Native articulated workspace model

**Status:** first native compositor integration is active on `experiment/origami-desktop-metaphor`. Four stable facets are assigned to newly created toplevels; rendering and pointer hit-testing consume the same projected locations. The workspace starts folded at 22 degrees.

This is deliberately a native Rust/Smithay experiment, not a browser client. The obsolete static browser prototype is removed from this branch.

## Model ownership

- `OrigamiWorkspace` owns fold angle, camera pose and a revision counter.
- `OrigamiWorkspace::project_window` projects a stable facet and local offset into output coordinates.
- `WaylandState` owns the workspace model and assigns each new toplevel a stable facet index.
- `mapped_toplevels` applies the projected location to root surfaces and their popup descendants.
- Pointer hit-testing uses the same projection as rendering.
- Camera navigation changes projection only; it does not mutate fold topology.
- Client surfaces remain rigid, axis-aligned rectangles. The model does not scale, skew or warp client buffers.

## Intended interaction

The native compositor currently exposes these bindings:

- `Super+F`: toggle flat/folded.
- `Super+Up` / `Super+Down`: adjust fold angle.
- `Super+Left` / `Super+Right`: orbit the camera.
- `Super+Enter`: launch Kitty.

`Super+F` toggles the fold between flat and 22 degrees. `Super+Up` and `Super+Down` change the fold in 6-degree increments, bounded by the model's ±32-degree limit. `Super+Left` and `Super+Right` orbit the camera.

## Geometric invariants

1. Facet identity is independent of camera pose.
2. Folding changes projected placement, not application identity or membership.
3. Camera orbit changes projection without changing fold angle or facet membership.
4. Client buffers remain axis-aligned rectangles.
5. Rendering and pointer hit-testing must consume the same projected geometry.

## Reconciliation note

The original stale Wayland integration was not copied over the reconciled compositor. Instead, facet identity, projection, shortcuts, popup placement and hit-testing were integrated into the current `WaylandState`, preserving the current DRM, cursor, input, XWayland and lifecycle paths.

## Validation boundary

The CI build and tests validate compilation and model behaviour, not target-hardware usability. Cursor presentation, keyboard delivery, Kitty launch, XWayland behaviour and NVIDIA DRM presentation still require runtime validation on the target host.
