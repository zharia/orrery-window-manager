/**
 * Revision-coherent feed from the composed scene and live presentation adapters
 * into derived spatial indexes. This is a complete replacement snapshot, not a
 * delta: consumers may publish it only after validating every paired revision.
 */
import type { SceneId, SceneRevision, SceneSnapshot } from "./scene.js";
import type { SpatialSurfaceGeometrySnapshot } from "./spatial-surface-geometry.js";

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

/** Structural validation of the transport payload. */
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


/**
 * Prove that every Wayland-backed feed entity is paired with geometry and a
 * calibration mapping from the same composed scene revision. This is the
 * publication gate before any background spatial-index build is enqueued.
 */
export function isSpatialSceneFeedConsistent(
  feed: SpatialSceneFeedSnapshot,
  scene: SceneSnapshot,
  surfaceGeometry: readonly SpatialSurfaceGeometrySnapshot[],
): boolean {
  if (!isSpatialSceneFeedSnapshot(feed)
    || scene.sceneId !== feed.sceneId
    || scene.revision !== feed.sceneRevision) return false;

  const mappings = new Map(scene.frameMappings.map((mapping) => [mapping.mappingId, mapping]));
  const windows = new Set(scene.nodes.flatMap((node) =>
    node.kind === "window" ? [node.surfaceBindingId] : [],
  ));
  const geometryByBinding = new Map<string, SpatialSurfaceGeometrySnapshot>();
  for (const geometry of surfaceGeometry) {
    if (geometry.sceneId !== feed.sceneId || geometry.sceneRevision !== feed.sceneRevision
      || geometryByBinding.has(geometry.surfaceBindingId)) return false;
    geometryByBinding.set(geometry.surfaceBindingId, geometry);
  }

  for (const entity of feed.entities) {
    if (!entity.surface) continue;
    const { bindingId, surfaceRevision, mappingId } = entity.surface;
    const mapping = mappings.get(mappingId);
    const geometry = geometryByBinding.get(bindingId);
    if (!windows.has(bindingId)
      || !mapping
      || mapping.ownerId !== bindingId
      || mapping.sourceFrame !== "wayland-surface-local"
      || mapping.targetFrame !== "orrery-world-v1"
      || !geometry
      || geometry.mappingId !== mappingId
      || geometry.surfaceRevision !== surfaceRevision
      || geometry.committed !== true) return false;
  }
  return true;
}


/** Plain immutable input shape consumed by the native spatial build adapter. */
export interface SpatialSceneIndexBuildInput {
  readonly sceneId: SceneId;
  readonly sceneRevision: SceneRevision;
  /** Feed sequence is the index generation; never allocate it independently. */
  readonly indexGeneration: number;
  readonly records: readonly {
    readonly entityId: string;
    readonly min: readonly [number, number, number];
    readonly max: readonly [number, number, number];
  }[];
}

/**
 * Convert a fully joined feed into native-builder records. Invisible entities
 * remain in OpenUSD but are omitted from the active presentation broad phase.
 * The feed sequence is reused as generation to prevent unrelated counters from
 * drifting out of order. Returns undefined rather than partial input on failure.
 */
export function createSpatialSceneIndexBuildInput(
  feed: SpatialSceneFeedSnapshot,
  scene: SceneSnapshot,
  surfaceGeometry: readonly SpatialSurfaceGeometrySnapshot[],
): SpatialSceneIndexBuildInput | undefined {
  if (!isSpatialSceneFeedConsistent(feed, scene, surfaceGeometry)) return undefined;
  const records = feed.entities
    .filter((entity) => entity.visible)
    .map((entity) => Object.freeze({
      entityId: entity.entityId,
      min: Object.freeze([...entity.bounds.min]) as readonly [number, number, number],
      max: Object.freeze([...entity.bounds.max]) as readonly [number, number, number],
    }));
  return Object.freeze({
    sceneId: feed.sceneId,
    sceneRevision: feed.sceneRevision,
    indexGeneration: feed.feedSequence,
    records: Object.freeze(records),
  });
}


