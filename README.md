# ORRERY
## A continuous, multidimensional information environment for Linux

ORRERY is a strategic information portal for the systems, tools and information that make up your digital world. Explore a project spatially, inspect dependencies, follow history, understand operational state, and move between perspectives without losing your place. The ambition is a desktop that feels less like disconnected windows and more like the command environment of an advanced spacecraft: coherent, navigable, hierarchical and alive with useful information.

ORRERY is not a window manager with a science-fiction skin. It is an information environment with a native Wayland execution substrate, persistent domain model, explicit transformations between information spaces, and a strategic interface through which those spaces can be explored.

### Technical overview
- Rust + Smithay: native Wayland protocol, surfaces, input, focus, outputs, frame scheduling and fallback.
- TypeScript + Node.js LTS: canonical entity/relationship model; Context, Environment and Workspace semantics; transformations, navigation policy, sessions and persistence orchestration.
- React + TypeScript: strategic UI composition, interaction and accessibility; never authoritative domain-state owner.
- Three.js: preferred candidate for the first spatial-renderer prototype, subject to M006 Linux host/workload validation; not a canonical information model or production commitment yet.
- WebGPU/WebGL: renderer backend paths subject to actual host/driver validation and explicit fallback/reduced mode.
- Embedded SurrealDB/SurrealKV: initial persistence candidate, accessed only by Node and subject to a technical gate.
- Hyrx: preferred typed messaging substrate for runtime composition; HyrxMQ for brokered/external integration where justified.
- Versioned Unix-domain-socket protocol between compositor and runtime, isolated behind an adapter.
- Nix, Cargo and pnpm for reproducible development.

The primary domain concepts are Context (persistent logical execution/resource grouping), Environment (functional composition) and Workspace (spatial arrangement and interaction). A Workspace may present application instances from multiple Contexts; a Context may be represented across multiple Workspaces. Each application instance belongs to exactly one Context for its lifetime. The active Context determines the default destination for new launches; it does not migrate running processes. Entities and typed relationships provide the identity substrate; applications remain autonomous functionality providers. Spatial, semantic, temporal and other information models are analytical views over that substrate, not competing desktop containers. The canonical information model, renderer-neutral presentation scene graph and backend render graph remain distinct. Transformations declare correspondence, preserved properties and information loss. A graph embedding is not truth; dimensionality follows the information task.

### Architecture and governance
- [Design Principles](docs/architecture/DESIGN_PRINCIPLES.md) — coherent ontology, subsystem ownership and lessons adopted from Plan 9, Niri and Kando
- [Context and Execution Model](docs/architecture/CONTEXT_EXECUTION_MODEL.md) — Context affinity, Workspace relationships and Linux-native execution isolation
- System specification
- Architecture and separation of duties
- Presentation Engine
- Contextual Interaction Engine (input adapters, interaction lifecycle, typed commands and transient command surfaces)
- Gesture-Driven Application Launcher (semantic invocation, marking-menu grammar, profiles and multimodal adapters)
- Scene Graph Model
- LOD and Visibility
- Scene Paging and Resources
- Project scope and feature admission
- Frame lifecycle and rendering invariants
- Configuration architecture
- Extension and provider boundaries
- ADR-0003 Strategic UI Rendering
- ADR-0004 Presentation and Rendering Architecture
- ADR-0006 Contextual Interaction and Command Architecture
- Development guide
- Testing strategy
- Spatial continuity tests
- Contextual interaction verification
- [Gesture-Driven Application Launcher](docs/architecture/GESTURE_DRIVEN_LAUNCHER.md)
- [Launcher gesture verification](docs/testing/LAUNCHER_GESTURE_TESTS.md)

### Monorepo
~~~text
apps/runtime/             Node process composition root
apps/strategic-ui/        React strategic interface and renderer adapter
rust/compositor/          Rust / Smithay compositor
packages/contracts/       Versioned domain and IPC contracts
packages/ontology/        Canonical ontology definitions
packages/information-spaces/
packages/transformations/
packages/geometry/
packages/navigation/
packages/presentation/    Renderer-neutral scene model, LOD, visibility and paging contracts
packages/persistence/
packages/test-support/
docs/architecture/ development/ ontology/ testing/ decisions/
project/milestones/ project/sprints/ project/templates/ project/tracking/
~~~

### Current status
This repository is the initial architecture and project-management scaffold. It does not claim the compositor, runtime or UI is implemented. Begin with M001 and M002. WebGPU host selection, Three.js production adoption and final database adoption remain decision gates.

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
- [Context Integration and Host Capability Model](docs/architecture/CONTEXT_INTEGRATION_MODEL.md) — Dev Container lessons, declarative Context configuration, Wayland/clipboard/portal/PipeWire integration, host capability mediation and security verification
