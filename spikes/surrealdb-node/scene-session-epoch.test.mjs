import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { fileURLToPath } from "node:url";
import { mkdtemp, rm } from "node:fs/promises";
import { once } from "node:events";
import { spawn } from "node:child_process";
import { fileURLToPath } from "node:url";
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
  let crashWorker;

  try {
    repository = await SurrealSceneSessionEpochRepository.open(resolve(directory));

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
      repository.reserve({ ...open(8, "race-b"), sceneId: "scene.race" }),
    ]);
    assert.equal(conflicting.filter((outcome) => outcome === "reserve").length, 1);
    assert.equal(conflicting.filter((outcome) => outcome === "epoch-conflict").length, 1);

    await repository.reserve({ ...open(10), sceneId: "scene.transition" });
    const [retirement, advance] = await Promise.all([
      repository.retire("scene.transition", 10),
      repository.reserve({ ...open(11), sceneId: "scene.transition" }),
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
    repository = undefined;

    crashWorker = spawn(
      process.execPath,
      [
        fileURLToPath(new URL("./crash-worker.mjs", import.meta.url)),
        resolve(directory),
        "scene.crash",
        "17",
        "open-after-crash",
      ],
      { stdio: ["ignore", "pipe", "pipe"] },
    );
    let workerStderr = "";
    crashWorker.stderr.setEncoding("utf8");
    crashWorker.stderr.on("data", (chunk) => { workerStderr += chunk; });
    const workerResult = await new Promise((resolveLine, rejectLine) => {
      crashWorker.once("error", rejectLine);
      crashWorker.once("exit", (code, signal) => {
        rejectLine(new Error(`crash worker exited before commit signal: code=${code}, signal=${signal}, stderr=${workerStderr}`));
      });
      let pending = "";
      crashWorker.stdout.setEncoding("utf8");
      crashWorker.stdout.on("data", (chunk) => {
        pending += chunk;
        const newline = pending.indexOf("\\n");
        if (newline >= 0) resolveLine(JSON.parse(pending.slice(0, newline)));
      });
    });
    assert.equal(workerResult.outcome, "reserve");

    crashWorker.kill("SIGKILL");
    const [, signal] = await once(crashWorker, "exit");
    assert.equal(signal, "SIGKILL");
    crashWorker = undefined;

    repository = await SurrealSceneSessionEpochRepository.open(resolve(directory));

    const crashRecord = await repository.get("scene.crash");
    assert.equal(crashRecord.highestReservedEpoch, 17);
    assert.equal(crashRecord.openRequestId, "open-after-crash");
    assert.equal(crashRecord.state, "reserved");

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
    if (crashWorker && crashWorker.exitCode === null && crashWorker.signalCode === null) {
      crashWorker.kill("SIGKILL");
      await once(crashWorker, "exit").catch(() => undefined);
    }
    await repository?.close().catch(() => undefined);
    await rm(directory, { recursive: true, force: true });
  }
});

test("SurrealKV preserves acknowledged reserve and retire commits after an unclean process kill", async () => {
  const directory = await mkdtemp(join(tmpdir(), "orrery-surrealkv-crash-"));
  const reservedSceneId = "scene.crash-reserved";
  const retiredSceneId = "scene.crash-retired";
  const writerPath = fileURLToPath(new URL("./crash-writer.mjs", import.meta.url));
  const child = spawn(process.execPath, [
    writerPath,
    resolve(directory),
    reservedSceneId,
    retiredSceneId,
  ], { stdio: ["ignore", "pipe", "pipe"] });

  let output = "";
  let errorOutput = "";
  child.stdout.setEncoding("utf8");
  child.stderr.setEncoding("utf8");
  child.stdout.on("data", (chunk) => { output += chunk; });
  child.stderr.on("data", (chunk) => { errorOutput += chunk; });

  try {
    await new Promise((resolveReady, rejectReady) => {
      const timeout = setTimeout(() => rejectReady(new Error("crash writer acknowledgement timed out")), 15000);
      const checkOutput = () => {
        if (output.includes("ACKNOWLEDGED")) {
          clearTimeout(timeout);
          resolveReady();
        }
      };
      child.stdout.on("data", checkOutput);
      child.once("error", (error) => {
        clearTimeout(timeout);
        rejectReady(error);
      });
      child.once("exit", (code, signal) => {
        if (!output.includes("ACKNOWLEDGED")) {
          clearTimeout(timeout);
          rejectReady(new Error(`crash writer exited before acknowledgement (code=${code}, signal=${signal}): ${errorOutput}`));
        }
      });
      checkOutput();
    });

    assert.equal(child.kill("SIGKILL"), true);
    await once(child, "exit");

    const repository = await SurrealSceneSessionEpochRepository.open(resolve(directory));
    try {
      const reserved = await repository.get(reservedSceneId);
      assert.equal(reserved.highestReservedEpoch, 41);
      assert.equal(reserved.openRequestId, "crash-reserved-open");
      assert.equal(reserved.state, "reserved");
      assert.equal(await repository.reserve({
        contractVersion: 1,
        sceneId: reservedSceneId,
        sessionEpoch: 41,
        openRequestId: "crash-reserved-open",
      }), "duplicate");

      const retired = await repository.get(retiredSceneId);
      assert.equal(retired.highestReservedEpoch, 42);
      assert.equal(retired.openRequestId, "crash-retired-open");
      assert.equal(retired.state, "retired");
      assert.equal(await repository.reserve({
        contractVersion: 1,
        sceneId: retiredSceneId,
        sessionEpoch: 42,
        openRequestId: "crash-retired-open",
      }), "retired-epoch");
    } finally {
      await repository.close();
    }
  } finally {
    if (child.exitCode === null && child.signalCode === null) {
      child.kill("SIGKILL");
      await once(child, "exit");
    }
    await rm(directory, { recursive: true, force: true });
  }
});
