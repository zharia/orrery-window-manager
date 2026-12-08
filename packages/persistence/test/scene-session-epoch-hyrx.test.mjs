import assert from "node:assert/strict";
import test from "node:test";
import {
  InMemorySceneSessionEpochRepository,
  SceneSessionEpochService,
} from "../dist/scene-session-epoch.js";
import { SceneSessionEpochHyrxBinding } from "../dist/scene-session-epoch-hyrx.js";

class FakeHyrxEndpoint {
  handlers = new Map();
  unregisterCalls = [];
  failRegistrationFor;
  failUnregisterFor;

  async registerRequestHandler(messageType, handler) {
    if (this.failRegistrationFor === messageType) {
      throw new Error(`registration failed: ${messageType}`);
    }
    if (this.handlers.has(messageType)) throw new Error(`duplicate route: ${messageType}`);
    this.handlers.set(messageType, handler);
    return async () => {
      this.unregisterCalls.push(messageType);
      if (this.failUnregisterFor === messageType) {
        throw new Error(`unregistration failed: ${messageType}`);
      }
      this.handlers.delete(messageType);
    };
  }
}

const createBinding = (endpoint) => new SceneSessionEpochHyrxBinding(
  endpoint,
  new SceneSessionEpochService(new InMemorySceneSessionEpochRepository()),
);

test("registers both epoch routes and dispatches validated reserve/retire commands", async () => {
  const endpoint = new FakeHyrxEndpoint();
  const binding = createBinding(endpoint);

  await binding.start();
  await binding.start();
  assert.deepEqual([...endpoint.handlers.keys()], [
    "scene.session.epoch.reserve",
    "scene.session.epoch.retire",
  ]);

  const reserve = await endpoint.handlers.get("scene.session.epoch.reserve")({
    messageType: "scene.session.epoch.reserve",
    contractVersion: 1,
    request: {
      contractVersion: 1,
      sceneId: "scene.alpha",
      sessionEpoch: 1,
      openRequestId: "open-one",
    },
  });
  assert.equal(reserve.outcome, "reserve");

  const retire = await endpoint.handlers.get("scene.session.epoch.retire")({
    messageType: "scene.session.epoch.retire",
    contractVersion: 1,
    sceneId: "scene.alpha",
    sessionEpoch: 1,
  });
  assert.equal(retire.outcome, "retire");

  await assert.rejects(
    endpoint.handlers.get("scene.session.epoch.reserve")({ messageType: "invalid" }),
    TypeError,
  );
  await binding.stop();
  assert.equal(endpoint.handlers.size, 0);
});

test("rolls back the first route when second-route registration fails", async () => {
  const endpoint = new FakeHyrxEndpoint();
  endpoint.failRegistrationFor = "scene.session.epoch.retire";
  const binding = createBinding(endpoint);

  await assert.rejects(binding.start(), /registration failed/);
  assert.equal(endpoint.handlers.size, 0);
  assert.deepEqual(endpoint.unregisterCalls, ["scene.session.epoch.reserve"]);
  await binding.stop();
});

test("startup rollback preserves failed unregister for a later stop retry", async () => {
  const endpoint = new FakeHyrxEndpoint();
  endpoint.failRegistrationFor = "scene.session.epoch.retire";
  endpoint.failUnregisterFor = "scene.session.epoch.reserve";
  const binding = createBinding(endpoint);

  await assert.rejects(binding.start(), AggregateError);
  assert.equal(endpoint.handlers.has("scene.session.epoch.reserve"), true);

  endpoint.failUnregisterFor = undefined;
  await binding.stop();
  assert.equal(endpoint.handlers.size, 0);
});

test("stop attempts both routes and retains only failed unregisters", async () => {
  const endpoint = new FakeHyrxEndpoint();
  const binding = createBinding(endpoint);
  await binding.start();

  endpoint.failUnregisterFor = "scene.session.epoch.retire";
  await assert.rejects(binding.stop(), AggregateError);
  assert.deepEqual(endpoint.unregisterCalls, [
    "scene.session.epoch.retire",
    "scene.session.epoch.reserve",
  ]);
  assert.deepEqual([...endpoint.handlers.keys()], ["scene.session.epoch.retire"]);

  endpoint.failUnregisterFor = undefined;
  await binding.stop();
  assert.equal(endpoint.handlers.size, 0);
});
