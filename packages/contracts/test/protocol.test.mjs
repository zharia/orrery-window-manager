import assert from "node:assert/strict";
import test from "node:test";
import { isEnvelope, PROTOCOL_VERSION } from "../dist/index.js";

const base = {
  protocolVersion: PROTOCOL_VERSION,
  messageId: "message-001",
  correlationId: "correlation-001",
  sequence: 0,
};

test("accepts command, query, event, error and snapshot envelopes", () => {
  const envelopes = [
    { ...base, kind: "command", command: "context.create", payload: {} },
    { ...base, kind: "query", query: "context.get", payload: { contextId: "ctx-1" } },
    { ...base, kind: "event", event: "context.created", payload: { contextId: "ctx-1" } },
    { ...base, kind: "ack", accepted: true, duplicate: false },
    { ...base, kind: "error", error: { code: "INVALID_ARGUMENT", message: "Invalid input", retryable: false } },
    { ...base, kind: "snapshot", snapshotVersion: 1, payload: { revision: 3 } },
  ];

  for (const envelope of envelopes) assert.equal(isEnvelope(envelope), true, envelope.kind);
});

test("rejects invalid common envelope identity and sequencing", () => {
  assert.equal(isEnvelope({ ...base, messageId: " " , kind: "event", event: "x", payload: null }), false);
  assert.equal(isEnvelope({ ...base, correlationId: "", kind: "event", event: "x", payload: null }), false);
  assert.equal(isEnvelope({ ...base, sequence: -1, kind: "event", event: "x", payload: null }), false);
  assert.equal(isEnvelope({ ...base, sequence: Number.MAX_SAFE_INTEGER + 1, kind: "event", event: "x", payload: null }), false);
  assert.equal(isEnvelope({ ...base, protocolVersion: 2, kind: "event", event: "x", payload: null }), false);
});

test("rejects missing or malformed discriminant-specific fields", () => {
  assert.equal(isEnvelope({ ...base, kind: "command", command: "", payload: {} }), false);
  assert.equal(isEnvelope({ ...base, kind: "query", query: " ", payload: {} }), false);
  assert.equal(isEnvelope({ ...base, kind: "event", event: "context.created" }), false);
  assert.equal(isEnvelope({ ...base, kind: "ack", accepted: true, duplicate: "no" }), false);
  assert.equal(isEnvelope({ ...base, kind: "error", error: { code: "E", message: "x", retryable: "no" } }), false);
  assert.equal(isEnvelope({ ...base, kind: "snapshot", snapshotVersion: 0, payload: {} }), false);
  assert.equal(isEnvelope({ ...base, kind: "unknown" }), false);
  assert.equal(isEnvelope(null), false);
  assert.equal(isEnvelope([]), false);
});
