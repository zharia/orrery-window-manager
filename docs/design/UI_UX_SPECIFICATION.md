# ORRERY UI/UX Specification — The Articulated Living Workspace

- **Status:** Approved product and interaction design direction; implementation remains subject to the delivery roadmap.
- **Scope:** Product metaphor, spatial composition, application presentation, navigation, folding, activity response, environment, visual hierarchy and interaction quality.
- **Normative language:** MUST, MUST NOT, SHOULD and MAY express requirements.
- **Related design:** [Art Direction](ART_DIRECTION.md)
- **Architecture:** [Design Principles](../architecture/DESIGN_PRINCIPLES.md) · [Presentation Engine](../architecture/PRESENTATION_ENGINE.md) · [Spatial Input Model](../architecture/SPATIAL_INPUT_MODEL.md)
- **Research:** [Computational Origami Algorithms, Representations and Libraries](../research/COMPUTATIONAL_ORIGAMI_ALGORITHMS.md) · [Window Manager and Spatial Desktop Inspiration Catalogue](../research/WINDOW_MANAGER_INSPIRATION_CATALOGUE.md)
- **Delivery authority:** [Project Delivery Plan](../../project/DELIVERY_PLAN.md)

## 1. Product metaphor

ORRERY is a **persistent, articulated origami workspace suspended within a living three-dimensional world**.

The desktop is not a flat background with windows placed upon it, nor a collection of conventional panels arranged inside a simulated room. It is a connected spatial work surface: an extensible sheet whose application-bearing facets are related through folds, creases and articulated geometry. The sheet occupies a world with depth, atmosphere, landmarks and a history that continues to evolve.

The metaphor has three interdependent parts:

1. **The workspace is the instrument of work.** It is a persistent, user-arranged spatial structure made of connected facets. It extends beyond the current view and can be navigated and reconfigured.
2. **Applications are precise apertures in that structure.** Each application remains an ordinary application, presented through a stable, planar and legible surface. The spatial structure may articulate around it; it does not deform the application's content.
3. **The environment is a world, not a shell.** It supplies scale, depth, orientation, atmosphere and temporal character. It does not organise applications, own their state or compete with them for attention.

The intended experience is simultaneously precise and expansive: an intimate, dependable working surface within a world that feels larger than the current task.

**Design thesis:** The interface is precise. The geometry is expressive. The environment is expansive. The palette is alive. The taste is restrained.

## 2. The workspace: a connected articulated sheet

### 2.1 Topology and continuity

The workspace MUST read as one persistent, connected spatial composition rather than unrelated floating windows. Application facets are connected through a crease structure that expresses adjacency, grouping, orientation and possible articulation.

The workspace:
- extends beyond the current viewport and has no requirement to fit within one finite platform;
- preserves user-authored application placement and spatial relationships;
- supports free navigation across its extent;
- may contain regions of varying density, orientation and fold configuration;
- retains continuity when the camera moves, the user changes focus or the environment changes;
- remains intelligible when only part of it is visible.

The connected-sheet metaphor is a design and spatial-organisation principle, not a claim that every arbitrary facet graph is physically rigid-foldable. Actual folding operations require explicit geometric validity and constraints. Do not imply that any arrangement can fold arbitrarily or that a standard tessellation solves every layout.

### 2.2 Facets and applications

Application-bearing facets are predominantly planar and rectangular. The settled application content region MUST be a regular rectangle with correct proportions, crisp rendering, predictable input mapping and accessible hit geometry.

Applications remain ordinary Wayland clients. They MUST NOT need to understand ORRERY's origami topology or implement custom rendering APIs. The compositor and presentation system own the spatial treatment around those surfaces.

The facet is not a card, browser panel or collapsible webpage. It is a region of the larger articulated workspace through which an application is presented.

Application identity, process lifecycle, execution Context, application state and keyboard focus are not derived from facet geometry, visual grouping or scene-graph parentage. Spatial presentation is not application ontology.

### 2.3 Creases, hinges and folds

