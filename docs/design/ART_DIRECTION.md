# ORRERY Art Direction — Articulated Workspace within a Procedural World

- **Status:** Approved design direction; implementation remains gated by the roadmap.
- **UI/UX specification:** [The Articulated Living Workspace](UI_UX_SPECIFICATION.md)
- **Applies to:** M006 visual identity and presentation; M004 spatial-workspace semantics; M007 optional geometric and volumetric enrichment.
- **Canonical plan:** [Project delivery plan](../../project/DELIVERY_PLAN.md)
- **Architecture:** [Presentation Engine](../architecture/PRESENTATION_ENGINE.md), [Terminal Hosting](../architecture/TERMINAL_HOSTING_ARCHITECTURE.md), [Project Scope](../architecture/PROJECT_SCOPE.md)
- **Implementation research:** [Computational Origami Algorithms, Representations and Libraries](../research/COMPUTATIONAL_ORIGAMI_ALGORITHMS.md)
- **Comparative inspiration:** [Window Manager and Spatial Desktop Inspiration Catalogue](../research/WINDOW_MANAGER_INSPIRATION_CATALOGUE.md)

## 1. Creative thesis

ORRERY is an **articulated origami workspace inhabited by a procedural 3D world**. The workspace is the desktop: a connected, navigable arrangement of mostly rectangular application facets joined by a geometrically constrained crease structure. The environment supplies atmosphere, depth, scale and orientation. It is scenery, not another interface and not the organising authority for applications.

The visual hierarchy is activity-responsive:
- **During interaction:** applications—especially the focused or directly manipulated application—become more prominent, crisp and visually authoritative. Nearby facets remain legible and spatially related.
- **During inactivity:** transient HUD and navigation controls auto-hide; application emphasis relaxes without making content unreadable; the environment gradually becomes more perceptible.
- **Across both states:** the workspace and world remain visible as one coherent composition. This is a continuous change in emphasis, not a mode switch or screen saver.

The emotional register is immersive, calm, intelligent and quietly potent. The world may be visually extraordinary at a distance, but it must never compete with active work. Avoid generic cyberpunk dashboards, game HUDs, conventional desktop wallpaper, and a workspace presented as one finite floating platform.

## 2. Visual language

### Form and composition

Application facets are predominantly rectangular, planar and stable. Their content regions MUST remain legible, correctly proportioned and interactive; do not warp text, terminal glyphs, tables, menus or controls. Origami geometry is expressed through the connected sheet, facet arrangement, crease lines, edge treatments, supporting folds and transitions around the application regions—not by deforming application content.


### Settled application surfaces and transitional geometry

A settled application surface MUST resolve to a regular rectangular, planar content region. This is a presentation invariant, not a requirement that every intermediate animation frame retain a rectangular outer silhouette.

During articulated transitions, the presentation layer MAY use a bounded triangular subdivision around and, where technically appropriate, temporarily within the application-surface presentation geometry. Triangular facets may rotate, expand, contract, separate and reconnect to create expressive non-rectangular intermediate silhouettes and trajectories. Their use should be deliberate and limited: triangles are a transition vocabulary, not a permanent tessellation imposed on every application.

Every transition MUST resolve to a valid settled application surface: rectangular content bounds, planar and correctly proportioned content, stable input mapping, legible controls and predictable accessibility geometry. The application continues to supply an ordinary rectangular Wayland surface; it is not required to know about or implement ORRERY's origami transitions. The compositor/presentation boundary owns any temporary geometric treatment and the mapping between presented geometry and the application's local surface coordinates.

This transitional geometry is distinct from persistent workspace crease topology. A temporary triangular subdivision MUST NOT silently rewrite the canonical facet/hinge graph, application identity, workspace arrangement or application state. If a transition changes persistent workspace topology, that change must be represented and validated as an explicit workspace operation, not inferred from animation meshes.

