import assert from "node:assert/strict";
import test from "node:test";
import { Runtime } from "../dist/runtime.js";
import { parseLogLevel } from "../dist/logger.js";

const silentLogger = { log() {} };

function service(name, calls, { startError, stopError } = {}) {
  return {
    name,
    async start() {
      calls.push(`start:${name}`);
      if (startError) throw startError;
    },
    async stop() {
      calls.push(`stop:${name}`);
      if (stopError) throw stopError;
    },
  };
}

test("starts services in order and stops them in reverse order", async () => {
  const calls = [];
  const runtime = new Runtime({
    logger: silentLogger,
    services: [service("one", calls), service("two", calls)],
  });

  await runtime.start();
  await runtime.start();
  assert.equal(runtime.state, "running");
  await runtime.stop();
  await runtime.stop();

  assert.deepEqual(calls, ["start:one", "start:two", "stop:two", "stop:one"]);
  assert.equal(runtime.state, "stopped");
});

test("serialises concurrent lifecycle requests", async () => {
  const calls = [];
  const runtime = new Runtime({ logger: silentLogger, services: [service("one", calls)] });

  await Promise.all([runtime.start(), runtime.start(), runtime.start()]);
  assert.deepEqual(calls, ["start:one"]);
  await Promise.all([runtime.stop(), runtime.stop()]);
  assert.deepEqual(calls, ["start:one", "stop:one"]);
});

test("rolls back attempted services in reverse order after startup failure", async () => {
  const calls = [];
  const startupFailure = new Error("second service failed");
  const runtime = new Runtime({
    logger: silentLogger,
    services: [
      service("one", calls),
      service("two", calls, { startError: startupFailure }),
      service("three", calls),
    ],
  });

  await assert.rejects(runtime.start(), (error) => error === startupFailure);
  assert.deepEqual(calls, ["start:one", "start:two", "stop:two", "stop:one"]);
  assert.equal(runtime.state, "stopped");
});

test("retains failed rollback services for a later cleanup attempt", async () => {
  const calls = [];
  const cleanupFailure = new Error("cleanup failed");
  let failFirstStop = true;
  const failingCleanup = {
    name: "one",
    async start() { calls.push("start:one"); },
    async stop() {
      calls.push("stop:one");
      if (failFirstStop) {
        failFirstStop = false;
        throw cleanupFailure;
      }
    },
  };
  const runtime = new Runtime({
    logger: silentLogger,
    services: [
      failingCleanup,
      service("two", calls, { startError: new Error("startup failed") }),
    ],
  });

  await assert.rejects(runtime.start(), AggregateError);
  assert.equal(runtime.state, "failed");
  await runtime.stop();
  assert.equal(runtime.state, "stopped");
  assert.deepEqual(calls, ["start:one", "start:two", "stop:two", "stop:one", "stop:one"]);
});

test("attempts every service during shutdown and reports failures", async () => {
  const calls = [];
  let failFirstStop = true;
  const first = {
    name: "one",
    async start() { calls.push("start:one"); },
    async stop() {
      calls.push("stop:one");
      if (failFirstStop) {
        failFirstStop = false;
        throw new Error("one did not stop");
      }
    },
  };
  const runtime = new Runtime({
    logger: silentLogger,
    services: [first, service("two", calls)],
  });

  await runtime.start();
  await assert.rejects(runtime.stop(), AggregateError);
  assert.deepEqual(calls, ["start:one", "start:two", "stop:two", "stop:one"]);
  assert.equal(runtime.state, "failed");

  await runtime.stop();
  assert.deepEqual(calls, ["start:one", "start:two", "stop:two", "stop:one", "stop:one"]);
  assert.equal(runtime.state, "stopped");
});

test("rejects duplicate and empty service names", () => {
  assert.throws(
    () => new Runtime({ logger: silentLogger, services: [service("same", []), service("same", [])] }),
    /must be unique/,
  );
  assert.throws(
    () => new Runtime({ logger: silentLogger, services: [service(" ", [])] }),
    /must be non-empty/,
  );
});

test("accepts only the supported runtime log levels", () => {
  assert.equal(parseLogLevel(undefined), "info");
  for (const level of ["debug", "info", "warn", "error"]) {
    assert.equal(parseLogLevel(level), level);
  }
  assert.throws(() => parseLogLevel("trace"), /Invalid ORRERY_LOG_LEVEL/);
});

test("reports immutable health and supports a clean restart", async () => {
  const calls = [];
  const runtime = new Runtime({ logger: silentLogger, services: [service("one", calls)] });

  assert.deepEqual(runtime.health, {
    state: "stopped",
    serviceCount: 1,
    activeServices: [],
    pendingCleanupServices: [],
  });
  await runtime.start();
  assert.deepEqual(runtime.health, {
    state: "running",
    serviceCount: 1,
    activeServices: ["one"],
    pendingCleanupServices: [],
  });
  assert.equal(Object.isFrozen(runtime.health), true);
  assert.equal(Object.isFrozen(runtime.health.activeServices), true);

  await runtime.stop();
  await runtime.start();
  await runtime.stop();
  assert.deepEqual(calls, ["start:one", "stop:one", "start:one", "stop:one"]);
});
