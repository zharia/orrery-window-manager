# Window Manager and Spatial Desktop Inspiration Catalogue

- **Status:** Research reference; not an architectural decision or implementation authorisation.
- **Purpose:** Preserve the complete set of projects identified in the initial ORRERY comparative survey, with their interaction models, fundamental UI/UX principles, differences from ORRERY and bounded lessons for future investigation.
- **Scope:** Fourteen projects from the supplied comparative survey. This is the identified set, not a claim that it exhausts all relevant projects or that every project remains maintained, mature or suitable as a dependency.
- **Source basis:** The initial comparative survey supplied for this catalogue. Descriptions below retain its reported scope; recommendations are ORRERY-specific analysis, not claims made by the projects themselves.

## 1. ORRERY's point of departure

ORRERY combines several concerns that are usually treated separately:

1. A native Wayland compositor and window-management system.
2. A persistent, connected spatial workspace rather than a set of isolated numbered desktops.
3. An articulated origami structure whose application-bearing facets are rigid; settled application content remains planar, rectangular, crisp and undistorted.
4. Independent camera framing, application prominence and environmental depth.
5. An activity-responsive hierarchy: active applications become prominent; transient controls recede during inactivity; the environment becomes more perceptible without making applications unreadable.
6. A persistent 3D environment with genuine temporal evolution and causal continuity.

The projects below are not interchangeable competitors. Some are close interaction precedents, some are compositor engineering references, and some illuminate only a particular spatial, perceptual or animation problem. A 3D desktop, a physically themed desktop and an articulated origami workspace are not the same thing.

## 2. Strongest comparators

### 2.1 Halley — spatial field, landmarks and retrieval

**Classification:** Primary inspiration for spatial workspace interaction and retrieval.

**Description**

Halley treats each display as an effectively unbounded spatial Field. Windows may overlap and be freely arranged. Related windows can be clustered; windows or groups can collapse into spatial landmarks and later be retrieved. Navigation includes camera movement, directional focus, off-screen bearings and history-aware retrieval.

**Fundamental UI/UX principles**
- Spatial position acts as memory: users can remember where work lives rather than which numbered desktop contains it.
- A continuous field supports free arrangement, overlap and grouping without forcing every window into a screen-sized grid.
- Landmarks and collapse/restore reduce visible clutter while retaining a route back to work.
- Directional and history-aware navigation make off-screen content discoverable.
- Per-display spatial fields make multi-output state explicit.

**Contrast with ORRERY**

Halley is a 2D spatial compositor. Its windows are free-positioned objects in a plane; it does not provide ORRERY's articulated origami facet/crease structure, persistent 3D environment or evolving environmental history. Its collapse and decay concepts must not be confused with geometrically constrained folding.

**What ORRERY can learn**
- Make off-screen discovery, directional navigation and spatial retrieval first-class requirements.
- Investigate stable landmarks, clusters and navigation history as ways to preserve spatial memory.
- Define clutter reduction so that collapsing a representation never destroys application identity or state.
- Study its Field, cluster, bearing and history concepts as interaction patterns, not as an ontology to import.

**Inspiration:** **Strong** — continuous spatial navigation, landmarks, clustering, retrieval and clutter management.

### 2.2 TideWM — multiple layout models and the Ocean canvas

**Classification:** Primary inspiration for spatial navigation and a close engineering comparator.

**Description**

TideWM offers three live-switchable modes: conventional tiling, scrolling columns and an infinite canvas called Ocean. Ocean supports free placement, grouping, camera pan and zoom, bookmarks and a world minimap. The project is written in Rust on Smithay.

**Fundamental UI/UX principles**
- Different work habits can be served by distinct layout models without forcing one universal arrangement.
- The Ocean canvas treats the workspace as a navigable continuous space.
- Pan and zoom are camera operations; bookmarks and a minimap support orientation and retrieval.
- Grouping allows related windows to remain spatially associated.
- The implementation demonstrates a contemporary Smithay-based route to multiple layout policies.

