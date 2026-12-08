import { mkdtemp, readdir, rm, stat } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { performance } from "node:perf_hooks";
import { SqliteSceneSessionEpochRepository } from "./scene-session-epoch.mjs";

async function directoryFiles(path, prefix = "") {
  const files = [];
  for (const entry of await readdir(path, { withFileTypes: true })) {
    const relativePath = prefix ? `${prefix}/${entry.name}` : entry.name;
    const child = join(path, entry.name);
    if (entry.isDirectory()) files.push(...await directoryFiles(child, relativePath));
    else files.push({ path: relativePath, bytes: (await stat(child)).size });
  }
  return files.sort((left, right) => left.path.localeCompare(right.path));
}

function percentile(samples, p) {
  const sorted = [...samples].sort((a, b) => a - b);
  return sorted[Math.min(sorted.length - 1, Math.ceil(sorted.length * p) - 1)];
}

const directory = await mkdtemp(join(tmpdir(), "orrery-sqlite-bench-"));
const path = join(directory, "epochs.db");
let repository;

try {
  const rssBeforeOpen = process.memoryUsage().rss;
  repository = new SqliteSceneSessionEpochRepository(path);
  const diagnostics = repository.diagnostics;
  const rssAfterOpen = process.memoryUsage().rss;
  const samples = [];
  const sceneCount = Number(process.env.ORRERY_BENCH_SCENES ?? 200);

  for (let index = 0; index < sceneCount; index += 1) {
    const sceneId = `bench.scene.${String(index).padStart(6, "0")}`;
    const operations = [
      () => repository.reserve({
        contractVersion: 1,
        sceneId,
        sessionEpoch: 1,
        openRequestId: `open-${index}-1`,
      }),
      () => repository.retire(sceneId, 1),
      () => repository.reserve({
        contractVersion: 1,
        sceneId,
        sessionEpoch: 2,
        openRequestId: `open-${index}-2`,
      }),
    ];

    for (const operation of operations) {
      const start = performance.now();
      await operation();
      samples.push(performance.now() - start);
    }
  }

  const rssAfterWrites = process.memoryUsage().rss;
  const filesBeforeClose = await directoryFiles(directory);
  repository.close();
  repository = undefined;
  const filesAfterClose = await directoryFiles(directory);
  const bytesBeforeClose = filesBeforeClose.reduce((total, file) => total + file.bytes, 0);
  const bytesAfterClose = filesAfterClose.reduce((total, file) => total + file.bytes, 0);

  console.log(JSON.stringify({
    benchmark: "sqlite-scene-session-epoch",
    engineVersion: diagnostics.sqliteVersion,
    nodeVersion: process.version,
    platform: process.platform,
    architecture: process.arch,
    journalMode: diagnostics.journalMode,
    synchronous: diagnostics.synchronous,
    sceneCount,
    transactionCount: samples.length,
    transactionLatencyMs: {
      p50: percentile(samples, 0.50),
      p95: percentile(samples, 0.95),
      p99: percentile(samples, 0.99),
      max: Math.max(...samples),
    },
    rssBytes: {
      beforeOpen: rssBeforeOpen,
      afterOpen: rssAfterOpen,
      afterWrites: rssAfterWrites,
      deltaAfterWrites: rssAfterWrites - rssBeforeOpen,
    },
    datastoreBytes: {
      beforeClose: bytesBeforeClose,
      afterClose: bytesAfterClose,
    },
    datastoreFiles: {
      beforeClose: filesBeforeClose,
      afterClose: filesAfterClose,
    },
    note: "Diagnostic CI measurement only; /tmp storage and shared runners are not representative target hardware.",
  }, null, 2));
} finally {
  repository?.close();
  await rm(directory, { recursive: true, force: true });
}
