import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { existsSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import test from "node:test";

import { SceneProjectionCoordinator } from "../../apps/runtime/dist/scene-projection.js";
import { UnixSceneMutationPort } from "../../apps/runtime/dist/scene-projection-ipc.js";
import { WorkspaceRegistry } from "../../apps/runtime/dist/workspaces.js";

const SERVICE = fileURLToPath(new URL("./service.py", import.meta.url));

async function waitForSocket(child, socketPath, stderr) {
  for (let attempt = 0; attempt < 300; attempt += 1) {
    if (existsSync(socketPath)) return;
    if (child.exitCode !== null || child.signalCode !== null) {
      throw new Error(`OpenUSD service exited during startup (${child.exitCode ?? child.signalCode}): ${stderr()}`);
    }
    await new Promise((resolve) => setTimeout(resolve, 20));
  }
  throw new Error(`OpenUSD service socket did not appear: ${stderr()}`);
}

test("Node Workspace coordinator integrates with a supervised OpenUSD Python process", {
  timeout: 30_000,
}, async () => {
  const directory = mkdtempSync(join(tmpdir(), "orrery-openusd-e2e-"));
  const socketPath = join(directory, "scene.sock");
  const stagePath = join(directory, "scene.usda");
  let errorOutput = "";
  const child = spawn(
    process.env.PYTHON ?? "python",
    [SERVICE, "--socket", socketPath, "--stage", stagePath],
    { stdio: ["ignore", "ignore", "pipe"] },
  );
  child.stderr.setEncoding("utf8");
  child.stderr.on("data", (chunk) => { errorOutput += chunk; });

  let port;
  try {
    await waitForSocket(child, socketPath, () => errorOutput);
    port = new UnixSceneMutationPort({ socketPath, deadlineMs: 5_000 });
    const registry = new WorkspaceRegistry();
    const coordinator = new SceneProjectionCoordinator({
      registry,
      port,
      sceneId: "scene-main",
      domainRevision: 0,
      sceneRevision: 0,
    });

    registry.createWorkspace(
      "workspace-a", "presentation-workspace-a", "A", 0,
    );
    registry.createWorkspace(
      "workspace-b", "presentation-workspace-b", "B", 1,
    );
    registry.registerWindow({
      windowId: "window-editor",
      presentationId: "presentation-window-editor",
      workspaceId: "workspace-a",
      contextId: "context-rust",
      surfaceBindingId: "surface-editor",
    }, 2);

    const initial = await coordinator.drain();
    assert.equal(initial.kind, "applied");
    assert.equal(initial.domainRevision, 3);
    assert.equal(initial.sceneRevision, 3);

    const styled = await port.applyMutation({
      mutationId: "mutation-user-presentation",
      expectedRevision: 3,
      layerId: "layer-runtime",
      operation: "upsert-window",
      node: {
        kind: "window",
        windowId: "window-editor",
        workspaceId: "workspace-a",
        contextId: "context-rust",
        presentationId: "presentation-window-editor",
        surfaceBindingId: "surface-editor",
        transform: {
          space: "parent-local",
          matrix: [
            1, 0, 0, 0,
            0, 1, 0, 0,
            0, 0, 1, 0,
            5, 6, 7, 1,
          ],
        },
        visible: false,
      },
    });
    assert.equal(styled.accepted, true);
    assert.equal(styled.revision, 4);

    const reconciled = await coordinator.reconcileFromAuthoritativeSnapshot();
    assert.equal(reconciled.kind, "reconciled");
    assert.equal(reconciled.domainRevision, 3);
    assert.equal(reconciled.sceneRevision, 5);

    let snapshot = await port.getSnapshot();
    let window = snapshot.nodes.find((node) => node.kind === "window");
    assert.equal(window.transform.matrix[12], 5);
    assert.equal(window.transform.matrix[13], 6);
    assert.equal(window.transform.matrix[14], 7);
    assert.equal(window.visible, false);

    const moved = registry.moveWindow("window-editor", "workspace-b", 3);
    assert.equal(moved.accepted, true);
    const moveResult = await coordinator.drain();
    assert.equal(moveResult.kind, "applied");
    assert.equal(moveResult.domainRevision, 4);
    assert.equal(moveResult.sceneRevision, 6);

    snapshot = await port.getSnapshot();
    window = snapshot.nodes.find((node) => node.kind === "window");
    assert.equal(window.workspaceId, "workspace-b");
    assert.equal(window.transform.matrix[12], 5);
    assert.equal(window.transform.matrix[13], 6);
    assert.equal(window.transform.matrix[14], 7);
    assert.equal(window.visible, false);

    registry.unregisterWindow("window-editor", 4);
    registry.removeWorkspace("workspace-a", 5);
    const removed = await coordinator.drain();
    assert.equal(removed.kind, "applied");
    assert.equal(removed.domainRevision, 6);
    assert.equal(removed.sceneRevision, 8);

    snapshot = await port.getSnapshot();
    assert.deepEqual(
      snapshot.nodes.map((node) => node.presentationId),
      ["presentation-workspace-b"],
    );
  } finally {
    if (port) await port.close();
    if (child.exitCode === null && child.signalCode === null) {
      child.kill("SIGTERM");
      await new Promise((resolve) => {
        const timer = setTimeout(() => {
          if (child.exitCode === null && child.signalCode === null) child.kill("SIGKILL");
        }, 2_000);
        child.once("exit", () => {
          clearTimeout(timer);
          resolve();
        });
      });
    }
    rmSync(directory, { recursive: true, force: true });
  }
});