**Contrast with ORRERY**

Ocean is a 2D canvas with visual effects, not a persistent, causally evolving 3D world. Its layout modes are not an articulated origami surface. The water aesthetic is not equivalent to ORRERY's environmental model.

**What ORRERY can learn**
- Examine camera semantics, zoom limits, minimap usefulness, bookmarks and workspace persistence.
- Study how layout policy can be separated from compositor lifecycle and input handling.
- Use the multiple-mode approach as a comparison point, while resisting the temptation to make ORRERY's core workspace switch among unrelated metaphors.
- Inspect Smithay integration and the boundary between layout models and compositor responsibilities.

**Inspiration:** **Strong** — camera navigation, spatial bookmarks, overview/minimap concepts and Smithay engineering.

### 2.3 Otto — Smithay compositor and scene-graph architecture

**Classification:** Primary architectural comparator.

**Description**

Otto is a Rust compositor built on Smithay, using a Skia renderer and the lay-rs scene graph. The supplied survey identifies a complete desktop shell, window management, tiling, stacking, Exposé-style views and hardware display-plane support.

**Fundamental UI/UX and architectural principles**
- A compositor can integrate window management and desktop-shell components within a coherent native system.
- Tiling, stacking and overview provide complementary ways to organise and inspect application surfaces.
- A scene graph can structure presentation and rendering concerns.
- Hardware display-plane support is an important consideration in a modern compositor's rendering path.

**Contrast with ORRERY**

Otto retains a conventional desktop metaphor, including dock, top bar and familiar window arrangements. Its scene graph is an implementation reference, not an origami workspace model or a persistent environmental world.

**What ORRERY can learn**
- Inspect Smithay compositor lifecycle, surface ownership, focus/input routing and rendering boundaries.
- Study how its scene graph relates to compositor state and renderer-specific presentation.
- Examine hardware display-plane support and where it is beneficial or constraining.
- Do not import its shell conventions or assume its renderer/scene graph should replace ORRERY's established architecture.

**Inspiration:** **Strong architectural reference; limited visual inspiration** — compositor engineering and rendering-boundary study.

### 2.4 DEsk — material metaphor and coherent rendered environment

**Classification:** Primary inspiration for materiality and integration of environment with interaction.

**Description**

DEsk renders the desktop as a physical desk. Applications appear as paper sheets; windows can be folded, unfolded and discarded. The room, desk and objects share GPU-rendered lighting.

**Fundamental UI/UX principles**
- The desktop metaphor can be expressed in the compositor's rendered scene and interaction model, not merely in wallpaper or theme.
- Material, lighting and object behaviour can reinforce one coherent visual world.
- Application surfaces can be presented as objects with spatial relationships and physical affordances.
- Environmental presentation and interface objects can share a consistent lighting model.

**Contrast with ORRERY**

DEsk is deliberately desk-bound and skeuomorphic. ORRERY is not a literal desk, room, paper-sheet simulation or fixed tabletop. ORRERY's origami is a geometric and kinematic organisation principle; it does not require every surface to look like paper. Its workspace is continuous and spatially navigable, within a replaceable, evolving world.

**What ORRERY can learn**
- Treat material response, lighting and environmental composition as parts of one presentation system.
- Ensure that application surfaces, structural facets and environment feel visually coherent without becoming the same material.
- Explore physical affordances selectively, while retaining the abstract computational character of ORRERY.
- Explicitly reject the literal desk, drawer and dock conventions where they conflict with the approved direction.

**Inspiration:** **Strong, selective** — materiality, lighting and coherent environmental presentation; not its desk metaphor.

### 2.5 CanvasWM — unbounded 2D workspace prototype

**Classification:** Focused interaction prototype.

**Description**

CanvasWM provides freely positioned windows on an unbounded 2D surface, with pan, zoom, momentum scrolling, directional navigation and overview. The survey identifies Smithay in its technology landscape, while noting that its DRM/KMS backend was marked work in progress.

