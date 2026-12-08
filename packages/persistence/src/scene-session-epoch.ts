import {
  decideSceneSessionReservation,
  decideSceneSessionRetirement,
  isSceneSessionEpochReserveCommandV1,
  isSceneSessionEpochRetireCommandV1,
  type SceneSessionEpochRecord,
  type SceneSessionEpochReserveCommandV1,
  type SceneSessionEpochReserveResultV1,
  type SceneSessionEpochRetireCommandV1,
  type SceneSessionEpochRetireResultV1,
  type SceneSessionOpenRequest,
  type SceneSessionReservationDecision,
  type SceneSessionRetirementDecision,
} from "@orrery/contracts";
import type { SceneId } from "@orrery/contracts";

/**
 * Node-owned persistence port for the scene-session epoch authority.
 *
 * Implementations must make reserve/retire atomic with their durable write.
 * This port deliberately exposes no database SDK types.
 */
export interface SceneSessionEpochRepository {
  reserve(request: SceneSessionOpenRequest): Promise<SceneSessionReservationDecision>;
  retire(sceneId: SceneId, sessionEpoch: number): Promise<SceneSessionRetirementDecision>;
  get(sceneId: SceneId): Promise<SceneSessionEpochRecord | undefined>;
  listRecords(): Promise<readonly SceneSessionEpochRecord[]>;
}

/**
 * Single-process test/development adapter only. It is not durable and must
 * never be used to claim restart safety.
 *
 * There is no await between read/decision/write in either mutation, so each
 * operation is atomic with respect to this Node event loop. A production
 * adapter must use a database transaction and its cross-process guarantees.
 */
export class InMemorySceneSessionEpochRepository implements SceneSessionEpochRepository {
  private readonly records = new Map<string, SceneSessionEpochRecord>();

  async reserve(request: SceneSessionOpenRequest): Promise<SceneSessionReservationDecision> {
    const current = this.records.get(request.sceneId);
    const outcome = decideSceneSessionReservation(current, request);
    if (outcome === "reserve") {
      this.records.set(request.sceneId, {
        recordVersion: 2,
        sceneId: request.sceneId,
        highestReservedEpoch: request.sessionEpoch,
        openRequestId: request.openRequestId,
        state: "reserved",
      });
    }
    return outcome;
  }

  async retire(sceneId: SceneId, sessionEpoch: number): Promise<SceneSessionRetirementDecision> {
    const current = this.records.get(sceneId);
    const outcome = decideSceneSessionRetirement(current, sceneId, sessionEpoch);
    if (outcome === "retire" && current !== undefined) {
      this.records.set(sceneId, { ...current, state: "retired" });
    }
    return outcome;
  }

  async get(sceneId: SceneId): Promise<SceneSessionEpochRecord | undefined> {
    const record = this.records.get(sceneId);
    return record === undefined ? undefined : { ...record };
  }

  async listRecords(): Promise<readonly SceneSessionEpochRecord[]> {
    return [...this.records.values()]
      .sort((left, right) => left.sceneId.localeCompare(right.sceneId))
      .map((record) => ({ ...record }));
  }
}

/**
 * Transport-neutral Node service logic. A Hyrx handler validates the incoming
 * command and delegates here; the service itself does not know about queues,
 * broker APIs, or persistence vendor types.
 */
export class SceneSessionEpochService {
  constructor(private readonly repository: SceneSessionEpochRepository) {}

  async handleReserve(
    command: SceneSessionEpochReserveCommandV1,
  ): Promise<SceneSessionEpochReserveResultV1> {
    if (!isSceneSessionEpochReserveCommandV1(command)) {
      throw new TypeError("invalid scene-session epoch reserve command");
    }
    const outcome = await this.repository.reserve(command.request);
    const record = await this.repository.get(command.request.sceneId);
    return {
      messageType: "scene.session.epoch.reserve.result",
      contractVersion: 1,
      outcome,
      ...(record === undefined ? {} : { record }),
    };
  }

  async handleRetire(
    command: SceneSessionEpochRetireCommandV1,
  ): Promise<SceneSessionEpochRetireResultV1> {
    if (!isSceneSessionEpochRetireCommandV1(command)) {
      throw new TypeError("invalid scene-session epoch retire command");
    }
    const outcome = await this.repository.retire(command.sceneId, command.sessionEpoch);
    const record = await this.repository.get(command.sceneId);
    return {
      messageType: "scene.session.epoch.retire.result",
      contractVersion: 1,
      outcome,
      ...(record === undefined ? {} : { record }),
    };
  }
}
