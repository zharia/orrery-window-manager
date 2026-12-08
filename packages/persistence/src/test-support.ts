import { randomUUID } from "node:crypto";
import type {
  SceneId,
  SceneSessionOpenRequest,
  SceneSessionReservationDecision,
  SceneSessionRetirementDecision,
} from "@orrery/contracts";
import type { SceneSessionEpochRepository } from "./scene-session-epoch.js";

function expectOutcome<T extends string>(actual: T, expected: T): void {
  if (actual !== expected) {
    throw new Error(`Repository contract expected ${expected}, received ${actual}`);
  }
}

/**
 * Reusable conformance suite for Node-owned repository adapters.
 *
 * Pass two independently opened repository instances pointing at the same
 * durable store to exercise cross-connection races. The default second
 * argument is suitable only for single-instance adapters. This suite does
 * not prove process-crash durability or power-loss guarantees.
 */
export async function runSceneSessionEpochRepositoryContract(
  primary: SceneSessionEpochRepository,
  secondary: SceneSessionEpochRepository = primary,
): Promise<void> {
  const prefix = `contract.${randomUUID().replaceAll("-", "")}`;
  const scene = (suffix: string) => `${prefix}.${suffix}` as SceneId;
  const request = (sceneId: SceneId, sessionEpoch: number, openRequestId: string): SceneSessionOpenRequest => ({
    contractVersion: 1,
    sceneId,
    sessionEpoch,
    openRequestId,
  });

  const basicScene = scene("basic");
  expectOutcome(await primary.reserve(request(basicScene, 4, "open-four")), "reserve");
  expectOutcome(await primary.reserve(request(basicScene, 4, "open-four")), "duplicate");
  expectOutcome(await secondary.reserve(request(basicScene, 4, "different-open")), "epoch-conflict");
  expectOutcome(await secondary.reserve(request(basicScene, 3, "open-three")), "stale-epoch");
  expectOutcome(await secondary.retire(basicScene, 3), "stale-epoch");
  expectOutcome(await primary.retire(basicScene, 4), "retire");
  expectOutcome(await secondary.retire(basicScene, 4), "already-retired");
  expectOutcome(await secondary.reserve(request(basicScene, 4, "open-four")), "retired-epoch");
  expectOutcome(await primary.reserve(request(basicScene, 5, "open-five")), "reserve");

  const current = await secondary.get(basicScene);
  if (current?.highestReservedEpoch !== 5
    || current.openRequestId !== "open-five"
    || current.state !== "reserved") {
    throw new Error("Repository contract failed to persist the advanced reservation");
  }
  const records = await secondary.listRecords();
  if (!records.some((record) => record.sceneId === basicScene)) {
    throw new Error("Repository contract failed to enumerate a stored scene");
  }

  const conflictScene = scene("conflict-race");
  const conflictOutcomes: SceneSessionReservationDecision[] = await Promise.all([
    primary.reserve(request(conflictScene, 1, "open-a")),
    secondary.reserve(request(conflictScene, 1, "open-b")),
  ]);
  if (conflictOutcomes.filter((outcome) => outcome === "reserve").length !== 1
    || conflictOutcomes.filter((outcome) => outcome === "epoch-conflict").length !== 1) {
    throw new Error("Repository contract allowed conflicting concurrent opens");
  }

  const transitionScene = scene("retire-advance-race");
  expectOutcome(await primary.reserve(request(transitionScene, 1, "open-one")), "reserve");
  const [retirement, advance]: [
    SceneSessionRetirementDecision,
    SceneSessionReservationDecision,
  ] = await Promise.all([
    primary.retire(transitionScene, 1),
    secondary.reserve(request(transitionScene, 2, "open-two")),
  ]);
  if (retirement !== "retire" && retirement !== "stale-epoch") {
    throw new Error(`Repository contract returned invalid retirement race outcome: ${retirement}`);
  }
  expectOutcome(advance, "reserve");
  const finalRecord = await primary.get(transitionScene);
  if (finalRecord?.highestReservedEpoch !== 2 || finalRecord.state !== "reserved") {
    throw new Error("A stale retirement mutated the newer reserved epoch");
  }
}