Triangulation is not permission for arbitrary mesh deformation. Facet transforms, adjacency, hinge constraints, collision behaviour, interpolation and hit-testing must have explicit semantics. Text, glyphs, menus, controls and other application content MUST NOT be stretched, skewed or non-uniformly warped. If content cannot remain legible and correctly mapped during an intermediate state, use a transition treatment that preserves the rectangular content plane while articulating its surrounding facets, edge geometry or support structure.

The crease structure is an articulated spatial composition, not a collection of collapsible cards or nested panels. Folding changes the geometric relationship between facets while preserving application identity, state and access. The workspace extends beyond the current view and is freely navigable; it must not read as one finite floating platform. Users own placement and arrangement. The environment does not dictate application positions.

The 3D environment uses procedural architecture, terrain, abstract formations, atmosphere, lighting and distant landmarks. It provides depth and orientation rather than application semantics. The default relationship is a workspace suspended within the world. Environmental geometry may visually echo crease directions or provide spatial landmarks, but it MUST NOT own, parent, constrain or determine application facets.

### Materials and atmosphere

See [Material and Physics Specification](MATERIAL_AND_PHYSICS_SPEC.md) for the renderer-neutral material contract, per-surface material roles, texture-channel requirements and physics integration boundaries.

The visual vocabulary may include architectural silhouettes, monumental abstract forms, terrain, atmospheric haze, volumetric light, restrained reflections, layered depth and carefully composed environmental colour. The environment should be visible and evocative, particularly during inactivity, without becoming visually noisy.

Application surfaces require strong contrast, crisp text and predictable hit targets. Facet edges and crease structures may use restrained illumination to communicate geometry and focus. Avoid excessive bloom, blur, particles, animated noise, glowing outlines and persistent HUD framing. The environment is scenery and orientation; application content remains the foreground authority.

### Motion

Motion is governed by user activity and purpose. Pointer/keyboard/navigation activity raises interface emphasis and reveals transient controls. After pointer inactivity, controls fade away first; over a longer interval, application emphasis gently relaxes and environmental visibility increases. Focused application content remains readable and its state remains apparent. Ambient motion—cloud drift, distant illumination, subtle atmospheric movement—may continue at low amplitude, but animation alone is not the definition of a living environment.

### Temporal evolution

ORRERY's environment is not a static scene with decorative animation. It is a world that continues to become: environmental state changes coherently over time, with continuity, causality and a recoverable history. Seasonal change is a defining example, not a one-off colour filter. Spring growth, summer abundance, autumn senescence and winter dormancy should emerge through related changes in vegetation, ground cover, daylight, solar trajectory, temperature, water and atmosphere. Weather should develop and dissipate as a system; ecological change should respond to environmental conditions; geological and architectural ageing should occur at much slower rates. The environment must express the passage of time through transformation, not merely through moving objects.

Model distinct but interacting temporal scales: seconds (wind, light and atmospheric motion), minutes (mist and cloud development), hours (sun position and shadows), days (weather patterns and short-term ecological response), months (seasonal cycles), years (ecological succession) and longer periods (erosion, sedimentation and ageing). These are conceptual scales, not a requirement for a continuously running high-cost simulation. Use bounded, deterministic or reproducible processes, coarse-grained updates, precomputed transitions and level-of-detail as appropriate. Do not simulate every raindrop, leaf or organism to claim temporal authenticity.

Environmental evolution must be causally coherent. A seasonal transition is not a simultaneous material recolour: changing daylight and temperature influence vegetation; foliage changes, falls and accumulates; ground cover and water conditions respond; atmospheric character follows the same evolving conditions. State should progress from prior state, elapsed time and relevant environmental conditions. Re-entering the desktop must not arbitrarily regenerate a different world or reset its history. Persist the minimal state and provenance needed to continue coherently; detailed simulation state may be reconstructed deterministically where feasible.

