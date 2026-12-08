# ADR-0002: Embedded Persistence Candidate

- Status: SQLite preferred persistence core; production integration gated
- Date: 2026-12-02

ORRERY needs durable entities, typed relationships, contexts, sessions, transformation metadata and potentially vector indexes. Prefer one embedded store if reliability and operational simplicity are acceptable.

Prefer SQLite through a maintained Node binding for durable transactional persistence. Node runtime is sole database owner. Use SQLite's established transaction and WAL implementation; ORRERY MUST NOT implement its own WAL. Keep repository/adapter boundary provider-independent.

Before final adoption verify current TS SDK and Linux/Nix packaging; transaction/recovery semantics; graph traversal; vector index/query semantics; full-text needs; memory/performance; backup/export/migration; licence/maintenance; process-kill recovery.

Do not add separate graph/vector databases without benchmark evidence. Domain packages must not depend on vendor query types. Derived embeddings/spatial indexes are rebuildable unless explicitly designated durable.

## Evaluation update — 2026-12-08

### SurrealDB embedded Node engine

The current stable SurrealDB release is 4.0.2. The current JavaScript SDK is 2.2.2; the official `@surrealdb/node` engine package is 3.2.0 and its peer range admits the 4.x `@surrealdb/node-native` engine. The Node engine runs in-process and supports `mem://` and persistent `surrealkv://` storage. SurrealDB 4.0 removed RocksDB as an on-disk engine; SurrealKV is now the on-disk engine for embedded and single-node deployments.

SurrealKV 1.0 has a stable on-disk format. Its default `sync=every` mode syncs each transaction before it is confirmed; the documented guarantee is that a commit is not visible to other transactions until it is durable. The JavaScript SDK exposes explicit transactions and documents write-conflict/retry handling. The datastore may be opened by **one process only**; another process opening the same path fails with a lock error. Sharing it between processes requires a database server. This constraint is compatible with the ORRERY decision that the Node runtime is the sole persistence owner, provided the runtime remains a single database-owning process.

