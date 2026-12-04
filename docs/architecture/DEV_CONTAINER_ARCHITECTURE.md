# Dev Container Architecture

**Status:** Normative architectural baseline  
**Scope:** Dev Container configuration, ORRERY Context extensions, lifecycle and runtime compatibility.

## 1. Governing decision

The Dev Container specification and its `devcontainer.json` are the **definitive base specification for an ORRERY Context**. An ORRERY Context is a superset of a Dev Container—not an independent environment model that merely borrows concepts from it.

The canonical relationship is:

`ORRERY Context = Dev Container configuration + ORRERY Context metadata/policy + Context-owned runtime and persistent-data state`

A reusable **Environment profile** is a named reference to a standard Dev Container configuration source (normally a directory containing `devcontainer.json`, with its associated files). It is not a second configuration schema. Multiple Contexts MAY reference the same profile/source, while retaining separate Context identities, container instances, lifecycle and persistent-data policies. A Context may pin a source revision for reproducible creation/rebuild.

The Dev Container specification defines the base development environment and retains its native semantics. ORRERY adds persistent Context identity, desired/actual lifecycle state, Context ownership of the execution domain and persistent data, Workspace/window relationships, and ORRERY-specific host integration policy. The Environment profile is only a reusable reference to the standard configuration source; it does not own Context lifecycle or data.

ORRERY MUST NOT create a parallel native schema for concepts already defined by the Dev Container specification. It MUST preserve standard fields and their meanings, and MUST NOT translate them into a competing ORRERY ontology.

## 2. Configuration structure and extensions

A Context definition consists of:
1. A standard Dev Container configuration source, normally a directory containing a conforming `devcontainer.json` and its referenced build/configuration files.
2. ORRERY-specific extension metadata, kept in a documented namespace and versioned independently.

Where appropriate, source-scoped ORRERY declarative extensions MAY use the Dev Container `customizations` mechanism (for example, `customizations.orrery`) rather than arbitrary unnamespaced top-level fields. Because an Environment profile may be shared, `customizations.orrery` MUST NOT be used to store per-Context identity, lifecycle, persistent-data, isolation or host-integration policy. Those belong to the ORRERY Context registry and are joined with the selected profile/source at resolution time.

The extension schema MUST NOT redefine or shadow standard Dev Container fields. Standard Dev Container tools should continue to interpret the base configuration; tools that do not understand ORRERY extensions may ignore those extensions without changing the meaning of the base configuration.

## 3. Dev Container semantics

ORRERY adopts the specification's native semantics for, including where applicable:
- `image`, `build`, Dockerfile/build configuration and image metadata;
- workspace folder and workspace mount;
- mounts, container user and user environment;
- `containerEnv`, `remoteEnv`, secrets and related environment configuration;
- Dev Container Features and their metadata;
- lifecycle commands and lifecycle phases;
- ports, forwarding and port attributes;
- tool/editor customizations and metadata;
- rebuild, creation and lifecycle behaviour.

The upstream Dev Container CLI and ecosystem SHOULD be used wherever they provide the specified behaviour. ORRERY should not reimplement parsing, Feature resolution, image construction or lifecycle semantics unnecessarily.

## 4. ORRERY Context extensions

ORRERY extensions may define:
- persistent Context identity and user-facing name;
- desired lifecycle state and restart policy;
- Context-specific persistence policy beyond the base workspace semantics;
- Workspace/window relationships (presentation state remains separate);
- policy for mediating Wayland, portals, clipboard, PipeWire, D-Bus, GPU/devices and other host integrations;
- ORRERY security constraints and runtime enforcement requirements.

These extensions supplement the base specification. They MUST NOT silently change the meaning of a standard Dev Container field.

## 5. Runtime and policy boundary

The Dev Container specification is the configuration contract; it does not itself guarantee that every requested operation is safe or supported on a particular host. ORRERY resolves the base configuration and extensions, evaluates them against its security policy and host/runtime support, then executes the approved result.

Unsupported or policy-denied required configuration MUST produce a clear error. ORRERY MUST NOT silently discard required settings, broaden host access, or fall back to direct host execution.

Container runtime selection remains behind an ORRERY-owned adapter. The runtime must faithfully implement the required Dev Container behaviour and ORRERY isolation contract. Docker Engine is the initial compatibility-oriented candidate; alternative runtimes require conformance testing.

## 6. Identity, lifecycle and persistence

Context identity is stable across container rebuild/recreate. Environment profile identity/source may be shared by multiple Contexts, but each Context records the source revision/snapshot it has adopted. Publishing a new profile revision does not silently change existing Contexts; adoption is explicit and produces a new resolved execution-plan revision. Context IDs, container IDs, process IDs, namespace handles and runtime state remain distinct/transient as appropriate.

Separate:
- image/build layers;
- disposable container writable layer;
- persistent workspace/project data;
- optional persistent Context home/configuration/state;
- secrets and credentials;
- ORRERY Context definition and lifecycle state.

Rebuild/recreate MUST preserve data declared persistent. Context deletion requires an explicit data-retention/destruction policy. Process state does not imply persistence across reboot.

## 7. Isolation and host integration

A Context owns a containerised execution domain. Required filesystem, namespace, resource and security controls must be enforced before launch. Container isolation is not VM equivalence or protection against kernel compromise.

Dev Container configuration may request mounts, devices, ports or other authority. ORRERY policy MUST validate such requests. Host paths, session sockets, D-Bus, devices and privileged execution are not granted merely because they appear in a base configuration; they require explicit policy approval and enforcement.

## 8. Compatibility and conformance

The project goal is to leverage the Dev Container specification and ecosystem as extensively as practicable, not to replace them with an ORRERY-specific approximation.

Implementation may be staged, but:
- the standard `devcontainer.json` remains the source of base configuration semantics;
- the supported specification version and feature matrix must be explicit;
- upstream CLI behaviour is preferred over custom interpretation;
- deviations and unsupported features are surfaced, not silently ignored;
- conformance tests cover standard fields, Features, lifecycle, mounts, users, ports and rebuild behaviour;
- ORRERY extensions are tested independently from base specification conformance.

## 9. Non-negotiable invariants

1. The Dev Container specification and `devcontainer.json` are the definitive base configuration for a Context, reached through its selected Environment profile/source.
2. An ORRERY Context is a superset of a Dev Container.
3. Standard Dev Container fields retain standard semantics.
4. ORRERY does not maintain a parallel schema for base Dev Container concepts.
5. ORRERY extensions are namespaced, versioned and additive.
6. Context identity and ORRERY lifecycle state remain distinct from transient container state.
7. Required isolation and policy enforcement fail closed.
8. No direct-host execution fallback is permitted.
