# Spatial Input Model

**Status:** foundational geometry implemented; device-to-world mapping, target arbitration and event delivery remain in progress.

This document specifies the first spatial input boundary for ORRERY. It complements [ADR-0001](../adr/0001-spatial-interaction-and-hyrx.md) and the [OpenUSD prim schema](OPENUSD_PRIM_SCHEMA.md).

## Ownership

- Smithay owns physical input acquisition, native Wayland surface lifecycle, keyboard focus, pointer capture and client event delivery.
- The compositor's spatial interaction layer interprets normalized input as world-space queries and resolves geometric candidates. It does not own domain identity or Workspace/Context policy.
- Node owns canonical ORRERY identities and authorization policy.
- OpenUSD describes composed scene geometry and transforms. It is not queried as a mutable event queue and does not own live device, focus or capture state.
- Hyrx is the communication substrate for cross-process ORRERY services. Ray intersection and target resolution are local compositor work and must not require a broker round trip.

## Coordinate convention

The canonical world frame follows the OpenUSD stage contract:

- Right-handed coordinate system.
- Y-up.
- Metres as the linear unit.
- Wayland surface-local coordinates use a top-left origin, positive X right and positive Y down.
- Workspace-local coordinates describe Window placement relative to a Workspace's work-area frame; they are distinct from world coordinates.
- Workspace views are camera frames defined relative to their Workspace frame. The active view maps world geometry through camera projection into the presentation viewport.
- Output-logical coordinates are a distinct frame; they must not be equated with world metres, Workspace-local coordinates or surface-local coordinates.
- Device adapters transform rays through the active view/viewport mapping into the canonical world frame before geometric queries. The adapter must identify its source frame and calibration; no global DPI assumption is permitted.

The relevant transform chain is surface-local → Window-local → Workspace-local → world → active camera/view → presentation viewport → output-logical. Each transform is explicit and composed in the declared OpenUSD Gf row-vector convention. Hit testing runs in world space after the composed Workspace and Window transforms have been applied; camera projection is used to construct input rays from viewport positions, not to redefine canonical geometry.

A rectangular Wayland presentation plane is described by:

- origin: the world-space top-left corner.
- u_axis: unit world-space direction from left to right.
- v_axis: unit world-space direction from top to bottom.
- width_metres and height_metres: physical extent.
- logical_width and logical_height: current Wayland logical surface extent.

The axes are orthogonal. This is a deliberate first-slice constraint for rectangular surface planes; arbitrary affine/sheared geometry and curved surfaces are not silently approximated. A transformed USD prim must be decomposed into this representation only when its resulting basis satisfies the validation rules.

## Ray and plane query

rust/compositor/src/spatial.rs provides:

- finite Vec3 operations;
- SpatialRay, a world-space half-line with normalized direction;
- validated SurfacePlane geometry;
- finite ray/rectangle intersection;
- SurfaceHit, containing world hit position, ray distance, normalized UV and Wayland logical coordinates.

The query rejects non-finite or degenerate input, parallel rays, intersections behind the ray origin and hits outside the finite rectangle. Workspace-local placement must be composed into the canonical world before the surface plane is queried; it is not a second competing geometry space. Rectangle edges are inclusive. A hit is converted to logical coordinates by scaling normalized U/V by the current logical surface extent; V is already top-to-bottom, so no implicit vertical inversion is applied.

`SurfacePlane::from_frame_mapping` consumes an explicit OpenUSD Gf row-vector affine mapping from one surface-local logical-pixel frame to the canonical world. It checks the mapping owner, affine final column, finite values, declared source-units-per-metre, equal X/Y basis scale and orthogonality before deriving the plane origin, axes and physical extent. The mapping must already represent the composed source-to-world transform; this function does not compose USD hierarchy transforms or query the stage. Missing calibration is a hard miss, not a licence to infer DPI.

The result is geometric evidence only. It does not itself establish that a surface is mapped, visible, eligible, topmost, authorized or interactive. `SurfaceHit::intersection` adapts a surface hit into the common spatial-intersection representation.

## Live surface identity

Each XDG toplevel receives an opaque `SurfaceBindingId` when its native
`WlSurface` is registered. The token contains a compositor-server generation
and a monotonically increasing sequence. It is not a Wayland object ID, USD
prim path, Window ID, Presentation ID, durable identifier or authorization
credential.

