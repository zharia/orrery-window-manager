# ADR-0019: Spatial Workspaces and Continuous Navigation

- **Status:** Accepted
- **Date:** 2026-12-07
- **Related:** ADR-0001, ADR-0004, ADR-0017, ADR-0018

## Context

ORRERY's Workspace model has historically been described as a spatial presentation/navigation domain, but parts of the implementation plan and test strategy still use virtual-desktop semantics: hide the previous Workspace's windows and show the next Workspace's windows. That model is inconsistent with ORRERY's purpose as a spatial desktop.

A Workspace is intended to be a work area located in a persistent shared 3D world. Each area has its own spatial frame, contains the presentation placements assigned to it, and defines a view from which that area is ordinarily observed. Navigating between Workspaces should make the spatial relationship between work areas perceptible rather than swapping isolated desktop contents.

## Decision

### 1. A Workspace is a spatial work area

A Workspace is a region/area of the shared ORRERY world, not a virtual desktop or a visibility bucket.

- Its spatial frame establishes an origin and orientation in the canonical world.
- Its Windows are placed relative to that frame and remain assigned to exactly one Workspace at a time.
- Optional bounds or guide geometry may describe the work area's extent. Bounds do not determine membership; Node's canonical assignment does.
- Each Workspace has one default view in the initial model. The view is a camera pose and projection defined relative to the Workspace frame. OpenUSD represents it with a `UsdGeomCamera` under the Workspace scene prim.
- Additional named views may be introduced later without creating new Workspaces or changing Window assignment.

Workspace identity, Window assignment and navigation policy remain Node-owned. OpenUSD owns the composed spatial arrangement and the durable Workspace view definition. The Presentation Engine owns camera evaluation/interpolation and rendering. Smithay remains authoritative for native Wayland surface lifecycle and delivery.

### 2. Workspace navigation is continuous camera movement

Switching to a Workspace means navigating the presentation camera from its current pose to the destination Workspace's default view.

- The transition is continuous and smooth; it is not a camera teleport, scene replacement or desktop-content swap.
- Camera position and orientation are interpolated in world space. Orientation interpolation must avoid Euler-angle discontinuities; quaternion interpolation is the initial implementation direction.
- The transition is transient session/presentation state. It does not rewrite the durable Workspace camera pose or Window transforms.
- A new navigation request may supersede an in-flight transition, beginning from the current interpolated camera pose rather than snapping to either endpoint.
- Active Workspace identity denotes the current navigation destination/area. It is not an execution scope, semantic visibility filter or Window-assignment operation.
- The initial navigation policy uses the Workspace's default view as the destination. Duration, easing and path shaping are Presentation Engine policy and must be configurable/tested; they are not domain identity.

### 3. The shared scene remains composed

All Workspaces and their assigned Windows remain in the shared composed scene while they are not the current navigation destination. A Window outside the current camera frustum is merely not currently visible from that view; it is not semantically hidden, unmapped, destroyed, unauthorised or removed from the scene.

Switching Workspaces MUST NOT:
- hide or show Windows solely because their Workspace is or is not active;
- change Window-to-Workspace assignment;
- change Context membership, process execution or container lifecycle;
- clone a Window into another Workspace;
- overwrite the Workspace's saved default view or durable Window arrangement.

An explicit Window move remains a separate domain operation. It changes the canonical Workspace assignment and the Window's spatial placement through an authorised scene projection.

### 4. Coordinate and authority boundaries

The spatial coordinate chain is explicit:

1. Wayland surface-local coordinates.
2. Workspace-local coordinates, used for Window placement within its work area.
3. Canonical ORRERY world coordinates, composed through Workspace and ancestor transforms.
4. View/camera coordinates and projection.
5. Output-logical and physical presentation coordinates.

No frame is implicitly interchangeable with another. Scene snapshots and input/pick results must carry the scene generation/revision needed to reject stale camera or geometry results. A camera view is a presentation construct, not an authority for Workspace membership or input authorization.

OpenUSD's Workspace prim uses a `UsdGeomXform` for the work-area frame, a child `UsdGeomCamera` for its default view, and Window child prims for assigned presentations. The session layer holds the active navigation target and in-flight camera pose; durable Workspace layers hold the default camera pose and spatial arrangement.

## Consequences

### Positive

- Workspaces become locations in a coherent spatial environment rather than mutually exclusive desktop pages.
- Users can understand where work areas sit relative to one another and navigate between them.
- Windows and applications remain live and spatially persistent while the user navigates elsewhere.
- The same world-space interaction and picking model applies across all Workspaces.

### Costs and constraints

- The Presentation Engine needs a camera/view model and a deterministic, interruptible transition system. The Rust spatial support layer contains `CameraPose`, `CameraTransition` and a revision-aware `WorkspaceNavigationController` that accepts Node-owned navigation intent and rejects stale revisions. Live registry, Hyrx/session and renderer integration remain outstanding. Retargeting currently preserves pose but not velocity continuity.
- Scene composition and picking must distinguish Workspace-local placement from world-space geometry and view/output projection.
- Existing hide/show-on-switch assumptions and tests must be removed.
- The SceneSnapshot v2 contract now exposes the Workspace-local default camera view, and the Python OpenUSD evaluation adapter authors/snapshots a durable `UsdGeomCamera`. The production OpenUSD adapter and Presentation Engine consumption remain outstanding.
- Reduced-motion and transition interruption policies require explicit design and tests.

## Required validation

1. Create two Workspaces with distinct world-space frames and default camera views.
2. Place Windows in each Workspace and verify both remain in the composed scene.
3. Navigate from one Workspace to the other and verify a continuous camera trajectory with no teleport or Workspace-based visibility toggle.
4. Interrupt a transition and verify the next transition starts at the current interpolated camera pose.
5. Verify camera orientation interpolation avoids Euler discontinuities.
6. Verify Window assignment, Context identity, native surface binding and process/container state are unchanged by navigation.
7. Verify Window movement changes canonical assignment and scene placement independently of camera navigation.
8. Verify Workspace default views and arrangements persist while active navigation state and in-flight camera transforms do not.
9. Verify ray construction and hit testing compose Workspace-local transforms into the canonical world and reject stale scene/view generations.

## Non-goals

- Treating each Workspace as a separate scene or independent compositor.
- Hiding, destroying, unmapping or suspending non-active Workspace Windows.
- Requiring a particular spatial arrangement, fixed Workspace topology or transition duration.
- Making camera/view state authoritative for domain membership, execution or authorization.