Support natural time (real local date, time and appropriate regional seasonal/climatic context), accelerated time for observing longer cycles, and curated time for selecting a temporal state or transition. These are presentation controls, not application-workspace controls. Geographic context must be explicit and configurable: seasonal and climatic behaviour must not assume Northern Hemisphere conventions. A Highveld environment, for example, should be capable of representing its summer-rainfall pattern rather than merely recolouring a temperate autumn/summer asset set. Avoid asserting that one generic seasonal calendar applies everywhere.

The Chromatic Engine participates in evolution: environmental colour distributions, illumination, atmospheric scattering and material response may change as consequences of environmental state. Interface and semantic colour domains remain protected; warnings, errors, focus and selection retain their meaning and sufficient contrast in every season and lighting condition.

Temporal transitions are continuous where perceptually appropriate, interruptible, deterministic or reproducible, and coherent under rapid user input or time changes. They must never delay input, conceal application state or become the only way to understand state. Reduced-motion and low-effects modes remain first-class; they may suppress animation and expensive simulation while preserving the correct temporal state and a legible representation of it. Such modes do not switch to software rendering.

The environment may have distinct histories and temporal behaviours: a regenerating ecosystem, an ancient eroding mineral landscape, or an evolving architectural world. These are different environmental models, not merely skins over one universal simulation.

## 3. Chromatic Engine — algorithmic colour system

The palette is mathematically related and user-adjustable, not a fixed collection of unrelated hex values.

### Colour model

Use OKLCH as the preferred authoring/interpolation space. Generate palettes deterministically from user-facing parameters:
- **Seed hue:** principal environmental hue.
- **Temperature/bias:** warm–cool displacement.
- **Chroma:** intensity and saturation ceiling.
- **Lightness range:** dark-to-light tonal span.
- **Contrast:** separation between semantic surfaces and text.
- **Accent ratio:** frequency of high-energy accents.
- **Environmental character:** optional presets such as deep forest, moss, dusk, canopy, mineral or bioluminescent.

A seed and parameter set must produce the same palette across launches and clients. Use analogous, split-complementary or controlled triadic relationships where appropriate; do not apply one harmony mechanically to every token. Generate tonal ramps and semantic roles from the same source palette.

### Three distinct colour domains

1. **Environmental colour:** atmosphere, background, spatial landmarks and ambient effects. Workspace-specific variation is permitted.
2. **Interface colour:** surfaces, borders, typography, selection, focus and component states. It remains coherent across Workspaces.
3. **Semantic colour:** error, warning, success, information, destructive action and accessibility-critical states. These meanings remain stable when the user changes environmental hue.

Environmental hue may tint interface elements within validated bounds. It must never erase semantic distinction, focus visibility or text contrast. Do not rely on hue alone to convey status.

### Package boundary and outputs

M006 introduces a small, pure, deterministic and renderer-independent design-system package. It should expose source theme parameters, generated palette and tonal ramps, semantic tokens, surface/material roles, typography/spacing tokens, focus/selection/status states, motion/effects preferences, a stable serialisable theme format and terminal palette export.

The Chromatic Engine has no compositor, OpenUSD, renderer or Hyrx dependency. It is not a theme server or runtime service. Clients consume resolved tokens; renderer adapters translate them into backend-specific materials and effects. A Kitty configuration exporter is the initial compatibility adapter, not a Kitty dependency. A future libghostty adapter may consume the same terminal palette if that backend is selected.

Validation includes gamut mapping, contrast checks for text and controls, visible focus states, colour-vision robustness for semantic status and deterministic fixtures. Provide high-contrast and low-effects presets.

## 4. Typography and terminal

Typography should combine a highly legible interface sans with a deliberate monospace family. Font choice is configurable, not a hard-coded dependency. The terminal emulator owns its grid, glyph metrics, cursor, selection, scrollback and text rendering.

The terminal is a first-class ORRERY Workspace surface and central to the product identity. Integration comes from shared palette tokens, supported typography preferences, surrounding surface treatment, focus cues and spatial placement—not reimplementation of terminal rendering.