Sources:
- [SurrealDB 4.x embedded engines](https://surrealdb.com/docs/reference/javascript/concepts/embedded-engines)
- [SurrealDB deployment models and one-process-per-datastore constraint](https://surrealdb.com/docs/operate/self-hosted/deployment-models)
- [SurrealDB JavaScript transaction API](https://surrealdb.com/docs/reference/javascript/concepts/transactions)
- [SurrealDB file-backed storage and SurrealKV](https://surrealdb.com/docs/running/file-backed)
- [SurrealDB 4.0.2 release](https://surrealdb.com/releases/4.0)

### SQLite comparison

- Node's built-in `node:sqlite` is not a production default for the currently pinned Node 22.16.0 runtime: Node 22.13 removed the command-line experimental flag, but the API remains experimental in the Node 22 line. Node 25.7 only moved it to release-candidate stability.
- `better-sqlite3` 13.2.0 supports Node >=22, provides synchronous transactions and prepared statements, and publishes prebuilt binaries for major platforms/architectures. Its own guidance recommends WAL mode for performance; its distribution may default WAL synchronous mode to NORMAL, so a durability-sensitive deployment must explicitly set `synchronous = FULL` and test the resulting crash behaviour.
- SQLite is an excellent narrow transactional store. It does not, by itself, fulfil ORRERY's wider graph/document/vector/time-series persistence objectives without adding schema and extension work.

Sources:
- [Node.js SQLite API stability](https://nodejs.org/api/sqlite.html)
- [better-sqlite3 project and Node requirements](https://github.com/WiseLibs/better-sqlite3)
- [better-sqlite3 transaction API](https://github.com/WiseLibs/better-sqlite3/blob/master/docs/api.md)
- [better-sqlite3 WAL and durability guidance](https://github.com/WiseLibs/better-sqlite3/blob/master/docs/performance.md)

### Current position — SQLite preferred

SQLite is the preferred persistence core for durable transactional state. The implementation spike uses `better-sqlite3` 13.2.0 with WAL mode, `synchronous=FULL`, `BEGIN IMMEDIATE` transactions and the shared provider-independent repository conformance suite. This delegates journaling, locking, crash recovery and transaction mechanics to the mature SQLite engine; ORRERY does not implement a WAL.

SurrealDB/SurrealKV remains an isolated comparative experiment. Its successful tests demonstrate that the engine can satisfy the tested session-epoch state machine, but do not make it the default or justify carrying a second database engine. The unified graph/document/vector question remains a separate requirements exercise: do not force SQLite to become a graph/vector database, and do not add a second durable store without a concrete workload and measured need.

The SQLite spike has already exercised independent connections, close/reopen, the SQLite backup API and acknowledged-commit SIGKILL recovery. These are prototype gates, not production package integration. Remaining gates include Nix/native packaging, representative workload comparison, source/restore isolation, target filesystem behaviour, migration/backup policy and explicit approval before promotion.

### Mandatory implementation spike before final adoption

1. Pin the exact compatible SDK, Node engine plugin and native engine versions; prove installation and execution on the supported Linux/Nix target and CI.
2. Open a file-backed SurrealKV store with `sync=every`; verify the engine version at startup and close it cleanly on shutdown.
3. Implement the epoch repository in the spike and run the common store conformance suite against it, including two concurrent opens with the same epoch but different request IDs and the retire-versus-advance race.
4. Kill the Node process at controlled points around reserve/retire commit, reopen the datastore, and verify that no acknowledged epoch is lost and no retired epoch can be resurrected.
5. Test backup/restore, corrupt/unavailable store behaviour, single-process lock enforcement, and memory use under the expected ORRERY workload.
6. Only after those gates pass, promote the adapter into `packages/persistence` and mark this ADR final.

The implementation spike must not make the native database SDK a dependency of domain contracts or Rust packages.

### Initial SurrealKV spike result — PASS (2026-12-08)

The first executable gate has passed on Ubuntu 24.04 with the pinned Node 22.16.0 runtime and exact direct dependencies. The spike's file-backed SurrealKV test passed:
- atomic reservation outcomes and idempotent retry;
- rejection of stale epochs, conflicting identities and reopening a retired epoch;
- concurrent same-epoch opens with different request IDs (one reservation winner);
- retire-versus-higher-epoch-advance race;
- deterministic record enumeration;
- clean close/reopen with acknowledged reservation state preserved.

This confirms the embedded Node engine can be installed and exercised in the Linux CI environment and that the chosen database-function/query-retry pattern satisfies the tested concurrency state machine. It is **not** evidence of power-loss/process-kill durability, NixOS packaging, backup/restore, multi-process access, or production memory footprint. The spike remains outside the production workspace and does not alter the provider-independent repository port.

### Nix development-shell gate — PASS (2026-12-08)

The same file-backed SurrealKV concurrency/reopen test also passed inside the repository's actual Nix development shell on Ubuntu 24.04. The locked Nixpkgs revision provides Node 22.22.2, while the ordinary CI job uses the project's explicit Node 22.16.0 patch pin; both passed the same spike. This confirms that the prebuilt native engine loads inside the Nix development environment on x86_64 Linux. The spike package's engine range is therefore `>=22.16.0 <23`, rather than an exact patch pin.

The same Nix devShell gate has now passed on both `x86_64-linux` and `aarch64-linux` GitHub runners using the flake's locked Nixpkgs revision. This verifies the native addon packages and SurrealKV operations on both architectures in the development shell. It is not yet a full NixOS system deployment or target-machine boot/runtime test.

The embedded engine also serialises datastore ownership through a process lock: the application must use one engine/connection for a given SurrealKV path and inject repository instances over that shared connection. Creating a second embedded `Surreal` engine against the same path is rejected as a lock conflict, even when attempted from the same Node process. The runtime composition root must therefore own the single database connection.

### Nix architecture matrix — PASS (2026-12-08)

The SurrealKV spike passed on both x86_64 and aarch64 Nix development shells. The matrix uses `ubuntu-24.04` and `ubuntu-24.04-arm`, installs the locked flake, then installs the pinned Node SDK/native engine and runs the same transactional concurrency/reopen suite. This confirms the native engine package resolution and runtime operation for both architectures supported by `flake.nix`.

### Process-kill recovery gate — PASS (2026-12-08)

The SurrealKV spike now starts a separate Node writer process, commits one reserved epoch and one retired epoch with `sync=every`, waits for the acknowledgement marker, and terminates the writer with `SIGKILL` without calling the datastore close method. A fresh process reopens the same directory and verifies both acknowledged records, including that the retired epoch remains non-resurrectable. This gate passed in CI run [48032438566](https://github.com/zharia/orrery-window-manager/actions/runs/48032438566) on the Ubuntu 24.04 / Node 22.16.0 evaluation job.

This is evidence of recovery after an unclean process termination following acknowledged commits. It is **not** a power-loss simulation and does not prove durability under storage-controller failure or filesystem corruption. Backup/restore, corrupt/unavailable-store fault injection and production memory use remain outstanding. The Nix architecture matrix is being rerun with the shared repository conformance harness and process-kill test.

### SIGKILL recovery gate — PASS (2026-12-08)

The spike now runs a writer in a separate Node process, waits until both a reservation and a retirement have returned successfully (the acknowledgement is emitted only after commit), then terminates that writer with `SIGKILL`. A fresh Node process reopens the same SurrealKV path and verifies both records, including the retired state and rejection of the retired epoch. This test passed on Node 22.16.0 and in both Nix devShell architecture jobs.

This establishes recovery after abrupt process termination following acknowledged commits. It does not establish survival of power loss, kernel panic, torn writes, storage-controller cache loss, or filesystem corruption. The next durability gate is cold backup/restore and explicit target-filesystem testing; power-loss claims remain prohibited until separately tested.

### Cold backup/restore gate — PASS (2026-12-08)

The spike now performs a cold backup: it closes the source datastore, copies the complete SurrealKV directory, opens the copied directory independently, verifies both reserved and retired records, mutates the restored copy, then reopens the source and verifies it is unchanged. This passed on Node 22.16.0 and in both x86_64/aarch64 Nix devShell jobs.

This verifies a closed-store filesystem copy and restore. It does not establish online backup consistency, incremental backups, backup encryption, retention, cross-device recovery, or power-loss durability.

### Initial memory/latency footprint — DIAGNOSTIC ONLY (2026-12-08)

A 200-scene / 600-transaction session-epoch workload was measured in CI on Node 22.16.0 x64 and Node 22.22.2 under x86_64/aarch64 Nix devShells. Observed median latency was 1.86–2.69 ms, with roughly 50–52 MB process-RSS growth from the Node process baseline. The x86_64 Nix run had a 55.84 ms p99 outlier; shared CI timing is noisy and these are not production SLOs. RSS includes the entire Node process, not just the engine.

The active WAL file was 33,587,200 bytes before clean close. After close, it had been flushed into a 51,111-byte SSTable plus manifest, and the directory was approximately 51 KB. Reopen and record verification passed. The apparent size contraction is therefore the WAL-to-SSTable transition, not data loss.

This is a narrow epoch-store dataset, not a representative ORRERY scene/domain workload. The measurement supports continuing the evaluation but does not justify final backend adoption. Sustained mixed workloads, larger record volumes, target-filesystem latency, compaction behaviour and total application RSS remain to be measured.


## Direction correction — 2026-12-08

The initial SurrealKV-first wording above is superseded by the SQLite-preferred position. Keep SurrealKV evaluation artifacts and historical results for comparison, but do not treat them as a production selection or introduce SurrealKV into the runtime composition root by default. The immediate implementation path is to run the SQLite spike in CI, complete its packaging/performance gates, then promote the adapter behind the existing Node-owned repository port only after review. Domain contracts and Rust remain database-vendor agnostic.
