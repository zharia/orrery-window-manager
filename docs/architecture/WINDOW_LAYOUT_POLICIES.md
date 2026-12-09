# Window Layout Policies

**Status:** normative product and architecture specification; implementation is not implied by this document.

ORRERY supports three first-class Workspace window-layout policies: **tiling**, **scrolling** and **floating**. They are policies for arranging ordinary native top-level windows, not separate window types or application runtimes.

## 1. Product requirements

1. Every Workspace has exactly one active primary layout policy: `tiling`, `scrolling` or `floating`.
2. **Tiling is the default policy** for newly created Workspaces and for existing Workspaces without an explicit saved policy.
3. Tiling follows the established i3/Sway interaction and arrangement model: a tree of containers, explicit horizontal/vertical splits, directional focus and movement, deterministic insertion, and user-controlled resizing.
4. Scrolling follows the Niri model: a horizontally navigable sequence of columns, with windows arranged within columns, focus-driven navigation and configurable column sizing. The workspace is a continuous strip rather than a grid of fixed pages.
5. Floating follows conventional desktop behaviour: windows retain independent Workspace-local positions and sizes, can overlap, and are moved/resized directly.
6. Users can change a Workspace's policy at any time. A policy change must not change Workspace membership, Context association, process state or native surface identity.
7. Layout policy is Workspace-scoped. Different Workspaces may use different policies simultaneously.
8. A user may explicitly mark an individual window as floating while the Workspace uses tiling or scrolling. Such a window is an overlay exception, not a fourth Workspace policy.
9. Dialogs and other transient surfaces follow their parent/client relationship and protocol semantics; they must not be blindly inserted as independent tiled or scrolling windows.
10. Layout must operate on native Wayland toplevels, including XWayland toplevels, without requiring application cooperation or Hyrx.

## 2. Ownership and authority

- **Node runtime** owns the canonical Workspace layout policy, durable layout tree/column arrangement, user preferences and policy changes. It validates and persists semantic layout commands.
- **Smithay compositor** owns native surface lifecycle, current focus, stacking, input, configure/ack sequencing, geometry application and actual presentation. It executes bounded, validated layout results and reports native facts.
- **OpenUSD** represents the composed spatial result and durable Workspace-authored arrangement. It is not the authority for focus, surface lifecycle or policy decisions.
- **Renderer** consumes the resulting scene and does not calculate or mutate the canonical layout.
- **Hyrx** may carry asynchronous cross-process policy commands/events. It is not in the per-frame or per-input layout hot path.

The compositor must remain able to host and arrange clients in its basic default policy without Node/Hyrx availability. The initial native implementation may own a bounded local policy executor; Node integration later becomes the canonical durable policy authority. Do not introduce synchronous IPC, database access, USD stage mutation or expensive tree traversal into Wayland input callbacks or frame submission.

## 3. Shared layout model

A Workspace layout consists of:
- a Workspace-level policy identifier and version;
- a set of managed toplevel windows, each with stable ORRERY identity and one Workspace assignment;
- policy-specific durable arrangement state;
- per-window transient state (mapped, minimized if supported, fullscreen, maximized, floating override, urgency and configure state);
- computed Workspace-local rectangles/transforms for the current output/view;
- a focused window/container reference, which is session state rather than durable arrangement identity.

The layout engine receives a revisioned snapshot and produces a deterministic layout result. A result identifies each window, its target Workspace-local geometry, presentation role and any required configure operation. Applying a result must preserve stable window identity. Stale revisions are rejected or recomputed; partial application must not publish a false successful layout revision.

Layout geometry is expressed in Workspace-local coordinates and converted through the existing explicit Workspace/output frame mappings. Do not conflate logical pixels with world metres or infer a global DPI. The 2D desktop layout is a first-class presentation mode in the spatial scene: windows remain attached to their Workspace frame, and camera navigation remains independent of layout policy.

Policy changes are explicit transactions:
1. capture the current window set, stable identities, effective geometry and focus;
2. construct the target policy state using deterministic conversion rules;
3. validate constraints and produce a complete target layout;
4. apply native geometry/configures;
5. publish the new policy and revision only when the transition is accepted;
6. preserve recoverable prior state if the transition fails.

A policy change never silently changes Workspace assignment. Windows that cannot be tiled/column-managed (for example, protocol-constrained transient surfaces) retain their appropriate special role.

## 4. Tiling policy — i3/Sway model (default)

Tiling uses a persistent container tree rather than a flat list of rectangles.

### 4.1 Tree and split semantics

