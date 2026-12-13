// Renderer-neutral geometry for the articulated workspace experiment.
// Facets are rigid rectangles; folds alter only their rigid transforms.
export const FACET_WIDTH = 2.45;
export const FACET_HEIGHT = 1.48;
export const FACET_COUNT = 4;

const clamp = (value, min, max) => Math.min(max, Math.max(min, value));

export function buildFacetGeometry(foldDegrees, count = FACET_COUNT) {
  if (!Number.isFinite(foldDegrees) || !Number.isInteger(count) || count < 1 || count > 32) {
    throw new RangeError("Invalid fold angle or facet count");
  }
  const hingeAngle = clamp(foldDegrees, -32, 32) * Math.PI / 180;
  const facets = [];
  let origin = { x: -(count * FACET_WIDTH) / 2, y: 0, z: 0 };
  let heading = 0;
  for (let index = 0; index < count; index += 1) {
    const cosine = Math.cos(heading);
    const sine = Math.sin(heading);
    const xAxis = { x: cosine, y: 0, z: -sine };
    const point = (x, y) => ({
      x: origin.x + x * xAxis.x,
      y: origin.y + y,
      z: origin.z + x * xAxis.z,
    });
    facets.push(Object.freeze({
      index,
      heading,
      corners: Object.freeze([
        point(0, -FACET_HEIGHT / 2),
        point(FACET_WIDTH, -FACET_HEIGHT / 2),
        point(FACET_WIDTH, FACET_HEIGHT / 2),
        point(0, FACET_HEIGHT / 2),
      ]),
      center: point(FACET_WIDTH / 2, 0),
      xAxis: Object.freeze(xAxis),
      normal: Object.freeze({ x: sine, y: 0, z: cosine }),
    }));
    origin = point(FACET_WIDTH, 0);
    heading += hingeAngle;
  }
  return Object.freeze(facets);
}

export function projectWorldPoint(point, camera, viewport) {
  const yaw = camera.yaw;
  const pitch = camera.pitch;
  const cy = Math.cos(yaw), sy = Math.sin(yaw);
  const cp = Math.cos(pitch), sp = Math.sin(pitch);
  const x1 = point.x * cy - point.z * sy;
  const z1 = point.x * sy + point.z * cy;
  const y2 = point.y * cp - z1 * sp;
  const z2 = point.y * sp + z1 * cp;
  const depth = camera.distance - z2;
  const focal = 720 * camera.zoom;
  const scale = focal / Math.max(2.5, depth);
  return {
    x: viewport.width / 2 + x1 * scale,
    y: viewport.height * 0.53 - y2 * scale,
    depth,
    scale,
  };
}

export function projectFacet(facet, camera, viewport) {
  const corners = facet.corners.map(point => projectWorldPoint(point, camera, viewport));
  const center = projectWorldPoint(facet.center, camera, viewport);
  const edge = projectWorldPoint({
    x: facet.center.x + facet.xAxis.x * 0.25,
    y: facet.center.y,
    z: facet.center.z + facet.xAxis.z * 0.25,
  }, camera, viewport);
  const angle = Math.atan2(edge.y - center.y, edge.x - center.x) * 180 / Math.PI;
  return { corners, center, angle, width: FACET_WIDTH * center.scale, height: FACET_HEIGHT * center.scale };
}
