import { createNodeEngines, engineVersion } from "@surrealdb/node";
import { Surreal, createRemoteEngines } from "surrealdb";

const SCHEMA = `
DEFINE TABLE IF NOT EXISTS scene_session SCHEMAFULL;
DEFINE FIELD IF NOT EXISTS record_version ON TABLE scene_session TYPE int;
DEFINE FIELD IF NOT EXISTS scene_id ON TABLE scene_session TYPE string;
DEFINE FIELD IF NOT EXISTS highest_reserved_epoch ON TABLE scene_session TYPE int;
DEFINE FIELD IF NOT EXISTS open_request_id ON TABLE scene_session TYPE string;
DEFINE FIELD IF NOT EXISTS state ON TABLE scene_session TYPE string
  ASSERT $value IN ["reserved", "retired"];

DEFINE FUNCTION IF NOT EXISTS fn::scene_session_reserve(
  $scene_id: string,
  $session_epoch: int,
  $open_request_id: string
) -> string {
  LET $record_id = type::record("scene_session", $scene_id);
  LET $current = SELECT * FROM $record_id;

  IF array::len($current) = 0 {
    CREATE ONLY $record_id CONTENT {
      record_version: 2,
      scene_id: $scene_id,
      highest_reserved_epoch: $session_epoch,
      open_request_id: $open_request_id,
      state: "reserved"
    };
    RETURN "reserve";
  };

  LET $record = $current[0];

  IF $session_epoch > $record.highest_reserved_epoch {
    UPDATE $record_id SET
      highest_reserved_epoch = $session_epoch,
      open_request_id = $open_request_id,
      state = "reserved";
    RETURN "reserve";
  };

  IF $session_epoch < $record.highest_reserved_epoch {
    RETURN "stale-epoch";
  };

  IF $open_request_id != $record.open_request_id {
    RETURN "epoch-conflict";
  };

  IF $record.state = "retired" {
    RETURN "retired-epoch";
  };

  RETURN "duplicate";
};

DEFINE FUNCTION IF NOT EXISTS fn::scene_session_retire(
  $scene_id: string,
  $session_epoch: int
) -> string {
  LET $record_id = type::record("scene_session", $scene_id);
  LET $current = SELECT * FROM $record_id;

  IF array::len($current) = 0 {
    RETURN "epoch-not-reserved";
  };

  LET $record = $current[0];

  IF $session_epoch < $record.highest_reserved_epoch {
    RETURN "stale-epoch";
  };

  IF $session_epoch > $record.highest_reserved_epoch {
    RETURN "epoch-not-reserved";
  };

  IF $record.state = "retired" {
    RETURN "already-retired";
  };

  UPDATE $record_id SET state = "retired";
  RETURN "retire";
};
`;

function toContractRecord(record) {
  if (!record) return undefined;
  return {
    recordVersion: record.record_version,
    sceneId: record.scene_id,
    highestReservedEpoch: record.highest_reserved_epoch,
    openRequestId: record.open_request_id,
    state: record.state,
  };
}

/**
 * Spike-only implementation of the Node-owned repository port.
 * All compare-and-mutate decisions execute inside database functions, which
 * SurrealDB documents as single transactions. Query retry replays the complete
 * function call when concurrent transactions conflict.
 */
export class SurrealSceneSessionEpochRepository {
  #db;
  #closed = false;

  static async open(directory, { initializeSchema = true } = {}) {
    const db = new Surreal({
      engines: {
        ...createRemoteEngines(),
        ...createNodeEngines(),
      },
    });
    console.log(`SurrealDB embedded native engine: ${engineVersion()}`);
    db.subscribe("error", (error) => {
      console.error("SurrealDB embedded engine initialisation error:", error, error.cause);
    });
    try {
      const endpoint = `surrealkv://${directory}?sync=every`;
      await db.connect(endpoint);
      await db.use({ namespace: "orrery", database: "session_epoch_spike" });
      if (initializeSchema) await db.query(SCHEMA).collect();
      return new SurrealSceneSessionEpochRepository(db);
    } catch (error) {
      await db.close().catch(() => undefined);
      throw error;
    }
  }

  constructor(db) {
    this.#db = db;
  }

  static get engineVersion() {
    return engineVersion();
  }

  async reserve(request) {
    this.#assertOpen();
    const [outcome] = await this.#db
      .query(
        "RETURN fn::scene_session_reserve($scene_id, $session_epoch, $open_request_id)",
        {
          scene_id: request.sceneId,
          session_epoch: request.sessionEpoch,
          open_request_id: request.openRequestId,
        },
      )
      .retry({ attempts: 8 })
      .collect();
    return outcome;
  }

  async retire(sceneId, sessionEpoch) {
    this.#assertOpen();
    const [outcome] = await this.#db
      .query(
        "RETURN fn::scene_session_retire($scene_id, $session_epoch)",
        { scene_id: sceneId, session_epoch: sessionEpoch },
      )
      .retry({ attempts: 8 })
      .collect();
    return outcome;
  }

  async get(sceneId) {
    this.#assertOpen();
    const [records] = await this.#db
      .query(
        "SELECT * FROM scene_session WHERE scene_id = $scene_id LIMIT 1",
        { scene_id: sceneId },
      )
      .collect();
    return toContractRecord(records?.[0]);
  }

  async listRecords() {
    this.#assertOpen();
    const [records] = await this.#db
      .query("SELECT * FROM scene_session ORDER BY scene_id ASC")
      .collect();
    return (records ?? []).map(toContractRecord);
  }

  async exportSql() {
    this.#assertOpen();
    return this.#db.export();
  }

  async importSql(sql) {
    this.#assertOpen();
    await this.#db.import(sql);
  }

  async close() {
    if (this.#closed) return;
    await this.#db.close();
    this.#closed = true;
  }

  #assertOpen() {
    if (this.#closed) throw new Error("SurrealDB repository is closed");
  }
}
