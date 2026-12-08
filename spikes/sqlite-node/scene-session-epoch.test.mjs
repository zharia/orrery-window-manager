import assert from "node:assert/strict";
import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";\nimport { spawn } from "node:child_process";
import { runSceneSessionEpochRepositoryContract } from "../../packages/persistence/dist/test-support.js";
import { SqliteSceneSessionEpochRepository } from "./scene-session-epoch.mjs";

async function withTempDir(fn) {
  const dir = await mkdtemp(join(tmpdir(), "orrery-sqlite-"));
  try { await fn(dir); }
  finally { await rm(dir, { recursive: true, force: true }); }
}

test("SQLite adapter passes shared repository contract across connections", async () => {
  await withTempDir(async (dir) => {
    const first = new SqliteSceneSessionEpochRepository(join(dir, "epochs.db"));
    const second = new SqliteSceneSessionEpochRepository(join(dir, "epochs.db"));
    try { await runSceneSessionEpochRepositoryContract(first, second); }
    finally { second.close(); first.close(); }
  });
});

test("acknowledged reserve and retire survive close/reopen", async () => {
  await withTempDir(async (dir) => {
    const path = join(dir, "epochs.db");
    let repository = new SqliteSceneSessionEpochRepository(path);
    assert.equal(await repository.reserve({
      contractVersion: 1, sceneId: "recovery.scene", sessionEpoch: 8, openRequestId: "request-eight",
    }), "reserve");
    assert.equal(await repository.retire("recovery.scene", 8), "retire");
    repository.close();

    repository = new SqliteSceneSessionEpochRepository(path);
    try {
      assert.deepEqual(await repository.get("recovery.scene"), {
        recordVersion: 2, sceneId: "recovery.scene", highestReservedEpoch: 8,
        openRequestId: "request-eight", state: "retired",
      });
      assert.equal(await repository.reserve({
        contractVersion: 1, sceneId: "recovery.scene", sessionEpoch: 8, openRequestId: "request-eight",
      }), "retired-epoch");
    } finally { repository.close(); }
  });
});

test("SQLite backup API creates a cold restorable copy", async () => {
  await withTempDir(async (dir) => {
    const source = join(dir, "source.db");
    const backup = join(dir, "backup.db");
    const repository = new SqliteSceneSessionEpochRepository(source);
    await repository.reserve({
      contractVersion: 1, sceneId: "backup.scene", sessionEpoch: 3, openRequestId: "backup-request",
    });
    await repository.backup(backup);
    repository.close();

    const restored = new SqliteSceneSessionEpochRepository(backup);
    try {
      assert.equal((await restored.get("backup.scene"))?.highestReservedEpoch, 3);
      assert.equal((await restored.listRecords()).length, 1);
    } finally { restored.close(); }
  });
});

test("acknowledged SQLite commits survive SIGKILL without close", async () => {
  await withTempDir(async (dir) => {
    const databasePath = join(dir, "crash.db");
    const writerPath = new URL("./crash-writer.mjs", import.meta.url);
    const child = spawn(process.execPath, [writerPath.pathname, databasePath], {
      stdio: ["ignore", "pipe", "pipe"],
    });
    let output = "";
    let errorOutput = "";
    child.stdout.setEncoding("utf8");
    child.stderr.setEncoding("utf8");
    child.stdout.on("data", (chunk) => { output += chunk; });
    child.stderr.on("data", (chunk) => { errorOutput += chunk; });

    await new Promise((resolve, reject) => {
      const timeout = setTimeout(() => reject(new Error("SQLite crash writer did not acknowledge")), 10000);
      const check = () => {
        if (output.includes("ACK_COMMITTED")) {
          clearTimeout(timeout);
          resolve();
        }
      };
      child.stdout.on("data", check);\n      check();
      child.once("error", (error) => {
        clearTimeout(timeout);
        reject(error);
      });
      child.once("exit", (code, signal) => {
        if (!output.includes("ACK_COMMITTED")) {
          clearTimeout(timeout);
          reject(new Error(`SQLite writer exited before acknowledgement: ${code}/${signal} ${errorOutput}`));
        }
      });
    });

    child.kill("SIGKILL");
    const [code, signal] = await new Promise((resolve) => child.once("close", (code, signal) => resolve([code, signal])));
    assert.equal(code, null);
    assert.equal(signal, "SIGKILL");

    const recovered = new SqliteSceneSessionEpochRepository(databasePath);
    try {
      assert.deepEqual(await recovered.get("process-crash.scene"), {
        recordVersion: 2, sceneId: "process-crash.scene", highestReservedEpoch: 41,
        openRequestId: "process-crash-request", state: "retired",
      });
      assert.equal(await recovered.reserve({
        contractVersion: 1, sceneId: "process-crash.scene", sessionEpoch: 41,
        openRequestId: "process-crash-request",
      }), "retired-epoch");
    } finally { recovered.close(); }
  });
});
