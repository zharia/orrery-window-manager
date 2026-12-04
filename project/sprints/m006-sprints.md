# M006 Sprint Definitions

All sprints begin Planned. Before starting, assign owner, timebox, branch/PR and dependencies. At completion record exact commands, commit references, evidence, defects, ontology/ADR/doc changes and follow-up.

## S006-01 UI Host Feasibility and Design System

**Goal:** Select Linux React host and validate rendering architecture, including a representative Presentation Engine prototype.

### Work
- [ ] Prototype two host strategies
- [ ] Driver tests
- [ ] Focus/input/accessibility/multimonitor
- [ ] Runtime protocol
- [ ] Define semantic visual-token roles and theme separation
- [ ] Reduced-motion behaviour and accessibility review
- [ ] UI frame lifecycle instrumentation
- [ ] Prototype renderer-neutral scene snapshot and renderer adapter boundary
- [ ] Prototype scene build off render/frame callbacks with immutable revision inputs
- [ ] Benchmark representative scene density, LOD and paging/resource pressure
- [ ] Compare WebGPU host options; record whether native renderer is justified
- [ ] Prototype Three.js scene using realistic entity/relationship data
- [ ] Compare direct Three.js integration and React Three Fiber without changing presentation contracts
- [ ] Exercise WebGPU and WebGL paths/fallbacks on target Linux host and document capability gaps
- [ ] Measure instancing/batching, draw calls, picking, GPU/CPU memory, resource disposal and frame-time percentiles
- [ ] Compare 2D and 3D alternatives for a spatial/graph task and a dense-data task
- [ ] Review ADR-0003/ADR-0004.

### Acceptance
- [ ] Host comparison and ADR
- [ ] Fallback demonstrated
- [ ] Semantic tokens distinguish entity, relationship, epistemic and operational meaning
- [ ] Reduced-motion mode preserves destination/focus/context cues
- [ ] Rendering path avoids blocking IPC, storage and expensive domain work
- [ ] Presentation scene graph is renderer-neutral and distinct from canonical ontology/render graph
- [ ] Stale scene preparation is discarded by revision/generation checks
- [ ] LOD/paging prototype has measured CPU/GPU memory and latency
- [ ] Three.js picking resolves through stable presentation IDs and explicit canonical correspondence
- [ ] WebGPU/WebGL differences and unsupported features are documented
- [ ] Direct Three.js vs React Three Fiber comparison includes lifecycle, scheduling, performance and maintenance
- [ ] GPU resource disposal and context/device-loss behaviour are tested
- [ ] Resolved geometry is shared by rendering, clipping, visibility, paint order and hit-testing; stale picks are rejected
- [ ] Strategic UI frame requests are demand-driven, coalesced and idle when clean; continuous rendering has explicit termination conditions
- [ ] Headless tests cover scene snapshots, geometry, hit-testing, lifecycle, scheduling and command routing

## S006-02 Strategic Spatial Overview

**Goal:** Deliver first strategic view of entities and regions.

### Work
- [ ] Snapshot/event client
- [ ] Spatial overview
- [ ] Selection
- [ ] LOD/viewport
- [ ] Context, Environment-profile reference and Workspace represented as distinct state dimensions
- [ ] Workspace presents application instances from at least two Contexts without merging their identity or execution membership
- [ ] A Context's application instances can be represented in more than one Workspace without duplication
- [ ] Context detail distinguishes active launch target from the Context affinity of existing instances
- [ ] Reconnect
- [ ] Immutable revisioned view models
- [ ] Deterministic layout and anchor/lock behaviour
- [ ] Verify navigation changes viewpoint without mutating persistent Workspace placement
- [ ] Verify new/unrelated windows do not gratuitously displace focused content
- [ ] Verify overview supports active selection/navigation at reduced detail
- [ ] Verify animation does not delay semantic navigation or newer intent
- [ ] Spatial continuity journey tests
- [ ] Asynchronous layout cancellation/stale-result handling
- [ ] Staged visibility/culling and discoverable exclusion states
- [ ] Scene page lifecycle and bounded resource manager
- [ ] Multi-view selection correspondence
- [ ] Demonstrate a view where 2D is chosen over 3D based on task requirements

### Acceptance
- [ ] UI state derived from runtime
- [ ] User navigates regions
- [ ] Reconnect consistent
- [ ] Unchanged input yields stable layout within declared tolerance
- [ ] Newer navigation cannot be overwritten by stale work
- [ ] Identity/context/provenance preserved through demonstrator journey
- [ ] Overview LOD preserves selection/drill-down and discloses aggregation
- [ ] Hidden/offscreen/occluded/paged-out/absent states are distinct
- [ ] Two views resolve selected scene nodes to the same canonical entity
- [ ] Memory pressure degrades detail without destabilising compositor/UI

## S006-03 Contextual Interaction and Command Surface

**Goal:** Prototype the Contextual Interaction Engine contract and validate a safe, context-sensitive command flow without making radial menus the primary desktop model.

