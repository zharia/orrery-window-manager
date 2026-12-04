# Gesture-Driven Application Launcher

**Status:** Proposed architecture baseline  
**Scope:** ORRERY Strategic Interface; built on the Contextual Interaction Engine (CIE)  
**Influence:** Kando Menu and marking-menu interaction patterns; adapted to ORRERY's semantic and multimodal architecture

## 1. Purpose

ORRERY's launcher is a differentiated, gesture-driven semantic command and application-invocation interface. It supports invoking autonomous application providers, launching instances into a selected Context, selecting the active Context for subsequent launches, selecting/applying an Environment profile to a Context, navigating Workspaces, and requesting authorised arrangement or system operations. It is not a justification to recreate generic application discovery or launch infrastructure: reuse existing providers and launch interfaces, and assess whether an existing launcher/gesture-menu application can be adopted or extended before implementing a bespoke surface.

It is not a conventional icon grid and not merely a radial menu attached to the desktop. The launcher provides a compact, learnable motor interface to the computational environment.

**Design principle: one semantic launcher, many ways to operate it.**

A radial/marking menu is one presentation and input technique. The same semantic operation must remain available through keyboard, pointer, touchpad, touchscreen, gamepad, pen, voice and accessibility interfaces, subject to the capabilities of the host and modality.

## 2. Architectural decomposition

Keep these responsibilities separate:

1. **Input adapters** normalise device events into modality-neutral interaction intents.
2. **Gesture recogniser** converts raw input sequences into a structured gesture description. It does not decide which application or command the gesture means.
3. **Gesture mapper** resolves a recognised gesture against the active profile, context and versioned mapping table.
4. **Launcher resolver** turns a semantic launcher command into a typed invocation with target, arguments and placement/context intent.
5. **Command validator/executor** validates the request against runtime policy, target state and Context, then delegates to the authoritative runtime or compositor owner.
6. **Presentation surfaces** render visible radial menus, keyboard palettes, search, contextual lists and other modality-specific affordances.

The recogniser, mapper and executor must be independently testable. No renderer object, icon position, menu sector or raw device event is a semantic command identity.

## 3. Visible-to-learned interaction

Support progressive disclosure:

- **Visible/browse mode:** show labelled choices, contextual availability and preview.
- **Guided marking mode:** activation reveals a surface; a directional path highlights a candidate.
- **Learned marking mode:** a recognised mark may resolve without waiting for the surface to render, when enabled and unambiguous.
- **Keyboard/search mode:** type-to-filter or navigate a command palette; direct invocation remains possible without pointer use.

The same gesture must retain its mapping when moving from visible to learned mode. Do not make users learn one geometry and then silently change it.

Gesture-only invocation is optional. Users must be able to disable it, slow it down, or require visible confirmation.

## 4. Gesture grammar and profiles

Prefer a small compositional grammar over one arbitrary gesture per installed application. A gesture represents a path through a command hierarchy or a named semantic action.

Illustrative command groups might include Invoke, Contexts, Environments, Workspaces and Actions. These are launcher groupings, not a new ontology or mandatory hierarchy; applications remain autonomous functionality providers.

Requirements:

- Stable command IDs are independent of gesture, sector, label, icon and application executable.
- Common directional sectors should remain stable across contexts wherever practical.
- The active Context may change launch defaults, available targets, emphasis, preview or secondary choices; it does not change existing application-instance Context affinity and should not silently reorder learned directions.
- Profiles may deliberately define different mappings for distinct contexts or user workflows.
- Profiles are versioned, inspectable, exportable and recoverable.
- Detect prefix ambiguity, duplicate marks and unreachable commands; never resolve collisions by undocumented precedence.
- Provide a discoverable practice/learning mode and show the active profile/mapping when useful.
- Default mappings must be usable before customisation; custom mappings must not be required for essential operations.

A mapping change is a user-visible configuration change. Provide migration or conflict resolution when a profile changes.

## 5. Spatial behaviour

Use a hybrid spatial model:

- **Gesture surface:** transient screen-space overlay, usually anchored at gesture origin.
- **Invocation scope:** aware of selected entity, focused native surface, applicable Context, active Environment profile, current Workspace, analytical view and output.
- **Persistent spatial representations:** applications, projects and workspaces may have representations elsewhere in ORRERY, but these are not required for quick invocation.

Support cursor-anchored and context-anchored surfaces where they improve the task. Environment-anchored launcher stations may be explored later.

Do not require camera rotation, depth hunting or occlusion navigation to invoke a common command. Spatial context supplies relevance; the launcher surface supplies precision. Keep a 2D fallback and reduced-motion behaviour.

## 6. Semantic invocation

