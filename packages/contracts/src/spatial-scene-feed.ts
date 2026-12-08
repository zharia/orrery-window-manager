/**
 * Revision-coherent feed from the composed scene and live presentation adapters
 * into derived spatial indexes. This is a complete replacement snapshot, not a
 * delta: consumers may publish it only after validating every paired revision.
 */
import type { SceneId, SceneRevision } from "./scene.js";

export const SPATIAL_SCENE_FEED_VERSION = 1 as const;

export interface SpatialSceneFeedEntity {
  readonly entityId: string;
  readonly bounds: {
    readonly min: readonly [number, number, number];
    readonly max: readonly [number, number, number];
  };
  readonly visible: boolean;
  /** Present only when this entity is backed by a live Wayland root surface. */
  readonly surface?: {
    readonly bindingId: string;
    readonly surfaceRevision: number;
    readonly mappingId: string;
  };
}

export interface SpatialSceneFeedSnapshot {
  readonly contractVersion: typeof SPATIAL_SCENE_FEED_VERSION;
  readonly sceneId: SceneId;
  readonly sceneRevision: SceneRevision;
  /** Monotonic feed sequence within one scene service lifetime. */
  readonly feedSequence: number;
  /** Complete means removals are represented by absence from this entity set. */
  readonly complete: true;
  readonly entities: readonly SpatialSceneFeedEntity[];
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function isId(value: unknown): value is string {
  return typeof value === "string" && value.length > 0 && value.length <= 256
    && value.trim() === value && /^[A-Za-z0-9][A-Za-z0-9._:-]*$/.test(value);
}

function isRevision(value: unknown): value is number {
  return Number.isSafeInteger(value) && (value as number) >= 0;
}

function isBounds(value: unknown): boolean {
  if (!isRecord(value) || !Array.isArray(value.min) || !Array.isArray(value.max)
    || value.min.length !== 3 || value.max.length !== 3) return false;
  const min = value.min;
  const max = value.max;
  return min.every((n) => typeof n === "number" && Number.isFinite(n))
    && max.every((n) => typeof n === "number" && Number.isFinite(n))
    && min.every((n, i) => n <= max[i]!);
}

/** Structural validation; mapping ownership and geometry revision are joined
 * against the matching SceneSnapshot and surface-geometry feed by the adapter.
 */
export function isSpatialSceneFeedSnapshot(value: unknown): value is SpatialSceneFeedSnapshot {
  if (!isRecord(value) || value.contractVersion !== SPATIAL_SCENE_FEED_VERSION
    || !isId(value.sceneId) || !isRevision(value.sceneRevision)
    || !Number.isSafeInteger(value.feedSequence) || (value.feedSequence as number) <= 0
    || value.complete !== true || !Array.isArray(value.entities)) return false;

  const entityIds = new Set<string>();
  const surfaceBindings = new Set<string>();
  for (const entity of value.entities) {
    if (!isRecord(entity) || !isId(entity.entityId) || entityIds.has(entity.entityId)
      || !isBounds(entity.bounds) || typeof entity.visible !== "boolean") return false;
    entityIds.add(entity.entityId);
    if (entity.surface !== undefined) {
      if (!isRecord(entity.surface) || !isId(entity.surface.bindingId)
        || !isRevision(entity.surface.surfaceRevision) || entity.surface.surfaceRevision === 0
        || !isId(entity.surface.mappingId) || surfaceBindings.has(entity.surface.bindingId)) return false;
      surfaceBindings.add(entity.surface.bindingId);
    }
  }
  return true;
}
