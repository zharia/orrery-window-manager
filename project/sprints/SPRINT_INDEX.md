# Sprint Index

The [Implementation Plan](../DELIVERY_PLAN.md) is the canonical source for sprint goals, work and exit criteria.

## Active delivery

**Only M001 is active.** Execution is sequential; one sprint is worked at a time. M002–M012 are parked until the Working Core MVP has passed on target hardware.

| Order | Sprint | Objective | Status |
|---:|---|---|---|
| 1 | S001-01 | Reproducible build and safe VT/DRM lifecycle | Infrastructure present; target-machine lifecycle acceptance open |
| 2 | S001-02 | Native XDG/SHM client buffer presentation | Rendering/submission path present; physical client presentation acceptance open |
| 3 | S001-03 | Functional seat, keyboard, pointer and focus | Input forwarding and click-to-focus code present; CI/hardware verification open |
| 4 | S001-04 | Basic window management | Next implementation sprint: move, resize, close and two-client operation |
| 5 | S001-05 | Working Core MVP integration and target-hardware acceptance | Blocked on S001-01 through S001-04 acceptance |

## Parked milestone plans

| Milestone | Sprint plan | Sprints | Status |
|---|---|---:|---|
| M002 | [Runtime and messaging](m002-sprints.md) | 4 | Parked until M001 acceptance |
| M003 | [Ontology and semantic validation](m003-sprints.md) | 3 | Existing groundwork retained; further work parked |
| M004 | [Workspace and spatial navigation](m004-sprints.md) | 3 | Parked |
| M005 | [Transformation engine](m005-sprints.md) | 3 | Parked |
| M006 | [Strategic interface and desktop integration](m006-sprints.md) | 5 | Parked |
| M007 | [Geometric engine and procedural scene generation](m007-sprints.md) | 6 | Parked |
| M008 | [Context execution and Dev Containers](m008-sprints.md) | 6 | Parked |
| M009 | [Multidimensional representation](m009-sprints.md) | 2 | Parked |
| M010 | [Temporal and dynamic information](m010-sprints.md) | 3 | Parked |
| M011 | [Persistence and recovery](m011-sprints.md) | 4 | Parked |
| M012 | [Production hardening and release](m012-sprints.md) | 4 | Parked |

Total: 48 sprints. Counts and exit criteria are governed by the canonical plan.
