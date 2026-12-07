import { randomUUID } from "node:crypto";
import {
  type CommandEnvelope,
  type ProtocolEnvelope,
  type QueryEnvelope,
  type SceneDomainProjection,
  type SceneMutation,
} from "@orrery/contracts";
import { IpcProtocolError, UnixIpcClient } from "./ipc.js";
import type { SceneMutationPort } from "./scene-projection.js";

interface PendingSceneResponse {
  readonly kind: "event" | "snapshot";
  readonly resolve: (payload: unknown) => void;
  readonly reject: (error: Error) => void;
  readonly timer: NodeJS.Timeout;
}

/**
 * Evaluation IPC adapter for the isolated OpenUSD scene process.
 *
 * It reuses ORRERY's framed Unix-socket protocol and never retries a command
 * after a disconnect or ambiguous response deadline.
 */
export class UnixSceneMutationPort implements SceneMutationPort {
  readonly #client: UnixIpcClient;
  readonly #deadlineMs: number;
  readonly #responses = new Map<string, PendingSceneResponse>();
  readonly #unsubscribe: () => void;
  #sequence = 0;
  #closed = false;

  constructor(options: {
    socketPath: string;
    deadlineMs?: number;
  }) {
    this.#deadlineMs = options.deadlineMs ?? 5_000;
    if (!Number.isSafeInteger(this.#deadlineMs) || this.#deadlineMs <= 0) {
      throw new TypeError("deadlineMs must be a positive safe integer");
    }
    this.#client = new UnixIpcClient({ socketPath: options.socketPath });
    this.#unsubscribe = this.#client.onMessage((message) => this.#receive(message));
  }

  get connected(): boolean {
    return this.#client.connected;
  }

  applyMutation(mutation: SceneMutation): Promise<unknown> {
    return this.#request(
      "command",
      "scene.apply-mutation",
      { mutation },
      "event",
    );
  }

  reconcileDomainProjection(projection: SceneDomainProjection): Promise<unknown> {
    return this.#request(
      "query",
      "scene.reconcile-domain-projection",
      { projection },
      "snapshot",
    );
  }

  getSnapshot(): Promise<unknown> {
    return this.#request("query", "scene.get-snapshot", {}, "snapshot");
  }

  async close(): Promise<void> {
    if (this.#closed) return;
    this.#closed = true;
    this.#unsubscribe();
    for (const [correlationId, pending] of this.#responses) {
      clearTimeout(pending.timer);
      pending.reject(new Error("Scene IPC port closed"));
      this.#responses.delete(correlationId);
    }
    await this.#client.close();
  }

  async #request(
    kind: "command" | "query",
    name: string,
    payload: unknown,
    responseKind: "event" | "snapshot",
  ): Promise<unknown> {
    if (this.#closed) throw new Error("Scene IPC port has been closed");
    if (!Number.isSafeInteger(this.#sequence) || this.#sequence < 0) {
      throw new IpcProtocolError("Scene IPC sequence exhausted");
    }

    const messageId = randomUUID();
    const correlationId = randomUUID();
    const response = new Promise<unknown>((resolve, reject) => {
      const timer = setTimeout(() => {
        this.#responses.delete(correlationId);
        reject(new Error("Scene IPC response deadline elapsed; execution status is unknown"));
      }, this.#deadlineMs);
      this.#responses.set(correlationId, {
        kind: responseKind,
        resolve,
        reject,
        timer,
      });
    });

    const base = {
      protocolVersion: 1 as const,
      messageId,
      correlationId,
      sequence: this.#sequence,
      payload,
    };
    this.#sequence += 1;
    const envelope: CommandEnvelope | QueryEnvelope = kind === "command"
      ? { ...base, kind, command: name }
      : { ...base, kind, query: name };

    try {
      const acknowledgement = await this.#client.request(envelope, this.#deadlineMs);
      if (!acknowledgement.accepted) {
        throw new IpcProtocolError("Scene IPC peer did not accept the request");
      }
    } catch (error) {
      const pending = this.#responses.get(correlationId);
      if (pending) {
        clearTimeout(pending.timer);
        this.#responses.delete(correlationId);
        pending.reject(error instanceof Error ? error : new Error(String(error)));
      }
      throw error;
    }

    return response;
  }

  #receive(message: ProtocolEnvelope): void {
    if (message.kind !== "event" && message.kind !== "snapshot") return;
    const pending = this.#responses.get(message.correlationId);
    if (!pending) return;

    if (pending.kind === "event" && message.kind === "event"
      && message.event === "scene.mutation-result") {
      this.#settle(message.correlationId, pending, message.payload);
      return;
    }
    if (pending.kind === "snapshot" && message.kind === "snapshot"
      && message.snapshotVersion === 1) {
      this.#settle(message.correlationId, pending, message.payload);
      return;
    }

    this.#settle(
      message.correlationId,
      pending,
      undefined,
      new IpcProtocolError("Scene IPC peer returned an unexpected response envelope"),
    );
  }

  #settle(
    correlationId: string,
    pending: PendingSceneResponse,
    payload: unknown,
    error?: Error,
  ): void {
    if (this.#responses.get(correlationId) !== pending) return;
    clearTimeout(pending.timer);
    this.#responses.delete(correlationId);
    if (error) pending.reject(error);
    else pending.resolve(payload);
  }
}
