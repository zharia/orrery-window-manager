import assert from "node:assert/strict";
import test from "node:test";
import {
  decideSceneSessionReservation,
  decideSceneSessionRetirement,
  isSceneSessionEpochRecord,
  isSceneSessionEpochReserveCommandV1,
  isSceneSessionEpochReserveResultV1,
  isSceneSessionEpochRetireCommandV1,
  isSceneSessionEpochRetireResultV1,
  isSceneSessionOpenRequest,
} from "../dist/scene-session.js";

const open = (sessionEpoch, openRequestId = "open-1") => ({
  contractVersion: 1,
  sceneId: "scene.alpha",
  sessionEpoch,
  openRequestId,
});

const record = (highestReservedEpoch, openRequestId = "open-1") => ({
  recordVersion: 2,
  sceneId: "scene.alpha",
  highestReservedEpoch,
  openRequestId,
  state: "reserved",
});

test("validates open requests and durable epoch records", () => {
  assert.equal(isSceneSessionOpenRequest(open(1)), true);
  assert.equal(isSceneSessionEpochRecord(record(1)), true);
  assert.equal(isSceneSessionOpenRequest(open(0)), false);
  assert.equal(isSceneSessionOpenRequest(open(Number.MAX_SAFE_INTEGER + 1)), false);
  assert.equal(isSceneSessionOpenRequest(open(1, " bad-id")), false);
});

test("reserves a first epoch and advances monotonically", () => {
  assert.equal(decideSceneSessionReservation(undefined, open(1)), "reserve");
  assert.equal(decideSceneSessionReservation(record(1), open(2, "open-2")), "reserve");
});

test("same epoch and same open request is an idempotent retry", () => {
  assert.equal(decideSceneSessionReservation(record(7, "retry-token"), open(7, "retry-token")), "duplicate");
});

test("same epoch with a different logical open is a conflict", () => {
  assert.equal(decideSceneSessionReservation(record(7, "first-token"), open(7, "second-token")), "epoch-conflict");
});

test("lower epochs are stale even after the prior session has closed", () => {
  assert.equal(decideSceneSessionReservation(record(8), open(7)), "stale-epoch");
});

test("a retired epoch cannot be reopened with its previous request identity", () => {
  const retired = { ...record(7, "retry-token"), state: "retired" };
  assert.equal(decideSceneSessionReservation(retired, open(7, "retry-token")), "retired-epoch");
  assert.equal(decideSceneSessionReservation(retired, open(8, "open-8")), "reserve");
});

test("retirement is exact-epoch fenced and idempotent", () => {
  const reserved = record(8, "open-8");
  const retired = { ...reserved, state: "retired" };
  assert.equal(decideSceneSessionRetirement(reserved, "scene.alpha", 8), "retire");
  assert.equal(decideSceneSessionRetirement(retired, "scene.alpha", 8), "already-retired");
  assert.equal(decideSceneSessionRetirement(reserved, "scene.alpha", 7), "stale-epoch");
  assert.equal(decideSceneSessionRetirement(reserved, "scene.alpha", 9), "epoch-not-reserved");
  assert.equal(decideSceneSessionRetirement(undefined, "scene.alpha", 8), "epoch-not-reserved");
});

test("records from another scene cannot be used as the current watermark", () => {
  assert.equal(decideSceneSessionReservation({ ...record(3), sceneId: "scene.beta" }, open(4)), "epoch-conflict");
});

test("validates Node-owned Hyrx reservation and retirement service contracts", () => {
  const reserveCommand = {
    messageType: "scene.session.epoch.reserve",
    contractVersion: 1,
    request: open(3, "open-three"),
  };
  const reserveResult = {
    messageType: "scene.session.epoch.reserve.result",
    contractVersion: 1,
    outcome: "reserve",
    record: record(3, "open-three"),
  };
  const retireCommand = {
    messageType: "scene.session.epoch.retire",
    contractVersion: 1,
    sceneId: "scene.alpha",
    sessionEpoch: 3,
  };
  const retireResult = {
    messageType: "scene.session.epoch.retire.result",
    contractVersion: 1,
    outcome: "retire",
    record: { ...record(3, "open-three"), state: "retired" },
  };

  assert.equal(isSceneSessionEpochReserveCommandV1(reserveCommand), true);
  assert.equal(isSceneSessionEpochReserveCommandV1({
    ...reserveCommand,
    request: { ...reserveCommand.request, contractVersion: 99 },
  }), false);
  assert.equal(isSceneSessionEpochReserveResultV1(reserveResult), true);
  assert.equal(isSceneSessionEpochRetireCommandV1(retireCommand), true);
  assert.equal(isSceneSessionEpochRetireCommandV1({ ...retireCommand, sessionEpoch: 0 }), false);
  assert.equal(isSceneSessionEpochRetireResultV1(retireResult), true);
});

test("validates versioned session-control v3 opens and closes", async () => {
  const {
    isSceneSessionOpenControlV3,
    isSceneSessionCloseControlV3,
  } = await import("../dist/scene-session.js");

  const openControl = {
    messageType: "spatial.scene.open",
    protocolVersion: 3,
    sceneId: "scene.alpha",
    sessionEpoch: 2,
    openRequestId: "open-stable-2",
  };
  const closeControl = {
    messageType: "spatial.scene.close",
    protocolVersion: 3,
    sceneId: "scene.alpha",
    sessionEpoch: 2,
  };

  assert.equal(isSceneSessionOpenControlV3(openControl), true);
  assert.equal(isSceneSessionOpenControlV3({ ...openControl, openRequestId: undefined }), false);
  assert.equal(isSceneSessionOpenControlV3({ ...openControl, protocolVersion: 2 }), false);
  assert.equal(isSceneSessionCloseControlV3(closeControl), true);
  assert.equal(isSceneSessionCloseControlV3({ ...closeControl, openRequestId: "unexpected" }), false);
});
