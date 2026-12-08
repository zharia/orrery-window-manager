/**
 * Durable fencing contract for scene-session opens.
 *
 * This is a transport-neutral record and decision model. It does not implement
 * persistence; adapters must make reservation atomic and durable.
 */
import type { SceneId } from "./scene.js";

export const SCENE_SESSION_OPEN_REQUEST_VERSION = 1 as const;
export const SCENE_SESSION_EPOCH_RECORD_VERSION = 2 as const;

export interface SceneSessionOpenRequest {
  readonly contractVersion: typeof SCENE_SESSION_OPEN_REQUEST_VERSION;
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
  readonly state: "reserved" | "retired";
}

export type SceneSessionReservationDecision =
  | "reserve"
  | "duplicate"
  | "stale-epoch"
  | "epoch-conflict"
  | "retired-epoch";

export type SceneSessionRetirementDecision =
  | "retire"
  | "already-retired"
  | "stale-epoch"
  | "epoch-not-reserved";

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
    && value.contractVersion === SCENE_SESSION_OPEN_REQUEST_VERSION
    && isId(value.sceneId)
    && isEpoch(value.sessionEpoch)
    && isId(value.openRequestId);
}

export function isSceneSessionEpochRecord(value: unknown): value is SceneSessionEpochRecord {
  return isRecord(value)
    && value.recordVersion === SCENE_SESSION_EPOCH_RECORD_VERSION
    && isId(value.sceneId)
    && isEpoch(value.highestReservedEpoch)
    && isId(value.openRequestId)
    && (value.state === "reserved" || value.state === "retired");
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
  if (request.openRequestId !== current.openRequestId) return "epoch-conflict";
  return current.state === "retired" ? "retired-epoch" : "duplicate";
}

/**
 * Pure close decision. The persistence adapter must serialize this decision
 * with the corresponding durable state transition.
 */
export function decideSceneSessionRetirement(
  current: SceneSessionEpochRecord | undefined,
  sceneId: SceneId,
  sessionEpoch: number,
): SceneSessionRetirementDecision {
  if (!isId(sceneId) || !isEpoch(sessionEpoch) || current === undefined) {
    return "epoch-not-reserved";
  }
  if (!isSceneSessionEpochRecord(current) || current.sceneId !== sceneId) {
    return "epoch-not-reserved";
  }
  if (sessionEpoch < current.highestReservedEpoch) return "stale-epoch";
  if (sessionEpoch > current.highestReservedEpoch) return "epoch-not-reserved";
  return current.state === "retired" ? "already-retired" : "retire";
}


/** Hyrx service contract for the Node-owned scene-session epoch authority. */
export const SCENE_SESSION_EPOCH_SERVICE_CONTRACT_VERSION = 1 as const;

export interface SceneSessionEpochReserveCommandV1 {
  readonly messageType: "scene.session.epoch.reserve";
  readonly contractVersion: typeof SCENE_SESSION_EPOCH_SERVICE_CONTRACT_VERSION;
  readonly request: SceneSessionOpenRequest;
}

export interface SceneSessionEpochReserveResultV1 {
  readonly messageType: "scene.session.epoch.reserve.result";
  readonly contractVersion: typeof SCENE_SESSION_EPOCH_SERVICE_CONTRACT_VERSION;
  readonly outcome: SceneSessionReservationDecision;
  readonly record?: SceneSessionEpochRecord;
}

export interface SceneSessionEpochRetireCommandV1 {
  readonly messageType: "scene.session.epoch.retire";
  readonly contractVersion: typeof SCENE_SESSION_EPOCH_SERVICE_CONTRACT_VERSION;
  readonly sceneId: SceneId;
  readonly sessionEpoch: number;
}

export interface SceneSessionEpochRetireResultV1 {
  readonly messageType: "scene.session.epoch.retire.result";
  readonly contractVersion: typeof SCENE_SESSION_EPOCH_SERVICE_CONTRACT_VERSION;
  readonly outcome: SceneSessionRetirementDecision;
  readonly record?: SceneSessionEpochRecord;
}

export function isSceneSessionEpochReserveCommandV1(
  value: unknown,
): value is SceneSessionEpochReserveCommandV1 {
  return isRecord(value)
    && value.messageType === "scene.session.epoch.reserve"
    && value.contractVersion === SCENE_SESSION_EPOCH_SERVICE_CONTRACT_VERSION
    && isSceneSessionOpenRequest(value.request);
}

export function isSceneSessionEpochRetireCommandV1(
  value: unknown,
): value is SceneSessionEpochRetireCommandV1 {
  return isRecord(value)
    && value.messageType === "scene.session.epoch.retire"
    && value.contractVersion === SCENE_SESSION_EPOCH_SERVICE_CONTRACT_VERSION
    && isId(value.sceneId)
    && isEpoch(value.sessionEpoch);
}

export function isSceneSessionEpochReserveResultV1(
  value: unknown,
): value is SceneSessionEpochReserveResultV1 {
  if (!isRecord(value)
    || value.messageType !== "scene.session.epoch.reserve.result"
    || value.contractVersion !== SCENE_SESSION_EPOCH_SERVICE_CONTRACT_VERSION
    || !["reserve", "duplicate", "stale-epoch", "epoch-conflict", "retired-epoch"].includes(
      String(value.outcome),
    )) return false;
  return value.record === undefined || isSceneSessionEpochRecord(value.record);
}

export function isSceneSessionEpochRetireResultV1(
  value: unknown,
): value is SceneSessionEpochRetireResultV1 {
  if (!isRecord(value)
    || value.messageType !== "scene.session.epoch.retire.result"
    || value.contractVersion !== SCENE_SESSION_EPOCH_SERVICE_CONTRACT_VERSION
    || !["retire", "already-retired", "stale-epoch", "epoch-not-reserved"].includes(
      String(value.outcome),
    )) return false;
  return value.record === undefined || isSceneSessionEpochRecord(value.record);
}

/** Wire version for scene open/close control messages; build requests remain v2. */
export const SCENE_SESSION_CONTROL_PROTOCOL_VERSION = 3 as const;

export interface SceneSessionOpenControlV3 {
  readonly messageType: "spatial.scene.open";
  readonly protocolVersion: typeof SCENE_SESSION_CONTROL_PROTOCOL_VERSION;
  readonly sceneId: SceneId;
  readonly sessionEpoch: number;
  readonly openRequestId: string;
}

export interface SceneSessionCloseControlV3 {
  readonly messageType: "spatial.scene.close";
  readonly protocolVersion: typeof SCENE_SESSION_CONTROL_PROTOCOL_VERSION;
  readonly sceneId: SceneId;
  readonly sessionEpoch: number;
}

export function isSceneSessionOpenControlV3(value: unknown): value is SceneSessionOpenControlV3 {
  return isRecord(value)
    && value.messageType === "spatial.scene.open"
    && value.protocolVersion === SCENE_SESSION_CONTROL_PROTOCOL_VERSION
    && isId(value.sceneId)
    && isEpoch(value.sessionEpoch)
    && isId(value.openRequestId);
}

export function isSceneSessionCloseControlV3(value: unknown): value is SceneSessionCloseControlV3 {
  return isRecord(value)
    && value.messageType === "spatial.scene.close"
    && value.protocolVersion === SCENE_SESSION_CONTROL_PROTOCOL_VERSION
    && isId(value.sceneId)
    && isEpoch(value.sessionEpoch)
    && !Object.prototype.hasOwnProperty.call(value, "openRequestId");
}
