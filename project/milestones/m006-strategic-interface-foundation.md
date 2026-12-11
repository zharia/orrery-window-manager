# M006 — Strategic Interface and Desktop Integration

- Status: Planned
- Dependencies: M001, M002, M003, M004, M008
- Objective: Deliver the first usable ORRERY desktop interface: strategic spatial view, safe commands/launcher and native terminal surface.
- Sprint count: 5

Detailed sprint goals, work items and exit criteria: [Canonical M006 plan](../DELIVERY_PLAN.md#m006--strategic-interface-and-desktop-integration).

Scope: optional React DOM client UI; revisioned renderer-neutral presentation; 2D-first/optional 3D; Chromatic Engine and shared design tokens; origami application facets, articulated crease structure and activity-responsive spatial presentation; contextual commands; semantic launcher/gesture adapters; adopted terminal emulator and PTY integration.

Non-goals: React as compositor component model; in-house terminal emulator; replacement of conventional desktop utilities where integration suffices.


## Visual identity and design-system responsibility

M006 is the delivery home for ORRERY's first coherent visual identity, as defined by [Art Direction](../../docs/design/ART_DIRECTION.md). It introduces a small, pure, deterministic and renderer-independent Chromatic Engine/design-system package. The package generates OKLCH-based palettes from user-adjustable seed hue, temperature, chroma, lightness, contrast and accent parameters; exposes semantic tokens and a stable theme format; and provides terminal palette export. Environmental, interface and semantic colour domains remain distinct. Semantic status and focus meaning cannot be remapped by environmental theme changes.

The visual foundation is an articulated origami application workspace within a procedural 3D environment. Application facets remain mostly rectangular, planar and legible; crease topology and constrained folds organise their spatial relationships. The workspace extends beyond the viewport and supports free panning. Camera navigation and folding are independent. The environment provides visible atmospheric scenery, depth and persistent landmarks, but does not own or dictate application layout or lifecycle. The default relationship is a suspended workspace within the world, not a finite floating platform.

M006 also establishes activity-responsive presentation: active applications gain prominence; transient HUD/navigation controls reveal during relevant interaction and auto-hide after inactivity; application emphasis relaxes more slowly while environmental visibility gradually increases. Focus and keyboard activity remain authoritative, application content never becomes unreadable, and separate time constants/hysteresis prevent flicker. Environmental animation is restrained and supports reduced-motion/low-effects preferences. All effects remain bounded and the interface remains fully usable when they are disabled.

The five existing sprint identifiers remain unchanged. S006-01 establishes the React DOM client-host boundary and accelerated rendering/resource isolation. S006-02 owns the Chromatic Engine, visual tokens, materials/surfaces, organic composition, multi-scale hierarchy, landmarks, LOD-aware presentation, contrast and low-effects mode. S006-03 applies tokens to focus/selection/command states while preserving keyboard-first clarity without animation. S006-04 may use branching/radial/clustered launcher composition and theme-derived icons while retaining complete keyboard/search access. S006-05 integrates terminal palette/typography through emulator-specific adapters, exports Kitty configuration for the current external-host path, and evaluates libghostty as a candidate rather than a predetermined selection.

M006 does not own Workspace ontology or advanced geometric infrastructure. It consumes M004's spatial contracts and may use M007 capabilities only when those milestones are legitimately available. See [Terminal Hosting Architecture](../../docs/architecture/TERMINAL_HOSTING_ARCHITECTURE.md) and [Art Direction](../../docs/design/ART_DIRECTION.md).
