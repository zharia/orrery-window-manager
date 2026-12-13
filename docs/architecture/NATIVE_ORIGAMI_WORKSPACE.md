# Native articulated workspace model

**Status:** experimental geometry model retained on top of the reconciled native compositor baseline. The current compositor runtime comes from `main`; the earlier facet-placement integration was written against an older Wayland server and is not active in this reconciled tree.

This is deliberately a native Rust/Smithay experiment, not a browser client. The obsolete static browser prototype is removed from this branch.

## Model ownership

- `OrigamiWorkspace` owns fold angle, camera pose and a revision counter.
- `OrigamiWorkspace::project_window` projects a stable facet and local offset into output coordinates.
- Camera navigation changes projection only; it does not mutate fold topology.
- Client surfaces remain rigid, axis-aligned rectangles. The model does not scale, skew or warp client buffers.

## Intended interaction

The previous prototype defined these bindings, which must be re-integrated against the current compositor input model before they are advertised as available:

- `Super+F`: toggle flat/folded.
- `Super+Up` / `Super+Down`: adjust fold angle.
- `Super+Left` / `Super+Right`: orbit the camera.
- `Super+Enter`: launch Kitty.

## Geometric invariants

1. Facet identity is independent of camera pose.
2. Folding changes projected placement, not application identity or membership.
3. Camera orbit changes projection without changing fold angle or facet membership.
4. Client buffers remain axis-aligned rectangles.
5. Rendering and pointer hit-testing must consume the same projected geometry.

## Reconciliation note

The former experimental branch was based on the stale `development` compositor and diverged from `main` by 741 commits. Its `wayland_server.rs` must not be copied wholesale over the current implementation: doing so would discard the current DRM, cursor, input, XWayland and lifecycle work. The geometry module and its tests are preserved here; porting its facet assignment, projection, shortcut handling and hit-testing into the current `WaylandState` is a distinct integration step.

## Validation boundary

A successful Rust build or unit-test run does not establish target-hardware usability. Cursor presentation, keyboard delivery, Kitty launch, XWayland behaviour and NVIDIA DRM presentation still require runtime validation on the target host.
