import test from "node:test";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdtemp, mkdir, readFile, rm, symlink, writeFile, stat } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { resolveVerifiedVolumeAsset } from "../dist/index.js";

const payload = Buffer.from("ORRERY VDB placeholder bytes\n");
const sha = createHash("sha256").update(payload).digest("hex");
const descriptor = (assetUri = "volumes/cloud.vdb", digest = sha) => ({
  contractVersion: 1,
  sceneId: "scene-main",
  sceneRevision: 3,
  volumeEntityId: "cloud",
  assetUri,
  assetSha256: digest,
  gridName: "density",
  fieldType: "float",
  semantic: "density",
  gridClass: "fog-volume",
  boundsWorldMeters: { min: [0, 0, 0], max: [1, 1, 1] },
  indexToWorld: [1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1],
  voxelSizeMeters: 1,
});
async function fixture(t) {
  const root = await mkdtemp(join(tmpdir(), "orrery-resolver-test-"));
  const assets = join(root, "assets");
  const staging = join(root, "staging");
  await mkdir(join(assets, "volumes"), { recursive: true });
  await writeFile(join(assets, "volumes/cloud.vdb"), payload);
  t.after(() => rm(root, { recursive: true, force: true }));
  return { root, assets, staging };
}
const options = (f, maxBytes = 4096) => ({ assetRoot: f.assets, stagingRoot: f.staging, maxBytes });

test("streams, verifies digest, and returns an owned staging artifact", async t => {
  const f = await fixture(t);
  const resolved = await resolveVerifiedVolumeAsset(descriptor(), options(f));
  assert.equal(resolved.bytes, payload.length);
  assert.equal(resolved.sha256, sha);
  assert.deepEqual(await readFile(resolved.path), payload);
  await resolved.dispose();
  await assert.rejects(stat(resolved.path));
});

test("rejects encoded traversal and absolute paths before filesystem access", async t => {
  const f = await fixture(t);
  for (const uri of ["../outside.vdb", "%2e%2e/outside.vdb", "volumes%2f..%2fsecret", "/etc/passwd", "file:///tmp/a", "volumes\\cloud.vdb"]) {
    await assert.rejects(resolveVerifiedVolumeAsset(descriptor(uri), options(f)), e => e.code === "invalid-asset-uri");
  }
});

test("rejects assets escaping the root through a symlink", async t => {
  const f = await fixture(t);
  const outside = join(f.root, "outside.vdb");
  await writeFile(outside, payload);
  await symlink(outside, join(f.assets, "escape.vdb"));
  await assert.rejects(resolveVerifiedVolumeAsset(descriptor("escape.vdb"), options(f)), e => e.code === "asset-outside-root");
});

test("enforces byte limits and digest", async t => {
  const f = await fixture(t);
  await assert.rejects(resolveVerifiedVolumeAsset(descriptor(), options(f, 4)), e => e.code === "asset-size-limit");
  await assert.rejects(resolveVerifiedVolumeAsset(descriptor("volumes/cloud.vdb", "0".repeat(64)), options(f)), e => e.code === "asset-digest-mismatch");
});

test("honours cancellation", async t => {
  const f = await fixture(t);
  const controller = new AbortController();
  controller.abort();
  await assert.rejects(resolveVerifiedVolumeAsset(descriptor(), { ...options(f), signal: controller.signal }), e => e.code === "aborted");
});
