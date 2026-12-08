import { resolve } from "node:path";
import { SurrealSceneSessionEpochRepository } from "./scene-session-epoch.mjs";

const [directory, reservedSceneId, retiredSceneId] = process.argv.slice(2);
if (!directory || !reservedSceneId || !retiredSceneId) {
  throw new Error("usage: crash-writer.mjs <directory> <reserved-scene-id> <retired-scene-id>");
}

const repository = await SurrealSceneSessionEpochRepository.open(resolve(directory));
await repository.reserve({
  contractVersion: 1,
  sceneId: reservedSceneId,
  sessionEpoch: 41,
  openRequestId: "crash-reserved-open",
});
await repository.reserve({
  contractVersion: 1,
  sceneId: retiredSceneId,
  sessionEpoch: 42,
  openRequestId: "crash-retired-open",
});
await repository.retire(retiredSceneId, 42);
process.stdout.write("ACKNOWLEDGED\n");

// Intentionally do not close the datastore: the parent kills this process
// after observing the acknowledgement to exercise unclean process recovery.
setInterval(() => {}, 1000);