Creases and hinges express the structural relationships between facets. Folding changes the geometric relationship between connected facets; it does not destroy, recreate or migrate the applications they present.

A valid fold operation MUST:
- preserve application identity, state and access;
- respect the supported crease/hinge topology and geometric constraints;
- have deterministic, explicit semantics;
- preserve the distinction between persistent workspace configuration and transient animation geometry;
- remain interruptible without leaving the workspace in an undefined state.

The workspace's fold state is independent of camera position. A fold changes the workspace configuration; panning or zooming changes the viewpoint. Neither may silently perform the other.

Do not present folding as arbitrary window animation, unconstrained hinge rotation or generic panel collapse. Closed crease loops, collision constraints, degrees of freedom and fold-path validity require explicit treatment. See the computational-origami research specification before implementing any origami operation.

### 2.4 Transitional geometry

The final, settled application surface is rectangular. Intermediate transitions have more expressive latitude.

A transition MAY use a limited number of triangular facets or temporary irregular silhouettes to articulate the workspace and create a sense of folding, unfolding, expansion or reconfiguration. Triangles are a transition vocabulary, not a permanent requirement that application surfaces remain triangular.

The transition MUST resolve to a normal rectangular application surface. Application content MUST NOT be stretched, skewed, non-uniformly scaled or perspective-distorted. If the content cannot remain correctly mapped and legible during an intermediate state, preserve it on a rectangular plane and articulate the surrounding geometry instead.

Temporary transition meshes MUST NOT mutate persistent crease topology, application placement or application state. Animation geometry is not workspace truth.

## 3. Spatial composition and navigation

### 3.1 The three perceptual tiers

The default composition has three simultaneous tiers:

1. **Active application — foreground.** The focused or directly operated application is the clearest and most prominent working surface. It is crisp, correctly proportioned and visually authoritative.
2. **Secondary applications — middle distance.** Other applications remain recognisable, spatially related and discoverable. They are subordinate, not discarded or made inaccessible.
3. **Environment — background and periphery.** The surrounding world remains perceptible, supplying depth, atmosphere, orientation and a sense of scale without competing with work.

These tiers describe visual hierarchy, not mandatory scene-graph layers or fixed physical distances. Composition may vary with viewport, density and user preference, but active application legibility remains paramount.

### 3.2 Independent presentation dimensions

Three parameters MUST remain conceptually and operationally distinct:

- **Camera scale / viewport framing:** how much of the workspace and world is visible from the current viewpoint.
- **Application prominence:** the relative scale, depth, placement and emphasis of the active application compared with secondary applications.
- **Environmental depth / exposure:** how much of the surrounding world is perceptible and how strongly its atmospheric depth reads.

The system MAY coordinate these parameters through a bounded presentation policy, but MUST NOT collapse them into one global scale multiplier.

Zooming out may reveal more workspace and environment without proportionally diminishing the active application's prominence. Zooming in may bring the active application closer without eliminating all environmental context. Focus changes may alter prominence without rewriting the user's persistent application arrangement.

### 3.3 Camera and workspace independence

Camera navigation changes viewpoint only. It MUST NOT:
- rearrange applications;
- change fold configuration;
- mutate crease topology;
- alter application identity or lifecycle;
- change persistent application placement.

Folding changes workspace configuration only. It MUST NOT be used as a disguised camera movement.

Navigation should preserve orientation and spatial continuity. Landmarks, facet relationships and the visible workspace structure should help users understand where they are and how to return to previously visited regions. Off-screen applications remain part of the workspace and retain their state.

### 3.4 Workspace configurations are not desktop modes

The workspace may appear compact, extended, folded or panoramic depending on its arrangement and the current view. These are descriptive configurations, not four mutually exclusive desktop modes or a requirement for a fixed mode switcher.

Likewise, overview, close work and navigation are changes in viewpoint and emphasis, not separate desktops with independent application identities. Moving between them should preserve continuity.

## 4. Activity-responsive visual hierarchy

