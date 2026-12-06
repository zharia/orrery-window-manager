# Compositor/Runtime IPC

## Purpose and authority

The compositor/runtime channel is a local control-plane transport, not a second domain model.

- **Rust/Smithay** owns native Wayland state, surface and output lifecycle, input/focus, DRM/KMS and frame scheduling.
- **Node.js runtime** owns canonical ORRERY identities, domain policy, Context/Workspace semantics, service orchestration and persistence.
- The compositor accepts already-resolved native commands and reports observed native facts. It does not interpret domain or semantic intent.
- Hyrx remains the service-messaging fabric. This socket is the narrow native compositor adapter, not a replacement for Hyrx or Wayland.

No synchronous request, database access or IPC wait may enter the compositor's frame, input, DRM or Wayland dispatch hot paths. IPC work must be polled/dispatched asynchronously and converted into bounded native commands.

## Transport contract

- Transport: Unix-domain stream socket on the local host.
- Framing: unsigned 32-bit big-endian payload length followed by exactly that many UTF-8 JSON bytes.
- Maximum frame payload: 1 MiB. Zero-length and oversized frames are protocol errors.
- A frame contains exactly one versioned protocol envelope. Stream reads may split one frame or coalesce multiple frames; decoders must support both.
- Protocol version is explicit in every envelope. Unsupported versions and malformed envelopes are rejected before dispatch.
- `messageId` identifies a message; `correlationId` links a request to its acknowledgement/error; `sequence` is a non-negative safe integer scoped by the sending peer.
- `ack` is a transport-level acknowledgement of acceptance/rejection and duplicate status. It is not proof that a higher-level visual effect has already been presented.
- `error` carries a stable code, human-readable message and retryability declaration. Callers must not infer retryability from the text.
- Connection bootstrap uses version-independent `hello` and `welcome` control messages; the client advertises a supported range and fresh nonce, and the server must select a mutually supported version while echoing that nonce. Normal envelopes are forbidden until the exchange succeeds.
- `snapshot` is the reconciliation mechanism after reconnect; it remains outstanding.

The current normal-envelope protocol version is 1. Connection bootstrap uses version-independent `hello` and `welcome` control messages: the client advertises a supported range and nonce, and the server selects the highest mutually supported version while echoing the nonce. Normal envelopes are forbidden until this exchange succeeds. The nonce correlates the handshake; it is not an authentication credential.

## Socket and process identity

- The socket resides in a runtime directory owned by the compositor/runtime service account and inaccessible to other users (directory mode 0700).
- The socket itself is mode 0600.
- The binder refuses to replace an existing filesystem entry. Stale-socket recovery must first prove that the entry is a socket owned by the expected account; never blindly unlink an arbitrary path.
- On Linux, the accepting process obtains peer PID, UID and GID through kernel `SO_PEERCRED`.
- Process-role authorisation compares the complete credentials against the process identity recorded by the trusted supervisor. UID-only checks are not sufficient to distinguish processes belonging to the same user.
- PID changes on restart. The supervisor must refresh the expected peer identity before accepting a replacement process.
- A peer-supplied role, Context ID or claimed UID is metadata, not authentication evidence.

The current Rust support module implements private socket binding, non-blocking listener setup, kernel credential retrieval and exact supervised-identity verification. `IpcConnection` provides bounded non-blocking reads and writes with a 256 KiB per-dispatch I/O budget and a 4 MiB per-peer output queue. The connection is an event-loop-neutral transport primitive; it is not yet registered with Smithay's calloop, and process supervision is not wired.

## Bounds, deadlines and failure semantics

Initial client defaults:

| Bound | Value |
|---|---:|
| Maximum frame payload | 1 MiB |
| Maximum outstanding requests | 128 |
| Maximum queued/in-flight bytes | 4 MiB |
| Default request deadline | 5 seconds |
| Connection deadline | 3 seconds |

These are conservative initial limits, not measured performance budgets. Server-side limits must be equal or stricter. Queue saturation is an explicit local failure; the client must not silently discard commands.

- A deadline before transmission means the request was not sent.
- A deadline after transmission means remote execution status is unknown. It is not safe to retry unless the command contract explicitly declares idempotency or a reconciliation query establishes the outcome.
- Disconnect fails all outstanding requests. The client never automatically replays commands.
- Reconnect is followed by an authoritative snapshot/reconciliation before the caller resumes stateful operations.
- Partial frames, invalid UTF-8, invalid JSON, malformed envelopes and unsupported versions terminate the connection.
- Backpressure must stop writes when the stream reports saturation. It must not be bypassed by draining an unbounded application queue.

## Implementation status

Implemented foundations:

- TypeScript encoder and incremental decoder with strict frame/UTF-8/envelope validation.
- Persistent Node Unix-socket client with correlated acknowledgements/errors, request deadlines, bounded outstanding requests/bytes, backpressure handling, reconnect support and no automatic command replay.
- Rust incremental frame codec with the same 4-byte big-endian framing and 1 MiB limit.
- Linux `SO_PEERCRED` extraction and exact PID/UID/GID comparison against a trusted supervisor identity; construction of an `IpcConnection` requires the expected supervised identity and fails closed on mismatch.
- Private socket binder that refuses existing paths, applies mode 0600 and requires a private owner-controlled parent directory.
- Shared protocol-v1 JSONL golden fixtures exercised by both Rust and TypeScript framing tests, plus tests for partial/coalesced frames, malformed frames, acknowledgements, remote errors, deadline ambiguity, queue bounds and disconnect behaviour.
- Version-independent TypeScript `hello`/`welcome` validators and highest-common-version negotiation; nonce-bound client handshake now runs on every socket connection. The Node client sends `hello` immediately after connect, validates the returned `welcome` and nonce, and does not transmit queued application envelopes until negotiation completes. Shared JSONL handshake fixtures are exercised by TypeScript tests.
- Rust now has a bounded JSON protocol decoder and per-connection `IpcProtocolSession`. `IpcConnection::read_ready` routes complete framed payloads through this session: the first message must be a valid `hello`, the server selects a supported version and queues a nonce-echoing `welcome`, and only then can application envelopes be returned for dispatch. Duplicate/extra handshake fields, duplicate JSON keys, invalid version ranges, malformed JSON, excessive nesting and pre-negotiation application traffic are rejected. Shared JSONL handshake fixtures are consumed by Rust tests.
- Rust non-blocking per-peer read/write transport with bounded dispatch work, bounded output buffering and tests for framed exchange and queue saturation.

Still outstanding for S002-02:

1. Connect the now-tested Rust session/transport primitives to the actual calloop listener and Node runtime process; add an end-to-end Rust/Node socket test. Snapshot reconciliation, sequence-gap handling and command idempotency remain outstanding.
2. Integrate the non-blocking listener/connection primitives with the compositor event loop once S001-02 creates the actual calloop runtime; no IPC waits may enter frame/input dispatch.
3. Connect the Node runtime composition root to the supervised compositor process and refresh peer identity on restart.
4. Add authoritative snapshot request/reconciliation and sequence-gap handling.
5. Add end-to-end tests against the real Rust endpoint and validate command-level idempotency/deduplication.
6. Define command-level idempotency and bounded deduplication semantics; transport retries remain disabled.

This is not yet a functioning end-to-end compositor/runtime IPC service. The current work establishes tested transport primitives and a client; the remaining integration is tracked in S002-02.
