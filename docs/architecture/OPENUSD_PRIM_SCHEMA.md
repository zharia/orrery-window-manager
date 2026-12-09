# OpenUSD Prim Schema — ORRERY Scene v1

**Status:** normative scene-model specification; native production adapter not yet selected.

This document defines how ORRERY concepts are projected into OpenUSD. It does not transfer domain authority from Node or native Wayland authority from Smithay.

## 1. Stage metadata

The stage root prim is `/ORRERY`, typed as `UsdGeomXform` and assigned as the stage default prim.

The root layer carries a namespaced `customLayerData.orrery` dictionary:

| Key | Type | Meaning |
|---|---|---|
| `contractVersion` | integer | Scene contract version; currently 2 |
| `sceneId` | string | Stable ORRERY scene identity |
| `revision` | integer | Monotonic composed-scene revision |
| `worldFrame` | string | `orrery-world-v1` |
| `linearUnit` | string | `meters` |
| `upAxis` | string | `Y` |
| `matrixConvention` | string | `openusd-gf-row-major-row-vector` |

Stage metadata is set with OpenUSD's `UsdGeom.SetStageUpAxis(stage, UsdGeom.Tokens.y)` and `UsdGeom.SetStageMetersPerUnit(stage, 1.0)`.

## 2. Prim hierarchy

The initial presentation hierarchy is:

```text
/ORRERY                         UsdGeomXform
└── Workspaces                  UsdGeomScope
    ├── <workspace-token>       UsdGeomXform (work-area anchor/frame)
    │   ├── Views                UsdGeomScope
    │   │   └── Default           UsdGeomCamera (Workspace's default view)
    │   ├── Region               optional spatial bounds/guide geometry
    │   └── Windows              UsdGeomScope
    │       └── <window-token>   UsdGeomXform
    └── ...
```

Prim tokens are address components, not identity. The evaluation adapter currently encodes UTF-8 IDs as deterministic `id_<hex>` tokens, but consumers must never derive ORRERY identity from that encoding or from an `SdfPath`.

A Window may be reparented or renamed in USD without changing its `presentationId`, `windowId` or Context reference. The explicit `workspaceId` metadata is the scene projection of Node's canonical Workspace assignment. A Workspace move is accepted by Node first, then reflected by a revisioned runtime-layer transaction that updates the reference and presentation hierarchy together. The hierarchy describes presentation grouping only; it is not the authority for assignment. Node remains authoritative for Workspace assignment and Context ownership.

## 3. Namespaced prim custom data

Each prim stores an `orrery` custom-data dictionary.

### Workspace prim

| Key | Type |
|---|---|
| `kind` | `"workspace"` |
| `workspaceId` | stable Workspace ID |
| `presentationId` | stable presentation ID |
| `defaultViewPath` | scene address of the Workspace's default `UsdGeomCamera`; not a durable identity |
| `regionBounds` | optional Workspace-local bounds/extent; descriptive/navigation geometry, not membership authority |

The Workspace Xform is the origin and orientation frame for a spatial work area. Its Window children are placed in that area using parent-local transforms. The optional Region geometry/bounds can describe an extent or navigable boundary; it does not determine which Windows belong to the Workspace. Membership remains Node-authoritative.

Each Workspace has one default view represented by a `UsdGeomCamera` beneath its `Views` scope. The camera transform is Workspace-local and defines the default viewpoint into that work area. It must be a rigid affine pose (orthonormal basis, positive determinant, no scale or shear); standard USD camera attributes define its projection and clipping. The camera prim path is a mutable scene address. The Workspace ID is the identity, and the default-view association is resolved through explicit Workspace metadata/indexing. Alternate named views may be added later without creating a new Workspace or changing Window assignment.

### Window prim

| Key | Type | Persistence |
|---|---|---|
| `kind` | `"window"` | runtime projection |
| `windowId` | stable Window ID | runtime projection |
| `workspaceId` | stable Workspace ID reference | runtime projection |
| `contextId` | optional, non-authoritative Context ID reference; omitted until process attribution is reliable | runtime projection |
| `presentationId` | stable presentation ID | runtime projection |
| `surfaceBindingId` | opaque live Smithay binding token | runtime only; never durable |

The Context and Workspace fields are references for projection, filtering and picking. They do not make the USD graph an ontology or grant it authority to change those relationships.

## 4. Transform and visibility

Workspace and Window prims use `UsdGeomXform` and `xformOp:transform`; the Workspace default view uses `UsdGeomCamera`. Workspace transforms establish the work-area frame, Window transforms place surfaces within it, and the camera transform establishes the view relative to that frame.

The contract matrix is row-major and uses OpenUSD Gf's row-vector convention; translation occupies the final row. Node transforms are **parent-local**, not implicit world transforms. World transforms are composed through the USD hierarchy.

