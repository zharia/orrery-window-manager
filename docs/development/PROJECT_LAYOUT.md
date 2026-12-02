# Repository Layout and Ownership

~~~text
apps/runtime/                 Node process composition root
apps/strategic-ui/            React strategic interface and renderer adapter
rust/compositor/              Smithay native compositor
packages/contracts/           Versioned domain and IPC contracts
packages/ontology/             Canonical ontology definitions
packages/information-spaces/  Space registry and domain models
packages/transformations/     Typed mapping and composition
packages/geometry/             Geometric models and layout
packages/navigation/           Focus and traversal
packages/presentation/         Derived scene model, LOD, visibility, paging contracts
apps/strategic-ui/interaction/  Logical CIE modules: input, state machine, context, commands, surfaces
packages/persistence/          Repositories and persistence coordination
packages/test-support/         Shared fixtures and test utilities
docs/architecture/
docs/development/
docs/ontology/
docs/testing/
docs/decisions/
project/milestones/
project/sprints/
project/templates/
project/tracking/
~~~

| Path | Owner | Responsibility |
|---|---|---|
| rust/compositor | Rust subsystem | Native Wayland execution |
| apps/runtime | Runtime subsystem | Process composition/lifecycle |
| apps/strategic-ui | UI subsystem | Strategic interaction, CIE surfaces/state and rendering adapter |
| packages/contracts | Cross-boundary owners | Typed versioned contracts |
| packages/ontology | Ontology steward | Canonical vocabulary/schemas |
| packages/information-spaces | Domain team | Space definitions |
| packages/transformations | Domain team | Mapping/composition |
| packages/geometry | Geometry subsystem | Geometric models/layout |
| packages/navigation | Domain/interaction | Navigation policy |
| packages/presentation | Presentation subsystem | Renderer-neutral scene snapshots, LOD, visibility, paging/resource-demand contracts |
| packages/persistence | Runtime infrastructure | Durable adapters/coordinator |
| docs | All contributors | Normative documentation |
| project | Project lead | Delivery plans/status |

Create directories when a real responsibility exists. Cross-language contracts are the shared authority across Rust/Node boundaries. The presentation package MUST NOT import database vendor types or renderer-specific GPU handles. Its scene graph is derived and is not the canonical ontology.
