# Level of Detail and Visibility Policy

## Principle

ORRERY's overview must remain informative without attempting to draw every entity at full fidelity. LOD is a structured information-selection policy, not merely a polygon-count optimisation.

## Independent dimensions

| Dimension | Overview | Detail |
|---|---|---|
| Visual | simple glyph/outline | rich geometry, labels, effects |
| Semantic | category and salient status | attributes, evidence, provenance |
| Structural | groups and aggregates | members and nested structure |
| Data | summary/statistics | sampled or complete records |
| Interaction | select/navigate | inspect/act/manipulate |

The dimensions may vary independently. A visually simple node can retain rich semantic selection; a detailed visual must not imply complete underlying data.

## Policy contract

An LOD policy declares inputs (viewport, scale, context, view purpose, user preferences, performance budget), thresholds, hysteresis, priorities, aggregation rules, omission disclosures, drill-down path and version. Policy output is deterministic for identical inputs.

Hysteresis prevents oscillation around thresholds. User focus, pinning, accessibility settings and active transitions may override automatic simplification, subject to explicit resource limits.

## Visibility states

Distinguish at least: in-scope, filtered-by-context, outside-region, offscreen, occluded, collapsed, paged-out, loading, unavailable and absent-from-source. The UI should expose why important content is not currently visible and provide navigation where possible.

## Culling order

1. Context and permission eligibility.
2. Information-space and view scope.
3. Structural traversal/aggregation.
4. Spatial bounds and region culling.
5. Viewport clipping.
6. Screen-space LOD.
7. Occlusion/overlap.
8. Render submission.

Stages may be reordered only with equivalent semantics and measured benefit. Semantic relevance ranking is a separate signal and must not be mistaken for geometric visibility.

## Tests

Test threshold hysteresis, stable output, drill-down completeness, aggregate membership, omitted-data disclosure, pinned-item retention, accessibility overrides, context changes and high-density workloads. Verify that offscreen/culled nodes remain navigable through semantic search or hierarchy where appropriate.
