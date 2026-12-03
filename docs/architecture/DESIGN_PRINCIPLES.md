# Design Principles

## Product principles
1. ORRERY is a Linux desktop with two integrated but independent concerns: development-environment management and spatial window management.
2. A usable end-to-end desktop journey precedes speculative abstractions.
3. Dev Containers are a reference, not a compatibility mandate.
4. Prefer Linux-native mechanisms and established desktop protocols.

## Ontology principles
1. **Context is execution:** a persistent shared execution domain.
2. **Environment is configuration:** a reusable configuration profile, not an execution domain or composition of applications/resources/services.
3. **Workspace is presentation:** spatial presentation/navigation, not an execution boundary.
4. **ApplicationInstance is invocation:** belongs to exactly one Context for its lifetime.
5. **No implicit migration:** active Context changes affect future launches only.
6. **No hidden authority:** each domain state has one canonical owner.
7. **No speculative ontology:** no general Resources or application capabilities without an approved concrete requirement.
8. **Representation is not ontology:** renderer nodes, window positions and visual grouping do not define semantic identity.

## Execution principles
- Applications launched into one Context share that Context's execution domain.
- Different Contexts have separate execution domains.
- Context policy is compiled into Linux mechanisms by a runtime-owned module.
- Required security properties fail closed when they cannot be established.
- Do not claim isolation without native-boundary evidence.
- Launcher is Context-aware but does not own universal application launch semantics.
- Running applications are not silently migrated or reconfigured.

## Configuration principles
- Environment profiles are reusable and versioned.
- Configuration resolves to explicit snapshots.
- Running processes retain launch-time configuration.
- Shared configuration directories are read-only by default.
- Secrets are separate from ordinary configuration and redacted.
- Inheritance and lifecycle hooks are deferred until justified.

## Presentation principles
- Workspace owns window placement and spatial navigation.
- Presentation state is independent of Context execution policy.
- Canonical domain model, renderer-neutral scene graph and backend render graph remain distinct.
- Navigation changes viewpoint; explicit movement changes persistent placement.
- Animation never delays semantic state changes and is interruptible.

## Engineering principles
- Rust/Smithay owns native Wayland/compositor responsibilities.
- TypeScript/Node owns canonical domain state and orchestration.
- React owns UI composition and transient interaction.
- Compositor remains useful in basic mode if runtime services fail.
- IPC is versioned, bounded and asynchronous where possible.
- Messaging is transport, not authority.
- Tests verify invariants and failure boundaries, not merely happy-path rendering.
- Every abstraction must justify its complexity against a real user journey.
