import { resolve } from "node:path";
import { SurrealSceneSessionEpochRepository } from "./scene-session-epoch.mjs";

const [directory, sceneId, epochText, openRequestId] = process.argv.slice(2);
if (!directory || !sceneId || !epochText || !openRequestId) {
  throw new Error("usage: crash-worker.mjs <directory> <scene-id> <epoch> <open-request-id>");
}

const repository = await SurrealSceneSessionEpochRepository.open(resolve(directory));
const outcome = await repository.reserve({
  contractVersion: 1,
  sceneId,
  sessionEpoch: Number(epochText),
  openRequestId,
});

// The parent kills this process immediately after receiving this line. The
// repository call resolves only after the database transaction has committed.
await new Promise((resolveWrite) => {
  process.stdout.write(`${JSON.stringify({ outcome })}\n`, resolveWrite);
});

// Keep the datastore open so the parent can SIGKILL the process rather than
// relying on a graceful database close.
await new Promise(() => {});