// Native request envelope. The protocol is deliberately transport-neutral;
// a future Hyrx/IPC adapter must preserve this envelope and its ordering.
export const SPATIAL_INDEX_BUILD_PROTOCOL_VERSION = 2 as const;
export const SPATIAL_INDEX_BUILD_MESSAGE_TYPE = "spatial.index.build" as const;
export const SPATIAL_INDEX_BUILD_MAX_RECORDS = 1_000_000;

export const SPATIAL_SCENE_SESSION_OPEN_MESSAGE_TYPE = "spatial.scene.open" as const;
export const SPATIAL_SCENE_SESSION_CLOSE_MESSAGE_TYPE = "spatial.scene.close" as const;

export interface SpatialSceneSessionRequest {
  readonly messageType:
    | typeof SPATIAL_SCENE_SESSION_OPEN_MESSAGE_TYPE
    | typeof SPATIAL_SCENE_SESSION_CLOSE_MESSAGE_TYPE;
  readonly protocolVersion: typeof SPATIAL_INDEX_BUILD_PROTOCOL_VERSION;
  readonly sceneId: SceneId;
  readonly sessionEpoch: number;
}

/** Validate the control-plane envelope used to open or retire a scene session. */
export function isSpatialSceneSessionRequest(value: unknown): value is SpatialSceneSessionRequest {
  return isRecord(value)
    && (value.messageType === SPATIAL_SCENE_SESSION_OPEN_MESSAGE_TYPE
      || value.messageType === SPATIAL_SCENE_SESSION_CLOSE_MESSAGE_TYPE)
    && value.protocolVersion === SPATIAL_INDEX_BUILD_PROTOCOL_VERSION
    && isId(value.sceneId)
    && Number.isSafeInteger(value.sessionEpoch)
    && (value.sessionEpoch as number) > 0;
}

export interface SpatialSceneIndexBuildRequest {
  readonly messageType: typeof SPATIAL_INDEX_BUILD_MESSAGE_TYPE;
  readonly protocolVersion: typeof SPATIAL_INDEX_BUILD_PROTOCOL_VERSION;
  readonly sceneId: SceneId;
  readonly sessionEpoch: number;
  readonly sceneRevision: SceneRevision;
  readonly indexGeneration: number;
  readonly records: SpatialSceneIndexBuildInput["records"];
}

/** Validate the exact envelope expected at the native boundary. */
export function isSpatialSceneIndexBuildRequest(value: unknown): value is SpatialSceneIndexBuildRequest {
  if (!isRecord(value)
    || value.messageType !== SPATIAL_INDEX_BUILD_MESSAGE_TYPE
    || value.protocolVersion !== SPATIAL_INDEX_BUILD_PROTOCOL_VERSION
    || !isId(value.sceneId)
    || !Number.isSafeInteger(value.sessionEpoch)
    || (value.sessionEpoch as number) <= 0
    || !isRevision(value.sceneRevision)
    || !Number.isSafeInteger(value.indexGeneration)
    || (value.indexGeneration as number) <= 0
    || !Array.isArray(value.records)
    || value.records.length > SPATIAL_INDEX_BUILD_MAX_RECORDS) return false;

  const ids = new Set<string>();
  for (const record of value.records) {
    if (!isRecord(record) || !isId(record.entityId) || ids.has(record.entityId)
      || !isBounds({ min: record.min, max: record.max })) return false;
    ids.add(record.entityId);
  }
  return true;
}

/**
 * Encode a complete build input as deterministic JSON for a future native
 * transport. The caller supplies the active session epoch; this is serialization
 * only and does not open a session, enqueue or send work.
 */
export function encodeSpatialSceneIndexBuildRequest(
  input: SpatialSceneIndexBuildInput,
  sessionEpoch: number,
): string | undefined {
  const request: SpatialSceneIndexBuildRequest = {
    messageType: SPATIAL_INDEX_BUILD_MESSAGE_TYPE,
    protocolVersion: SPATIAL_INDEX_BUILD_PROTOCOL_VERSION,
    sceneId: input.sceneId,
    sessionEpoch,
    sceneRevision: input.sceneRevision,
    indexGeneration: input.indexGeneration,
    records: input.records,
  };
  if (!isSpatialSceneIndexBuildRequest(request)) return undefined;
  return JSON.stringify(request);
}
