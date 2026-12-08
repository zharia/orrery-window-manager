# SurrealDB Node / SurrealKV evaluation spike

This isolated spike evaluates the current SurrealDB embedded Node engine against the ORRERY scene-session epoch repository contract. It is deliberately outside the production workspace and does not make SurrealDB a runtime dependency.

Pinned direct dependencies:
- `surrealdb` 2.2.2
- `@surrealdb/node` 3.2.0
- `@surrealdb/node-native` 4.0.2

The spike opens a file-backed SurrealKV datastore with `sync=every`, defines transactional reserve/retire functions, and exercises monotonicity, idempotency, conflicting concurrent opens, retire-versus-advance races and close/reopen persistence.

Run with Node 22.16.0:

```sh
npm install --no-save --no-package-lock
npm test
```

This is an evaluation harness, not a production adapter. Its direct dependencies are pinned, but it intentionally has no committed lockfile yet. It does not establish NixOS packaging, cross-process access, full crash recovery, backup/restore, or production memory characteristics.

## First verification result

The first executable gate passed on Ubuntu 24.04 with the repository-pinned Node 22.16.0 runtime and the exact direct dependency versions above. The CI test confirmed file-backed SurrealKV open/close, transactional reserve/retire decisions, idempotent retry, conflicting concurrent open fencing, the retire-versus-advance race, deterministic enumeration, and acknowledged state surviving a close/reopen cycle.

This establishes that the embedded Node engine and the prototype transaction model work in the Linux CI environment. A follow-up attempt to open a second independent SurrealKV client against the same directory failed during engine initialization with `UnexpectedConnectionError`; the Node runtime must therefore share one repository/client instance per datastore until the engine's multi-client semantics are clarified. Concurrent queries through that single client are exercised by the race tests. This does **not** yet establish cross-process access, NixOS packaging, process-kill durability, backup/restore, or production memory use.

The embedded engine enforces one datastore lock per process, not one independent connection per repository object. The test therefore shares one `Surreal` instance for concurrent calls and closes it fully before reopening the path. The production Node composition root must own one database connection and inject repository/service instances over that connection; it must not instantiate a second embedded engine for the same path.

## Nix and architecture verification

The same test now passes inside the repository's locked Nix development shell on both `x86_64-linux` and `aarch64-linux`. The matrix runs on Ubuntu 24.04 x64 and ARM64 runners. The standard Node CI test passes on the pinned 22.16.0 runtime; the Nix flake currently resolves Node 22.22.2 from its locked Nixpkgs revision.

This proves the native engine can load and operate on both supported Linux architectures in the development shell. It does not yet prove a full NixOS system deployment, boot-time service integration, or process-kill durability.

## Process-kill recovery result — PASS

The spike now launches a separate Node writer process, commits one reservation and one retirement, emits an acknowledgement only after both repository calls return, and is then terminated by the parent with `SIGKILL`. A fresh process reopens the same SurrealKV directory and verifies both records, including the retired state and rejection of the retired epoch. This passed in the standalone Node job and in both Nix architecture jobs.

This is evidence of recovery after abrupt process termination once `sync=every` has returned. It is not a power-loss test: the kernel and storage device remain running, and the test does not simulate torn writes, controller cache loss, or filesystem corruption.

## Cold backup/restore result — PASS

The spike now closes the source database cleanly, copies the complete SurrealKV directory, opens the copied directory as an independent datastore, verifies the reserved/retired state, mutates the restored copy, and reopens the source to prove the two copies are independent. This passed on the standalone Node job and both Nix architecture jobs.

The test is intentionally a **cold filesystem copy**. It does not claim online backup consistency, incremental backup, encryption-at-rest, retention policy, or disaster recovery across a different filesystem/device.
