import test from "node:test";
import assert from "node:assert/strict";
import { isVolumeRenderPassDescriptor } from "../dist/volume-render-pass.js";

const pass = {
  contractVersion: 1,
  sceneId: "scene-main",
  sceneRevision: 7,
  outputId: "output-0",
  viewport: { width: 1920, height: 1080 },
  worldToClip: [
    1, 0, 0, 0,
    0, 1, 0, 0,
    0, 0, 1, 0,
    0, 0, 0, 1,
  ],
  cameraWorldMeters: [0, 0, 8],
  opaqueDepth: {
    encoding: "linear-camera-space-meters",
    compare: "volume-before-opaque",
    farMeters: 1000,
  },
  integration: {
    stepSizeMeters: 0.25,
    extinctionPerMeter: 1.2,
    maxSteps: 512,
    terminationTransmittance: 0.01,
  },
  colorLinear: [0.72, 0.82, 1],
};

test("accepts a bounded volume pass with explicit depth semantics", () => {
  assert.equal(isVolumeRenderPassDescriptor(pass), true);
});

test("rejects incompatible depth encoding and unbounded integration", () => {
  assert.equal(isVolumeRenderPassDescriptor({
    ...pass,
    opaqueDepth: { ...pass.opaqueDepth, encoding: "device-depth" },
  }), false);
  assert.equal(isVolumeRenderPassDescriptor({
    ...pass,
    integration: { ...pass.integration, maxSteps: 1000000 },
  }), false);
});

test("rejects invalid viewport, non-finite transforms and invalid extinction", () => {
  assert.equal(isVolumeRenderPassDescriptor({
    ...pass,
    viewport: { width: 0, height: 1080 },
  }), false);
  assert.equal(isVolumeRenderPassDescriptor({
    ...pass,
    worldToClip: pass.worldToClip.map((value, index) => index === 3 ? Infinity : value),
  }), false);
  assert.equal(isVolumeRenderPassDescriptor({
    ...pass,
    integration: { ...pass.integration, extinctionPerMeter: -1 },
  }), false);
});

test("rejects stale identity shape and negative radiance", () => {
  assert.equal(isVolumeRenderPassDescriptor({
    ...pass,
    sceneRevision: -1,
  }), false);
  assert.equal(isVolumeRenderPassDescriptor({
    ...pass,
    colorLinear: [0.2, -0.1, 0.3],
  }), false);
});