The canonical stage is right-handed, Y-up and metre-based. Wayland surface-local and output-logical coordinates remain separate frames: both use logical pixels with an origin at the top-left and positive Y downward. Every calibrated source frame is represented by a `SceneFrameMapping` in the snapshot: a stable mapping ID and frame-owner ID, source/target frame, explicit source-units-per-metre calibration and a source-to-world affine matrix. For a logical-pixel frame, the X/Y basis lengths must equal the reciprocal of the declared pixels-per-metre value; the mapping must use the OpenUSD Gf row-vector affine convention and be non-singular. Calibration is per output/frame owner, never a global DPI guess. An empty mapping list means no calibration has been supplied; consumers must not invent one. No adapter may silently treat Wayland logical pixels as metres.

The TypeScript transform contract is a fixed-size 16-element matrix tuple and explicitly declares `space: "parent-local"`. Visibility in a scene snapshot is the composed authored visibility opinion on that prim, not an implicit existence flag. Invisible does not mean deleted, unmapped, unauthorised or semantically absent; effective visibility is composed through the hierarchy.

## 5. Layer stack and persistence

Workspace camera definitions and spatial anchors are durable Workspace-layer opinions. The currently active Workspace and any in-flight camera/navigation transform are transient session-layer state; switching Workspaces MUST NOT rewrite durable Workspace camera poses or Window placements.

The initial composition strength, strongest to weakest, is:

1. Stage session layer — transient selection, navigation and previews.
2. User override layer — durable user-authored presentation opinions.
3. Runtime projection layer — generated Workspace/window projections; transient.
4. Workspace scene layer — durable spatial anchors and base arrangement.

The root layer's sublayer order is therefore user override, runtime projection, Workspace scene. OpenUSD's session layer remains stronger than the root layer stack.

The runtime layer must not persist Window prims or surface-binding tokens. Production should use an in-memory/anonymous runtime layer. The Python evaluation spike uses an empty file-backed placeholder solely to make its composition recipe reopenable; it deliberately never saves runtime opinions to that file.

Workspace and user-override layers are saved. Session and runtime opinions are not. A persistence operation must never call a broad stage save that serializes transient layers indiscriminately.

## 6. Stable identity index

The scene service maintains indexes:

- `presentationId -> SdfPath`
- `workspaceId -> SdfPath`

The path is only a current address. Indexes are rebuilt after composition or namespace edits by traversing composed prims and reading explicit `orrery` custom data. Duplicate stable IDs or dangling Window-to-Workspace references reject the composition.

No `SdfPath`, `UsdPrim`, `UsdStage`, native pointer or USD object handle crosses the TypeScript scene contract.

## 7. Revision and mutation publication

The root-layer `revision` is the composed-scene revision. A mutation carries an expected revision. A stale expected revision is rejected without running the edit. An accepted edit advances exactly one revision. A failed composition restores the edited layer and leaves the revision unchanged.

The evaluation adapter serializes all stage access through one owner and returns a new snapshot only after validation. Production must preserve this single-writer invariant or replace it with an explicitly tested synchronization model. Layer rollback and revision update must be one publication boundary.

## 8. Authority boundaries

- Node runtime owns domain identity, Workspace assignment, Context ownership, authorisation and persistence policy.
- OpenUSD owns the composed spatial presentation model and its layer composition.
- Smithay owns Wayland surface lifecycle, buffers, focus, input and output presentation.
- The scene service projects opaque live surface bindings; it cannot create, destroy or grant access to native Wayland resources.
- Renderers consume immutable snapshots or USD-native scene data; they do not become scene authorities.



## 9. Workspace layout policy projection

The Workspace prim's `orrery` custom-data dictionary projects the current canonical layout contract with these fields:

| Key | Type | Meaning |
|---|---|---|
| `layoutPolicy` | `"tiling" | "scrolling" | "floating"` | Active primary Workspace policy; new Workspaces default to `"tiling"` |
| `layoutSchemaVersion` | integer | Version of the policy-specific arrangement payload |
| `layoutStateRef` | string | Optional stable reference to the canonical versioned Workspace layout payload; not a USD prim path |

Window prim custom data may additionally project:

| Key | Type | Meaning |
|---|---|---|
| `layoutRole` | `"managed" | "floating-override" | "transient" | "fullscreen"` | Current policy participation/presentation role |
| `layoutOrder` | integer | Stable ordering within its tiling parent or scrolling column |
| `layoutContainerId` | string | Stable logical container/column identity when applicable; never derived from a prim path |

The policy-specific durable payload contains the tiling tree (stable logical node IDs, split orientation, child order, weights and container modes), scrolling columns (stable column IDs, order, width modes and per-column window order/weights), and floating geometry/stacking. It is versioned and validated independently of USD path addresses. The Node Workspace domain remains authoritative for this state; the Workspace layer may author its durable representation or reference the canonical payload.

The runtime projection layer publishes computed Workspace-local transforms and geometry. It must not replace the durable tree/column relationships with a flat list of rectangles. Session-layer state may contain focused column, viewport offset, active selection and in-flight scroll transition. These transient values are never saved as durable Workspace arrangement.

A policy change is a revisioned transaction: validate the target policy state, compute a complete arrangement, apply native geometry/configures, then publish the accepted policy revision. A stale or failed operation must not leave a partially published canonical layout. Smithay still owns native focus and surface lifecycle; OpenUSD remains a projection/composition mechanism. See [Window Layout Policies](WINDOW_LAYOUT_POLICIES.md).
