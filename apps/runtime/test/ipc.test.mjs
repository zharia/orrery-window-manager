import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createServer } from "node:net";
import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
import {
  IpcDeadlineError,
  IpcFrameDecoder,
  IpcProtocolError,
  IpcRemoteError,
  UnixIpcClient,
  encodeIpcFrame,
  encodeIpcHandshakeFrame,
} from "../dist/ipc.js";

const base = {
  protocolVersion: 1,
  messageId: "message-001",
  correlationId: "correlation-001",
  sequence: 1,
};
const command = (correlationId = base.correlationId) => ({
  ...base,
  correlationId,
  kind: "command",
  command: "compositor.window.focus",
  payload: { windowId: "window-1" },
});
const ack = (correlationId = base.correlationId) => ({
  ...base,
  correlationId,
  kind: "ack",
  accepted: true,
  duplicate: false,
});

async function withSocketPath(run) {
  const directory = await mkdtemp(join(tmpdir(), "orrery-ipc-"));
  const socketPath = join(directory, "runtime.sock");
  try {
    await run(socketPath);
  } finally {
    await rm(directory, { recursive: true, force: true });
  }
}

function encodeControlFrame(message) {
  const payload = Buffer.from(JSON.stringify(message), "utf8");
  const frame = Buffer.allocUnsafe(4 + payload.length);
  frame.writeUInt32BE(payload.length, 0);
  payload.copy(frame, 4);
  return frame;
}

function listen(socketPath, onFrame, onHandshake) {
  let buffered = Buffer.alloc(0);
  const server = createServer((socket) => {
    socket.on("data", (chunk) => {
      buffered = Buffer.concat([buffered, chunk]);
      while (buffered.length >= 4) {
        const length = buffered.readUInt32BE(0);
        if (buffered.length < length + 4) break;
        const message = JSON.parse(buffered.toString("utf8", 4, length + 4));
        buffered = buffered.subarray(length + 4);
        if (message.kind === "hello") {
          if (onHandshake) onHandshake(message, socket);
          else socket.write(encodeControlFrame({
            kind: "welcome",
            selectedVersion: 1,
            nonce: message.nonce,
          }));
          continue;
        }
        onFrame(message, socket);
      }
    });
  });
  return new Promise((resolve, reject) => {
    server.once("error", reject);
    server.listen(socketPath, () => resolve(server));
  });
}

test("encodes and incrementally decodes partial and coalesced frames", () => {
  const first = encodeIpcFrame(command("corr-1"));
  const second = encodeIpcFrame(ack("corr-2"));
  const decoder = new IpcFrameDecoder();
  assert.deepEqual(decoder.push(first.subarray(0, 2)), []);
  assert.deepEqual(decoder.push(first.subarray(2, 9)), []);
  assert.deepEqual(decoder.push(Buffer.concat([first.subarray(9), second])), [
    command("corr-1"),
    ack("corr-2"),
  ]);
});

test("rejects oversized, empty, malformed and unsupported frames", () => {
  const decoder = new IpcFrameDecoder();
  const empty = Buffer.alloc(4);
  assert.throws(() => decoder.push(empty), IpcProtocolError);

  const oversized = Buffer.alloc(4);
  oversized.writeUInt32BE(1_048_577);
  assert.throws(() => decoder.push(oversized), IpcProtocolError);

  const malformed = Buffer.from([0, 0, 0, 1, 0xff]);
  assert.throws(() => decoder.push(malformed), IpcProtocolError);

  const invalidUtf8 = Buffer.from([0, 0, 0, 1, 0xff]);
  assert.throws(() => decoder.push(invalidUtf8), IpcProtocolError);

  const invalid = Buffer.from(JSON.stringify({ kind: "command" }));
  const invalidFrame = Buffer.alloc(4 + invalid.length);
  invalidFrame.writeUInt32BE(invalid.length);
  invalid.copy(invalidFrame, 4);
  assert.throws(() => decoder.push(invalidFrame), IpcProtocolError);
});

test("validates envelopes before encoding", () => {
  assert.throws(() => encodeIpcFrame({ kind: "command" }), IpcProtocolError);
});


test("completes nonce-bound handshake before sending queued application requests", async () => {
  await withSocketPath(async (socketPath) => {
    let handshake;
    let receivedCommand = false;
    const server = await listen(socketPath, (message, socket) => {
      receivedCommand = true;
      socket.write(encodeIpcFrame(ack(message.correlationId)));
    }, (message, socket) => {
      handshake = message;
      assert.equal(message.kind, "hello");
      assert.equal(message.minimumVersion, 1);
      assert.equal(message.maximumVersion, 1);
      assert.equal(typeof message.nonce, "string");
      setTimeout(() => socket.write(encodeControlFrame({
        kind: "welcome",
        selectedVersion: 1,
        nonce: message.nonce,
      })), 30);
    });
    const client = new UnixIpcClient({ socketPath });
    try {
      const pending = client.request(command("corr-handshake"));
      await new Promise((resolve) => setTimeout(resolve, 10));
      assert.ok(handshake);
      assert.equal(receivedCommand, false);
      const result = await pending;
      assert.equal(result.kind, "ack");
      assert.equal(receivedCommand, true);
    } finally {
      await client.close();
      await new Promise((resolve) => server.close(resolve));
    }
  });
});

