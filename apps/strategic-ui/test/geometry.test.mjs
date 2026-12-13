import test from "node:test";
import assert from "node:assert/strict";
import { buildFacetGeometry, projectFacet, FACET_WIDTH, FACET_HEIGHT } from "../src/geometry.mjs";

test("workspace facets remain connected by exact shared crease endpoints", () => {
  const facets = buildFacetGeometry(18);
  assert.equal(facets.length, 4);
  for (let index = 0; index < facets.length - 1; index += 1) {
    const right = facets[index].corners[1];
    const nextLeft = facets[index + 1].corners[0];
    assert.ok(Math.hypot(right.x - nextLeft.x, right.y - nextLeft.y, right.z - nextLeft.z) < 1e-10);
    const rightBottom = facets[index].corners[2];
    const nextTop = facets[index + 1].corners[3];
    assert.ok(Math.hypot(rightBottom.x - nextTop.x, rightBottom.y - nextTop.y, rightBottom.z - nextTop.z) < 1e-10);
  }
});

test("folding preserves every facet's rigid rectangular dimensions", () => {
  for (const angle of [-32, -18, 0, 18, 32]) {
    const facets = buildFacetGeometry(angle);
    for (const facet of facets) {
      const [a, b, c, d] = facet.corners;
      const distance = (p, q) => Math.hypot(p.x-q.x, p.y-q.y, p.z-q.z);
      assert.ok(Math.abs(distance(a, b) - FACET_WIDTH) < 1e-10);
      assert.ok(Math.abs(distance(b, c) - FACET_HEIGHT) < 1e-10);
      assert.ok(Math.abs(distance(c, d) - FACET_WIDTH) < 1e-10);
      assert.ok(Math.abs(distance(d, a) - FACET_HEIGHT) < 1e-10);
      assert.ok(Math.abs(facet.xAxis.x ** 2 + facet.xAxis.z ** 2 - 1) < 1e-10);
    }
  }
});

test("camera projection changes presentation without mutating workspace topology", () => {
  const facets = buildFacetGeometry(21);
  const before = JSON.stringify(facets);
  const camera = { yaw: 0.7, pitch: 0.4, distance: 11, zoom: 1 };
  const viewport = { width: 1200, height: 620 };
  const projected = projectFacet(facets[0], camera, viewport);
  assert.equal(projected.corners.length, 4);
  assert.ok(Number.isFinite(projected.center.x));
  assert.ok(Number.isFinite(projected.center.y));
  assert.equal(JSON.stringify(facets), before);
});

test("invalid fold angles and excessive topology are rejected", () => {
  assert.throws(() => buildFacetGeometry(Number.NaN), RangeError);
  assert.throws(() => buildFacetGeometry(10, 0), RangeError);
  assert.throws(() => buildFacetGeometry(10, 33), RangeError);
});
