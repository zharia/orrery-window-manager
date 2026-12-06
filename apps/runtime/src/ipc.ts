import { randomBytes } from "node:crypto";
import { createConnection, type Socket } from "node:net";
import { TextDecoder } from "node:util";
import {
  isEnvelope,
  isProtocolWelcome,
  type ProtocolHandshake,
  type AckEnvelope,
  type CommandEnvelope,
  type ErrorEnvelope,
  type ProtocolEnvelope,
  type QueryEnvelope,
} from "@orrery/contracts";

export const MAX_IPC_FRAME_BYTES = 1_048_576;
export const MAX_IPC_QUEUED_MESSAGES = 128;
export const MAX_IPC_QUEUED_BYTES = 4 * 1_048_576;
export const DEFAULT_IPC_DEADLINE_MS = 5_000;
export const DEFAULT_IPC_CONNECT_TIMEOUT_MS = 3_000;
const UTF8_DECODER = new TextDecoder("utf-8", { fatal: true });

export class IpcProtocolError extends Error {
  constructor(message: string) {
    super(message);
    this.name = "IpcProtocolError";
  }
}

export class IpcRemoteError extends Error {
  readonly code: string;
  readonly retryable: boolean;

  constructor(envelope: ErrorEnvelope) {
    super(envelope.error.message);
    this.name = "IpcRemoteError";
    this.code = envelope.error.code;
    this.retryable = envelope.error.retryable;
  }
}

export class IpcDeadlineError extends Error {
  readonly executionStatus: "not-sent" | "unknown";

  constructor(executionStatus: "not-sent" | "unknown") {
    super(executionStatus === "not-sent"
      ? "IPC request expired before transmission"
      : "IPC request deadline elapsed; remote execution status is unknown");
    this.name = "IpcDeadlineError";
    this.executionStatus = executionStatus;
  }
}

export function encodeIpcFrame(envelope: ProtocolEnvelope): Buffer {
  if (!isEnvelope(envelope)) throw new IpcProtocolError("Refusing to encode an invalid protocol envelope");

  const payload = Buffer.from(JSON.stringify(envelope), "utf8");
  if (payload.length === 0 || payload.length > MAX_IPC_FRAME_BYTES) {
    throw new IpcProtocolError(`IPC payload must be between 1 and ${MAX_IPC_FRAME_BYTES} bytes`);
  }

  const frame = Buffer.allocUnsafe(4 + payload.length);
  frame.writeUInt32BE(payload.length, 0);
  payload.copy(frame, 4);
  return frame;
}


/** Encode a version-independent connection-bootstrap message. */
export function encodeIpcHandshakeFrame(message: ProtocolHandshake): Buffer {
  const payload = Buffer.from(JSON.stringify(message), "utf8");
  if (payload.length === 0 || payload.length > MAX_IPC_FRAME_BYTES) {
    throw new IpcProtocolError(`IPC handshake payload must be between 1 and ${MAX_IPC_FRAME_BYTES} bytes`);
  }
  const frame = Buffer.allocUnsafe(4 + payload.length);
  frame.writeUInt32BE(payload.length, 0);
  payload.copy(frame, 4);
  return frame;
}

/** Incremental big-endian length-prefixed decoder with a strict per-frame memory bound. */
export class IpcFrameDecoder {
  #buffer = Buffer.alloc(0);
  #expectedLength: number | undefined;