**Fundamental UI/UX principles**
- Windows can occupy a continuous surface larger than the visible display.
- Camera pan and zoom support navigation without requiring workspace pagination.
- Momentum scrolling can make movement through a large canvas feel continuous.
- Directional navigation and overview offer complementary ways to find content.

**Contrast with ORRERY**

CanvasWM is a 2D surface model. It does not provide an articulated facet/hinge graph, 3D environment or temporal ecology. The supplied survey characterises it as small and early-stage, so it should not be treated as a mature implementation foundation.

**What ORRERY can learn**
- Examine the simplest possible semantics for camera movement, momentum and overview.
- Keep camera motion independent from persistent application placement and fold state.
- Use it as a focused prototype/reference rather than a dependency or architectural authority.

**Inspiration:** **Moderate** — bounded study of infinite-canvas navigation and camera/placement separation.

## 3. Spatial and immersive desktop experiments

### 3.1 Simula — Linux VR desktop

**Classification:** Inspiration for 3D application placement and interaction.

**Description**

Simula is a Linux VR desktop that places conventional application windows in a 3D virtual environment. The survey describes it as built around Godot and compatible with Monado-supported headsets.

**Fundamental UI/UX principles**
- Conventional application windows can be placed and manipulated as objects in a spatial environment.
- Depth, distance and spatial placement can organise applications beyond a flat desktop.
- Selection and focus become spatial interaction problems, not merely 2D pointer targeting.
- A 3D environment can provide context for otherwise conventional application surfaces.

**Contrast with ORRERY**

Simula is headset-dependent VR. ORRERY is a native desktop compositor intended for a conventional display; it must communicate spatial hierarchy without assuming head tracking or immersive hardware. Simula's Godot-based approach is not an architectural prescription for ORRERY.

**What ORRERY can learn**
- Study spatial selection, focus, occlusion, depth ordering and the ergonomics of manipulating application surfaces.
- Identify which 3D interaction ideas survive when reduced to a single fixed viewpoint.
- Preserve ordinary application surfaces and their input semantics while changing their presentation context.

**Inspiration:** **Selective** — 3D application placement, focus and spatial interaction; not headset dependence or engine choice.

### 3.2 3dux — head-coupled perspective on an ordinary display

**Classification:** Research inspiration for spatial perception and depth cues.

**Description**

3dux is a research prototype using head-coupled perspective, off-axis projection and hand gestures to create depth-aware interfaces on an ordinary display. The survey describes a browser demo and a Linux distribution as being on its roadmap.

**Fundamental UI/UX principles**
- Viewpoint-dependent perspective and parallax can communicate depth on a flat physical display.
- The user's viewpoint can become an input to spatial presentation.
- Gestures can complement conventional pointer interaction.
- Spatial perception need not always require a VR headset.

**Contrast with ORRERY**

3dux investigates display perception and interaction techniques, not a full compositor or persistent desktop world. Head-coupled projection assumes tracking and calibration that ORRERY cannot require for its baseline experience.

**What ORRERY can learn**
- Study whether restrained parallax and perspective improve spatial awareness on a conventional monitor.
- Treat viewpoint tracking as an optional enhancement, never a dependency for comprehension or navigation.
- Compare static depth cues against motion-based cues for comfort, legibility and disorientation.
- Apply the principle cautiously: ORRERY's application content must remain planar and undistorted.

**Inspiration:** **Selective research inspiration** — subtle depth cues and perspective; optional tracking only.

### 3.3 Zwin — XR-native Wayland spatial extension

**Classification:** Inspiration for Wayland compatibility in spatial presentation.

**Description**

Zwin is described as a VR-native Wayland extension that places 2D Linux applications and 3D applications side by side in XR.

**Fundamental UI/UX principles**
- Existing 2D applications can coexist with native 3D content in a spatial environment.
- Wayland application compatibility can be retained while introducing a new presentation context.
- Spatial presentation need not imply that every application is rewritten as a 3D application.

**Contrast with ORRERY**

