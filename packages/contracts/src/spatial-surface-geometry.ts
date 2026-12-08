/**
 * Revision-paired committed Wayland surface geometry.
 *
 * The compositor supplies logical surface dimensions from Smithay's processed
 * surface state. A consumer must join these dimensions with a calibration
 * whose ownerId equals surfaceBindingId and reject stale scene/surface pairs.
 */
import type { SceneId, SceneRevision } from "./scene.js";

export const SPATIAL_SURFACE_GEOMETRY_VERSION = 1 as const;

export interface SpatialSurfaceGeometrySnapshot {
  readonly contractVersion: typeof SPATIAL_SURFACE_GEOMETRY_VERSION;
  readonly sceneId: SceneId;
  readonly sceneRevision: SceneRevision;
  readonly surfaceBindingId: string;
  /** Monotonic for commits to this live root surface binding. */
  readonly surfaceRevision: number;
  readonly mappingId: string;
  readonly logicalWidth: number;
  readonly logicalHeight: number;
  /** Aggregated root+subsurface rectangle in root logical coordinates. */
  readonly surfaceTreeBounds: {
    readonly x: number;
    readonly y: number;
    readonly width: number;
    readonly height: number;
  };
  readonly committed: true;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function isId(value: unknown): value is string {
  return typeof value === "string"
    && value.length > 0
    && value.length <= 128
    && value.trim() === value
    && /^[A-Za-z0-9][A-Za-z0-9._:-]*$/.test(value);
}

export function isSpatialSurfaceGeometrySnapshot(
  value: unknown,
): value is SpatialSurfaceGeometrySnapshot {
  return isRecord(value)
    && value.contractVersion === SPATIAL_SURFACE_GEOMETRY_VERSION
    && isId(value.sceneId)
    && Number.isSafeInteger(value.sceneRevision)
    && (value.sceneRevision as number) >= 0
    && isId(value.surfaceBindingId)
    && Number.isSafeInteger(value.surfaceRevision)
    && (value.surfaceRevision as number) > 0
    && isId(value.mappingId)
    && Number.isSafeInteger(value.logicalWidth)
    && (value.logicalWidth as number) > 0
    && Number.isSafeInteger(value.logicalHeight)
    && (value.logicalHeight as number) > 0
    && isRecord(value.surfaceTreeBounds)
    && Number.isSafeInteger(value.surfaceTreeBounds.x)
    && Number.isSafeInteger(value.surfaceTreeBounds.y)
    && Number.isSafeInteger(value.surfaceTreeBounds.width)
    && (value.surfaceTreeBounds.width as number) > 0
    && Number.isSafeInteger(value.surfaceTreeBounds.height)
    && (value.surfaceTreeBounds.height as number) > 0
    && value.committed === true;
}
