import Database from "better-sqlite3";
import {
  decideSceneSessionReservation,
  decideSceneSessionRetirement,
} from "../../packages/contracts/dist/index.js";

/** SQLite candidate; Node runtime owns this connection. */
export class SqliteSceneSessionEpochRepository {
  #db;
  #select;
  #upsert;
  #list;

  constructor(path, options = {}) {
    this.#db = new Database(path, { timeout: options.busyTimeoutMs ?? 5000, ...options });
    this.#db.pragma("journal_mode = WAL");
    this.#db.pragma("synchronous = FULL");
    this.#db.pragma("foreign_keys = ON");
    this.#db.pragma("busy_timeout = 5000");
    this.#db.exec(`
      CREATE TABLE IF NOT EXISTS scene_session_epoch (
        scene_id TEXT PRIMARY KEY NOT NULL,
        record_version INTEGER NOT NULL CHECK (record_version = 2),
        highest_reserved_epoch INTEGER NOT NULL CHECK (highest_reserved_epoch >= 0),
        open_request_id TEXT NOT NULL,
        state TEXT NOT NULL CHECK (state IN ('reserved', 'retired'))
      ) WITHOUT ROWID
    `);
    this.#select = this.#db.prepare(
      "SELECT scene_id, record_version, highest_reserved_epoch, open_request_id, state FROM scene_session_epoch WHERE scene_id = ?",
    );
    this.#upsert = this.#db.prepare(`
      INSERT INTO scene_session_epoch
        (scene_id, record_version, highest_reserved_epoch, open_request_id, state)
      VALUES (@sceneId, @recordVersion, @highestReservedEpoch, @openRequestId, @state)
      ON CONFLICT(scene_id) DO UPDATE SET
        record_version = excluded.record_version,
        highest_reserved_epoch = excluded.highest_reserved_epoch,
        open_request_id = excluded.open_request_id,
        state = excluded.state
    `);
    this.#list = this.#db.prepare(`
      SELECT scene_id, record_version, highest_reserved_epoch, open_request_id, state
      FROM scene_session_epoch ORDER BY scene_id
    `);
  }

  #record(row) {
    if (row === undefined) return undefined;
    return {
      recordVersion: row.record_version,
      sceneId: row.scene_id,
      highestReservedEpoch: row.highest_reserved_epoch,
      openRequestId: row.open_request_id,
      state: row.state,
    };
  }

  async reserve(request) {
    return this.#db.transaction(() => {
      const current = this.#record(this.#select.get(request.sceneId));
      const outcome = decideSceneSessionReservation(current, request);
      if (outcome === "reserve") {
        this.#upsert.run({
          sceneId: request.sceneId, recordVersion: 2,
          highestReservedEpoch: request.sessionEpoch,
          openRequestId: request.openRequestId, state: "reserved",
        });
      }
      return outcome;
    }).immediate();
  }

  async retire(sceneId, sessionEpoch) {
    return this.#db.transaction(() => {
      const current = this.#record(this.#select.get(sceneId));
      const outcome = decideSceneSessionRetirement(current, sceneId, sessionEpoch);
      if (outcome === "retire" && current !== undefined) {
        this.#upsert.run({ ...current, state: "retired" });
      }
      return outcome;
    }).immediate();
  }

  async get(sceneId) {
    return this.#record(this.#select.get(sceneId));
  }

  async listRecords() {
    return this.#list.all().map((row) => this.#record(row));
  }

  get diagnostics() {
    return {
      sqliteVersion: this.#db.prepare("SELECT sqlite_version() AS version").get().version,
      journalMode: this.#db.pragma("journal_mode", { simple: true }),
      synchronous: this.#db.pragma("synchronous", { simple: true }),
    };
  }

  close() {
    this.#db.close();
  }

  backup(destination) {
    return this.#db.backup(destination);
  }
}
