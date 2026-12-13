# ORRERY Delivery Roadmap

- Revision: 2026-12-10
- Governing strategy: Working Core MVP first; feature expansion is gated

## Delivery rule

**M001 is the only active milestone.** Do not advance runtime integration, ontology expansion, Context execution, spatial presentation, strategic UI, persistence or advanced rendering until a usable native Wayland compositor has been demonstrated on the target machine.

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

## Product design direction

The approved visual direction is the **Living Computational Ecosystem**: an organic, forest-like, multi-scale interface with deterministic, user-adjustable colour. It is a post-M001 design specification, not active implementation scope. See [Art Direction](../docs/design/ART_DIRECTION.md). M004 owns spatial Workspace semantics and navigation; M006 owns the Chromatic Engine and first usable visual identity; M007 owns optional advanced geometry and bounded volumetric enrichment. Existing terminal-hosting and renderer ownership decisions remain authoritative.

## Deferred milestones

| Milestone | Purpose | Gate |
|---|---|---|
| M002 | Runtime and messaging | M001 accepted |
| M003 | Ontology and semantic validation | M002 accepted |
| M008 | Context execution and Dev Containers | M002 and M003 accepted |
| M004 | Workspace and spatial navigation | M001–M003 contracts stable; must not delay M008/M006 |
| M006 | Strategic interface and desktop integration | M004 and M008 accepted |
| M005 | Transformation engine | First usable desktop delivered |
| M007 | Geometric engine, spatial indexing and volumetric fields | First usable desktop delivered |
| M009 | Multidimensional representation | First usable desktop delivered |
| M010 | Temporal and dynamic information | First usable desktop delivered |
| M011 | Persistence and recovery | Context/runtime integration is real |
| M012 | Production hardening and release | Required product milestones integrated |

Deferred means parked, not cancelled. Existing code and decisions remain available, but no new scope is added while M001 is open. Future messaging may use HyrxCore/HyrxMQ only; Hyrx++ is not part of ORRERY.

## Governance

- A sprint closes only with evidence for its user-visible exit criterion.
- M001 closes only when the complete Core MVP journey works on target hardware.
- Hardware acceptance is distinct from CI acceptance; never substitute one for the other.
- Keep implementation sequential. Do not create parallel sprints to make progress appear broader.
- File a pull request only for a significant milestone, not for each incremental commit.
- Preserve milestone identifiers; the canonical [Implementation Plan](DELIVERY_PLAN.md) defines detailed work and exit criteria.
