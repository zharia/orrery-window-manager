# ORRERY
## A continuous, multidimensional information environment for Linux

ORRERY is a strategic information portal for the systems, tools and information that make up your digital world. Explore a project spatially, inspect dependencies, follow history, understand operational state, and move between perspectives without losing your place. The ambition is a desktop that feels less like disconnected windows and more like the command environment of an advanced spacecraft: coherent, navigable, hierarchical and alive with useful information.

ORRERY is not a window manager with a science-fiction skin. It is an information environment with a native Wayland execution substrate, persistent domain model, explicit transformations between information spaces, and a strategic interface through which those spaces can be explored.

### Technical overview
- Rust + Smithay: native Wayland protocol, surfaces, input, focus, outputs, frame scheduling and fallback.
- TypeScript + Node.js LTS: ontology, entity identity, information spaces, relationships, contexts, transformations, navigation policy, sessions and persistence orchestration.
- React + TypeScript: strategic UI, presentation and interaction; never authoritative domain-state owner.
- WebGPU: preferred accelerated visualisation backend, subject to Linux host/driver validation.
- Embedded SurrealDB/SurrealKV: initial persistence candidate, accessed only by Node and subject to a technical gate.
- Versioned Unix-domain-socket IPC between compositor and runtime.
- Nix, Cargo and pnpm for reproducible development.

Spatial, semantic, hierarchical, temporal, causal, dependency, operational, quantitative, provenance and epistemic spaces retain their own semantics. The Transformation Engine defines explicit projections, embeddings, restrictions, aggregations, interpolations and compositions. A graph embedding is not truth; a projection records what it preserves and loses.

### Architecture and governance
- [System specification](docs/architecture/SYSTEM_SPECIFICATION.md)
- [Architecture and separation of duties](docs/architecture/ARCHITECTURE.md)
- [Project scope and feature admission](docs/architecture/PROJECT_SCOPE.md)
- [Frame lifecycle and rendering invariants](docs/architecture/FRAME_LIFECYCLE.md)
- [Configuration architecture](docs/architecture/CONFIGURATION_ARCHITECTURE.md)
- [Extension and provider boundaries](docs/architecture/EXTENSION_ARCHITECTURE.md)
- [Development guide](docs/development/DEVELOPMENT_GUIDE.md)
- [Testing strategy](docs/testing/TESTING_STRATEGY.md)
- [Spatial continuity tests](docs/testing/SPATIAL_CONTINUITY_TESTS.md)

### Monorepo
~~~text
apps/runtime/             Node process composition root
apps/strategic-ui/        React strategic interface
rust/compositor/          Rust / Smithay compositor
packages/contracts/       Versioned domain and IPC contracts
packages/ontology/        Canonical ontology definitions
packages/information-spaces/
packages/transformations/
packages/geometry/
packages/navigation/
packages/persistence/
packages/test-support/
docs/architecture/ development/ ontology/ testing/ decisions/
project/milestones/ project/sprints/ project/templates/ project/tracking/
~~~

### Current status
This repository is the initial architecture and project-management scaffold. It does not claim the compositor, runtime or UI is implemented. Begin with M001 and M002. WebGPU host selection and final database adoption remain decision gates.

### Development
The first bootstrap sprint must pin toolchains and configure these intended commands:
~~~sh
nix develop
pnpm install
pnpm lint
pnpm typecheck
pnpm test
cargo test --workspace
~~~

### Governance
Every change traces to a requirement, ontology term, ADR, milestone or defect. Ontology changes require review and compatibility analysis. Tests and tracking updates accompany implementation. Do not claim completion without reproducible evidence.

**Licence:** TBD. No licence is asserted until selected by the repository owner.
