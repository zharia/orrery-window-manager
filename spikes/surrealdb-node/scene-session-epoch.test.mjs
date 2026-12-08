import assert from "node:assert/strict";
import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import test from "node:test";
import { SurrealSceneSessionEpochRepository } from "./scene-session-epoch.mjs";

const open = (sessionEpoch, openRequestId = `open-${sessionEpoch}`) => ({
  contractVersion: 1,
  sceneId: "scene.alpha",
  sessionEpoch,
  openRequestId,
});

test("SurrealKV atomically fences epochs and preserves acknowledged state across reopen", async () => {
  const directory = await mkdtemp(join(tmpdir(), "orrery-surrealkv-"));
  let repository;
  let peerRepository;

  try {
    repository = await SurrealSceneSessionEpochRepository.open(resolve(directory));
    peerRepository = await SurrealSceneSessionEpochRepository.open(resolve(directory));

    assert.equal(await repository.reserve(open(1)), "reserve");
    assert.equal(await repository.reserve(open(1)), "duplicate");
    assert.equal(await repository.reserve(open(1, "different-request")), "epoch-conflict");
    assert.equal(await repository.reserve(open(0)), "stale-epoch");
    assert.equal(await repository.reserve(open(2)), "reserve");

    assert.equal(await repository.retire("scene.alpha", 1), "stale-epoch");
    assert.equal(await repository.retire("scene.alpha", 2), "retire");
    assert.equal(await repository.retire("scene.alpha", 2), "already-retired");
    assert.equal(await repository.reserve(open(2)), "retired-epoch");
    assert.equal(await repository.reserve(open(3)), "reserve");

    await repository.reserve({ ...open(6), sceneId: "scene.retired" });
    assert.equal(await repository.retire("scene.retired", 6), "retire");

    const conflicting = await Promise.all([
      repository.reserve({ ...open(8, "race-a"), sceneId: "scene.race" }),
      peerRepository.reserve({ ...open(8, "race-b"), sceneId: "scene.race" }),
    ]);
    assert.equal(conflicting.filter((outcome) => outcome === "reserve").length, 1);
    assert.equal(conflicting.filter((outcome) => outcome === "epoch-conflict").length, 1);

    await repository.reserve({ ...open(10), sceneId: "scene.transition" });
    const [retirement, advance] = await Promise.all([
      repository.retire("scene.transition", 10),
      peerRepository.reserve({ ...open(11), sceneId: "scene.transition" }),
    ]);
    assert.ok(retirement === "retire" || retirement === "stale-epoch");
    assert.equal(advance, "reserve");

    const transitionRecord = await repository.get("scene.transition");
    assert.equal(transitionRecord.highestReservedEpoch, 11);
    assert.equal(transitionRecord.state, "reserved");

    const records = await repository.listRecords();
    assert.deepEqual(
      records.map((record) => record.sceneId),
      ["scene.alpha", "scene.race", "scene.retired", "scene.transition"],
    );

    await repository.close();
    await peerRepository.close();
    peerRepository = undefined;
    repository = await SurrealSceneSessionEpochRepository.open(resolve(directory));

    const restored = await repository.get("scene.alpha");
    assert.equal(restored.highestReservedEpoch, 3);
    assert.equal(restored.openRequestId, "open-3");
    assert.equal(restored.state, "reserved");

    const restoredRetired = await repository.get("scene.retired");
    assert.equal(restoredRetired.highestReservedEpoch, 6);
    assert.equal(restoredRetired.state, "retired");
    assert.equal(
      await repository.reserve({ ...open(6), sceneId: "scene.retired" }),
      "retired-epoch",
    );
    assert.equal(
      await repository.reserve({ ...open(7), sceneId: "scene.retired" }),
      "reserve",
    );
  } finally {
    await repository?.close().catch(() => undefined);
    await peerRepository?.close().catch(() => undefined);
    await rm(directory, { recursive: true, force: true });
  }
});
