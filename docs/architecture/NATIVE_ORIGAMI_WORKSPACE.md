# Native articulated workspace implementation

**Status:** experimental native compositor implementation on `experiment/origami-desktop-metaphor`.

The origami workspace experiment lives in the Rust/Smithay compositor. There is no browser client or HTML renderer in this implementation.

## Runtime ownership

- `OrigamiWorkspace` owns the fold angle, camera pose and revision counter.
- Each mapped XDG toplevel is assigned a stable facet index when its native surface is created.
- `OrigamiWorkspace::project_window` computes the output-space placement from facet identity, local window offset, surface extent and current output dimensions.
- The same projection is used by the renderer snapshot and pointer hit-testing.
- Smithay continues to own native surface buffers, lifecycle, focus and input dispatch.
- The DRM/GLES owner advances an autonomous background-ambience clock. It changes only the clear colour; it does not mutate workspace state.

## Interaction

- `Super+F`: toggle flat/folded.
- `Super+Up` / `Super+Down`: adjust fold angle in four-degree increments.
- `Super+Left` / `Super+Right`: orbit the camera.
- `Super+Enter`: launch Kitty.

## Geometric invariants

1. Facet identity is assigned independently of camera pose.
2. Folding changes the projected position of each facet; it does not reassign applications.
3. Camera orbit changes projection without changing fold angle or facet membership.
4. The compositor changes native surface placement only. Client buffers remain axis-aligned rectangular surfaces; the fold does not scale, skew or warp application content.
5. Pointer hit-testing evaluates the same projected location used for rendering.

## Current experimental limits

This is the first native interaction slice: a four-facet 2×2 workspace with a provisional cross-crease projection. It establishes compositor ownership and input/render consistency, but is not yet the complete spatial scene renderer. The native surfaces are repositioned as rigid screen-aligned rectangles rather than rendered as arbitrary 3D planes. Persistent OpenUSD topology, revisioned fold transactions, continuous animated hinge interpolation, pointer-driven orbit/dolly, and a fully spatial environment renderer remain subsequent work.

## Build and run

From a Linux VT, using the repository's existing DRM hardware path:

```sh
cargo build --manifest-path rust/Cargo.toml --package orrery-compositor
ORRERY_DRM_DEVICE=/dev/dri/by-path/<your-pci-device>-card \
  cargo run --manifest-path rust/Cargo.toml --package orrery-compositor -- --compositor-smoke
```

Use the DRM diagnostics to identify the correct device. Do not launch the native compositor from inside an existing Wayland session.