### Work
- [ ] Define input-intent contract and adapters for pointer/keyboard; document touch/gamepad extension points
- [ ] Implement deterministic Idle → Armed → Preview → Commit/Pending → Result/Cancel lifecycle in a testable module
- [ ] Define stable command IDs, schemas, target references, applicability, compositor/runtime permission requirements, risk, idempotency and acknowledgement fields
- [ ] Resolve selected entity/Context/Environment-profile/Workspace/view and actual host-operation support snapshot for a command invocation
- [ ] Prototype keyboard-accessible command palette
- [ ] Prototype optional radial/marking menu with stable common sectors and visible labels
- [ ] Specify overlay activation, focus capture/restoration, dismissal and multi-output handling
- [ ] Ensure runtime validates commands and owns domain mutation; compositor owns native operations
- [ ] Add context/target revalidation, stale-result rejection and cancellation paths
- [ ] Record usability observations and revise geometry without changing command identity

### Acceptance
- [ ] Preview never executes; cancel before commit leaves domain state unchanged
- [ ] Commit validates target/context/capability and produces a correlated request
- [ ] Success/failure is displayed only after authoritative acknowledgement
- [ ] Duplicate/retry behaviour follows declared idempotency policy
- [ ] Keyboard operation reaches every essential command and uses the same command ID
- [ ] Common marking-menu sectors remain stable across context changes or remapping is explicit
- [ ] Focus/input capture is released on cancel, UI failure and teardown
- [ ] No menu or renderer object becomes canonical entity identity or persistent geometry
- [ ] Test results are recorded in docs/testing/CONTEXTUAL_INTERACTION_TESTS.md


## S006-04 Gesture-Driven Application Launcher

**Goal:** Prototype a semantic launcher with visible and learned marking interaction, independent gesture recognition/mapping, and modality-equivalent command invocation.

### Work
- [ ] Evaluate existing launchers and gesture-menu projects (including Kando where technically compatible), application discovery sources and standard launch/invocation interfaces; record adopt/integrate/extend/build findings before implementing a bespoke surface
- [ ] Define the ORRERY launcher request envelope: selected application, explicit target Context and only generic launch metadata supported by the desktop integration; do not define application-specific action schemas or a universal launch-contract framework
- [ ] Define immutable ApplicationInstance Context affinity and distinguish active launch Context from focused-window Context
- [ ] Specify behaviour for single-instance applications and delegated activation that would otherwise cross Context boundaries
- [ ] Separate input adapters, gesture recogniser, profile mapper, launcher resolver and command executor
- [ ] Implement keyboard palette and search as the baseline accessible launcher surface
- [ ] Define deterministic gesture trace and replay format
- [ ] Implement recogniser thresholds and profile mapping validation
- [ ] Prototype visible radial/marking menu with stable labelled sectors
- [ ] Demonstrate same mapping in visible and learned marking modes
- [ ] Add profile versioning, inspection, export/recovery and conflict reporting
- [ ] Test ambiguity, prefix conflicts, duplicate marks and unreachable commands
- [ ] Define context-sensitive availability without silent directional remapping
- [ ] Explicitly target a Context when launching an application; never interpret Context selection as migration of an existing process
- [ ] Prototype one composite invocation (application + context + placement request) without claiming atomic execution
- [ ] Record usability measures: false activation, recognition error, completion time, discoverability and learning curve

### Acceptance
- [ ] Gesture recognition is deterministic and testable independently of UI and execution
- [ ] Gesture mapping resolves to stable semantic command IDs, never menu indices or renderer identity
- [ ] Preview, cancellation and ambiguous recognition do not execute
- [ ] Commit revalidates target Context, target instance affinity and required native-operation support/policy
- [ ] Selecting a different active Context does not alter any running ApplicationInstance affinity
- [ ] Visible and learned modes preserve the same gesture mapping
- [ ] Essential launcher operations are available through keyboard and accessible navigation
- [ ] Common sectors remain stable across context changes; deliberate remapping is explicit
- [ ] Profile collisions are detected and surfaced, not silently prioritised
- [ ] Executor feedback distinguishes pending, success, partial success and failure
- [ ] Unsupported native operations produce an explicit result, not false success
- [ ] Input/focus state is cleaned up on cancellation, focus loss and teardown
- [ ] Verification evidence is recorded in docs/testing/LAUNCHER_GESTURE_TESTS.md

## Consistency gate

Before accepting a sprint, verify that implemented behaviour matches [ORRERY Design Principles](../../docs/architecture/DESIGN_PRINCIPLES.md). In particular, Context, Environment-profile reference and Workspace must remain distinct; applications are autonomous; ORRERY does not impose universal application capability declarations or app-specific launch contracts; visual/gesture structures are not ontology; and messaging/presentation mechanisms do not become sources of canonical truth.

## Milestone integration review

Record delivered/not delivered, tests and exact commands, evidence/PR, defects/follow-up, ontology/ADR/docs updated.