**Current reality:** M001 launches Kitty with Super+Enter as an ordinary Wayland client. Kitty is not currently embedded in ORRERY and is not a compositor-owned emulator abstraction. Preserve this external-client model through M001. M006 S006-05 evaluates the replaceable terminal-host boundary and libghostty as a candidate; Kitty remains a valid external host. See [ADR-0010](../decisions/ADR-0010-existing-terminal-emulator-and-native-terminal-surfaces.md).

Terminal content remains crisp, aligned and rectangular. Do not render terminal text as curved, extruded or perspective-distorted geometry. Terminal applications remain portable to conventional external terminals.

## 5. Spatial composition and activity-responsive presentation

M004 defines spatial Workspace semantics and navigation. The origami application workspace is a connected, persistent spatial structure whose facets and crease topology are independent of the camera. Panning and zooming change the viewpoint only; folding changes workspace configuration only. Neither operation may implicitly perform the other. Applications retain identity, state and access when folded, off-screen or at reduced overview detail.

The environment is a separate presentation system. It may provide persistent landmarks, atmospheric depth and procedural scenery. Replacing or regenerating the environment MUST NOT alter application identity, layout, crease topology or fold state. Environmental landmarks assist orientation but do not impose layout constraints.

Activity-responsive presentation is a first-class policy, not a decorative afterthought. Derive emphasis from pointer/keyboard activity, application focus, direct application interaction and navigation state. HUD controls reveal on relevant activity and auto-hide after inactivity. Application emphasis relaxes more slowly than HUD visibility; environmental exposure increases gradually. Use hysteresis and separate time constants to prevent flicker. Pointer inactivity alone MUST NOT imply that an application is unfocused or inactive; keyboard focus and ongoing application activity remain authoritative. Provide user-adjustable timing and an option to disable automatic environmental transitions.

### Spatial scale, camera framing and application prominence

Spatial composition MUST give the active application clear visual priority while retaining a perceptible, meaningful view of the environment. Achieve this through coordinated but independent control of camera framing, application prominence and environmental depth—not by making the environment disappear whenever an application receives focus.

Treat the following as distinct presentation dimensions:

- **Camera scale / viewport framing:** controls how much of the workspace and surrounding world is visible. User zoom changes viewpoint and visible extent; it does not change workspace layout, fold configuration, application identity or application geometry.
- **Application prominence:** controls the active application's relative visual scale, placement, depth ordering and emphasis compared with secondary applications. Focus may bring the active application perceptually forward while preserving its native aspect ratio and planar content surface.
- **Environmental depth and exposure:** controls the visible extent and atmospheric readability of the surrounding world. The environment remains visible during active work, especially through the periphery and spaces around the workspace; it must not compete with the active application.

The intended default hierarchy is three spatial tiers: (1) the active application in the foreground, largest and optically crisp; (2) secondary applications in a middle tier, recognisable and accessible without competing for attention; and (3) the environment as an expansive background/peripheral field that supplies depth, atmosphere and orientation. These are perceptual relationships, not mandatory fixed distances or a prescribed three-layer scene graph.

Camera zoom and application prominence MUST remain independently controllable. Zooming out may reveal more workspace and environment without proportionally diminishing the active application's prominence. Zooming in may bring the active application closer without eliminating all environmental context. The presentation system may coordinate these dimensions through bounded policies, but MUST NOT conflate them into one global scale multiplier.

Spatial emphasis MUST preserve application content proportions, crispness, legibility, input mapping and accessibility geometry. Do not obtain prominence through non-uniform scaling, perspective distortion of content, blur that impairs secondary-app access, or arbitrary movement that changes persistent workspace arrangement. Any temporary focus movement is presentation state and MUST NOT mutate canonical application placement or crease topology.

Use subtle scale and depth differences rather than conventional persistent borders, glowing outlines, docks or toolbars as the primary focus signal. Environmental visibility is not a reason to reduce the active application's usable content area. When visual density or available display area makes all three tiers difficult to preserve, prioritise active application legibility, then secondary application access, while retaining environmental visibility where composition permits.

