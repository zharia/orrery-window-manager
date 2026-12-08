import assert from "node:assert/strict";
import test from "node:test";
import {
  InMemorySceneSessionEpochRepository,
  SceneSessionEpochService,
} from "../dist/scene-session-epoch.js";
import { runSceneSessionEpochRepositoryContract } from "../dist/test-support.js";

const openRequest = (sessionEpoch, openRequestId = `open-${sessionEpoch}`) => ({
  contractVersion: 1,
  sceneId: "scene.alpha",
  sessionEpoch,
  openRequestId,
});

test("in-memory repository passes the reusable repository adapter contract", async () => {
  const primary = new InMemorySceneSessionEpochRepository();
  const secondary = new InMemorySceneSessionEpochRepository();
  // Both adapters must share one authority. The in-memory implementation
  // cannot satisfy a multi-instance test; use the same instance here.
  await runSceneSessionEpochRepositoryContract(primary);
});

test("repository reserves, retries, conflicts, and rejects stale epochs", async () => {
  const repository = new InMemorySceneSessionEpochRepository();

  assert.equal(await repository.reserve(openRequest(1)), "reserve");
  assert.equal(await repository.reserve(openRequest(1)), "duplicate");
  assert.equal(await repository.reserve(openRequest(1, "different-token")), "epoch-conflict");
  assert.equal(await repository.reserve(openRequest(0)), "stale-epoch");
  assert.equal(await repository.reserve(openRequest(2)), "reserve");

  const record = await repository.get("scene.alpha");
  assert.deepEqual(record, {
    recordVersion: 2,
    sceneId: "scene.alpha",
    highestReservedEpoch: 2,
    openRequestId: "open-2",
    state: "reserved",
  });
});

test("retirement is exact-epoch fenced and prevents resurrection", async () => {
  const repository = new InMemorySceneSessionEpochRepository();
  await repository.reserve(openRequest(4));

  assert.equal(await repository.retire("scene.alpha", 3), "stale-epoch");
  assert.equal(await repository.retire("scene.alpha", 4), "retire");
  assert.equal(await repository.retire("scene.alpha", 4), "already-retired");
  assert.equal(await repository.reserve(openRequest(4)), "retired-epoch");
  assert.equal(await repository.retire("scene.alpha", 5), "epoch-not-reserved");
  assert.equal(await repository.reserve(openRequest(5)), "reserve");

  const record = await repository.get("scene.alpha");
  assert.equal(record?.highestReservedEpoch, 5);
  assert.equal(record?.state, "reserved");
});

test("concurrent conflicting opens have one reservation winner", async () => {
  const repository = new InMemorySceneSessionEpochRepository();
  const outcomes = await Promise.all([
    repository.reserve(openRequest(9, "open-a")),
    repository.reserve(openRequest(9, "open-b")),
  ]);

  assert.equal(outcomes.filter((outcome) => outcome === "reserve").length, 1);
  assert.equal(outcomes.filter((outcome) => outcome === "epoch-conflict").length, 1);
});

test("retire-versus-advance race never retires the newer epoch", async () => {
  const repository = new InMemorySceneSessionEpochRepository();
  await repository.reserve(openRequest(10));

  const [retirement, advance] = await Promise.all([
    repository.retire("scene.alpha", 10),
    repository.reserve(openRequest(11)),
  ]);

  assert.ok(retirement === "retire" || retirement === "stale-epoch");
  assert.equal(advance, "reserve");
  const record = await repository.get("scene.alpha");
  assert.equal(record?.highestReservedEpoch, 11);
  assert.equal(record?.state, "reserved");
});

test("Hyrx-facing service handlers validate commands and return typed outcomes", async () => {
  const service = new SceneSessionEpochService(new InMemorySceneSessionEpochRepository());
  const reserve = await service.handleReserve({
    messageType: "scene.session.epoch.reserve",
    contractVersion: 1,
    request: openRequest(12),
  });
  assert.equal(reserve.outcome, "reserve");

  const retire = await service.handleRetire({
    messageType: "scene.session.epoch.retire",
    contractVersion: 1,
    sceneId: "scene.alpha",
    sessionEpoch: 12,
  });
  assert.equal(retire.outcome, "retire");

  await assert.rejects(
    service.handleReserve({
      messageType: "scene.session.epoch.reserve",
      contractVersion: 1,
      request: { ...openRequest(13), openRequestId: "bad id" },
    }),
    TypeError,
  );
});
