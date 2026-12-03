# ORRERY

## A spatial Linux desktop and development-environment manager

ORRERY is a Linux desktop environment that brings two concerns together without conflating them:

1. **Development-environment management:** persistent Contexts, reusable Environment configuration, application launching and execution lifecycle.
2. **Spatial window management:** Workspaces, window presentation, navigation and interaction.

A Context is a first-class execution domain. Applications launched into the same Context share its Context-level execution environment. A Workspace is an independent presentation space: it may display applications from several Contexts, and the same Context may be represented in several Workspaces. Moving between Workspaces does not change process execution policy.

ORRERY is informed by the Dev Container model, but is not a promise of Dev Container specification compatibility and does not require Docker or OCI. The initial execution implementation is Linux-native.

### Core ontology

| Concept | Meaning | Owns |
|---|---|---|
| Workspace | Spatial presentation and navigation domain | Window placement, layout and presentation state |
| Context | Persistent shared execution domain | Execution policy, lifecycle and application membership |
| Environment | Reusable configuration profile | Environment variables and optional configuration directories |
| ApplicationInstance | One application invocation | Identity and immutable Context association |

An ApplicationInstance belongs to exactly one Context for its lifetime. Changing the active Context changes the default destination for future launches; it does not migrate running processes. Application-specific launch semantics are not generalised into an ORRERY compatibility framework: the launcher resolves the selected application and target Context, then invokes the application according to the applicable application/Context contract.

Environment configuration is resolved into a versioned snapshot when applied to a Context. Running processes retain the environment with which they were launched. Secrets are handled separately from ordinary configuration.

### Technical overview

- Rust + Smithay: native Wayland protocol, surfaces, input, focus, outputs, frame scheduling and fallback.
- TypeScript + Node.js LTS: canonical domain model, Context and Environment semantics, Workspace presentation policy, lifecycle orchestration and persistence.
- React + TypeScript: strategic UI composition, interaction and accessibility; never authoritative domain-state owner.
- Three.js: candidate for the first spatial-renderer prototype, subject to host/workload validation; not a production commitment.
- Embedded SurrealDB/SurrealKV: persistence candidate, accessed only by Node and subject to a technical gate.
- Hyrx: typed messaging substrate for runtime composition; HyrxMQ only where brokered/external integration is justified.
- Versioned Unix-domain-socket protocol between compositor and runtime.
- Nix, Cargo and pnpm for reproducible development.

The canonical domain model, renderer-neutral presentation scene graph and backend render graph remain distinct. The compositor remains operational in a basic mode if the runtime or messaging layer is unavailable.

### Architecture and governance

- [Design Principles](docs/architecture/DESIGN_PRINCIPLES.md)
- [Architecture and Separation of Duties](docs/architecture/ARCHITECTURE.md)
- [Context Execution Model](docs/architecture/CONTEXT_EXECUTION_MODEL.md)
- [Context Integration Model](docs/architecture/CONTEXT_INTEGRATION_MODEL.md)
- [Configuration Architecture](docs/architecture/CONFIGURATION_ARCHITECTURE.md)
- [Project Scope](docs/architecture/PROJECT_SCOPE.md)
- [Architecture Closure and Open Decisions](docs/architecture/ARCHITECTURE_CLOSURE.md)
- [System Specification](docs/architecture/SYSTEM_SPECIFICATION.md)
- [Testing Strategy](docs/testing/TESTING_STRATEGY.md)
- [Gesture-Driven Application Launcher](docs/architecture/GESTURE_DRIVEN_LAUNCHER.md)

### Monorepo

```text
apps/runtime/             Node process composition root
apps/strategic-ui/        React strategic interface and renderer adapter
rust/compositor/          Rust / Smithay compositor
packages/contracts/       Versioned domain and IPC contracts
packages/ontology/        Canonical ontology definitions
packages/information-spaces/
packages/transformations/
packages/geometry/
packages/navigation/
packages/presentation/    Renderer-neutral scene model and layout contracts
packages/persistence/
packages/test-support/
docs/architecture/ development/ ontology/ testing/ decisions/
project/milestones/ project/sprints/ project/templates/ project/tracking/
```

### Current status

This repository is an architecture and project-management scaffold. It does not claim that the compositor, runtime or UI is implemented. Begin with M001 and M002. WebGPU host selection, Three.js production adoption and final database adoption remain decision gates.

### Development

```sh
nix develop
pnpm install
pnpm lint
pnpm typecheck
pnpm test
cargo test --workspace
```

### Governance

Every change traces to a requirement, ontology term, ADR, milestone or defect. Ontology changes require review and compatibility analysis. Tests and tracking updates accompany implementation. Do not claim completion without reproducible evidence.

**Licence:** TBD. No licence is asserted until selected by the repository owner.