Zwin is XR-first and headset-dependent. ORRERY is a native desktop compositor with a spatial workspace on a conventional display. ORRERY's environment is not intended to turn every application into a 3D object.

**What ORRERY can learn**
- Study the boundary between ordinary Wayland surfaces and spatial presentation.
- Preserve application compatibility while allowing compositor-owned spatial composition.
- Keep application semantics and lifecycle separate from renderer-specific geometry.

**Inspiration:** **Selective** — Wayland surface compatibility and separation of application content from spatial presentation.

### 3.4 Frametop — VR multi-display and multi-input desktop

**Classification:** Inspiration for spatial multi-display organisation and alternative input modalities.

**Description**

Frametop is a VR desktop for arranging real monitor outputs and application windows as panels. The survey lists mouse, controller, hand, eye and voice input.

**Fundamental UI/UX principles**
- Multiple physical displays and application windows can be represented together in a spatial environment.
- Users may select from several input modalities rather than relying on one pointer.
- Spatial panel arrangement can support different working configurations.
- A desktop can act as a spatial presentation layer over existing displays and applications.

**Contrast with ORRERY**

Frametop is primarily a VR presentation and input layer over existing desktop systems. ORRERY is intended to own the native compositor and workspace model rather than merely re-present an existing desktop in VR.

**What ORRERY can learn**
- Consider input abstraction so that keyboard, pointer and future modalities share coherent interaction semantics.
- Study multi-display spatial composition and how physical-output identity is represented.
- Do not introduce eye/hand/controller input merely because it is available; each modality must solve a demonstrated task better than the baseline.

**Inspiration:** **Selective** — multi-display spatial organisation and modality-independent interaction concepts.

### 3.5 Spatial Desktop — WebXR presentation of an existing desktop

**Classification:** Inspiration for bridging an existing compositor and a spatial presentation layer.

**Description**

Spatial Desktop projects a Hyprland desktop, individual windows and virtual machines into a WebXR environment as interactive panels. The survey identifies IWSDK as part of its foundation.

**Fundamental UI/UX principles**
- An existing desktop can be projected into a spatial environment without replacing its underlying window manager.
- Whole-desktop and individual-window presentation can coexist.
- Virtual machines can be represented alongside ordinary desktop windows.
- WebXR can serve as a spatial interaction/presentation layer over existing systems.

**Contrast with ORRERY**

Spatial Desktop is a WebXR layer, not a replacement compositor or native spatial workspace. ORRERY owns native Wayland lifecycle, input and workspace presentation; it is not simply a remote panel viewer.

**What ORRERY can learn**
- Study the separation between source desktop/window identity and its spatial representation.
- Examine how individual windows are selected and manipulated when projected into another coordinate system.
- Treat this as a boundary/interop reference, not a model for ORRERY's native architecture.

**Inspiration:** **Selective** — desktop-to-spatial presentation boundaries and compatibility.

## 4. Other useful references

### 4.1 fwm — rigid-body window physics

**Classification:** Inspiration for physically coherent window motion.

**Description**

The survey identifies rigid-body window physics, momentum, collision and continuous desktop strips as fwm's notable features.

**Fundamental UI/UX principles**
- Window movement can have inertia and momentum rather than stopping instantaneously.
- Collision and spatial continuity can make manipulation feel physically coherent.
- Continuous desktop strips provide a navigable arrangement beyond isolated screen regions.

**Contrast with ORRERY**

The survey does not identify an origami model or persistent 3D world. Window rigid-body motion is not equivalent to rigid-facet origami: ORRERY's facets are connected by explicit hinges and constrained fold kinematics, not arbitrary free-body collisions.

**What ORRERY can learn**
- Study bounded inertia, momentum, collision response and interruption behaviour.
- Use physical motion only where it clarifies manipulation; avoid playful physics that impairs precision.
- Keep window-motion physics distinct from crease/hinge kinematics.

**Inspiration:** **Selective** — motion feel, inertia and collision principles, not workspace geometry.