- A leaf represents one managed toplevel window.
- A split container has an ordered child list and one orientation: horizontal (side-by-side) or vertical (stacked).
- A container may contain nested split containers. The tree supports arbitrary mixed horizontal/vertical composition.
- Each split stores relative child allocation weights. Resizing adjusts weights while preserving the tree and sibling order.
- A container may expose tabbed or stacked presentation as an explicit container layout mode; this changes presentation of its children, not their identity or Workspace membership.
- A single leaf fills the available tiling region, subject to declared minimum-size constraints and configured gaps/borders.

### 4.2 Insertion and focus

- New ordinary windows are inserted adjacent to the focused leaf in a deterministic location. The default insertion rule creates a split using the current/default split orientation; it must not randomly rearrange existing windows.
- The default split orientation is horizontal for a new sibling unless the user has selected a different orientation or an explicit directional insertion command determines it.
- Directional focus moves to the geometrically adjacent eligible leaf/container. It must not depend on pointer position.
- Directional move reparents the focused leaf into the requested neighbouring position while preserving its identity and, where possible, its subtree.
- Focus and selection are distinct from hover. Keyboard focus remains governed by Smithay's seat and native focus rules.
- A focused container may be split horizontally or vertically; the user can change a container between split, tabbed and stacked presentation modes.

### 4.3 Resizing and constraints

- Keyboard-driven directional resizing is a first-class operation.
- Pointer-driven boundary resizing may be supported, but must update split weights rather than detach a window from the tree.
- The engine must respect client minimum/maximum size hints where feasible, with deterministic conflict handling when sibling constraints cannot all be satisfied.
- Gaps, borders, inner/outer spacing and default split orientation are configurable per Workspace or inherited from user defaults.
- Fullscreen is a temporary presentation state that suspends the visible tiling arrangement without destroying the underlying tree. Leaving fullscreen restores the same tree and weights.
- A per-window floating override removes that leaf from normal tiling allocation and presents it as an overlay; toggling it back reinserts it at its prior logical tree location where possible.

### 4.4 Expected interaction vocabulary

The policy must provide equivalents for: focus left/right/up/down; move window left/right/up/down; split horizontal/vertical; change layout to tabbed/stacked; grow/shrink in a direction; toggle floating; toggle fullscreen; and change Workspace layout policy. Exact key bindings are configurable and are not prescribed by this document.

## 5. Scrolling policy — Niri-inspired column model

Scrolling is a horizontally navigable sequence of columns. It is not a conventional fixed-grid tiler and not merely a viewport that clips a large canvas.

### 5.1 Column model

- A Workspace contains an ordered horizontal sequence of columns.
- A column contains one or more windows arranged vertically. A single-window column is the default.
- Each column has a width mode/target width and a stable position in the sequence.
- Windows within a multi-window column have vertical allocation weights and may be focused/selected independently.
- The active/focused column is brought into the usable viewport by horizontal scrolling; neighbouring columns remain part of the same continuous Workspace.
- Column widths may use configured presets (for example, narrow, normal, wide and full-width) plus an explicit custom width. Presets are semantic choices, not hard-coded pixel constants.
- The default insertion behaviour creates a new column adjacent to the focused column. An explicit command may insert a window into the current column instead.
- A column may be expanded to the available width; returning to its prior width restores its previous width mode.

### 5.2 Navigation and focus

- Focus navigation within a column moves between its vertically arranged windows.
- Horizontal focus navigation selects the adjacent column and scrolls it into view.
- Moving a window horizontally moves it between columns or creates a new column according to the explicit command; it must not unexpectedly reorder unrelated columns.
- The viewport follows focus with a smooth, interruptible horizontal transition. A new target supersedes an in-flight transition from its current interpolated position.
- Scrolling the viewport manually does not by itself change keyboard focus. Focus, hover, pointer capture and viewport position remain separate state.
- The layout must keep the focused window fully usable and must not make off-viewport columns inaccessible to keyboard navigation.

### 5.3 Geometry and sizing

- Column width is selected from the configured width mode, available viewport width and client constraints.
- Windows in a column are vertically allocated using explicit weights/stacking semantics; constraints must be handled deterministically.
- Oversized columns or windows may be clipped by the viewport only as a presentation effect; their canonical geometry and identity remain intact.
- Gaps and spacing are configurable. The policy must avoid gratuitous reflow when a new column is added.
- Fullscreen and per-window floating overrides are temporary presentation states and must preserve the underlying column arrangement.

### 5.4 Distinction from Workspace navigation

Niri-style horizontal column scrolling is **inside one Workspace**. ORRERY's spatial Workspace switching is a separate camera/navigation operation between Workspace frames in the shared world. Scrolling columns must not create new Workspaces, alter Workspace membership or repurpose the Workspace camera transition.

## 6. Floating policy

