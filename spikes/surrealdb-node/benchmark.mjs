import { mkdtemp, readdir, rm, stat } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { performance } from "node:perf_hooks";
import { SurrealSceneSessionEpochRepository } from "./scene-session-epoch.mjs";

async function directoryBytes(path) {
  let total = 0;
  for (const entry of await readdir(path, { withFileTypes: true })) {
    const child = join(path, entry.name);
    if (entry.isDirectory()) total += await directoryBytes(child);
    else total += (await stat(child)).size;
  }
  return total;
}

function percentile(samples, p) {
  const sorted = [...samples].sort((a, b) => a - b);
  return sorted[Math.min(sorted.length - 1, Math.ceil(sorted.length * p) - 1)];
}

const directory = await mkdtemp(join(tmpdir(), "orrery-surrealkv-bench-"));
let repository;

try {
  const rssBeforeOpen = process.memoryUsage().rss;
  repository = await SurrealSceneSessionEpochRepository.open(resolve(directory));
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
  const bytesBeforeClose = await directoryBytes(directory);
  await repository.close();
  repository = undefined;
  const bytesAfterClose = await directoryBytes(directory);

  console.log(JSON.stringify({
    benchmark: "surrealkv-scene-session-epoch",
    engineVersion: SurrealSceneSessionEpochRepository.engineVersion,
    nodeVersion: process.version,
    platform: process.platform,
    architecture: process.arch,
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
    note: "Diagnostic CI measurement only; /tmp storage and shared runners are not representative target hardware.",
  }, null, 2));
} finally {
  await repository?.close().catch(() => undefined);
  await rm(directory, { recursive: true, force: true });
}
