# ORRERY Ontology

**Ontology version:** 1.0.1  
**Status:** Accepted foundational vocabulary  
**Canonical machine-readable registry:** [`packages/ontology/ontology.json`](../../packages/ontology/ontology.json)  
**Governance:** [Ontology Governance](ONTOLOGY_GOVERNANCE.md)

## 1. Purpose and authority

This ontology defines ORRERY's canonical vocabulary and the meanings/cardinalities of its foundational concepts. It is the semantic contract shared by architecture documents, persistence, service contracts, validation and user interfaces.

The machine-readable registry is the canonical term catalogue. Architecture specifications remain authoritative for detailed operational behaviour; this ontology gives their concepts stable identities and prevents inconsistent meanings across subsystems.

This is a foundational ontology, not a claim that every term already has a runtime type, database table or implementation. Terms explicitly marked as infrastructure or presentation roles must not be mistaken for domain entities.

## 2. Foundational distinction

ORRERY has three distinct foundational domains:

| Concept | Domain | Authority |
|---|---|---|
| **Context** | Execution and isolation | Node/TypeScript semantic runtime; container runtime enforces the execution boundary |
| **Workspace** | Spatial work area and navigation in the shared 3D world | Node owns identity/assignment/navigation policy; OpenUSD owns composed spatial arrangement/default view; Presentation Engine and Smithay present and navigate it |
| **Environment profile** | Reusable configuration source | Standard Dev Container configuration; Node runtime records adoption/revision |

These concepts are orthogonal. A Workspace does not contain or own a Context. A Context does not own a Workspace. A Context can be represented in multiple Workspaces through windows; a Workspace can present windows associated with multiple Contexts.

## 3. Accepted terms

### 3.1 Context — `orrery:entity/context`

A persistent identity and lifecycle owner of a containerised execution environment, including its adopted Dev Container configuration source, isolated execution domain, process population, security policy and explicitly persistent data.

- **Kind:** Entity
- **Owner:** Node/TypeScript semantic runtime
- **Scope:** Execution and isolation; non-spatial
- **Cardinality:** One selected Environment profile/source per Context; at most one active container execution domain at a time; zero or more confirmed ApplicationInstances.
- **Invariant:** Every running Context has one container execution domain. Required isolation failure prevents launch; host-process fallback is forbidden.
- **Not:** Workspace, Environment profile, process group, systemd scope, visual grouping, focused application or arbitrary view filter.

A Context definition and its explicitly persistent data survive container recreation. A container instance and its process state are runtime state, not the persistent identity of the Context.

### 3.2 Environment profile — `orrery:entity/environment-profile`

A reusable reference to a standard Dev Container configuration source, normally a directory containing `devcontainer.json` and referenced files.

- **Kind:** Entity
- **Owner:** Node/TypeScript semantic runtime
- **Cardinality:** Each Context selects exactly one source; one source may be referenced by zero or more Contexts.
- **Invariant:** Each Context records the revision or resolved snapshot it has adopted. Profile changes do not silently mutate existing Contexts.
- **Not:** A running container, Context identity, or competing ORRERY schema for standard Dev Container fields.

The Dev Container specification defines standard configuration semantics. ORRERY extensions are additive, namespaced and versioned.

### 3.3 Workspace — `orrery:entity/workspace`

A spatial work area in ORRERY's shared 3D world. It establishes a spatial frame, organises managed Window placements within that area and has a defined default view into it. It does not own process execution or Context lifecycle.

- **Kind:** Entity
- **Owner:** Node/TypeScript runtime for canonical identity, assignment and navigation policy; OpenUSD for composed spatial arrangement and Workspace view definition; Presentation Engine/Smithay for camera movement and native presentation.
- **Cardinality:** A Workspace presents zero or more Windows; each managed Window belongs to exactly one Workspace at a time; each Workspace has exactly one default view in the initial model.
- **Invariant:** Switching Workspaces navigates continuously between their default views in the shared world. It does not replace the scene, semantically hide other Workspaces, move Window assignments, or change Context membership, process execution or container lifecycle. Moving a Window is a separate explicit assignment operation.
- **Not:** Context, container, display output, application process group, virtual desktop whose contents are swapped on activation, or visibility filter.

