# Native ORRERY desktop

The experimental desktop metaphor is implemented in the Rust/Smithay compositor, not in a browser client. The compositor assigns each native XDG toplevel to a stable workspace facet and projects the four facets as a connected articulated sheet.

## Start

Build and launch the native compositor from a Linux VT using the repository's existing hardware-backed path:

```sh
cargo build --manifest-path rust/Cargo.toml --package orrery-compositor
ORRERY_DRM_DEVICE=/dev/dri/by-path/<your-pci-device>-card \
  cargo run --manifest-path rust/Cargo.toml --package orrery-compositor -- --compositor-smoke
```

Use the repository's DRM diagnostic scripts to identify the correct device. Do not start the compositor from inside an existing Wayland session.

## Native controls

- `Super+F`: toggle between flat and folded workspace.
- `Super+Up` / `Super+Down`: increase or decrease crease articulation.
- `Super+Left` / `Super+Right`: orbit the camera independently.
- `Super+Enter`: launch Kitty.

The compositor owns facet identity, fold angle, camera projection, native surface placement and matching pointer hit-testing. Wayland client surfaces remain rigid, axis-aligned rectangles; their buffers are not scaled, skewed or warped by the fold. Camera orbit changes only the projected positions and does not change facet assignment or fold angle.

This is the first native interaction slice. The current Smithay/GLES surface path presents the native clients; later work will replace the provisional 2x2 facet projection with the full scene renderer while retaining the domain invariants. No HTML, JavaScript or browser process is involved.
