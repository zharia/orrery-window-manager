# ORRERY

## A spatial Linux desktop and development-environment manager

ORRERY combines two concerns without conflating them:

1. **Development-environment management:** persistent Contexts, reusable Environment configuration, application launching and execution lifecycle.
2. **Spatial window management:** Workspaces, window presentation, navigation and interaction.

A **Context** is a persistent operational execution/lifecycle domain: applications launched into it are descendants of one Context Supervisor, inherit its resolved Environment snapshot and belong to its supervised process population. A **Workspace** is an independent presentation space. Switching Workspaces does not change process execution or lifecycle.

**Important security boundary:** initial Contexts are not security sandboxes. They share the logged-in user identity, host namespaces, filesystem view and desktop session. Separate Context supervisors/cgroups provide process grouping, lifecycle and optional resource accounting—not hostile-code isolation or access control. Do not run untrusted applications on the assumption that Contexts contain them.

ORRERY is informed by the Dev Container model, but is not a promise of Dev Container specification compatibility and does not require Docker or OCI. The initial execution implementation is Linux-native.

### Core ontology

| Concept | Meaning | Owns |
|---|---|---|
| Workspace | Spatial presentation and navigation domain | Window placement, layout and presentation state |
| Context | Persistent operational execution/lifecycle domain | Supervisor, process population and application membership |
| Environment | Reusable configuration profile | Environment variables and optional configuration directories |
| LaunchAttempt | Record of an invocation request | Selected target, Environment revision and observable outcome |
| ApplicationInstance | Confirmed application invocation | Identity and immutable Context association |

Every managed native top-level window belongs to exactly one Workspace at a time. It may be moved explicitly, but is not cloned across Workspaces. An ApplicationInstance may own multiple windows; each window has one Workspace assignment.

An ApplicationInstance is created only when process membership under the selected Context Supervisor is confirmed. A delegated single-instance or D-Bus activation whose process cannot be attributed remains an unattributed LaunchAttempt; ORRERY does not pretend otherwise.

An Environment is resolved into an immutable versioned snapshot before launch. One Environment reference per Context is supported initially. Running processes retain their launch-time configuration. Secrets are handled separately from ordinary configuration.

### Technical overview

- Rust + Smithay: native Wayland protocol, surfaces, input, focus, outputs, frame scheduling and fallback.
- TypeScript + Node.js LTS: canonical domain model, Context/Environment semantics, Workspace presentation policy, lifecycle orchestration and persistence.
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
- [Architecture Closure and Decision Register](docs/architecture/ARCHITECTURE_CLOSURE.md)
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