ORRERY responds to meaningful activity by continuously redistributing visual emphasis. It does not switch abruptly between a conventional desktop and an idle screensaver.

### 4.1 During active interaction

When the user operates the workspace or an application:
- the active application becomes prominent, crisp and authoritative;
- nearby facets remain visible as secondary context;
- crease lines and structural edges may become subtly more legible;
- relevant navigation and contextual controls appear;
- the environment remains visible, particularly around and beyond the workspace, but is visually restrained.

The active application must not become a conventional full-screen takeover merely because it has focus. The composition should preserve the relationship between work surface and world.

### 4.2 During inactivity

After relevant activity ceases:
- transient HUD and navigation controls fade first;
- application emphasis relaxes more slowly;
- application content remains readable and recognisable;
- the environment gradually becomes more perceptible;
- the workspace configuration, application positions and fold state remain unchanged.

The result is not a hidden desktop. Applications remain present; the environment simply becomes more apparent as the user's attention withdraws.

### 4.3 Activity is not pointer movement

Pointer inactivity alone MUST NOT be interpreted as loss of application focus or application inactivity. Keyboard focus, ongoing keyboard input, application activity and explicit navigation state remain authoritative.

Use separate time constants and hysteresis for HUD visibility, application prominence and environmental exposure. This avoids flicker and prevents a small pointer pause from making the interface disappear. Transitions MUST be continuous, interruptible and deterministic under rapid focus changes.

Users SHOULD be able to adjust the timing and disable automatic environmental transitions. Reduced-motion and low-effects preferences MUST preserve the same hierarchy without requiring animation.

## 5. The environment: a world that continues to become

### 5.1 Purpose and relationship to the workspace

The environment is a persistent three-dimensional setting around the articulated workspace. It provides:
- depth, scale and atmosphere;
- orientation and memorable spatial landmarks;
- visual richness beyond the immediate work surface;
- a sense of place and continuity;
- temporal change independent of the user's current application activity.

The default relationship is a workspace suspended within the world. The environment may visually echo the workspace's geometry, but it MUST NOT parent, constrain, arrange or own application facets. It is replaceable independently of the workspace.

The environment is not a wallpaper image, a second interface, a game level or a conventional room filled with skeuomorphic desk objects. It may use procedural architecture, terrain, mineral forms, vegetation, atmospheric systems, distant structures, light and shadow. Its visual character should be immersive and composed rather than noisy or theatrically busy.

### 5.2 Genuine temporal evolution

The world is not made alive merely by moving clouds or particles. **ORRERY inhabits a world that continues to become.**

Environmental state should evolve through coherent processes and retain continuity:
- seasonal change affects vegetation, ground cover, daylight, temperature, water and atmosphere;
- weather systems develop, move and dissipate;
- ecological growth, senescence, colonisation and decay respond to conditions;
- geological and architectural forms may weather, erode or accumulate change over much longer periods.

These processes operate at different temporal scales: seconds, minutes, hours, days, months, years and longer. They need not run as expensive continuous simulations. Bounded updates, deterministic reconstruction, precomputed transitions and level-of-detail are acceptable when they preserve causal continuity.

A season is not a palette swap. Environmental changes should be related: altered light and temperature influence vegetation; foliage changes and accumulates; ground cover and water respond; atmospheric character follows the same conditions.

Environmental state and history MUST survive re-entry and renderer replacement. The system should persist the minimum state and provenance required to continue coherently; deterministic reconstruction may be used where appropriate. Reopening the desktop must not arbitrarily generate a different world or reset its history.

Support natural local time, accelerated time for observing longer cycles and curated time for selecting a temporal state or transition. Geographic and climatic context must be explicit and configurable. Do not assume Northern Hemisphere seasons: a Highveld environment, for example, should be able to express a summer-rainfall climate.

Different environments may have different histories and temporal models. A regenerating ecosystem, an ancient mineral landscape and an evolving architectural world need not be forced into one universal simulation.

### 5.3 Ambient behaviour

