# ORRERY Art Direction — The Living Computational Ecosystem

- **Status:** Approved design direction; implementation remains gated by the roadmap.
- **Applies to:** M006 visual identity and presentation; M004 spatial-workspace semantics; M007 optional geometric and volumetric enrichment.
- **Canonical plan:** [Project delivery plan](../../project/DELIVERY_PLAN.md)
- **Architecture:** [Presentation Engine](../architecture/PRESENTATION_ENGINE.md), [Terminal Hosting](../architecture/TERMINAL_HOSTING_ARCHITECTURE.md), [Project Scope](../architecture/PROJECT_SCOPE.md)

## 1. Creative thesis

ORRERY should feel like entering a living computational ecosystem: a forest of information, tools and relationships whose organisation is grown, layered, multi-scale and legible. The forest is a design grammar, not a literal woodland simulator.

Its qualities translate into interface behaviour:
- **Organic structure:** branching, clustering, adjacency, growth and interdependence rather than arbitrary grids and industrial chrome.
- **Multi-scale composition:** fine detail resolves into larger structures; local information belongs to comprehensible regions.
- **Fractal restraint:** repeated motifs create coherence, not recursive decoration everywhere.
- **Natural depth:** atmosphere, occlusion, distance and light establish hierarchy without sacrificing legibility.
- **Living stillness:** subtle, purposeful response rather than perpetual motion.
- **Computational precision:** organic form never excuses ambiguous controls, unstable layout or imprecise interaction.

The emotional register is calm, intelligent, immersive and quietly potent. Avoid generic cyberpunk dashboards, game HUDs and photorealistic forest wallpaper.

## 2. Visual language

### Form and composition

Use branching and network structures as recurring motifs: trunks, roots, canopies, mycelial paths, clearings, growth rings, orbital arcs and constellations. Prefer asymmetrical balance, clustered composition, nested regions and deliberate negative space.

Organic geometry is appropriate for environmental framing, landmarks, transitions and navigation cues. Functional controls retain recognisable forms and predictable hit targets. Text-bearing surfaces remain planar and legible: do not bend terminal glyphs, tables, menus or dense text to imitate natural forms.

The forest metaphor may operate at several levels: Workspaces as clearings or regions; related application groups as groves; persistent spatial landmarks as orientation cues; fine branching detail as a visual suggestion of relationships. These are presentation metaphors only. They create no ontology, ownership, authorisation or process relationships.

### Materials and atmosphere

The visual vocabulary may include dark layered substrates, soft translucency, restrained edge light, diffuse ambient illumination, depth haze, fine grain, organic contours and occasional bioluminescent accents.

Materials must preserve contrast and avoid obscuring application content. Glass-like translucency is selective, not universal. Avoid excessive bloom, blur, particles, animated noise, glowing outlines and decorative HUD framing. The environment is a backdrop and navigational aid; application content remains the foreground authority.

### Motion

Motion should suggest growth, settling, breathing and spatial passage: reveal by emergence or gentle propagation; dismiss by receding or folding; use continuous camera movement for spatial Workspace changes; provide restrained focus and selection response.

Motion must be interruptible, deterministic and coherent under rapid input. It must never delay input, conceal state changes or become the only way to understand state. Reduced-motion and low-effects modes are first-class. No always-on simulation is required.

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

## 5. Spatial composition and the forest metaphor

M004 defines the spatial truth: Workspaces are work areas in one persistent shared 3D world, each with a local coordinate frame and default camera view. Switching Workspace is camera navigation, not scene replacement or hiding all other Workspaces.

The forest metaphor may inform presentation: Workspaces can read as clearings; persistent landmarks can aid orientation; application clusters can be arranged as groves or constellations; camera travel can reveal relationships; local environmental tint can distinguish regions without changing semantic meaning.

Do not hard-code these metaphors into Workspace ontology or mandatory layout rules. Users retain control over placement and navigation. The first usable interface remains 2D-first; depth and 3D are used only where they improve spatial comprehension.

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

1. Coherent visual identity spans strategic interface, spatial overview, launcher, native application surfaces and terminal integration.
2. Theme generation is deterministic, user-adjustable and serialisable.
3. Semantic colours and focus remain stable when environmental parameters change.
4. Interface remains legible and usable with environmental effects disabled.
5. 2D is a complete first-class representation; 3D is justified by information value.
6. Renderer-specific objects do not leak into canonical contracts.
7. Terminal remains emulator-rendered, crisp and rectangular; Kitty export supports the current external-host path, and embedded backend selection follows S006-05 evidence.
8. Performance, accessibility, hardware acceleration and graceful degradation are demonstrated on supported hardware.

## 11. Explicit exclusions

This direction does not authorise turning ORRERY into a game engine or game-like HUD; a literal photorealistic forest or perpetual procedural animation; a universal 3D interface; custom terminal emulation or React-rendered terminal protocol; React ownership of native surfaces or compositor lifecycle; replacing Smithay or adding Bevy solely for effects; using Hyrx for rendering/input/frame-critical work; treating scene hierarchy or visual metaphors as ontology; making OpenVDB the universal spatial object store; mandatory fluid simulation or volumetrics for the first usable desktop; or sacrificing performance, accessibility and functional clarity for atmosphere.

## 12. Related decisions

- [ADR-0004 — Presentation and Rendering Architecture](../decisions/ADR-0004-presentation-and-rendering-architecture.md)
- [ADR-0010 — Existing Terminal Emulator and Native Terminal Surfaces](../decisions/ADR-0010-existing-terminal-emulator-and-native-terminal-surfaces.md)
- [ADR-0011 — Compositor-Owned Native Presentation](../decisions/ADR-0011-compositor-owned-desktop-component-model.md)
- [ADR-0017 — OpenUSD Canonical Scene Graph](../decisions/ADR-0017-openusd-canonical-scene-graph.md)
- [ADR-0018 — Rust/OpenUSD/wgpu Rendering](../decisions/ADR-0018-rust-openusd-wgpu-rendering.md)
- [ADR-0019 — Spatial Workspaces and Continuous Navigation](../decisions/ADR-0019-spatial-workspaces-and-continuous-navigation.md)
- [ADR-0020 — Spatial Indexing and Volumetric Fields](../decisions/ADR-0020-spatial-indexing-and-volumetric-fields.md)
