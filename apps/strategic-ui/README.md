# Strategic Interface — Articulated Workspace Experiment

This directory now contains the first executable visual experiment for ORRERY's desktop metaphor. It is deliberately dependency-free and runs as a static browser application; it is not yet the production compositor renderer or the final M006 visual system.

## Run

From this directory:

```sh
python3 -m http.server 4173
```

Open `http://localhost:4173`.

## Interaction

- Drag the scene to orbit the camera; use the wheel to dolly.
- Select a facet to change application emphasis.
- Adjust **Crease Articulation** to fold or unfold the connected workspace.
- Use **Unfold** or press `F` to return to the flat arrangement.
- Arrow keys move selection between facets.
- Adjust **World Time** or pause it independently of the workspace.

## Implemented experiment

- Four rigid, rectangular application facets joined edge-to-edge by explicit crease boundaries.
- A single constrained hinge angle applied between neighbouring facets; each facet remains a rigid rectangle.
- Camera yaw, pitch and distance are transient presentation state and do not modify facet topology.
- Application surfaces are rendered as independent, crisp rectangular planes with no content warp, skew or blur.
- Environmental drift and Highveld temporal ambience are updated in an isolated SVG/CSS layer. Pausing or advancing the world does not mutate the workspace.
- Keyboard selection, pointer selection, reduced-motion CSS and an immediate unfold path.

## Deliberate limits

This is a geometry and interaction prototype, not a claim of production 3D rendering. The scene is projected into SVG for fast iteration; the next renderer milestone must replace this adapter with the selected hardware-accelerated scene renderer while preserving these domain invariants. It is not connected to live Smithay surfaces, OpenUSD, Hyrx, or runtime scene snapshots. No native application lifecycle or focus authority is moved into this client.

The geometry module is independently testable with Node's built-in test runner. The tests assert crease continuity, rigid facet dimensions and camera/topology separation.