### 3.4 LaunchAttempt — `orrery:entity/launch-attempt`

A durable record of an application invocation request, selected target and observable outcome.

- **Kind:** Entity
- **Owner:** Node/TypeScript semantic runtime
- **Invariant:** A request, hand-off or activation response does not prove process creation or Context membership.
- **Promotion rule:** Only verified process membership inside the selected Context container may result in a Context-bound ApplicationInstance.

Permitted outcomes are `requested`, `handed_off`, `confirmed`, `delegated_unattributed`, `failed`, `timed_out` and `unknown`.

### 3.5 ApplicationInstance — `orrery:entity/application-instance`

A confirmed application invocation whose process membership within a Context container execution domain has been established.

- **Kind:** Entity
- **Owner:** Node/TypeScript semantic runtime
- **Cardinality:** Exactly one immutable Context association; zero or more Windows.
- **Invariant:** Do not create one merely because a launcher or activation request returned success. Unattributed delegated activation remains a LaunchAttempt.
- **Not:** Application catalogue metadata, a launch request or a Wayland surface.

### 3.6 Window — `orrery:entity/window`

A managed top-level presentation object representing an application's native window within ORRERY's spatial desktop.

- **Kind:** Entity
- **Owner:** Rust/Smithay for native window facts and presentation; Node runtime for canonical Workspace association
- **Cardinality:** Exactly one Workspace at a time; zero or one reliably attributed ApplicationInstance; one native root Wayland Surface.
- **Invariant:** Window placement does not determine or alter Context membership.
- **Not:** A Workspace, a process, or a synonym for every Wayland Surface object.

### 3.7 Desktop component — `orrery:role/desktop-component`

A presentation role played by a client or native surface when participating in desktop-level presentation: for example a launcher, panel, dock, dashboard or status indicator.

- **Kind:** Presentation role, not a universal domain entity
- **Owner:** Rust/Smithay compositor
- **Invariant:** The compositor owns native surface lifecycle, placement, geometry, visibility, stacking, focus and input arbitration.
- **Implementation:** Prefer existing Wayland clients and established protocols. A component need not be a separate process, registry record or canonical domain entity. React can render ORRERY-specific content but does not own its native presentation.

This is deliberately a role rather than an entity: the ontology must not force every widget, panel or status item into a bespoke object model.

### 3.8 Wayland Surface — `orrery:protocol/wayland-surface`

A native Wayland protocol surface with client-owned content and compositor-managed protocol state, buffers and presentation.

- **Kind:** Protocol object
- **Owner:** Rust/Smithay compositor
- **Invariant:** Visual adjacency or geometry does not establish semantic ownership or association. A surface may realise a Window or participate in a desktop-component role according to its protocol role.

### 3.9 Display output — `orrery:entity/display-output`

A compositor-managed physical or virtual display target on which native surfaces may be presented.

- **Kind:** Entity
- **Owner:** Rust/Smithay compositor
- **Invariant:** An output is not a Workspace or Context. Output geometry and membership are native compositor facts.

## 4. Infrastructure terms

Infrastructure concepts are defined to make architectural contracts precise, but they are not substitutes for domain entities.

### Hyrx broker — `orrery:infrastructure/hyrx-broker`

A messaging infrastructure instance routing messages within one trust domain. ORRERY's target topology has one host-global broker and one independent broker per Context.

A broker is not authoritative for Context identity, Workspace state or application identity. Context-local brokers are isolated; a host-controlled Context Gateway mediates explicit allowlisted forwarding. Context-to-Context access is denied by default. Hyrx does not replace Wayland.

