import assert from "node:assert/strict";
import { randomUUID } from "node:crypto";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createServer } from "node:net";
import test from "node:test";
import {
  encodeIpcFrame,
  encodeIpcHandshakeFrame,
  IpcFrameDecoder,
} from "../dist/ipc.js";
import { UnixSceneMutationPort } from "../dist/scene-projection-ipc.js";

const IDENTITY = [
  1, 0, 0, 0,
  0, 1, 0, 0,
  0, 0, 1, 0,
  0, 0, 0, 1,
];

function snapshotFor(projection, revision) {
  const transform = { space: "parent-local", matrix: IDENTITY };
  return {
    contractVersion: 2,
    sceneId: projection.sceneId,
    revision,
    coordinateConvention: {
      linearUnit: "meters",
      upAxis: "Y",
      matrixConvention: "openusd-gf-row-major-row-vector",
      handedness: "right",
      worldFrame: "orrery-world-v1",
      surfaceFrame: "wayland-surface-local",
      outputFrame: "wayland-output-logical",
      viewportFrame: "presentation-viewport",
      workspaceFrame: "workspace-local",
    },
    layers: [
      { layerId: "layer-workspace", kind: "workspace", ownerId: projection.sceneId, writable: true, persistent: true },
      { layerId: "layer-runtime", kind: "runtime-projection", ownerId: projection.sceneId, writable: false, persistent: false },
      { layerId: "layer-user", kind: "user-override", ownerId: "user-default", writable: true, persistent: true },
      { layerId: "layer-session", kind: "session", ownerId: "session-current", writable: true, persistent: false },
    ],
    frameMappings: [],
    nodes: [
      ...projection.workspaces.map((workspace) => ({
        kind: "workspace",
        workspaceId: workspace.workspaceId,
        presentationId: workspace.presentationId,
        transform,
        defaultView: {
          transform: {
            space: "parent-local",
            matrix: [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 5, 1],
          },
          projection: "perspective",
          focalLengthMm: 50,
          horizontalApertureMm: 36,
          verticalApertureMm: 24,
          clippingRangeMeters: [0.1, 10000],
        },
        visible: true,
      })),
      ...projection.windows.map((window) => ({
        kind: "window",
        windowId: window.windowId,
        workspaceId: window.workspaceId,
        contextId: window.contextId,
        presentationId: window.presentationId,
        surfaceBindingId: window.surfaceBindingId,
        transform,
        visible: true,
      })),
    ],
  };
}

test("Unix scene port uses the shared handshake and correlates mutation and snapshot responses", async () => {
  const directory = mkdtempSync(join(tmpdir(), "orrery-scene-ipc-"));
  const socketPath = join(directory, "scene.sock");
  let serverSequence = 0;
  const server = createServer((socket) => {
    const decoder = new IpcFrameDecoder();
    socket.on("data", (chunk) => {
      for (const message of decoder.push(chunk)) {
        if (message.kind === "hello") {
          socket.write(encodeIpcHandshakeFrame({
            kind: "welcome",
            selectedVersion: 1,
            nonce: message.nonce,
          }));
          continue;
        }
        const ack = {
          protocolVersion: 1,
          messageId: randomUUID(),
          correlationId: message.correlationId,
          sequence: serverSequence++,
          kind: "ack",
          accepted: true,
          duplicate: false,
        };
        socket.write(encodeIpcFrame(ack));
        if (message.kind === "command" && message.command === "scene.apply-mutation") {
          const mutation = message.payload.mutation;
          socket.write(encodeIpcFrame({
            protocolVersion: 1,
            messageId: randomUUID(),
            correlationId: message.correlationId,
            sequence: serverSequence++,
            kind: "event",
            event: "scene.mutation-result",
            payload: {
              accepted: true,
              sceneId: "scene-main",
              previousRevision: mutation.expectedRevision,
              revision: mutation.expectedRevision + 1,
            },
          }));
        } else if (message.kind === "query"
          && message.query === "scene.reconcile-domain-projection") {
          socket.write(encodeIpcFrame({
            protocolVersion: 1,
            messageId: randomUUID(),
            correlationId: message.correlationId,
            sequence: serverSequence++,
            kind: "snapshot",
            snapshotVersion: 2,
            payload: snapshotFor(message.payload.projection, 31),
          }));
        }
      }
    });
  });

  await new Promise((resolve, reject) => {
    server.once("error", reject);
    server.listen(socketPath, resolve);
  });

  const port = new UnixSceneMutationPort({ socketPath });
  try {
    const mutationResult = await port.applyMutation({
      mutationId: "mutation-window-move",
      expectedRevision: 30,
      layerId: "layer-runtime",
      operation: "move-window-workspace",
      presentationId: "presentation-window-1",
      workspaceId: "workspace-2",
    });
    assert.equal(mutationResult.accepted, true);
    assert.equal(mutationResult.previousRevision, 30);
    assert.equal(mutationResult.revision, 31);

    const projection = {
      contractVersion: 1,
      sceneId: "scene-main",
      domainRevision: 8,
      workspaces: [{
        workspaceId: "workspace-1",
        presentationId: "presentation-workspace-1",
      }],
      windows: [{
        windowId: "window-1",
        workspaceId: "workspace-1",
        contextId: "context-python",
        presentationId: "presentation-window-1",
        surfaceBindingId: "surface-binding-1",
      }],
    };
    const snapshot = await port.reconcileDomainProjection(projection);
    assert.equal(snapshot.sceneId, "scene-main");
    assert.equal(snapshot.revision, 31);
    assert.equal(snapshot.nodes[1].contextId, "context-python");
    assert.equal(port.connected, true);
  } finally {
    await port.close();
    await new Promise((resolve) => server.close(resolve));
    rmSync(directory, { recursive: true, force: true });
  }
});
