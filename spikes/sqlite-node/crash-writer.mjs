import { SqliteSceneSessionEpochRepository } from "./scene-session-epoch.mjs";

const [databasePath] = process.argv.slice(2);
if (!databasePath) throw new Error("database path argument required");

const repository = new SqliteSceneSessionEpochRepository(databasePath);
await repository.reserve({
  contractVersion: 1,
  sceneId: "process-crash.scene",
  sessionEpoch: 41,
  openRequestId: "process-crash-request",
});
await repository.retire("process-crash.scene", 41);

// The acknowledgement is emitted only after both synchronous transactions
// returned. Keep the connection open so the parent can SIGKILL this process.
process.stdout.write("ACK_COMMITTED\n");