A launcher entry may express more than starting an executable. It resolves to a typed request against the canonical model; it does not own the lifecycle of the referenced application, Context, Environment or Workspace.

- Request application invocation in a specified Context; focusing an existing instance is a separate presentation action.
- Request a new application invocation in the active Context or an explicitly named Context; create an ApplicationInstance only after process membership is confirmed.
- Open a specific document, project, URL or application target.
- Invoke an application-defined action.
- Select a Context; apply its Environment profile; navigate to a Workspace.
- Request an application placement/arrangement.
- Invoke a system command, such as locking the session, if authorised.

Represent composite outcomes as typed invocation intent, not as a string macro. For example, “open terminal in Hyrx Development beside current editor” should declare application, target Context and Workspace placement intent. The execution layer records a LaunchAttempt for the terminal request. It creates a new ApplicationInstance only after confirming that the launched process belongs to the named Context Supervisor; delegated or unattributed activation remains a LaunchAttempt. It does not move the existing editor into that Context. Existing instances retain immutable Context affinity. The requested window is assigned to exactly one Workspace; an existing window is never cloned or silently reassigned. The execution layer may satisfy the request in stages, report partial completion, or reject unsupported requests; it must not falsely claim atomicity.

Application discovery/metadata and command definitions should be provider-adapted. Do not make desktop-file paths or executable strings the canonical identity of an application entity.

## 7. Modality equivalence

All adapters target the same semantic command registry and invocation contracts.

| Operation | Example modality mapping |
|---|---|
| Open launcher | configured shortcut, pointer gesture, touch affordance, voice activation |
| Navigate choices | mark/trace, arrows, Tab, D-pad, switch scanning |
| Select/commit | release gesture, Enter, tap, button press, voice confirmation |
| Back/cancel | reverse/back gesture, Escape, Back, cancellation command |
| Search | type-to-filter, dedicated search surface, accessible text entry |
| Invoke learned command | recognised mark, keyboard shortcut, named command |

Voice is an optional adapter, not a required control plane. Speech recognition must not silently commit high-impact actions; use confirmation appropriate to risk and ambiguity. Accessibility is part of the interaction contract, not a later radial-menu patch.

## 8. Lifecycle, safety and feedback

Use the CIE lifecycle: Activate → Armed → Browse/Mark → Preview → Commit → Pending → Acknowledged Result, or Cancel.

- Preview never executes.
- Releasing before the configured commit boundary cancels.
- Context, target and applicable runtime policy are revalidated at commit.
- Ambiguous or low-confidence recognition does not invoke a command; present candidates or request explicit selection.
- Acknowledgement comes from the authoritative executor; visual feedback must distinguish pending, success, partial success and failure.
- Focus/input capture is released on cancellation, failure, focus loss, teardown and policy invalidation.
- Invocation is correlated and follows declared idempotency/retry policy.
- Risky or irreversible commands require suitable confirmation or a reversible/undo strategy.
- No default arbitrary shell execution. Automation/shell actions require explicit runtime policy, audit and clear presentation.

## 9. Verification requirements

Test recogniser and mapper separately from UI rendering and execution.

- Deterministic replay of recorded gesture traces across device sampling rates and minor path variation.
- Threshold, direction-sector, dwell, jitter, handedness and cancellation tests.
- Prefix/collision detection and profile migration tests.
- Visible-mode and learned-mode mapping equivalence.
- No execution during preview, cancellation or ambiguous recognition.
- Context/target/policy invalidation before commit.
- Keyboard and accessibility equivalence for every essential launcher operation.
- Focus restoration, multi-output, superseding invocation and teardown.
- Stale asynchronous search/metadata results cannot replace newer results.
- Usability evaluation records recognition error, false activation, completion time, discoverability and learning curve; do not optimise solely for raw speed.
- Test on real input hardware and target Linux host; simulator results alone are insufficient.

## 10. Implementation staging

1. Define typed launcher invocation and application/context entities.
2. Implement keyboard palette and search as the baseline accessible surface.
3. Implement normalised input-intent and gesture trace contracts.
4. Build a deterministic recogniser and profile/mapping validator.
5. Prototype visible radial/marking menu with stable sectors.
6. Add optional learned marks with confidence/ambiguity handling.
7. Add additional adapters incrementally; preserve semantic contract.
8. Evaluate composite application/Context/placement requests against actual compositor support.

The launcher is a Strategic Interface feature using the CIE. See [ORRERY Design Principles](DESIGN_PRINCIPLES.md) for the normative Context/Environment/Workspace distinctions and provider model. It does not own canonical application identity, Context/Environment/Workspace ontology, persistent spatial layout or native execution authority.