### 4.2 Aqueous — compositor-side motion and effects

**Classification:** Inspiration for compositor-owned animation and focus-aware presentation.

**Description**

The survey identifies compositor-side motion, Vulkan effects, focus-aware opacity and integrated layout policy.

**Fundamental UI/UX principles**
- Motion and visual effects can be compositor responsibilities rather than application responsibilities.
- Focus can influence presentation properties such as opacity.
- Layout policy and animation can be coordinated at the window-management layer.
- GPU effects can be integrated into the compositor's presentation path.

**Contrast with ORRERY**

Aqueous is primarily conventional 2D window management. Its effects do not amount to a persistent spatial environment or articulated origami workspace. Its Vulkan path should not be assumed compatible with ORRERY's selected rendering architecture.

**What ORRERY can learn**
- Keep application clients unaware of compositor-owned transitions and emphasis.
- Study focus-aware presentation policies and animation scheduling.
- Treat opacity carefully: never reduce secondary application legibility or make focus ambiguous.
- Reuse principles, not renderer-specific code or assumptions.

**Inspiration:** **Strong subsystem inspiration** — compositor-owned transitions, focus-aware presentation and animation policy.

### 4.3 Atrium — room-based spatial memory

**Classification:** Inspiration for spatial memory and stable workspace locations.

**Description**

The survey identifies Atrium as using stable workspace locations and a deliberate room metaphor to support spatial memory.

**Fundamental UI/UX principles**
- Stable locations can help users remember where work belongs.
- A room metaphor can give a workspace recognisable spatial context.
- Spatial identity can be more memorable than an abstract workspace number.

**Contrast with ORRERY**

Atrium organises work through rooms rather than one continuous articulated world. ORRERY's environment is a surrounding, replaceable world; application arrangement is user-owned and is not dictated by room boundaries.

**What ORRERY can learn**
- Investigate persistent landmarks and location consistency as aids to orientation.
- Consider whether environmental regions can provide optional memory cues without becoming mandatory containers.
- Preserve free navigation and user-authored arrangement; do not force an application into a room because of its category.

**Inspiration:** **Selective** — spatial memory, stable landmarks and environmental identity; not room-based workspace partitioning.

### 4.4 Umbriel — Rust compositor engineering

**Classification:** Secondary architectural reference.

**Description**

The survey identifies Umbriel as a Rust compositor with layout policies, per-output workspaces and animation.

**Fundamental UI/UX and architectural principles**
- Layout policy can be explicit and modular.
- Workspace state can be scoped to individual outputs.
- Animation can be integrated into a compositor's presentation model.
- A Rust compositor provides another implementation point of comparison.

**Contrast with ORRERY**

The survey describes conventional layouts and desktop-shell assumptions, not a continuous spatial field, articulated geometry or evolving 3D environment.

**What ORRERY can learn**
- Compare per-output workspace semantics and policy boundaries.
- Study how animation state interacts with layout and compositor lifecycle.
- Use it as an additional engineering reference, not as evidence that ORRERY should adopt conventional shell behaviour.

**Inspiration:** **Moderate architectural reference** — output-scoped workspace policy and compositor animation.

## 5. Cross-project study map

| ORRERY concern | Projects to study | Principal question |
|---|---|---|
| Spatial workspace and retrieval | Halley | How are landmarks, clusters, history and off-screen windows represented and retrieved? |
| Camera, pan, zoom and overview | TideWM, CanvasWM, Halley | How are camera state, navigation, bookmarks and workspace placement kept distinct? |
| Native compositor architecture | Otto, TideWM, Umbriel | How are surfaces, focus, input, outputs, layout and rendering boundaries organised? |
| Materiality and environmental presentation | DEsk | How can lighting, materials and environment form one coherent presentation without literal skeuomorphism? |
| Spatial perception on a conventional display | 3dux | Which parallax and perspective cues improve depth without requiring a headset or distorting content? |
| 3D application interaction | Simula, Zwin, Frametop | How are focus, selection, occlusion and ordinary application surfaces handled in spatial contexts? |
| Desktop-to-spatial interoperability | Spatial Desktop, Zwin | How is application identity preserved across presentation coordinate systems? |
| Motion and physical response | fwm, Aqueous | How should inertia, collision, focus transitions and compositor-owned animation behave? |
| Spatial memory and environmental landmarks | Atrium, Halley | Can stable landmarks improve orientation without constraining user-authored layout? |

