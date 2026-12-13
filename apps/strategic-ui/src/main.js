import { buildFacetGeometry, projectFacet, projectWorldPoint, FACET_COUNT } from "./geometry.mjs";

const svgNS = "http://www.w3.org/2000/svg";
const scene = document.querySelector("#scene");
const facetLayer = document.querySelector("#facet-layer");
const creaseLayer = document.querySelector("#crease-layer");
const appLayer = document.querySelector("#application-layer");
const environmentLayer = document.querySelector("#environment-layer");
const foldInput = document.querySelector("#fold");
const foldValue = document.querySelector("#fold-value");
const speedInput = document.querySelector("#world-speed");
const speedValue = document.querySelector("#world-speed-value");
const revision = document.querySelector("#revision");
const facetTabs = document.querySelector("#facet-tabs");
const clock = document.querySelector("#clock");
const worldState = document.querySelector("#world-state");
const motionToggle = document.querySelector("#motion-toggle");

const applications = [
  { title: "ORRERY / TERMINAL", subtitle: "SYSTEM CONSOLE", type: "terminal", lines: ["$ orrery status", "scene: composed", "workspace: connected", "renderer: hardware"] },
  { title: "FIELD NOTES", subtitle: "KNOWLEDGE / 12 ITEMS", type: "notes", lines: ["A world is not a wallpaper.", "Creases are persistent relations.", "Camera motion is not topology."] },
  { title: "OBSERVATORY", subtitle: "LIVE / WORLD STATE", type: "chart", lines: ["ATMOSPHERE      72%", "BIOME           HIGHVELD", "CYCLE           LATE SUMMER"] },
  { title: "WORKBENCH", subtitle: "PROJECT / ORRERY", type: "files", lines: ["◫  compositor.rs", "◫  scene.usda", "◫  workspace.ts"] },
];
const names = ["CONSOLE", "NOTES", "OBSERVATORY", "WORKBENCH"];
const camera = { yaw: -0.24, pitch: 0.55, distance: 10.5, zoom: 1 };
let selectedFacet = 0;
let foldDegrees = Number(foldInput.value);
let worldTime = 0;
let worldSpeed = Number(speedInput.value) / 2;
let paused = false;
let dragging = false;
let previousPointer = null;
let lastFrame = performance.now();
let frameCount = 0;

function el(tag, attrs = {}, parent) {
  const node = document.createElementNS(svgNS, tag);
  for (const [key, value] of Object.entries(attrs)) node.setAttribute(key, String(value));
  parent?.append(node);
  return node;
}
function pointsAttribute(points) { return points.map(point => `${point.x.toFixed(2)},${point.y.toFixed(2)}`).join(" "); }
function setText(selector, value) { document.querySelector(selector).textContent = value; }

function renderWorkspace() {
  const facets = buildFacetGeometry(foldDegrees);
  const viewport = { width: 1200, height: 620 };
  facetLayer.replaceChildren();
  creaseLayer.replaceChildren();
  appLayer.replaceChildren();
  const projected = facets.map(facet => projectFacet(facet, camera, viewport));

  // Draw distant facets first. The app surfaces are separate rigid rectangles:
  // no perspective warp, skew, blur or distortion is applied to their content.
  const order = facets.map((facet, index) => ({ facet, index }))
    .sort((a, b) => projected[b.index].center.depth - projected[a.index].center.depth);
  for (const { facet, index } of order) {
    const shape = el("polygon", {
      points: pointsAttribute(projected[index].corners),
      class: `facet-plane ${index === selectedFacet ? "is-active" : ""}`,
      fill: index === selectedFacet ? "url(#activeFill)" : "url(#facetFill)",
      "data-facet": index,
    }, facetLayer);
    shape.addEventListener("click", () => selectFacet(index));
    const edge = el("polyline", {
      points: pointsAttribute([...projected[index].corners, projected[index].corners[0]]),
      class: "facet-edge",
    }, facetLayer);
    edge.style.pointerEvents = "none";
  }

  // Creases are explicit shared boundaries between adjacent rigid facets.
  for (let index = 0; index < facets.length - 1; index += 1) {
    const a = projected[index].corners[1];
    const b = projected[index].corners[2];
    el("line", { x1: a.x, y1: a.y, x2: b.x, y2: b.y, class: "crease-line" }, creaseLayer);
    el("circle", { cx: (a.x + b.x) / 2, cy: (a.y + b.y) / 2, r: 4, class: "crease-pin" }, creaseLayer);
  }

  for (const { facet, index } of order) {
    const p = projected[index];
    const group = el("g", {
      class: `application-surface ${index === selectedFacet ? "is-selected" : ""}`,
      transform: `translate(${p.center.x.toFixed(2)} ${p.center.y.toFixed(2)}) rotate(${p.angle.toFixed(2)})`,
      "data-facet": index,
      tabindex: "0",
      role: "button",
      "aria-label": `${applications[index].title}, workspace facet ${index + 1}`,
    }, appLayer);
    const width = Math.max(154, Math.min(286, p.width * 0.83));
    const height = Math.max(98, Math.min(158, p.height * 0.79));
    const x = -width / 2, y = -height / 2;
    el("rect", { x, y, width, height, rx: 2, class: "app-frame" }, group);
    el("rect", { x, y, width, height: 25, class: "app-titlebar" }, group);
    el("circle", { cx: x + 12, cy: y + 12.5, r: 2.2, class: "window-dot" }, group);
    el("circle", { cx: x + 20, cy: y + 12.5, r: 2.2, class: "window-dot" }, group);
    el("text", { x: x + 31, y: y + 16, class: "app-title" }, group).textContent = applications[index].title;
    el("text", { x: x + 12, y: y + 43, class: "app-subtitle" }, group).textContent = applications[index].subtitle;
    applications[index].lines.forEach((line, lineIndex) => {
      el("text", { x: x + 12, y: y + 65 + lineIndex * 15, class: index === 0 ? "app-code" : "app-line" }, group).textContent = line;
    });
    group.addEventListener("click", event => { event.stopPropagation(); selectFacet(index); });
    group.addEventListener("keydown", event => {
      if (event.key === "Enter" || event.key === " ") { event.preventDefault(); selectFacet(index); }
    });
  }
  setText("#revision", String(1 + Math.round(Math.abs(foldDegrees) * 2) + selectedFacet).padStart(4, "0"));
}

