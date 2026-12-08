/**
 * Durable fencing contract for scene-session opens.
 *
 * This is a transport-neutral record and decision model. It does not implement
 * persistence; adapters must make reservation atomic and durable.
 */
import type { SceneId } from "./scene.js";

export const SCENE_SESSION_EPOCH_RECORD_VERSION = 1 as const;

export interface SceneSessionOpenRequest {
  readonly contractVersion: typeof SCENE_SESSION_EPOCH_RECORD_VERSION;
  readonly sceneId: SceneId;
  readonly sessionEpoch: number;
  /** Stable across retries of this logical open; unlike AMQP correlationId. */
  readonly openRequestId: string;
}

export interface SceneSessionEpochRecord {
  readonly recordVersion: typeof SCENE_SESSION_EPOCH_RECORD_VERSION;
  readonly sceneId: SceneId;
  readonly highestReservedEpoch: number;
  readonly openRequestId: string;
}

export type SceneSessionReservationDecision =
  | "reserve"
  | "duplicate"
  | "stale-epoch"
  | "epoch-conflict";

const ID_PATTERN = /^[A-Za-z0-9][A-Za-z0-9._:-]{0,255}$/;

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function isId(value: unknown): value is string {
  return typeof value === "string" && ID_PATTERN.test(value);
}

function isEpoch(value: unknown): value is number {
  return Number.isSafeInteger(value) && (value as number) > 0;
}

export function isSceneSessionOpenRequest(value: unknown): value is SceneSessionOpenRequest {
  return isRecord(value)
    && value.contractVersion === SCENE_SESSION_EPOCH_RECORD_VERSION
    && isId(value.sceneId)
    && isEpoch(value.sessionEpoch)
    && isId(value.openRequestId);
}

export function isSceneSessionEpochRecord(value: unknown): value is SceneSessionEpochRecord {
  return isRecord(value)
    && value.recordVersion === SCENE_SESSION_EPOCH_RECORD_VERSION
    && isId(value.sceneId)
    && isEpoch(value.highestReservedEpoch)
    && isId(value.openRequestId);
}

/**
 * Pure decision function. The persistence adapter must serialize this decision
 * with the corresponding durable write; calling this helper alone is not atomic.
 */
export function decideSceneSessionReservation(
  current: SceneSessionEpochRecord | undefined,
  request: SceneSessionOpenRequest,
): SceneSessionReservationDecision {
  if (!isSceneSessionOpenRequest(request)) return "stale-epoch";
  if (current === undefined) return "reserve";
  if (!isSceneSessionEpochRecord(current) || current.sceneId !== request.sceneId) {
    return "epoch-conflict";
  }
  if (request.sessionEpoch > current.highestReservedEpoch) return "reserve";
  if (request.sessionEpoch < current.highestReservedEpoch) return "stale-epoch";
  return request.openRequestId === current.openRequestId ? "duplicate" : "epoch-conflict";
}
