/**
 * Transport-neutral contracts for revisioned spatial queries.
 *
 * These contain stable ORRERY identities and canonical world-space values only.
 * OpenUSD paths, OpenVDB tree/grid handles and native implementation objects
 * must never cross this boundary.
 */
import type { SceneId, SceneRevision } from "./scene.js";

export const SPATIAL_CONTRACT_VERSION = 1 as const;
export const SPATIAL_WORLD_FRAME = "orrery-world-v1" as const;
export const SPATIAL_LINEAR_UNIT = "meters" as const;
export const MAX_SPATIAL_QUERY_RESULTS = 4096 as const;

export type SpatialVec3 = readonly [number, number, number];

export interface SpatialAabb {
  readonly min: SpatialVec3;
  readonly max: SpatialVec3;
}

export interface SpatialFrustumPlane {
  /** Unit inward-facing normal. The inside half-space has non-negative distance. */
  readonly normal: SpatialVec3;
  readonly distanceMeters: number;
}

interface SpatialQueryLimit {
  readonly limit: number;
}

export type SpatialQuery =
  | (SpatialQueryLimit & {
      readonly kind: "aabb-range";
      readonly bounds: SpatialAabb;
    })
  | (SpatialQueryLimit & {
      readonly kind: "ray";
      readonly origin: SpatialVec3;
      /** Unit direction vector. */
      readonly direction: SpatialVec3;
      readonly maxDistanceMeters: number;
    })
  | (SpatialQueryLimit & {
      readonly kind: "frustum";
      readonly planes: readonly [
        SpatialFrustumPlane,
        SpatialFrustumPlane,
        SpatialFrustumPlane,
        SpatialFrustumPlane,
        SpatialFrustumPlane,
        SpatialFrustumPlane,
      ];
    })
  | (SpatialQueryLimit & {
      readonly kind: "nearest-points";
      readonly center: SpatialVec3;
      readonly radiusMeters: number;
    });

export interface SpatialIndexSnapshotDescriptor {
  readonly contractVersion: typeof SPATIAL_CONTRACT_VERSION;
  readonly sceneId: SceneId;
  readonly sceneRevision: SceneRevision;
  readonly indexGeneration: number;
  readonly coordinateFrame: typeof SPATIAL_WORLD_FRAME;
  readonly linearUnit: typeof SPATIAL_LINEAR_UNIT;
  /** Only complete generations may be advertised as queryable. */
  readonly complete: true;
  readonly entityCount: number;
  readonly pointCount: number;
  readonly volumeGridCount: number;
}

export interface SpatialQueryRequest {
  readonly contractVersion: typeof SPATIAL_CONTRACT_VERSION;
  readonly requestId: string;
  readonly sceneId: SceneId;
  readonly expectedSceneRevision: SceneRevision;
  readonly expectedIndexGeneration: number;
  readonly query: SpatialQuery;
}

export type SpatialQueryStatus =
  | "ok"
  | "stale-scene"
  | "stale-index"
  | "unavailable"
  | "invalid-query";

export interface SpatialQueryMatch {
  readonly entityId: string;
  /** Present for ray and nearest-point queries; measured in canonical metres. */
  readonly distanceMeters?: number;
}

