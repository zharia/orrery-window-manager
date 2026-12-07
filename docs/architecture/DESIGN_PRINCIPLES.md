# Design Principles

## Product principles

1. ORRERY is a Linux desktop integrating development-environment management and spatial window management.
2. Contexts are first-class owners of containerised execution environments.
3. The Dev Container specification and `devcontainer.json` are the definitive base specification for a Context; ORRERY Contexts are additive supersets.
4. Prefer Linux-native, rootless container mechanisms and established desktop protocols where they satisfy the contract.
5. **Integrate before implementing.** ORRERY assembles and orchestrates existing Linux/Wayland applications, services, protocols, libraries and frameworks wherever they satisfy the requirement. Recreating conventional desktop functionality is a last resort, not a product objective.
6. Prefer existing applications and services first, established protocols/APIs second, existing libraries/frameworks third, and new ORRERY-specific implementations only for demonstrated gaps.
7. Preserve the autonomy and portability of existing applications; do not require ORRERY-specific rewrites or APIs for ordinary desktop use.
8. Do not create a bespoke abstraction, registry, protocol or framework when an established mechanism already expresses the required behaviour.
9. A usable end-to-end desktop journey precedes speculative abstractions.

## Ontology principles

1. **Context is container ownership:** a persistent execution-environment identity and lifecycle owner.
2. **Context configuration is Dev Container-based:** standard `devcontainer.json` defines the base; additive ORRERY extensions define Context-specific semantics. No parallel schema redefines standard fields.
3. **Workspace is presentation:** spatial presentation/navigation, not an execution boundary.
4. **ApplicationInstance is verified membership:** belongs to exactly one Context for its lifetime.
5. **No implicit migration:** active Context changes affect future launches only.
6. **No hidden authority:** each domain state has one canonical owner.
7. **No speculative ontology:** no general Resources or application capabilities without an approved concrete requirement.
8. **Representation is not ontology:** renderer nodes, window positions and visual grouping do not define semantic identity.

## Execution and isolation principles

- Every Context executes applications inside its own container execution domain by default.
- Separate Contexts are isolated from one another using supported Linux container mechanisms.
- A supervisor, systemd scope or cgroup is not by itself a container or security boundary.
- Required isolation fails closed; never silently launch a Context application on the host.
- Prefer rootless operation, least privilege and explicit host-service/device exposure.
- Do not claim stronger isolation than the runtime and native-boundary tests demonstrate.
- Host desktop integration must be mediated and explicit; convenience is not justification for unrestricted socket or filesystem sharing.
- Launcher is Context-aware but does not own universal application launch semantics.
- Running applications are not silently migrated or reconfigured.

## Configuration principles

- Environment profiles are reusable references to standard Dev Container configuration sources; they are not an alternate schema.
- `devcontainer.json` is the authoritative base configuration; standard fields retain their Dev Container semantics.
- ORRERY Context extensions are additive, namespaced and versioned; no parallel schema duplicates standard fields.
- Use upstream Dev Container CLI/ecosystem behaviour for standard configuration, Features, builds and lifecycle wherever possible.
- Resolved Context specifications are immutable per create/rebuild operation.
- Persistent data is distinguished from disposable container state.
- Secrets are separate from ordinary configuration and redacted.
- Lifecycle operations are explicit, bounded and reproducible.
- Unsupported configuration is rejected or reported, never silently ignored.

## Presentation principles

- Workspace owns window placement and spatial navigation.
- Presentation state is independent of Context execution policy.
- Canonical domain model, renderer-neutral scene graph and backend render graph remain distinct.
- Navigation changes viewpoint; explicit movement changes persistent placement.
- Animation never delays semantic state changes and is interruptible.

## Engineering principles

- The compositor is an integration and policy boundary, not a mandate to reimplement every desktop facility.
- Existing Wayland clients remain ordinary clients unless a concrete desktop role requires additional compositor policy.
- Prefer standard Wayland protocols and existing Linux desktop services; implement or enable only the protocol surface required by validated integration targets.
- A toolkit choice is local to a component. React is not mandatory for third-party or ORRERY desktop components.
- Compatibility claims require protocol/API and behaviour validation; toolkit identity alone does not establish compatibility.
- Rust/Smithay owns native Wayland/compositor responsibilities.
- TypeScript/Node owns canonical domain state and container orchestration.
- React provides UI composition and transient interaction for ORRERY-authored interfaces where appropriate; it is not mandatory for adopted desktop clients.
- Compositor remains useful in basic mode if runtime services fail.
- IPC is versioned, bounded and asynchronous where possible.
- Messaging is transport, not authority.
- Tests verify isolation boundaries, host-integration policy and failure behaviour, not merely happy-path rendering.
- Every abstraction must justify its complexity against a real user journey.