Low-amplitude cloud drift, atmospheric movement, distant illumination and other restrained ambient effects may continue during inactivity. Such motion is subordinate to the workspace and must not demand attention.

Environmental evolution must never delay input, obscure application state or become the only way to communicate meaning. Reduced-motion and low-effects modes may suppress animation and expensive simulation while preserving the correct temporal state.

## 6. Visual language, palette and material character

The detailed visual system is specified in [Art Direction](ART_DIRECTION.md). This section establishes the experience-level constraints.

### 6.1 Aesthetic character

The intended character is mathematical nature: a precise computational workspace inhabiting an expansive, evolving world. It combines:
- geometric precision in application facets, alignments and crease structures;
- organic irregularity in environmental forms, growth, erosion and stratification;
- monumental environmental scale contrasted with intimate application surfaces;
- atmospheric depth and carefully controlled light rather than decorative interface chrome;
- asymmetry and negative space without sacrificing legibility or orientation.

Origami is the geometry metaphor, not a requirement to make every surface look like literal folded paper. Avoid Japanese-themed ornament as shorthand for origami, generic cyberpunk, generic science-fiction dashboards and game-like HUDs.

### 6.2 Materials

Materials should reinforce hierarchy and spatial meaning:
- application facets may read as refined, durable and precise surfaces;
- structural edges and hinge details may use restrained metallic or mineral treatments;
- translucent or frosted materials may be used selectively for environmental transitions, not as universal glassmorphism;
- stone, mineral, terrain and organic materials belong primarily to the environment.

Do not turn every element into a literal physical prop. Material treatment must never reduce application contrast or text clarity.

### 6.3 Chromatic system

The palette is generated and coherent rather than a fixed assortment of unrelated colours. Environmental colour may evolve with time, climate and world state. Interface colour remains consistent and semantic colour retains stable meaning.

Environmental hue MUST NOT compromise text contrast, focus visibility, selection, warnings, errors or other semantic states. The palette system is deterministic and user-adjustable; details are in [Art Direction](ART_DIRECTION.md).

### 6.4 Typography and content integrity

Application content is authoritative. Text, terminal glyphs, tables, menus and controls remain crisp, planar, correctly proportioned and interactive. Do not use blur, bloom, perspective, extrusion or geometric distortion on content to create atmosphere.

Terminal rendering remains the responsibility of the terminal emulator. ORRERY integrates the terminal as an application surface; it does not recreate terminal glyph rendering as part of the environmental scene.

## 7. Interaction and control principles

1. **Directness:** users act on applications and workspace structures, not on decorative representations that merely resemble them.
2. **Spatial continuity:** navigation preserves the user's sense of location and relationship between facets.
3. **Separation of intent:** camera movement, workspace folding, application focus and persistent placement are distinct operations.
4. **Reversibility:** transitions and navigation should be interruptible; persistent structural changes must have explicit semantics.
5. **Discoverability:** contextual controls appear when relevant and recede when not needed. Essential operations remain available through keyboard interaction.
6. **Consistency:** the same application remains the same application across views, folds and environmental changes.
7. **Predictability:** visual prominence must not silently change focus, input routing, application state or persistent layout.
8. **Accessibility:** spatial presentation supplements rather than replaces comprehensible keyboard navigation and accessible application surfaces.

The environment does not become an interaction target merely because it is visible. Environmental interaction, if introduced later, must be purposeful and must not interfere with ordinary desktop work.

## 8. Focus, input and accessibility invariants

- Native Wayland surface lifecycle, input delivery and keyboard focus retain their designated compositor authority.
- Visual emphasis and keyboard focus must agree where they represent the same active application; visual prominence alone does not grant focus.
- Hit-testing and input mapping must use the same resolved presentation geometry as rendering.
- Transitional geometry must not create ambiguous or stale hit targets.
- Application content remains correctly mapped throughout transitions.
- Essential actions remain keyboard accessible.
- Focus and selection remain distinguishable without relying solely on colour or animation.
- Text contrast, text scale and hit-target size take precedence over atmospheric subtlety.
- Reduced-motion, low-effects and high-contrast preferences are first-class.
- Secondary applications may be visually subordinate but must not become semantically absent or inaccessible merely because they are off-screen, folded or not focused.

