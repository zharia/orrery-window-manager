# ADR-0002: Embedded Persistence Candidate

- Status: Accepted for evaluation; not final lock-in
- Date: 2026-12-02

ORRERY needs durable entities, typed relationships, contexts, sessions, transformation metadata and potentially vector indexes. Prefer one embedded store if reliability and operational simplicity are acceptable.

Evaluate embedded SurrealDB with SurrealKV. Node runtime is sole database owner. Keep repository/adapter boundary provider-independent.

Before final adoption verify current TS SDK and Linux/Nix packaging; transaction/recovery semantics; graph traversal; vector index/query semantics; full-text needs; memory/performance; backup/export/migration; licence/maintenance; process-kill recovery.

Do not add separate graph/vector databases without benchmark evidence. Domain packages must not depend on vendor query types. Derived embeddings/spatial indexes are rebuildable unless explicitly designated durable.
