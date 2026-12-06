import test from "node:test";
import assert from "node:assert/strict";
import { isSemanticRecordEnvelope } from "../dist/semantic-records.js";

test("accepts a structurally valid semantic object record", () => {
  assert.equal(isSemanticRecordEnvelope({
    recordType: "object",
    recordId: "record:context:01",
    ontologyVersion: "1.0.0",
    termId: "orrery:entity/context",
    properties: { identity: "context-01" },
  }), true);
});

test("accepts a structurally valid semantic relationship record", () => {
  assert.equal(isSemanticRecordEnvelope({
    recordType: "relationship",
    recordId: "record:edge:01",
    ontologyVersion: "1.0.0",
    relationshipId: "orrery:relation/contains-application-instance",
    domain: { recordId: "record:context:01", termId: "orrery:entity/context" },
    range: { recordId: "record:app:01", termId: "orrery:entity/application-instance" },
  }), true);
});

test("accepts a syntactically valid but unregistered object term without claiming registry resolution", () => {
  const candidate = {
    recordType: "object",
    recordId: "record:future:01",
    ontologyVersion: "1.0.0",
    termId: "orrery:entity/not-yet-registered",
    properties: {},
  };
  assert.equal(isSemanticRecordEnvelope(candidate), true);
  if (isSemanticRecordEnvelope(candidate)) {
    assert.equal(candidate.termId, "orrery:entity/not-yet-registered");
  }
});

test("rejects an object record using a relationship term as its object type", () => {
  assert.equal(isSemanticRecordEnvelope({
    recordType: "object",
    recordId: "record:invalid:01",
    ontologyVersion: "1.0.0",
    termId: "orrery:relation/owns-window",
    properties: {},
  }), false);
});

test("rejects a relationship record with an invalid endpoint reference", () => {
  assert.equal(isSemanticRecordEnvelope({
    recordType: "relationship",
    recordId: "record:edge:02",
    ontologyVersion: "1.0.0",
    relationshipId: "orrery:relation/owns-window",
    domain: { recordId: "record:app:01", termId: "orrery:relation/owns-window" },
    range: { recordId: "record:window:01", termId: "orrery:entity/window" },
  }), false);
});

test("rejects malformed record envelopes", () => {
  assert.equal(isSemanticRecordEnvelope(null), false);
  assert.equal(isSemanticRecordEnvelope([]), false);
  assert.equal(isSemanticRecordEnvelope({
    recordType: "object",
    recordId: " ",
    ontologyVersion: "1.0.0",
    termId: "orrery:entity/context",
    properties: {},
  }), false);
  assert.equal(isSemanticRecordEnvelope({
    recordType: "object",
    recordId: "record:context:01",
    ontologyVersion: "1.x.0",
    termId: "orrery:entity/context",
    properties: {},
  }), false);
});
