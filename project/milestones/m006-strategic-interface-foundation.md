# M006 — Strategic Interface Foundation

- Status: Planned
- Objective: First navigable strategic portal, Presentation Engine vertical slice and validated Linux UI host/rendering architecture.
- Dependencies: M002, M003, M004.

## Scope

React UI; runtime client; host/WebGPU spike; entity selection; spatial overview; renderer-neutral scene snapshots; LOD/visibility; scene revisioning and stale-result rejection; resource/paging prototype; reconnection; Three.js spatial-renderer evaluation; contextual command interaction prototype; gesture-driven semantic launcher prototype.

## Integration and reuse gate

Before building conventional desktop facilities, evaluate existing Wayland applications/services and standard protocols/APIs. In particular, assess adoption or integration of existing launchers, panels, notifications and status utilities. The custom Strategic Interface scope is ORRERY-specific spatial/contextual presentation and interaction, not a replacement desktop shell. Record findings using [Integration and Reuse Review](../../docs/architecture/INTEGRATION_REUSE_REVIEW.md).

## Renderer evaluation

Three.js is the preferred candidate for the first spatial-rendering prototype, not a pre-approved production dependency. Compare direct Three.js integration with React Three Fiber behind the same renderer-neutral presentation contract. Validate WebGPU and WebGL paths on the actual Linux host/driver/browser or embedded host combination. Include fallback/reduced mode and retain 2D views as first-class.

Benchmark representative spatial, hierarchical and graph workloads at increasing density. Evaluate instancing/batching, draw calls, scene traversal, culling, LOD, paging, multi-view, selection/picking, CPU/GPU memory, resource disposal and device/context loss. Record frame-time p50/p95/p99, scene-preparation duration, selection latency, transition duration and resource residency with hardware, driver, backend and workload specified.

## Sprint breakdown

S006-01 host spike; S006-02 strategic overview; S006-03 contextual interaction and command-surface prototype.

## Acceptance criteria

- [ ] Strategic UI and runtime use the normative Context/Environment-profile/Workspace distinctions: isolated execution/lifecycle domain, reusable Dev Container configuration source, and spatial presentation respectively
- [ ] A Workspace can present application instances from multiple Contexts; a Context can be represented across multiple Workspaces
- [ ] ApplicationInstance has exactly one Context affinity; selecting another active Context changes the default target for new launches and does not migrate existing instances
- [ ] Environment profiles may be reused by multiple Contexts; changing a profile reference does not change Context identity, and Workspace presentation remains independent of Context execution/lifecycle
- [ ] Applications remain autonomous; ORRERY invokes selected applications in an explicitly selected Context and does not require universal application capability declarations or a generic application launch-contract framework
- [ ] Existing desktop applications/services/protocols considered for any launcher, panel, notification or status functionality; reuse assessment recorded and no conventional utility is recreated without a demonstrated gap
- [ ] Overview is an active navigation/manipulation mode with identity-preserving selection at reduced detail
- [ ] Spatial continuity is demonstrated: unrelated changes do not gratuitously displace focused content; navigation is distinct from persistent movement
- [ ] Animation never delays semantic state changes, command acknowledgement or superseding user intent
- [ ] Design decisions are checked against docs/architecture/DESIGN_PRINCIPLES.md; no new ontology or subsystem is introduced without a stated requirement
- [ ] UI consumes snapshots/events
- [ ] not domain owner
- [ ] host ADR
- [ ] region navigation
- [ ] fallback/reduced mode
- [ ] canonical model, presentation scene graph and render graph remain distinct
- [ ] immutable scene snapshots identify all relevant source/policy revisions
- [ ] stale async scene/layout/resource preparation cannot replace a newer view
- [ ] semantic, structural, data, visual and interaction LOD have explicit policies
- [ ] visibility states distinguish filtered, offscreen, occluded, paged-out and absent
- [ ] paging/resource budgets and safe GPU resource retirement are prototyped
- [ ] at least two independent views can resolve selection to the same canonical identity
- [ ] resolved presentation geometry is authoritative and shared by layout, clipping, visibility/culling, paint order, hit-testing and accessibility bounds
- [ ] stale hit/pick results from superseded scene generations are rejected
- [ ] detach/reparent and final destruction have distinct, idempotent lifecycle semantics with explicit shared-resource ownership
- [ ] Strategic Interface rendering is demand-driven, coalesces invalidations and returns to idle when no visual work remains
- [ ] continuous rendering has explicit owned reasons and termination conditions; native compositor scheduling remains independent
- [ ] one focus-aware command router in the CIE supports scoped/priority layers, deterministic precedence, bounded sequences and active-command queries
- [ ] keyboard, gesture, palette and accessible surfaces resolve to stable command IDs rather than duplicating command semantics
- [ ] focus-path/target/mode changes invalidate pending sequences and stale command targets are revalidated at commit
- [ ] renderer-independent headless tests cover scene snapshots, geometry/hit-testing, lifecycle, scheduling and command routing
- [ ] Three.js prototype demonstrates selection mapping to canonical identity without using Object3D identity as domain identity
- [ ] direct Three.js and React Three Fiber integration comparison recorded
- [ ] WebGPU/WebGL capability matrix and fallback behaviour verified on target Linux host
- [ ] 2D and 3D views compared for task suitability
- [ ] performance and memory results recorded against declared workload and reference hardware
- [ ] CIE interaction state machine and typed command contract are specified and prototyped
- [ ] at least one keyboard-accessible command surface and one optional radial/marking-menu experiment share stable command IDs
- [ ] preview/cancel produce no domain mutation; commit revalidates context and target
- [ ] execution feedback waits for runtime/compositor acknowledgement
- [ ] focus capture/restoration, superseding invocation and native-operation support/policy changes are tested
- [ ] launcher invocation contract is independent of gesture and presentation surface
- [ ] keyboard/search launcher is the accessible baseline; radial/marking surface is an optional adapter
- [ ] gesture recogniser, profile mapper and executor are separate testable modules
- [ ] visible and learned marking modes preserve stable gesture mappings
- [ ] profiles detect collisions and context changes do not silently remap learned directions
- [ ] at least one composite application/context/placement intent is prototyped with explicit partial-failure semantics
- [ ] launcher invocation names the target Context explicitly and creates a new ApplicationInstance there; it never reassigns an existing instance
- [ ] Context execution policy and Linux enforcement architecture are documented; kernel sandbox implementation and security validation are not falsely claimed as delivered by this strategic-interface milestone