test("connects on demand and resolves requests only after correlated acknowledgement", async () => {
  await withSocketPath(async (socketPath) => {
    const server = await listen(socketPath, (message, socket) => {
      socket.write(encodeIpcFrame(ack(message.correlationId)));
    });
    const client = new UnixIpcClient({ socketPath });
    try {
      const result = await client.request(command());
      assert.equal(result.kind, "ack");
      assert.equal(result.accepted, true);
      assert.equal(client.connected, true);
    } finally {
      await client.close();
      await new Promise((resolve) => server.close(resolve));
    }
  });
});

test("maps correlated remote errors without treating them as transport failures", async () => {
  await withSocketPath(async (socketPath) => {
    const server = await listen(socketPath, (message, socket) => {
      socket.write(encodeIpcFrame({
        ...base,
        correlationId: message.correlationId,
        kind: "error",
        error: { code: "FOCUS_DENIED", message: "Focus denied", retryable: false },
      }));
    });
    const client = new UnixIpcClient({ socketPath });
    try {
      await assert.rejects(client.request(command()), (error) => {
        assert.ok(error instanceof IpcRemoteError);
        assert.equal(error.code, "FOCUS_DENIED");
        assert.equal(error.retryable, false);
        return true;
      });
      assert.equal(client.connected, true);
    } finally {
      await client.close();
      await new Promise((resolve) => server.close(resolve));
    }
  });
});

test("reports unknown execution status when a transmitted request times out", async () => {
  await withSocketPath(async (socketPath) => {
    const server = await listen(socketPath, () => {});
    const client = new UnixIpcClient({ socketPath });
    try {
      await assert.rejects(client.request(command(), 30), (error) => {
        assert.ok(error instanceof IpcDeadlineError);
        assert.equal(error.executionStatus, "unknown");
        return true;
      });
    } finally {
      await client.close();
      await new Promise((resolve) => server.close(resolve));
    }
  });
});

test("bounds outstanding requests instead of allowing an unbounded queue", async () => {
  await withSocketPath(async (socketPath) => {
    const server = await listen(socketPath, () => {});
    const client = new UnixIpcClient({ socketPath, maxQueuedMessages: 1 });
    try {
      const first = client.request(command("corr-first"), 100);
      await assert.rejects(client.request(command("corr-second")), /queue is full/);
      await assert.rejects(first, IpcDeadlineError);
    } finally {
      await client.close();
      await new Promise((resolve) => server.close(resolve));
    }
  });
});

test("does not replay in-flight commands after a peer disconnect", async () => {
  await withSocketPath(async (socketPath) => {
    let received = 0;
    let serverSocket;
    let server = await listen(socketPath, () => { received += 1; });
    server.on("connection", (socket) => { serverSocket = socket; });
    const client = new UnixIpcClient({ socketPath });
    try {
      const pending = client.request(command("corr-before-disconnect"), 2_000);
      await new Promise((resolve) => setTimeout(resolve, 20));
      serverSocket?.destroy();
      await assert.rejects(pending, /disconnected/);
      await new Promise((resolve) => server.close(resolve));
      assert.equal(received, 1);

      server = await listen(socketPath, (message, socket) => {
        socket.write(encodeIpcFrame(ack(message.correlationId)));
      });
      const result = await client.request(command("corr-after-reconnect"));
      assert.equal(result.correlationId, "corr-after-reconnect");
      assert.equal(received, 1);
    } finally {
      await client.close();
      await new Promise((resolve) => server.close(resolve));
    }
  });
});

test("uses shared version-independent handshake wire fixtures", async () => {
  const fixtureUrl = new URL("../../../packages/contracts/test/fixtures/ipc-handshake-v1.jsonl", import.meta.url);
  const lines = (await readFile(fixtureUrl, "utf8")).trim().split(/\r?\n/);
  const decoder = new IpcFrameDecoder();
  assert.equal(lines.length, 2);
  for (const line of lines) {
    const message = JSON.parse(line);
    const frame = encodeIpcHandshakeFrame(message);
    assert.equal(frame.readUInt32BE(0), Buffer.byteLength(line));
    assert.equal(frame.subarray(4).toString("utf8"), JSON.stringify(message));
    assert.deepEqual(decoder.push(frame), [message]);
  }
});

test("uses the shared protocol-v1 golden fixtures byte-for-byte", async () => {
  const fixtureUrl = new URL("../../../packages/contracts/test/fixtures/ipc-v1.jsonl", import.meta.url);
  const lines = (await readFile(fixtureUrl, "utf8")).trim().split(/\r?\n/);
  const decoder = new IpcFrameDecoder();

  assert.equal(lines.length, 6);
  for (const line of lines) {
    const envelope = JSON.parse(line);
    const frame = encodeIpcFrame(envelope);
    assert.equal(frame.readUInt32BE(0), Buffer.byteLength(line));
    assert.equal(frame.subarray(4).toString("utf8"), JSON.stringify(envelope));
    assert.deepEqual(decoder.push(frame), [envelope]);
  }
});
