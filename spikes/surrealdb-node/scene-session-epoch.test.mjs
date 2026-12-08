import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { fileURLToPath } from "node:url";
import { cp, mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import test from "node:test";
import { SurrealSceneSessionEpochRepository } from "./scene-session-epoch.mjs";
import { runSceneSessionEpochRepositoryContract } from "../../packages/persistence/dist/test-support.js";

const open = (sessionEpoch, openRequestId = `open-${sessionEpoch}`) => ({
  contractVersion: 1,
  sceneId: "scene.alpha",
  sessionEpoch,
  openRequestId,
});

test("SurrealKV atomically fences epochs and preserves acknowledged state across reopen", {
  timeout: 30_000,
}, async () => {
  const directory = await mkdtemp(join(tmpdir(), "orrery-surrealkv-"));
  let repository;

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

    await runSceneSessionEpochRepositoryContract(repository);

    await repository.close();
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
    await rm(directory, { recursive: true, force: true });
  }
});



test("SurrealDB logical export/import restores schema, functions and epoch records", {
  timeout: 30_000,
}, async () => {
  const sourceDirectory = await mkdtemp(join(tmpdir(), "orrery-surrealkv-export-source-"));
  const targetDirectory = await mkdtemp(join(tmpdir(), "orrery-surrealkv-export-target-"));
  let sourceRepository;
  let targetRepository;

  try {
    sourceRepository = await SurrealSceneSessionEpochRepository.open(resolve(sourceDirectory));
    assert.equal(await sourceRepository.reserve({
      contractVersion: 1,
      sceneId: "scene.logical-backup",
      sessionEpoch: 20,
      openRequestId: "logical-open-twenty",
    }), "reserve");
    assert.equal(await sourceRepository.retire("scene.logical-backup", 20), "retire");
    assert.equal(await sourceRepository.reserve({
      contractVersion: 1,
      sceneId: "scene.logical-backup",
      sessionEpoch: 21,
      openRequestId: "logical-open-twenty-one",
    }), "reserve");

    const sqlDump = await sourceRepository.exportSql();
    assert.equal(typeof sqlDump, "string");
    assert.ok(sqlDump.length > 0);

    // Import into a genuinely empty namespace/database; do not preinstall the
    // schema or functions, otherwise the export could silently omit them.
    targetRepository = await SurrealSceneSessionEpochRepository.open(
      resolve(targetDirectory),
      { initializeSchema: false },
    );
    await targetRepository.importSql(sqlDump);

    const restored = await targetRepository.get("scene.logical-backup");
    assert.equal(restored.highestReservedEpoch, 21);
    assert.equal(restored.openRequestId, "logical-open-twenty-one");
    assert.equal(restored.state, "reserved");
    assert.equal(await targetRepository.reserve({
      contractVersion: 1,
      sceneId: "scene.logical-backup",
      sessionEpoch: 21,
      openRequestId: "logical-open-twenty-one",
    }), "duplicate");
    assert.equal(await targetRepository.retire("scene.logical-backup", 21), "retire");
  } finally {
    await targetRepository?.close().catch(() => undefined);
    await sourceRepository?.close().catch(() => undefined);
    await rm(sourceDirectory, { recursive: true, force: true });
    await rm(targetDirectory, { recursive: true, force: true });
  }
});

test("SurrealKV supports a cold directory backup and independent restore", {
  timeout: 30_000,
}, async () => {
  const sourceDirectory = await mkdtemp(join(tmpdir(), "orrery-surrealkv-source-"));
  const backupDirectory = await mkdtemp(join(tmpdir(), "orrery-surrealkv-backup-"));
  let sourceRepository;
  let backupRepository;

  try {
    sourceRepository = await SurrealSceneSessionEpochRepository.open(resolve(sourceDirectory));
    assert.equal(await sourceRepository.reserve({
      contractVersion: 1,
      sceneId: "scene.backup",
      sessionEpoch: 5,
      openRequestId: "backup-open-five",
    }), "reserve");
    assert.equal(await sourceRepository.retire("scene.backup", 5), "retire");
    assert.equal(await sourceRepository.reserve({
      contractVersion: 1,
      sceneId: "scene.backup",
      sessionEpoch: 6,
      openRequestId: "backup-open-six",
    }), "reserve");
    await sourceRepository.close();
    sourceRepository = undefined;

    // SurrealKV is copied only after a clean close; no live files are copied.
    await cp(sourceDirectory, backupDirectory, { recursive: true });
    backupRepository = await SurrealSceneSessionEpochRepository.open(resolve(backupDirectory));

    const restored = await backupRepository.get("scene.backup");
    assert.equal(restored.highestReservedEpoch, 6);
    assert.equal(restored.openRequestId, "backup-open-six");
    assert.equal(restored.state, "reserved");

    assert.equal(await backupRepository.reserve({
      contractVersion: 1,
      sceneId: "scene.backup",
      sessionEpoch: 7,
      openRequestId: "backup-open-seven",
    }), "reserve");
    await backupRepository.close();
    backupRepository = undefined;

    sourceRepository = await SurrealSceneSessionEpochRepository.open(resolve(sourceDirectory));
    const original = await sourceRepository.get("scene.backup");
    assert.equal(original.highestReservedEpoch, 6);
    assert.equal(original.openRequestId, "backup-open-six");
    assert.equal(original.state, "reserved");
  } finally {
    await backupRepository?.close().catch(() => undefined);
    await sourceRepository?.close().catch(() => undefined);
    await rm(sourceDirectory, { recursive: true, force: true });
    await rm(backupDirectory, { recursive: true, force: true });
  }
});

test("SurrealKV preserves acknowledged reserve and retire commits after an unclean process kill", {
  timeout: 30_000,
}, async () => {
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
      const timeout = setTimeout(() => rejectReady(new Error("crash writer acknowledgement timed out")), 15_000);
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
