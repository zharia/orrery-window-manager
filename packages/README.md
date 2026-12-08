# Domain Packages

Packages contain reusable domain logic and infrastructure ports. Apps compose packages. Packages must not import app entrypoints, UI components, compositor internals or concrete database SDKs unless the package is the persistence adapter. Keep package dependency direction acyclic and explicit.

- `@orrery/volume-service`: resolver/admission orchestration, revision-safe immutable snapshots and native-grid lifecycle ownership.
