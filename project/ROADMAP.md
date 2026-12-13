# ORRERY Delivery Roadmap

- Revision: 2026-12-10
- Governing strategy: Working Core MVP first; feature expansion is gated

## Delivery rule

**M001 is the only active milestone.** XWayland override-redirect popup mapping triggers pointer-focus re-evaluation at the stationary pointer location, and pointer activation no longer transfers keyboard focus to those transient surfaces. Chromium menu hardware acceptance remains outstanding under issue #90. Do not advance runtime integration, ontology expansion, Context execution, spatial presentation, strategic UI, persistence or advanced rendering until a usable native Wayland compositor has been demonstrated on the target machine.

The Working Core MVP is deliberately small:

- Start and stop cleanly on a supported Linux VT using one DRM/KMS output
- Accept an ordinary XDG-Shell Wayland client
- Display committed SHM-backed client content on the physical output
- Advertise a functional Wayland seat and deliver keyboard/pointer input to the focused client
- Support basic map/unmap, stacking, focus, move/resize and close operations
- Operate independently of Node, Hyrx, OpenUSD and higher-level ORRERY services
- Launch test applications through a documented manual/external path; no custom launcher is required

A passing unit test, protocol smoke harness, architectural decision, renderer benchmark or CI run is not a working desktop. The acceptance journey must be executed on target hardware and its evidence recorded.

## Active critical path

| Order | Sprint | Implementation objective | Acceptance evidence |
|---:|---|---|---|
| 1 | S001-01 | Reproducible build; safe VT, libseat and DRM lifecycle | Repeatable launch/shutdown on target hardware |
| 2 | S001-02 | Present real XDG client SHM buffers through the native output | Visible ordinary Wayland client window |
| 3 | S001-03 | Advertise seat; route keyboard, pointer and focus | Physical input operates the focused client |
| 4 | S001-04 | Basic window management | Two clients can be focused, stacked, moved/resized and closed |
| 5 | S001-05 | End-to-end Core MVP integration | Complete target-hardware acceptance journey |

Only one sprint is the active implementation focus at a time. Reuse existing partial implementation; do not rewrite working infrastructure merely to match this table. The immediate work is missing behaviour, not another test framework or architecture layer.

## Deferred milestones

| Milestone | Purpose | Gate |
|---|---|---|
| M002 | Runtime and messaging | M001 accepted |
| M003 | Ontology and semantic validation | M002 accepted |
| M008 | Context execution and Dev Containers | M002 and M003 accepted |
| M004 | Workspace, spatial navigation and window layout policies (i3/Sway tiling default, Niri-style scrolling, floating) | M001–M003 contracts stable; must not delay M008/M006 |
| M006 | Strategic interface and desktop integration, including broad freedesktop.org interoperability | M004 and M008 accepted |
| M005 | Transformation engine | First usable desktop delivered |
| M007 | Geometric engine, procedural scene generation, spatial indexing and volumetric fields | First usable desktop delivered; M004–M006 foundations stable |
| M009 | Multidimensional representation | First usable desktop delivered |
| M010 | Temporal and dynamic information | First usable desktop delivered |
| M011 | Persistence and recovery | Context/runtime integration is real |
| M012 | Production hardening and release | Required product milestones integrated |

Future 3D scene direction: generated environments will be authored from compact, deterministic procedural definitions (generator/version, seed, parameters and explicit user overrides), composed through OpenUSD, and materialised into bounded GPU-oriented scene data. Repeated content must use shared prototypes/instancing; large environments must use spatial chunks, progressive detail and explicit CPU/GPU budgets. USD remains the canonical composed scene description, not a mandate to store every repeated generated object as unique geometry. See [Procedural Scene Generation](../docs/architecture/PROCEDURAL_SCENE_GENERATION.md). This is planning only; it does not change the active M001 scope or authorise implementation before the existing gates.

Freedesktop interoperability is a cross-cutting product requirement, not a notification-only feature. The complete applicability register, layer ownership and maturity policy are defined in [Freedesktop Interoperability Architecture](../docs/architecture/FREEDESKTOP_INTEROPERABILITY.md). Implementation remains gated behind M001 and is delivered in coherent M006 desktop-integration slices, with foundational services scheduled earlier where dependency order requires.\n\nDeferred means parked, not cancelled. Existing code and decisions remain available, but no new scope is added while M001 is open. Future messaging may use HyrxCore/HyrxMQ only; Hyrx++ is not part of ORRERY.

## Governance

- A sprint closes only with evidence for its user-visible exit criterion.
- M001 closes only when the complete Core MVP journey works on target hardware.
- Hardware acceptance is distinct from CI acceptance; never substitute one for the other.
- Keep implementation sequential. Do not create parallel sprints to make progress appear broader.
- File a pull request only for a significant milestone, not for each incremental commit.
- Preserve milestone identifiers; the canonical [Implementation Plan](DELIVERY_PLAN.md) defines detailed work and exit criteria.
