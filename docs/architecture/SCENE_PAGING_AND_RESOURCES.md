# Scene Paging and Resource Management

## Scope

Paging controls the residency of derived scene fragments and presentation assets. It does not define canonical entity persistence; the runtime/database remains responsible for durable domain data.

## Page model

A page is a bounded, versioned scene fragment with declared source revisions, spatial/structural coverage, estimated CPU/GPU cost, dependencies, priority and lifecycle. Loading a page MUST be asynchronous, cancellable and safe to retry. Partial failure must not corrupt the currently published scene.

## Lifecycle

Requested → Loading → Preparing → Resident → Dormant → Evictable → Released.

Failure and cancellation are explicit terminal/retry paths. Transitions are idempotent. A page is not Resident until its data and required resources are ready for the promised LOD. Lower-detail fallback may be published earlier if explicitly marked.

## Resource ownership

The renderer owns backend-specific resources. The Presentation Engine owns demand, references and budgets, not raw backend handles. Resource retirement is deferred until all scene snapshots and in-flight GPU submissions that reference the resource have released it. Backend adapters provide completion/fence semantics.

## Budget and eviction

Track CPU scene memory, decoded assets, GPU allocations, staging buffers, page counts and concurrent builds. Eviction considers recency, visibility, view importance, pinning, transition dependencies, rehydration cost and memory pressure. No policy may silently evict user-pinned state. Allocation failure should trigger lower LOD, reduced concurrency, eviction/retry and finally a visible degraded state rather than process-wide failure.

## Crash and restart

Transient scene pages and GPU resources are rebuildable. Persist only durable user intent (pins, anchors, layout constraints, bookmarks and settings) through runtime repositories. On restart, rebuild scene pages from canonical state and durable intent. Do not promise durable page-cache contents.

## Metrics

Expose page-in latency, page-out latency, resident bytes by resource class, eviction reason, cache hit/miss, allocation failure, rebuild count and stale/cancelled work.