  push(chunk: Buffer): Array<ProtocolEnvelope | ProtocolHandshake> {
    const messages: Array<ProtocolEnvelope | ProtocolHandshake> = [];
    let offset = 0;

    while (offset < chunk.length) {
      const targetLength = this.#expectedLength === undefined
        ? 4
        : 4 + this.#expectedLength;
      const take = Math.min(targetLength - this.#buffer.length, chunk.length - offset);
      this.#buffer = this.#buffer.length === 0
        ? Buffer.from(chunk.subarray(offset, offset + take))
        : Buffer.concat([this.#buffer, chunk.subarray(offset, offset + take)]);
      offset += take;

      if (this.#expectedLength === undefined && this.#buffer.length === 4) {
        const length = this.#buffer.readUInt32BE(0);
        if (length === 0 || length > MAX_IPC_FRAME_BYTES) {
          this.reset();
          throw new IpcProtocolError(`Invalid IPC frame length: ${length}`);
        }
        this.#expectedLength = length;
      }

      if (this.#expectedLength !== undefined && this.#buffer.length === 4 + this.#expectedLength) {
        let value: unknown;
        try {
          value = JSON.parse(UTF8_DECODER.decode(this.#buffer.subarray(4)));
        } catch {
          this.reset();
          throw new IpcProtocolError("IPC frame does not contain valid JSON");
        }
        if (isProtocolWelcome(value) || (typeof value === "object" && value !== null
          && "kind" in value && value.kind === "hello")) {
          messages.push(value as ProtocolHandshake);
        } else if (isEnvelope(value)) {
          messages.push(value);
        } else {
          this.reset();
          throw new IpcProtocolError("IPC frame contains an invalid handshake or unsupported protocol envelope");
        }
        this.#buffer = Buffer.alloc(0);
        this.#expectedLength = undefined;
      }
    }

    return messages;
  }

  reset(): void {
    this.#buffer = Buffer.alloc(0);
    this.#expectedLength = undefined;
  }
}

interface PendingRequest {
  readonly resolve: (ack: AckEnvelope) => void;
  readonly reject: (error: Error) => void;
  readonly timer: NodeJS.Timeout;
  sent: boolean;
}

interface QueuedFrame {
  readonly correlationId: string;
  readonly frame: Buffer;
}

export interface UnixIpcClientOptions {
  readonly socketPath: string;
  readonly connectTimeoutMs?: number;
  readonly maxQueuedMessages?: number;
  readonly maxQueuedBytes?: number;
}

type RequestEnvelope = CommandEnvelope | QueryEnvelope;

/**
 * Persistent Unix-domain-socket client. It never replays commands after disconnect:
 * callers must reconnect and reconcile from an authoritative snapshot before retrying.
 */
export class UnixIpcClient {
  readonly #options: Required<UnixIpcClientOptions>;
  readonly #pending = new Map<string, PendingRequest>();
  readonly #queue: QueuedFrame[] = [];
  readonly #listeners = new Set<(message: ProtocolEnvelope) => void>();
  #socket: Socket | undefined;
  #connectPromise: Promise<void> | undefined;
  #decoder = new IpcFrameDecoder();
  #queuedBytes = 0;
  #closed = false;
  #writing = false;
  #blocked = false;
  #established = false;
  #handshakeNonce: string | undefined;
  #handshakeComplete: (() => void) | undefined;

  constructor(options: UnixIpcClientOptions) {
    if (options.socketPath.trim().length === 0) throw new TypeError("socketPath must be non-empty");
    const connectTimeoutMs = options.connectTimeoutMs ?? DEFAULT_IPC_CONNECT_TIMEOUT_MS;
    const maxQueuedMessages = options.maxQueuedMessages ?? MAX_IPC_QUEUED_MESSAGES;
    const maxQueuedBytes = options.maxQueuedBytes ?? MAX_IPC_QUEUED_BYTES;
    if (!Number.isSafeInteger(connectTimeoutMs) || connectTimeoutMs <= 0) {
      throw new TypeError("connectTimeoutMs must be a positive safe integer");
    }
    if (!Number.isSafeInteger(maxQueuedMessages) || maxQueuedMessages <= 0) {
      throw new TypeError("maxQueuedMessages must be a positive safe integer");
    }
    if (!Number.isSafeInteger(maxQueuedBytes) || maxQueuedBytes < 5) {
      throw new TypeError("maxQueuedBytes must be at least five bytes");
    }
    this.#options = { socketPath: options.socketPath, connectTimeoutMs, maxQueuedMessages, maxQueuedBytes };
  }

  get connected(): boolean {
    return this.#socket !== undefined && !this.#socket.destroyed && this.#established;
  }

  onMessage(listener: (message: ProtocolEnvelope) => void): () => void {
    this.#listeners.add(listener);
    return () => this.#listeners.delete(listener);
  }

  connect(): Promise<void> {
    if (this.#closed) return Promise.reject(new Error("IPC client has been closed"));
    if (this.connected) return Promise.resolve();
    if (this.#connectPromise) return this.#connectPromise;

    this.#connectPromise = new Promise<void>((resolve, reject) => {
      const socket = createConnection({ path: this.#options.socketPath });
      let settled = false;
      const timeout = setTimeout(() => {
        if (settled) return;
        settled = true;
        socket.destroy();
        reject(new Error("IPC connection/handshake deadline elapsed"));
      }, this.#options.connectTimeoutMs);

      const fail = (error: Error) => {
        if (!settled) {
          settled = true;
          clearTimeout(timeout);
          reject(error);
        }
        this.#failConnection(error);
      };

      socket.once("connect", () => {
        if (settled) return;
        socket.setNoDelay(true);
        this.#socket = socket;
        this.#decoder.reset();
        this.#established = false;
        this.#handshakeNonce = randomBytes(24).toString("hex");
        this.#handshakeComplete = () => {
          if (settled) return;
          settled = true;
          clearTimeout(timeout);
          resolve();
          this.#pump();
        };
        socket.on("data", (chunk: Buffer) => this.#receive(chunk));
        socket.on("error", fail);
        socket.on("close", () => fail(new Error("IPC peer disconnected")));
        const hello = {
          kind: "hello" as const,
          minimumVersion: 1,
          maximumVersion: 1,
          nonce: this.#handshakeNonce,
        };
        socket.write(encodeIpcHandshakeFrame(hello));
      });

      socket.once("error", fail);
    }).finally(() => {
      this.#connectPromise = undefined;
    });

    return this.#connectPromise;
  }

  request(envelope: RequestEnvelope, deadlineMs = DEFAULT_IPC_DEADLINE_MS): Promise<AckEnvelope> {
    if (this.#closed) return Promise.reject(new Error("IPC client has been closed"));
    if (!isEnvelope(envelope) || (envelope.kind !== "command" && envelope.kind !== "query")) {
      return Promise.reject(new IpcProtocolError("IPC request must be a valid command or query envelope"));
    }
    if (!Number.isSafeInteger(deadlineMs) || deadlineMs <= 0) {
      return Promise.reject(new TypeError("deadlineMs must be a positive safe integer"));
    }
    if (this.#pending.has(envelope.correlationId)) {
      return Promise.reject(new IpcProtocolError("A request with this correlationId is already pending"));
    }

    let frame: Buffer;
    try {
      frame = encodeIpcFrame(envelope);
    } catch (error) {
      return Promise.reject(error instanceof Error ? error : new Error(String(error)));
    }

    if (this.#pending.size >= this.#options.maxQueuedMessages
      || this.#queuedBytes + frame.length > this.#options.maxQueuedBytes) {
      return Promise.reject(new Error("IPC outbound queue is full"));
    }

    return new Promise<AckEnvelope>((resolve, reject) => {
      const timer = setTimeout(() => {
        const pending = this.#pending.get(envelope.correlationId);
        if (!pending) return;
        this.#pending.delete(envelope.correlationId);
        this.#removeQueued(envelope.correlationId);
        reject(new IpcDeadlineError(pending.sent ? "unknown" : "not-sent"));
      }, deadlineMs);

      this.#pending.set(envelope.correlationId, { resolve, reject, timer, sent: false });
      this.#queue.push({ correlationId: envelope.correlationId, frame });
      this.#queuedBytes += frame.length;
      this.#pump();
      if (!this.connected) {
        void this.connect().catch((error: unknown) => {
          this.#failPending(error instanceof Error ? error : new Error(String(error)));
        });
      }
    });
  }

  async close(): Promise<void> {
    if (this.#closed) return;
    this.#closed = true;
    this.#failPending(new Error("IPC client closed"));
    const socket = this.#socket;
    this.#socket = undefined;
    if (!socket || socket.destroyed) return;
    await new Promise<void>((resolve) => {
      socket.end(() => resolve());
      socket.once("close", () => resolve());
      socket.destroy();
    });
  }

  #pump(): void {
    const socket = this.#socket;
    if (!socket || socket.destroyed || !this.#established || this.#writing || this.#blocked) return;

    while (this.#queue.length > 0) {
      const item = this.#queue.shift();
      if (!item) return;
      const pending = this.#pending.get(item.correlationId);
      if (!pending) {
        this.#queuedBytes -= item.frame.length;
        continue;
      }

      pending.sent = true;
      this.#writing = true;
      const canContinue = socket.write(item.frame, () => {
        if (this.#socket !== socket) return;
        this.#queuedBytes -= item.frame.length;
        this.#writing = false;
        this.#pump();
      });
      if (!canContinue) {
        this.#blocked = true;
        socket.once("drain", () => {
          this.#blocked = false;
          this.#pump();
        });
      }
      return;
    }
  }

  #receive(chunk: Buffer): void {
    try {
      for (const message of this.#decoder.push(chunk)) {
        if ("kind" in message && message.kind === "welcome") {
          if (!isProtocolWelcome(message)
            || message.nonce !== this.#handshakeNonce
            || message.selectedVersion !== 1
            || this.#established) {
            throw new IpcProtocolError("IPC peer supplied an invalid or unexpected handshake welcome");
          }
          this.#established = true;
          this.#handshakeNonce = undefined;
          const complete = this.#handshakeComplete;
          this.#handshakeComplete = undefined;
          complete?.();
          continue;
        }
        if ("kind" in message && message.kind === "hello") {
          throw new IpcProtocolError("IPC server sent a client-only hello message");
        }
        if (!this.#established || !isEnvelope(message)) {
          throw new IpcProtocolError("IPC application traffic arrived before handshake completion");
        }
        if (message.kind === "ack") {
          const pending = this.#pending.get(message.correlationId);
          if (pending) {
            clearTimeout(pending.timer);
            this.#pending.delete(message.correlationId);
            pending.resolve(message);
            continue;
          }
        } else if (message.kind === "error") {
          const pending = this.#pending.get(message.correlationId);
          if (pending) {
            clearTimeout(pending.timer);
            this.#pending.delete(message.correlationId);
            pending.reject(new IpcRemoteError(message));
            continue;
          }
        }
        for (const listener of this.#listeners) listener(message);
      }
    } catch (error) {
      this.#socket?.destroy(error instanceof Error ? error : new Error(String(error)));
    }
  }

  #removeQueued(correlationId: string): void {
    const index = this.#queue.findIndex((item) => item.correlationId === correlationId);
    if (index < 0) return;
    const [item] = this.#queue.splice(index, 1);
    if (item) this.#queuedBytes -= item.frame.length;
  }

  #failPending(error: Error): void {
    for (const pending of this.#pending.values()) {
      clearTimeout(pending.timer);
      pending.reject(error);
    }
    this.#pending.clear();
    this.#queue.length = 0;
    this.#queuedBytes = 0;
    this.#writing = false;
    this.#blocked = false;
  }

  #failConnection(error: Error): void {
    const socket = this.#socket;
    if (!socket) return;
    this.#socket = undefined;
    this.#decoder.reset();
    this.#established = false;
    this.#handshakeNonce = undefined;
    this.#handshakeComplete = undefined;
    this.#failPending(error);
  }
}