## 9. Explicit anti-patterns

The following are contrary to the ORRERY experience:

- conventional windows pasted onto a wallpaper image;
- a single finite floating platform presented as the entire workspace;
- persistent docks, taskbars, toolbars or navigation rails as the primary interaction model;
- collapsible cards, nested webpage panels or folders-of-panels masquerading as origami;
- permanently triangular or irregular application content surfaces;
- warped, skewed, extruded or perspective-distorted application content;
- arbitrary window physics or unconstrained hinge animation presented as valid folding;
- camera zoom that silently rearranges the workspace or changes application prominence by the same global multiplier;
- focus effects that hide the environment completely or make the active application consume the entire world;
- inactivity behaviour that hides applications or treats pointer silence as loss of focus;
- environmental scenery that dictates application layout, identity, lifecycle or focus;
- environmental colour that changes semantic UI meaning;
- decorative animation mistaken for persistent temporal evolution;
- excessive bloom, particles, blur, glowing outlines or noisy procedural detail;
- game-like HUDs, generic cyberpunk dashboards or literal desk-and-paper skeuomorphism.

## 10. Acceptance criteria for design reviews

A proposed design or implementation conforms to this specification when the following can be demonstrated:

1. **Workspace continuity:** applications inhabit a connected, navigable workspace that extends beyond the current view.
2. **Surface integrity:** settled application content is rectangular, planar, crisp, correctly proportioned and interactive.
3. **Expressive transitions:** limited triangular or irregular transitional geometry may be used, but every transition resolves to a normal application surface without corrupting content or persistent topology.
4. **Valid articulation:** persistent folds operate on explicit, constrained workspace geometry rather than arbitrary window animation.
5. **Independent controls:** camera framing, application prominence and environmental exposure remain separate dimensions.
6. **Stable identity:** focus, navigation, folding, off-screen placement and environment replacement do not change application identity or lifecycle.
7. **Activity hierarchy:** active work is prominent; secondary applications remain recognisable; the environment remains perceptible.
8. **Graceful inactivity:** HUD controls disappear first, application emphasis relaxes more slowly, and the environment becomes more apparent without hiding or rearranging applications.
9. **Living environment:** temporal change has continuity and causal relationships, survives re-entry and is not reduced to palette changes or decorative motion.
10. **Visual restraint:** atmosphere and material richness never compromise content legibility, focus or interaction.
11. **Accessible operation:** essential tasks remain keyboard accessible and usable with reduced motion and low effects.
12. **Separation of concerns:** renderer geometry, environmental state and visual metaphors do not become application ontology, execution policy or native Wayland authority.

## 11. Design authority and delivery boundaries

This specification records the intended product experience. It does not by itself authorise implementation, change milestone sequencing or override architecture and delivery decisions.

- **M001:** establish and accept the working native compositor core. The metaphor is not a reason to delay or broaden this gate.
- **M004:** introduce the approved spatial Workspace semantics, navigation and constrained workspace operations at the scope authorised by the delivery plan.
- **M006:** establish the visual identity, design tokens, application presentation language and activity-responsive visual hierarchy within the approved scope.
- **M007:** evaluate optional advanced geometry, procedural environmental forms and volumetric techniques where justified.

The implementation must continue to respect the established ownership boundaries: Smithay owns native Wayland lifecycle, input, focus and outputs; the canonical domain model owns application and Workspace identity; OpenUSD owns the composed spatial presentation scene; renderer adapters own backend-specific rendering resources; the terminal emulator owns terminal rendering. No visual metaphor overrides those authorities.

The design is successful when the user experiences neither a conventional desktop with decorative 3D scenery nor a game interface with windows attached. It should feel like a precise, continuous workspace whose geometry can articulate and whose surrounding world has a life of its own.