### Context Gateway — `orrery:infrastructure/context-gateway`

A host-controlled mediation component forwarding explicitly authorised, directional and allowlisted messages between one Context-local broker and the host-global broker.

Context identity is derived from trusted host provisioning/runtime evidence, not from Context-supplied claims. Forwarding is bounded, authenticated, audited and re-authorised by the destination service.

## 5. Canonical relationships

| Relationship | Domain → range | Cardinality / meaning |
|---|---|---|
| `uses-environment-profile` | Context → Environment profile | Each Context selects exactly one; a profile may be shared by many Contexts |
| `contains-application-instance` | Context → ApplicationInstance | A Context has zero or more; each ApplicationInstance has exactly one Context |
| `presents-window` | Workspace → Window | A Workspace presents zero or more; each managed Window has exactly one Workspace |
| `owns-window` | ApplicationInstance → Window | An ApplicationInstance may own zero or more; a Window has zero or one attributed ApplicationInstance |
| `realised-by-surface` | Window → root Wayland Surface | One managed Window has one root Surface |
| `adjacent-to` | Entity ↔ Entity | Symmetric geometric relation only; never implies ownership or semantic association |

The complete typed relationship records are in the machine-readable registry.

## 6. Authority and representation boundaries

| Concern | Authority |
|---|---|
| Canonical Context, Workspace, LaunchAttempt and ApplicationInstance identity/state | Node/TypeScript semantic runtime |
| Container execution and isolation enforcement | Container runtime under ORRERY policy |
| Native Wayland clients, surfaces, outputs, focus and presentation | Rust/Smithay compositor |
| Desktop-component presentation policy | Rust/Smithay compositor with ORRERY-specific semantics |
| Graphical content rendering | Client's toolkit; React/TypeScript for ORRERY-specific graphical content |
| Terminal application rendering | OpenTUI for ORRERY-authored terminal applications |
| Semantic commands, queries and domain events | Versioned Hyrx service contracts |
| Message routing and transport | Hyrx brokers and host-controlled gateways |

The scene graph is a derived presentation representation, not canonical domain identity. A message is not canonical state. A rendered component is not its domain authority. A Wayland surface is not proof of process attribution.

## 7. Explicitly excluded from the foundational ontology

The following are not accepted as additional core domain entities merely because they occur in implementation:

- Generic **Resource** or **Capability** entities: excluded from the current minimal ORRERY ontology.
- A universal **DesktopComponent** entity/registry: presentation role only unless a concrete lifecycle requirement justifies a distinct entity.
- A React component as a desktop/window-management authority.
- A broker, queue, exchange, routing key, socket or shared-memory segment as a domain entity.
- A renderer scene node as canonical domain identity.
- An Environment schema duplicating standard Dev Container fields.
- A Workspace-to-Context ownership relation.
- An ApplicationInstance inferred from a launch acknowledgement or unverified surface association.

New terms require a demonstrated semantic need, an owner, typed relationships and an impact review.

## 8. Provenance and epistemic discipline

Claims about process membership, client identity, surface ownership, configuration revision and runtime state must retain their evidence/provenance.

Use the controlled assertion modes in the registry: observed, explicitly asserted, externally sourced, deterministically derived, inferred and predicted. Confidence is not truth. Similarity is not identity. Temporal succession is not causation. Visual adjacency is not semantic association. Unknown attribution remains unknown.

## 9. Versioning and evolution

The ontology uses stable namespaced IDs. Labels may evolve; IDs do not encode implementation language, database keys or mutable names. A breaking change to identity, cardinality, relation direction or persisted meaning requires an ADR, migration analysis and compatibility review. Deprecated terms remain traceable and must identify their replacement where one exists.

See [Ontology Governance](ONTOLOGY_GOVERNANCE.md) and [Ontology Changelog](ONTOLOGY_CHANGELOG.md).