Transitions between prominence and framing states MUST be continuous, interruptible and stable under rapid focus changes and user zoom input. Avoid oscillation or competing camera/focus controllers; define precedence and compose the independent parameters deterministically. Reduced-motion and low-effects modes MUST preserve the same hierarchy without requiring animated scale changes.

The environment and workspace are independently replaceable and independently testable. The initial working surface remains functionally complete without environmental effects.

## 6. Geometry and generative methods

M006 may use inexpensive procedural 2D/SVG geometry, gradients, shader accents or a modest renderer-backed environment to establish visual identity. M007 may later provide advanced geometric methods where measurable value exists.

Candidate techniques include L-systems and recursive branching, phyllotaxis, bounded fractal motifs, reaction-diffusion patterns, mycelial/network fields, conformal scale fields, adaptive detail and precomputed sparse volumes. These are techniques to evaluate, not a mandate to implement every method.

Generated geometry must be deterministic where it affects navigation or layout, bounded in complexity, cancellable, LOD-aware and disposable. Decorative geometry is presentation state, not canonical domain state. Persistent landmarks may live in the presentation scene where they serve orientation; transient particles and shader detail must not become individual semantic entities.

## 7. Architecture and ownership

| Concern | Owner |
|---|---|
| Canonical entities, relationships, Context and Workspace assignment | Domain runtime |
| Persistent spatial composition and presentation-authored state | OpenUSD scene |
| Native Wayland surfaces, input, focus, outputs and presentation policy | Smithay compositor |
| Renderer-specific geometry, shaders, materials, textures and GPU resources | Renderer adapter |
| Design tokens and deterministic palette generation | M006 design-system package |
| Environmental temporal state, history and evolution policy | Dedicated temporal/environment services; renderer-independent state contracts |
| Terminal protocol, glyphs, scrollback and terminal rendering | Adopted terminal emulator |
| Terminal PTY/session coordination and native surface integration | ORRERY terminal integration |
| Process and execution lifecycle | Context/runtime |

The renderer is not the ontology. OpenUSD is not the domain model. React does not own native window lifecycle. Hyrx is not a rendering or input path. The compositor's frame/input path must not wait for palette generation, scene authoring, asset loading or volumetric work.

The current native compositor uses Smithay's EGL/GLES rendering path. The strategic/spatial rendering path is not yet a completed production integration. Renderer selection and interoperation must follow existing Presentation Engine and rendering ADRs; this specification does not imply that wgpu already drives the desktop or silently select a new engine.

## 8. Performance and graceful degradation

The desktop must remain usable with advanced environmental effects disabled. Define explicit budgets for frame time, GPU memory, CPU work, draw calls, asset size and asynchronous preparation before enabling expensive effects.

Use distance/importance LOD, visibility culling, bounded asset paging, resource retirement and demand-driven updates. Do not run perpetual particle, physics, weather, fluid or volumetric simulation merely to make the desktop appear alive.

Hardware acceleration is required by the project. Software rendering is not an acceptable substitute for the supported production path. Reduced-effects mode means fewer effects on the accelerated path, not silent fallback to software rendering.

## 9. Accessibility and interaction

- Contrast, text scale, focus visibility and hit targets take precedence over atmospheric subtlety.
- Keyboard access remains complete for essential operations.
- Focus and selection are distinguishable without animation or colour alone.
- Reduced-motion and low-effects modes are supported.
- Environmental animation must not distract or impair reading.
- Spatial navigation retains a comprehensible 2D/keyboard path.

## 10. Delivery boundaries

