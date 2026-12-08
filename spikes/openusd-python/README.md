# OpenUSD Python API spike

This directory is an isolated evaluation harness, not a production runtime or a decision to embed Python in ORRERY.

It exercises the official OpenUSD Python bindings against the v26.11 release line (the v26.11.1 source release) to validate stage metadata, layer composition, stable-ID lookup, runtime window projection, Workspace-local default `UsdGeomCamera` authoring and persistence boundaries. The `usd-core` wheel contains the core USD libraries; it does not include Hydra or the optional imaging stack.

The production binding/process decision remains open. The results must be compared with a native C++ service process and Rust FFI before selecting the deployment model.

## Run

Requires CPython 3.12 and a compatible Linux x86-64 wheel:

```sh
python -m venv .venv
. .venv/bin/activate
python -m pip install --only-binary=:all: -r spikes/openusd-python/requirements.txt
python -m unittest discover -s spikes/openusd-python -p 'test_*.py' -v
```

The spike uses temporary directories and does not write scene data into the repository.


## Benchmark

Run the synthetic stage benchmark on the target host (not as a CI performance gate):

```sh
python spikes/openusd-python/benchmark.py --windows 1000 --workspaces 8
```

It reports stage startup/composition, workspace and window authoring, traversal, stable-ID lookup, user-override edits, durable-layer save and peak process RSS. Results are environment-specific; compare Python bindings with equivalent C++ service and Rust FFI workloads on the same machine. No timing threshold is inferred from hosted CI.


## Shared snapshot contract

`OpenUsdStage.snapshot()` emits the JSON-compatible SceneSnapshot v2 shape. The Python tests compare its output with `packages/contracts/test/fixtures/openusd-scene-v2.json`; the TypeScript contract tests validate the same fixture. This is the first cross-language contract seam, not a production transport implementation.


## Coordinate-frame calibration

Scene snapshots now include `frameMappings`. Each mapping identifies a source logical frame, the canonical `orrery-world-v1` target, an explicit source-units-per-metre calibration and an OpenUSD Gf row-vector affine matrix. The TypeScript contract checks that the X/Y basis lengths agree with the declared calibration and rejects non-affine or duplicate mappings.

The isolated stage spike has no Smithay output topology, so its snapshot deliberately emits an empty mapping list. Empty means no authoritative calibration has been supplied; it does not mean that consumers may assume a DPI. Live per-output mappings will be supplied only after Smithay publishes authoritative output mode/scale information.


The adapter dispatcher supports the initial typed mutation set: `upsert-workspace`, `upsert-window`, `move-window-workspace` and `remove-presentation`. It enforces Workspace versus runtime layer ownership, preserves world-space placement on reparent, cleans empty runtime Workspace scopes after Window removal, and rejects Workspace deletion while assigned Windows remain or stronger user/session layers still own opinions. Duplicate Window IDs and duplicate opaque surface-binding IDs are rejected during composed-scene validation, with transaction rollback.


Workspace deletion may require cleanup in both the transient runtime layer and durable Workspace layer. The adapter snapshots every touched layer and restores all of them if composition validation fails; it refuses deletion while stronger user/session opinions or live Window projections remain. This keeps the runtime parent over and durable Workspace prim within one revision publication boundary.


The evaluation stage now accepts a Node domain projection as a reconciliation operation. It creates missing Workspace/Window prims, removes stale managed projections, updates canonical Workspace/Context/surface-binding identity, and preserves existing USD-owned transforms and visibility. Window reparenting preserves composed world placement. Durable Workspace and transient runtime layers are snapshotted together; a stronger user/session opinion or invalid identity causes rollback. The returned scene snapshot is the acknowledgement consumed by the Node projection coordinator. This is still an evaluation process boundary, not a production deployment choice.


## Isolated process evaluation

`service.py` runs the stage adapter behind a Unix-domain socket using ORRERY's 4-byte big-endian length-prefixed protocol, protocol-v1 hello/welcome handshake, bounded 1 MiB frames, duplicate-key rejection and bounded JSON nesting. The service checks `SO_PEERCRED` against the exact launching Node PID/UID/GID, requires a mode-0700 owned socket directory and creates a mode-0600 socket. It exposes `scene.apply-mutation`, `scene.reconcile-domain-projection` and `scene.get-snapshot`. `apps/runtime/src/scene-projection-ipc.ts` is the Node port implementation. The OpenUSD evaluation workflow builds the Node workspace and runs `test_node_service.mjs` against the real Python process. This validates the process boundary only; it does not select Python as the production binding or supply a production supervisor, durable outbox or crash-recovery policy.


## Scene contract v2 parity

The evaluation adapter emits the shared SceneSnapshot v2 contract, including Workspace-local default camera views and the explicit `frameMappings` collection. Workspace mutation fixtures must provide the v2 `defaultView`; the adapter rejects incomplete v2 Workspace nodes. USD camera clipping range is stored as a single-precision vector, so the JSON snapshot rounds those values to six decimal places to avoid leaking binary float representation noise into the cross-language contract.

## Spatial bounds extraction (evaluation)

`OpenUsdStage.extract_spatial_bounds(time_code=None, included_purposes=("default", "render", "proxy"))` is a separate, read-only evaluation operation. It returns composed world-space AABBs in ORRERY metres, tied to the current scene revision and selected USD time code. It uses `UsdGeom.BBoxCache`, inherited visibility and stage metres-per-unit. Only prims with explicit `orrery.entityId` metadata are candidates; duplicate IDs fail closed. Missing IDs are not fabricated from prim paths. Non-boundable, invisible, empty or non-finite geometry is reported as an omission.

This does not create bounds for Window Xforms. Window geometry must be sourced from the live compositor's committed logical surface size and the exact owner-matched `SceneFrameMapping`. The live Rust adapter now exposes the root surface's logical extent and commit revision. Subsurface-tree aggregation is still outstanding; therefore root extents must not be represented as complete visual-tree bounds until the geometry policy is settled and tested.

The extractor tests cover composed parent transforms, rotation, inherited bounds, visibility, duplicate IDs and invalid time codes. The operation is deliberately outside the frame/input path.

The live Wayland snapshot now aggregates the logical bounds of the committed root and subsurface tree using each processed `SurfaceView.dst` and logical offset. It retains the root size separately and permits negative child offsets. Child commit invalidation is not yet propagated to the root surface revision, so this aggregate is not yet eligible for production spatial-index publication.

## USD volume asset schema check

The OpenUSD evaluation suite now authors and reopens a standard `UsdVol.Volume` with a `UsdVol.OpenVDBAsset` child, an explicit `field:density` relationship, grid name/type, an asset path, stable ORRERY volume identity and conservative `extent`. This validates scene composition and metadata only; it does not claim that OpenUSD itself loads or renders the VDB. The separate C++ OpenVDB spike validates the actual grid file read/write path.