The compositor keeps the native `WlSurface` behind a local
`SurfaceBindingRegistry`. The mapped-toplevel snapshot carries the opaque
binding ID alongside the native object for compositor-internal rendering.
Unmapping does not retire the binding: a still-live toplevel can remap. The
binding is removed when Smithay reports toplevel destruction. A token from
another server generation cannot resolve in the current registry, and removed
tokens are not reused within a generation.

The Node runtime's `SurfaceBindingId` remains its domain-facing identity.
The compositor token is the native binding-side value that must be explicitly
joined to that runtime identity through the future Hyrx registration contract.
The two are not silently assumed to be the same identifier. That Hyrx
registration, acknowledgement and disconnect/reconnect reconciliation are not
implemented yet.

## Target arbitration and occlusion

`SpatialTargetCandidate<T>` represents a geometric candidate independently
of its target type, allowing a surface plane or a future native 3D collider to
participate in the same arbitration function. The resolver:

- discards invisible candidates and invalid/negative distances;
- ignores non-interactive candidates that do not occlude input;
- chooses the nearest remaining intersection;
- resolves equal-distance candidates by descending stacking order, then stable
  target identity;
- returns no target when the nearest candidate is a visible, non-interactive
  occluder, rather than allowing input to pass through it.

This is geometric arbitration only. The scene adapter must supply composed
visibility, input eligibility, occlusion policy and stacking order. Those
values are not inferred from prim existence or from a hit alone.

## Workspace navigation is not input focus

The Rust compositor support layer now provides a clock-agnostic `CameraTransition`: it interpolates world-space position with smoothstep easing and orientation with shortest-arc quaternion slerp. The renderer supplies frame deltas; retargeting starts from the current interpolated pose. `CameraPose::from_openusd_matrix` decodes rigid OpenUSD Gf row-vector transforms, and `compose_with_parent` composes a Workspace-local camera pose into its Workspace world pose. This is a deterministic math primitive, not yet connected to Workspace-switch commands, Hyrx, the session layer or the live renderer.

The active Workspace identifies the current spatial navigation destination. It is not a visibility filter and does not determine pointer hover, keyboard focus, pointer capture or activation target. During a Workspace transition, the Presentation Engine moves the view through the shared world; the spatial input layer resolves against the current composed scene generation and active camera pose. A hit or pick produced against a superseded view/scene generation must be rejected or re-resolved.

## Interaction state is not one focus variable

The live interaction model must keep these relationships independent:

- **Hover target:** the current geometric/semantic target under a source.
- **Keyboard focus:** the target receiving keyboard input.
- **Pointer capture:** the target retaining a source during a drag or other captured interaction.
- **Activation target:** the target of a discrete activation action.

A conventional 2D desktop policy may coordinate these relationships, but the underlying model must not collapse them. For example, a pointer can hover one surface while keyboard focus remains on another, and an active drag can retain capture after the ray leaves the captured surface.

## Next implementation stages

1. Bind stable Smithay surface identities to stable presentation-object identities without deriving identity from USD prim paths.
2. Derive validated world-space surface planes from revisioned scene snapshots and explicit SceneFrameMapping calibration.
3. Resolve multiple hit candidates with deterministic ordering, occlusion, visibility and interaction eligibility.
4. Introduce modality-independent semantic actions and independent hover/focus/capture state.
5. Adapt resolved pointer and keyboard semantics into Smithay seat events; advertise seat capabilities only when the corresponding delivery path is live.
6. Add a native 3D target using the same source, candidate and semantic-action pipeline.
7. Measure the local hot path; Hyrx remains outside per-sample geometry and hit-test execution.

## Verification boundary

Unit tests cover normalized ray construction, front-facing intersection, surface-local coordinate mapping, inclusive edges, rotated plane basis, parallel rays, behind-origin rays, out-of-bounds hits, invalid geometry, explicit frame-mapping calibration/owner validation and generation-scoped surface-binding lifecycle.

These tests do not yet prove USD transform extraction, output calibration, production scene-snapshot ingestion, native 3D collider intersection, input device delivery, Wayland focus/capture semantics, physical hardware behaviour or Hyrx performance.


## COSMIC review: device-to-client delivery

The compositor input path is not complete when a device is enumerated or a capability is advertised. The required route is backend event → seat/device association → shortcut/grab arbitration → target/focus/capture resolution → ordered Wayland event delivery → release/removal cleanup. XWayland grabs and pointer constraints belong to this seat-level policy. Keep hover, keyboard focus, pointer capture and activation target independent. See [Lessons from COSMIC Comp](COSMIC_COMP_LESSONS.md).