| Stage | Appropriate work | Not implied |
|---|---|---|
| M001 | Compositor correctness and acceptance; Kitty remains an external Wayland client | Theme engine, forest environment, launcher, terminal hosting, spatial renderer |
| M004 | Shared spatial Workspace model, coordinate frames, camera views and navigation; neutral landmarks only where required | Finished forest art, theme engine, renderer implementation |
| M006 | Chromatic Engine, design tokens, 2D-first organic visual language, React DOM interface, launcher presentation, terminal palette contract and terminal-host feasibility gate | New compositor architecture, custom emulator, mandatory 3D scene, full procedural forest |
| M007 | Optional adaptive geometry, procedural organic forms, spatial indexing and bounded precomputed volumetric presentation | Real-time weather/physics, mandatory volumetrics, game-engine scope |

### M006 acceptance principles

1. Coherent visual identity spans the origami application workspace, spatial overview, contextual controls, native application surfaces and terminal integration.
2. Application facets remain predominantly rectangular, planar, crisp and interactive; origami geometry governs their spatial articulation without deforming their content.
3. Camera navigation and workspace folding are independent operations with independent state.
4. Activity-responsive emphasis reveals controls and prioritises active applications; inactivity auto-hides transient HUD and gradually increases environmental visibility without making applications unreadable.
5. The environment is independently replaceable and cannot mutate application identity, layout, focus, lifecycle or fold state.
6. Theme generation is deterministic, user-adjustable and serialisable; semantic colours and focus remain stable when environmental parameters change.
7. The environment expresses temporal evolution rather than relying on decorative animation: at minimum, its design contracts account for coherent day/night and seasonal transitions, distinct timescales, geographic context, continuity and natural/accelerated/curated time modes. This is an architectural and visual acceptance principle, not a demand for a full ecological simulator in M006.
8. Environmental state and history are independent of application identity, layout, focus, lifecycle and fold state. Re-entry or renderer replacement does not arbitrarily reset or regenerate the world.
9. The interface remains legible and usable with environmental effects disabled; reduced-motion and low-effects modes preserve temporal state while reducing motion and computational cost.
10. Renderer-specific objects do not leak into canonical contracts. Terminal remains emulator-rendered, crisp and rectangular; Kitty export supports the current external-host path.
11. Performance, accessibility, hardware acceleration and graceful degradation are demonstrated on supported hardware.

## 11. Explicit exclusions

This direction does not authorise turning ORRERY into a game engine or game-like HUD; a conventional desktop wallpaper with windows pasted over it; a finite floating platform as the only workspace metaphor; collapsible webpage-like application panels; deformation of native application content; environment-owned application layout or lifecycle; persistent navigation chrome; a universal 3D interface; custom terminal emulation; React ownership of native surfaces or compositor lifecycle; replacing Smithay or adding Bevy solely for effects; using Hyrx for rendering/input/frame-critical work; treating scene hierarchy or visual metaphors as ontology; making OpenVDB the universal spatial object store; mandatory fluid simulation, full ecological simulation or volumetrics for the first usable desktop; resetting environmental history on scene reload; treating seasonal change as a simple palette swap; or sacrificing performance, accessibility and functional clarity for atmosphere.

## 12. Related decisions

- [ADR-0004 — Presentation and Rendering Architecture](../decisions/ADR-0004-presentation-and-rendering-architecture.md)
- [ADR-0010 — Existing Terminal Emulator and Native Terminal Surfaces](../decisions/ADR-0010-existing-terminal-emulator-and-native-terminal-surfaces.md)
- [ADR-0011 — Compositor-Owned Native Presentation](../decisions/ADR-0011-compositor-owned-desktop-component-model.md)
- [ADR-0017 — OpenUSD Canonical Scene Graph](../decisions/ADR-0017-openusd-canonical-scene-graph.md)
- [ADR-0018 — Rust/OpenUSD/wgpu Rendering](../decisions/ADR-0018-rust-openusd-wgpu-rendering.md)
- [ADR-0019 — Spatial Workspaces and Continuous Navigation](../decisions/ADR-0019-spatial-workspaces-and-continuous-navigation.md)
- [ADR-0020 — Spatial Indexing and Volumetric Fields](../decisions/ADR-0020-spatial-indexing-and-volumetric-fields.md)