## 6. Priority and recommended use

### Highest-priority source-level study

1. **Halley** — strongest interaction comparator for spatial memory, landmarks, clustering and retrieval.
2. **TideWM** — strong comparator for infinite-canvas navigation, camera semantics, persistence and Smithay implementation.
3. **Otto** — strongest engineering comparator for a contemporary Smithay compositor and scene-graph/rendering boundaries.
4. **DEsk** — strongest visual/material comparator for coherent rendered environment and application presentation, with its literal desk metaphor explicitly excluded.

### Focused subsystem investigations

- **CanvasWM:** simple camera and infinite-canvas mechanics.
- **Aqueous:** compositor-owned motion and focus-aware presentation.
- **fwm:** inertia, collision and physically coherent motion.
- **3dux:** depth cues and perspective on a conventional display.
- **Simula and Zwin:** 3D application focus and Wayland surface compatibility.
- **Frametop:** multi-display spatial organisation and alternative input modalities.
- **Spatial Desktop:** projection of existing desktop/window identity into a spatial presentation.
- **Atrium:** stable spatial memory and landmarks.
- **Umbriel:** output-scoped workspace policy and compositor animation.

These priorities express research value, not a dependency recommendation. Source-level review must separately establish project status, technical fit, security posture, licence and code-reuse conditions before any code is considered.

## 7. Guardrails for applying inspiration

1. **Do not conflate spatial similarity with architectural equivalence.** Floating windows in a 3D scene do not constitute an origami workspace; a paper-like window fold is not necessarily rigid-foldable articulation.
2. **Do not import whole metaphors.** ORRERY is not a desk, room collection, VR panel wall, water canvas or conventional desktop shell.
3. **Preserve ordinary application surfaces.** Applications continue to provide normal Wayland surfaces. Settled content remains planar, rectangular, correctly proportioned, crisp and interactive.
4. **Keep geometry formal.** Persistent folds belong to a validated facet/hinge model. Do not substitute arbitrary rigid-body physics or unconstrained mesh animation for crease kinematics.
5. **Keep camera and workspace state separate.** Pan/zoom must not mutate application placement or fold configuration.
6. **Keep environment and application semantics separate.** Environmental landmarks may aid orientation but cannot own application identity, layout, focus or lifecycle.
7. **Make spatial controls discoverable without permanent chrome.** Minimap, bookmarks, bearings, history and overview are candidate mechanisms; ORRERY's approved direction still excludes persistent docks/toolbars.
8. **Preserve the application-first hierarchy.** Depth, parallax, opacity and environmental effects must never compromise active-app prominence, secondary-app legibility or input mapping.
9. **Evaluate performance and accessibility.** Motion, tracking, 3D effects and alternative input are optional only where they add measurable value; reduced-motion and low-effects modes remain first-class.
10. **Review licences before reuse.** A project can be an excellent design reference while being unsuitable as a code dependency.

## 8. Relationship to other ORRERY documentation

- [Art Direction](../design/ART_DIRECTION.md) defines the approved workspace, environment, hierarchy and visual constraints.
- [Computational Origami Algorithms, Representations and Libraries](COMPUTATIONAL_ORIGAMI_ALGORITHMS.md) defines the formal geometric and algorithmic vocabulary for origami implementation.
- [Project Delivery Plan](../../project/DELIVERY_PLAN.md) remains authoritative for milestone sequencing and implementation gates.

This catalogue is a research index. It does not change the delivery plan, authorise implementation ahead of the M001 gate, select dependencies, or supersede architecture decision records.