export interface SpatialQueryResponse {
  readonly contractVersion: typeof SPATIAL_CONTRACT_VERSION;
  readonly requestId: string;
  readonly sceneId: SceneId;
  readonly sceneRevision: SceneRevision;
  readonly indexGeneration: number;
  readonly status: SpatialQueryStatus;
  readonly matches: readonly SpatialQueryMatch[];
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function isId(value: unknown): value is string {
  return typeof value === "string"
    && value.length > 0
    && value.length <= 256
    && value.trim() === value
    && /^[A-Za-z0-9][A-Za-z0-9._:-]*$/.test(value);
}

function isRevision(value: unknown): value is number {
  return Number.isSafeInteger(value) && (value as number) >= 0;
}

function isGeneration(value: unknown): value is number {
  return Number.isSafeInteger(value) && (value as number) > 0;
}

function isFiniteNumber(value: unknown): value is number {
  return typeof value === "number" && Number.isFinite(value);
}

function isVec3(value: unknown): value is SpatialVec3 {
  return Array.isArray(value)
    && value.length === 3
    && value.every(isFiniteNumber);
}

function isAabb(value: unknown): value is SpatialAabb {
  if (!isRecord(value) || !isVec3(value.min) || !isVec3(value.max)) return false;
  const min = value.min;
  const max = value.max;
  return min.every((coordinate, index) => coordinate <= max[index]);
}

function isFrustumPlane(value: unknown): value is SpatialFrustumPlane {
  if (!isRecord(value) || !isVec3(value.normal) || !isFiniteNumber(value.distanceMeters)) {
    return false;
  }
  const length = Math.hypot(...value.normal);
  return Math.abs(length - 1) <= 1e-5;
}

function isQueryLimit(value: unknown): value is number {
  return Number.isSafeInteger(value)
    && (value as number) > 0
    && (value as number) <= MAX_SPATIAL_QUERY_RESULTS;
}

export function isSpatialQuery(value: unknown): value is SpatialQuery {
  if (!isRecord(value) || !isQueryLimit(value.limit)) return false;
  if (value.kind === "aabb-range") return isAabb(value.bounds);
  if (value.kind === "ray") {
    if (!isVec3(value.origin) || !isVec3(value.direction) || !isFiniteNumber(value.maxDistanceMeters)
      || value.maxDistanceMeters < 0) return false;
    return Math.abs(Math.hypot(...value.direction) - 1) <= 1e-5;
  }
  if (value.kind === "frustum") {
    return Array.isArray(value.planes)
      && value.planes.length === 6
      && value.planes.every(isFrustumPlane);
  }
  if (value.kind === "nearest-points") {
    return isVec3(value.center)
      && isFiniteNumber(value.radiusMeters)
      && value.radiusMeters >= 0;
  }
  return false;
}

export function isSpatialIndexSnapshotDescriptor(
  value: unknown,
): value is SpatialIndexSnapshotDescriptor {
  return isRecord(value)
    && value.contractVersion === SPATIAL_CONTRACT_VERSION
    && isId(value.sceneId)
    && isRevision(value.sceneRevision)
    && isGeneration(value.indexGeneration)
    && value.coordinateFrame === SPATIAL_WORLD_FRAME
    && value.linearUnit === SPATIAL_LINEAR_UNIT
    && value.complete === true
    && Number.isSafeInteger(value.entityCount)
    && (value.entityCount as number) >= 0
    && Number.isSafeInteger(value.pointCount)
    && (value.pointCount as number) >= 0
    && Number.isSafeInteger(value.volumeGridCount)
    && (value.volumeGridCount as number) >= 0;
}

export function isSpatialQueryRequest(value: unknown): value is SpatialQueryRequest {
  return isRecord(value)
    && value.contractVersion === SPATIAL_CONTRACT_VERSION
    && isId(value.requestId)
    && isId(value.sceneId)
    && isRevision(value.expectedSceneRevision)
    && isGeneration(value.expectedIndexGeneration)
    && isSpatialQuery(value.query);
}

export function isSpatialQueryResponse(value: unknown): value is SpatialQueryResponse {
  if (!isRecord(value)
    || value.contractVersion !== SPATIAL_CONTRACT_VERSION
    || !isId(value.requestId)
    || !isId(value.sceneId)
    || !isRevision(value.sceneRevision)
    || !isGeneration(value.indexGeneration)
    || !["ok", "stale-scene", "stale-index", "unavailable", "invalid-query"].includes(String(value.status))
    || !Array.isArray(value.matches)
    || value.matches.length > MAX_SPATIAL_QUERY_RESULTS) return false;

  const ids = new Set<string>();
  for (const match of value.matches) {
    if (!isRecord(match) || !isId(match.entityId) || ids.has(match.entityId)) return false;
    if (match.distanceMeters !== undefined
      && (!isFiniteNumber(match.distanceMeters) || match.distanceMeters < 0)) return false;
    ids.add(match.entityId);
  }
  return value.status === "ok" || value.matches.length === 0;
}