function selectFacet(index) {
  selectedFacet = index;
  [...facetTabs.children].forEach((tab, i) => tab.classList.toggle("active", i === index));
  renderWorkspace();
}
names.forEach((name, index) => {
  const button = document.createElement("button");
  button.className = index === 0 ? "facet-tab active" : "facet-tab";
  button.textContent = `0${index + 1}  ${name}`;
  button.addEventListener("click", () => selectFacet(index));
  facetTabs.append(button);
});

function renderEnvironment(delta) {
  if (!paused) worldTime += delta * worldSpeed;
  const phase = (worldTime / 110) % 1;
  const warmth = 0.5 + 0.5 * Math.sin(phase * Math.PI * 2 - 0.8);
  document.documentElement.style.setProperty("--world-warmth", warmth.toFixed(3));
  document.documentElement.style.setProperty("--world-drift", `${(worldTime * 2.4) % 120}px`);
  if (frameCount % 30 === 0) {
    const totalSeconds = Math.floor(worldTime);
    const hours = (14 + Math.floor(totalSeconds / 3600)) % 24;
    const minutes = Math.floor(totalSeconds / 60) % 60;
    const seconds = totalSeconds % 60;
    clock.textContent = [hours, minutes, seconds].map(value => String(value).padStart(2, "0")).join(":");
    worldState.textContent = warmth > 0.55 ? "WORLD · HIGHVELD / LATE SUMMER" : "WORLD · HIGHVELD / BLUE HOUR";
  }
  // Environmental motion is confined to this layer; it cannot touch workspace state.
  if (frameCount % 3 === 0) {
    environmentLayer.replaceChildren();
    for (let i = 0; i < 7; i += 1) {
      const x = ((i * 193 + worldTime * (2 + i * 0.16)) % 1500) - 150;
      const y = 105 + Math.sin(worldTime * 0.07 + i * 1.7) * (20 + i * 4) + i * 48;
      el("circle", { cx: x, cy: y, r: 1.2 + (i % 3) * 0.6, class: "ambient-point" }, environmentLayer);
    }
  }
}

function animate(now) {
  const delta = Math.min(0.05, (now - lastFrame) / 1000);
  lastFrame = now;
  frameCount += 1;
  renderEnvironment(delta);
  requestAnimationFrame(animate);
}
foldInput.addEventListener("input", () => {
  foldDegrees = Number(foldInput.value);
  foldValue.textContent = `${foldDegrees}°`;
  renderWorkspace();
});
speedInput.addEventListener("input", () => {
  worldSpeed = Number(speedInput.value) / 2;
  speedValue.textContent = `${worldSpeed.toFixed(1).replace(/\.0$/, "")}×`;
});
document.querySelector("#unfold").addEventListener("click", () => {
  foldDegrees = 0;
  foldInput.value = "0";
  foldValue.textContent = "0°";
  renderWorkspace();
});
document.querySelector("#reset").addEventListener("click", () => {
  camera.yaw = -0.24; camera.pitch = 0.55; camera.distance = 10.5; camera.zoom = 1;
  foldDegrees = 18; foldInput.value = "18"; foldValue.textContent = "18°";
  selectFacet(0);
});
motionToggle.addEventListener("click", () => {
  paused = !paused;
  motionToggle.textContent = paused ? "RESUME WORLD" : "PAUSE WORLD";
  motionToggle.setAttribute("aria-pressed", String(paused));
  document.querySelector(".desktop").classList.toggle("world-paused", paused);
});
scene.addEventListener("pointerdown", event => {
  if (event.target.closest(".application-surface") || event.target.closest(".facet-plane")) return;
  dragging = true;
  previousPointer = { x: event.clientX, y: event.clientY };
  scene.setPointerCapture(event.pointerId);
});
scene.addEventListener("pointermove", event => {
  if (!dragging || !previousPointer) return;
  const dx = event.clientX - previousPointer.x;
  const dy = event.clientY - previousPointer.y;
  camera.yaw += dx * 0.006;
  camera.pitch = Math.max(-0.2, Math.min(1.2, camera.pitch + dy * 0.004));
  previousPointer = { x: event.clientX, y: event.clientY };
  renderWorkspace();
});
scene.addEventListener("pointerup", () => { dragging = false; previousPointer = null; });
scene.addEventListener("pointercancel", () => { dragging = false; previousPointer = null; });
scene.addEventListener("wheel", event => {
  event.preventDefault();
  camera.distance = Math.max(7, Math.min(18, camera.distance + Math.sign(event.deltaY) * 0.65));
  renderWorkspace();
}, { passive: false });
window.addEventListener("keydown", event => {
  if (event.target instanceof HTMLInputElement) return;
  if (event.key === "ArrowRight") selectFacet((selectedFacet + 1) % FACET_COUNT);
  if (event.key === "ArrowLeft") selectFacet((selectedFacet + FACET_COUNT - 1) % FACET_COUNT);
  if (event.key.toLowerCase() === "f") document.querySelector("#unfold").click();
});

renderWorkspace();
requestAnimationFrame(animate);