- Each window has an independent Workspace-local position and size.
- Windows may overlap; stacking order is explicit and deterministic.
- New windows receive a predictable initial placement that avoids obscuring the focused window where practical.
- Pointer drag moves the window; edge/border drag resizes it. Keyboard move/resize commands are available.
- Focus policy remains configurable, with click-to-focus as the initial baseline. Raising a window and focusing it are coordinated but remain distinct operations.
- Fullscreen is a separate temporary state and does not erase the saved floating geometry.
- Toggling from floating to tiling or scrolling inserts the window using the target policy's deterministic insertion rule. Toggling back to floating restores the last valid floating geometry when available.

## 7. Special surfaces and exceptions

- XDG transient parents, modal dialogs, popups, menus and subsurfaces retain protocol-defined parent/positioning semantics. They are not independent layout leaves unless explicitly promoted to independent toplevels.
- Layer-shell surfaces, panels, desktop backgrounds and exclusive zones are not ordinary Workspace windows and are outside these three policies.
- Fullscreen, maximized and minimized states are orthogonal presentation states; they must not corrupt the underlying tree or column model.
- A client may request geometry through XDG configure semantics, but the compositor's layout policy remains authoritative for the final managed geometry. Configure/ack/commit sequencing must be respected.
- XWayland windows enter the same policy model after native toplevel association; X11-specific hints are adapted at the protocol boundary.

## 8. Persistence and OpenUSD projection

The canonical durable layout policy and policy-specific arrangement belong to the Workspace domain state, not to native surface objects or USD prim paths.

Persist:
- Workspace policy (`tiling`, `scrolling`, `floating`) and schema version;
- tiling container tree, child order, split orientation, split weights and container presentation modes;
- scrolling column order, per-column width mode/target width, window order and vertical allocation weights;
- floating window positions, sizes and stacking order;
- per-window floating override and last-known floating geometry;
- user-configured policy defaults and spacing/size presets.

Do not persist as durable arrangement:
- native pointers, Wayland object IDs, XWayland XIDs or surface-binding tokens;
- output-specific transient configure serials;
- current pointer capture, hover or in-flight animation state;
- a computed rectangle as the sole representation of a tiling/scrolling relationship.

The OpenUSD Workspace prim projects the active policy and durable arrangement metadata. Window prims project their current Workspace-local transforms and explicit layout role. Computed transforms may be published into the runtime projection layer; durable policy/tree/column state is authored in the appropriate Workspace layer or represented by a versioned Workspace layout payload referenced from it. Session-only viewport offset, focused column and in-flight scroll transition belong in the session layer. The precise payload encoding must be versioned and validated; prim paths are never stable identifiers.

## 9. Multi-output and spatial behaviour

- The initial layout is computed against the Workspace's active presentation viewport/output geometry.
- Moving a Workspace between outputs or changing output scale/available geometry triggers a deterministic reflow, not a change of policy or arrangement identity.
- Tiling split weights and scrolling column width modes survive viewport changes; floating positions are clamped or transformed according to an explicit, deterministic policy.
- A Workspace remains a spatial work area. Layout policy determines relative placement within its frame; it does not determine Workspace membership, camera pose, world location or visibility.
- A future 3D/spatial presentation may transform or distribute the same logical arrangement, but must preserve the policy's ordering, adjacency and focus semantics. It must not create a second independent window-layout authority.

## 10. Implementation sequence and acceptance

Implement after the Working Core MVP gate and in the Workspace/spatial milestone (M004); this specification does not authorise expanding the active M001 compositor-core scope.

Recommended sequence:
1. Introduce the versioned Workspace layout-policy contract and default-to-tiling migration.
2. Implement deterministic tiling tree and native geometry/configure application.
3. Add floating overrides, fullscreen preservation and policy conversion.
4. Implement scrolling columns, width modes, focus-follow and smooth viewport transitions.
5. Persist/recover Workspace policy and arrangement; project to OpenUSD.
6. Add multi-output reflow and cross-policy edge-case handling.

Acceptance requires:
- A new Workspace starts in tiling mode without user configuration.
- Two or more native Wayland clients tile predictably; split, directional focus/move, resize and close preserve the tree.
- A Workspace can switch to scrolling; columns can be navigated by keyboard, focus follows the viewport smoothly, and column/window ordering remains stable.
- A Workspace can switch to floating; windows overlap, move, resize, focus and raise correctly.
- Different Workspaces can simultaneously use different policies.
- An individual window can float above a tiling/scrolling Workspace and rejoin without losing its logical placement.
- Dialogs/popups/transients behave correctly and are not accidentally tiled.
- Policy and arrangement survive restart; no native handles are persisted.
- Layout changes do not alter Context/process lifecycle, Workspace membership or spatial Workspace navigation.
- CI verifies deterministic policy/layout logic; target-hardware acceptance verifies real client configure/input/presentation behaviour.

This work is gated by M001 acceptance and the M004 dependencies. A passing layout unit test does not prove correct native configure sequencing, input, GPU presentation or target-hardware behaviour.
