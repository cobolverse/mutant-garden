// Mutant Garden: one plant for each mutant in data/garden.json, which
// tools/harvest.py writes by running cobmut on real cobolverse COBOL.
// The soil, the plants and the pollen are COBOL (cob/), compiled to shaders
// by cobgl as the page loads. This file only decides where each plant grows
// and says what it is when you point at it.

import { createStage } from "./cobgl/stage.js";

const $ = (s) => document.querySelector(s);
const esc = (s) => String(s ?? "").replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);
// cobmut writes a change as `old` to `new`
const ticks = (s) => esc(s).replace(/`([^`]*)`/g, "<code>$1</code>");
const cob = async (name) => (await fetch(`cob/${name}.cob`)).text();
const hash = (n) => { const x = Math.sin(n * 12.9898 + 78.233) * 43758.5453; return x - Math.floor(x); };
const plural = (n, one, many = `${one}s`) => `${n.toLocaleString("en-US")} ${n === 1 ? one : many}`;

// The operators, in the order BLOOM.cob colours them, with those colours.
const OPS = [
  ["ror", "relation turned", "#ed455c"], ["lcr", "AND for OR", "#fc9429"], ["neg", "IF negated", "#a366f2"],
  ["aor", "+ − × ÷ swapped", "#4599fc"], ["verb", "ADD for SUBTRACT", "#fcdb38"], ["move", "MOVE source", "#fc8cc7"],
  ["const", "literal off by one", "#f7f7ed"], ["del", "statement dropped", "#4ddbc7"],
];
const OP_CODE = Object.fromEntries(OPS.map(([op], k) => [op, k]));
const STATUS = { killed: 0, survived: 1, invalid: 2 };
const HOW = { fail: 0, error: 1, timeout: 2 };
const MAX = 2048; // PLOTS and LOOKS OCCURS 2048 TIMES
const MAX_BEDS = 16; // BEDS OCCURS 16 TIMES

const [garden, SOIL, STEM, BLOOM, POLLEN, MOTE] = await Promise.all([
  fetch("data/garden.json").then((r) => r.json()),
  ...["SOIL", "STEM", "BLOOM", "POLLEN", "MOTE"].map(cob),
]);
const beds = garden.beds.slice(0, MAX_BEDS);
const plants = [];
beds.forEach((bed, b) => bed.mutants.forEach((m, j) => {
  if (plants.length < MAX) plants.push({ bed, b, j, m, status: STATUS[m.status] ?? 2, op: OP_CODE[m.op] ?? 7, how: HOW[m.how] ?? 0 });
}));
const cut = garden.beds.reduce((n, b) => n + b.mutants.length, 0) - plants.length;

/* ---- where each plant grows. The ground is SOIL.cob's: depth z from 0 (near, at
   the bottom of the screen) to 1 (far), across from -1 to 1, narrowing with depth.
   Beds go from the back, in the order of garden.json; in a bed, plants go in
   source order, left to right and row by row towards you. */
const ground = (across, z) => ({ x: across * (1 - 0.42 * z), y: -0.96 + 1.26 * z });
const LEFT = -0.93, RIGHT = 0.93, GAP = 1.4;
const PLOTS = new Float32Array(MAX * 4), LOOKS = new Float32Array(MAX * 4), BEDS = new Float32Array(MAX_BEDS * 4);
let order = [], slotOf = new Int32Array(plants.length), rowDz = 0.05, labelsAt = [];

function layout() {
  const w = innerWidth, h = innerHeight;
  // Columns: as many as makes a row about half as deep, on the screen, as a plant is wide.
  let best = null;
  for (let cols = 8; cols <= 140; cols++) {
    const rows = beds.reduce((n, bed) => n + Math.ceil(bed.mutants.length / cols), 0) + GAP * beds.length + 0.4;
    const colPx = ((RIGHT - LEFT) / 2) * w * 0.8 / cols, rowPx = (1.26 / 2) * h / rows;
    const miss = Math.abs(Math.log(rowPx / (0.5 * colPx)));
    if (!best || miss < best.miss) best = { cols, rows, colPx, rowPx, miss };
  }
  const { cols, rows } = best;
  rowDz = 1 / rows;
  const size = Math.min(9 * best.colPx / h, 9.6 * best.rowPx / h);
  let cursor = rows - 0.2;
  labelsAt = [];
  BEDS.fill(0);
  beds.forEach((bed, b) => {
    cursor -= GAP;
    const far = cursor, n = Math.ceil(bed.mutants.length / cols);
    BEDS.set([(far - n - 0.15) / rows, (far + 0.35) / rows, -0.965, 0.965], b * 4);
    labelsAt.push(ground(-0.965, (far + 0.35) / rows));
    for (const p of plants) if (p.b === b) {
      const row = Math.floor(p.j / cols), col = p.j % cols;
      const across = LEFT + ((col + 0.5 + (hash(p.j * 3 + b) - 0.5) * 0.3) * (RIGHT - LEFT)) / cols;
      p.z = (far - row - 0.5 + (hash(p.j * 7 + b) - 0.5) * 0.25) / rows;
      const at = ground(across, p.z);
      p.x = at.x; p.y = at.y; p.size = size * (1 - 0.42 * p.z);
    }
    cursor -= n;
  });
  // Far plants first, so the near ones are drawn over them.
  order = plants.map((_, i) => i).sort((a, b) => plants[b].z - plants[a].z);
  order.forEach((i, slot) => {
    const p = plants[i];
    slotOf[i] = slot;
    PLOTS.set([p.x, p.y, p.size, hash(i + 1)], slot * 4);
  });
  look();
  placeLabels();
}

/* ---- what each plant looks like: STATUS, OP, DIM, HOW */
let show = "all", onlyOp = -1, chosen = -1, hover = -1, chosenBed = -1;
function dimmed(p) {
  return (show === "bloom" && p.status !== 1) || (show === "wilt" && p.status !== 0) || (onlyOp >= 0 && p.op !== onlyOp);
}
function look() {
  order.forEach((i, slot) => { const p = plants[i]; LOOKS.set([p.status, p.op, dimmed(p) ? 1 : 0, p.how], slot * 4); });
}

/* ---- the stage */
const canvas = $("#garden");
let stage = null;
try {
  stage = createStage(canvas, { pixelRatio: Math.min(devicePixelRatio, 1.5) });
  const r = stage.edit([
    { name: "SOIL", pixel: SOIL, file: "SOIL" },
    { name: "PLANTS", vertex: STEM, vertexFile: "STEM", pixel: BLOOM, file: "BLOOM", mode: "triangles", count: 6, instances: plants.length, blend: "over" },
    { name: "POLLEN", vertex: POLLEN, vertexFile: "POLLEN", pixel: MOTE, file: "MOTE", mode: "points", count: Math.min(600, 40 + plants.length), blend: "add" },
  ]);
  if (!r.ok) throw new Error(`${r.error.file} line ${r.error.line}: ${r.error.message}`);
} catch (e) {
  stage = null;
  $("#nogpu").hidden = false;
  $("#nogpu").textContent = `The garden needs WebGL 2 to grow (${e.message}). Every plant is still in the list.`;
}
const t0 = performance.now();
const clock = () => (performance.now() - t0) / 1000;
let frames = 0;
function draw() {
  if (!stage) return;
  stage.frame({
    CLOCK: clock(), CHOSEN: chosen >= 0 ? slotOf[chosen] : -1, HOVER: hover >= 0 ? slotOf[hover] : -1,
    "ROW-DZ": rowDz, "BED-COUNT": beds.length, "CHOSEN-BED": chosenBed, PLANTS: plants.length, BEDS, PLOTS, LOOKS,
  });
  frames++;
  requestAnimationFrame(draw);
}
requestAnimationFrame(draw);
$("#wind").addEventListener("input", (e) => stage?.turn("WIND", +e.target.value));

/* ---- the words */
const shortName = (bed) => bed.program.split("/").pop();
const home = (bed) => bed.home ?? bed.repo.split("/")[1];
const where = (p) => `${shortName(p.bed)}:${p.m.line}`;
const fateWord = (p) => p.status === 1 ? "in bloom" : p.status === 0 ? "wilted" : "a stone";
const killedHow = { fail: "failed", error: "crashed", timeout: "hung until it timed out" };
function fate(p) {
  if (p.status === 1) return "Every test passed with this bug in place. A test that tells the two versions apart would kill it.";
  if (p.status === 2) return "This mutant didn't compile, so it says nothing about the tests.";
  return `Killed by the test <q>${esc(p.m.killed_by)}</q>, which ${killedHow[p.m.how] ?? "failed"}.`;
}
const nBloom = plants.filter((p) => p.status === 1).length, nWilt = plants.filter((p) => p.status === 0).length;
const nStone = plants.length - nBloom - nWilt;
$("#counts").innerHTML = `<b>${plants.length.toLocaleString("en-US")}</b> plants in ${plural(beds.length, "bed")} · `
  + `<b class="wilt">${nWilt}</b> wilted · <b class="bloom">${nBloom}</b> in bloom${nStone ? ` · ${plural(nStone, "stone")}` : ""}`
  + ` · mutation score <b>${garden.score ?? "n/a"}%</b>${cut ? ` · ${cut} more not planted` : ""}`;
$("#ops").innerHTML = OPS.map(([op, what, colour], k) => {
  const n = plants.filter((p) => p.op === k).length;
  return `<li><button type="button" data-op="${k}" aria-pressed="false" title="${esc(what)}: show only these">
    <i class="dot" style="background:${colour}"></i><span class="op">${op}</span><span class="n">${n}</span></button></li>`;
}).join("");
$("#ops").addEventListener("click", (e) => {
  const b = e.target.closest("[data-op]");
  if (!b) return;
  onlyOp = onlyOp === +b.dataset.op ? -1 : +b.dataset.op;
  for (const x of document.querySelectorAll("[data-op]")) x.setAttribute("aria-pressed", String(+x.dataset.op === onlyOp));
  look();
});
$("#key .row").addEventListener("click", (e) => {
  const b = e.target.closest("[data-show]");
  if (!b) return;
  show = b.dataset.show;
  for (const x of document.querySelectorAll("[data-show]")) x.setAttribute("aria-pressed", String(x === b));
  look();
});
const day = garden.made ? garden.made.slice(0, 10) : "";
$("#made").innerHTML = `Harvested ${esc(day)} with ${esc(garden.compiler || "GnuCOBOL")}${garden.run ? ` in <a href="${esc(garden.run)}">this run</a>` : ""}`
  + ` · drawn by <a href="https://github.com/cobolverse/cobgl">cobgl</a> · <a href="https://github.com/cobolverse/mutant-garden">source</a>`;

/* ---- the bed labels */
function placeLabels() {
  const w = innerWidth, h = innerHeight;
  $("#labels").innerHTML = beds.map((bed, b) => {
    const at = labelsAt[b];
    return `<button type="button" data-bed="${b}" aria-pressed="${b === chosenBed}" style="left:${((at.x + 1) / 2) * w}px;top:${((1 - at.y) / 2) * h - 2}px">
      <b>${esc(shortName(bed))}</b> <span class="sc">${bed.score}%</span> <span class="s">${esc(home(bed))} · ${bed.killed} wilted, ${bed.survived} in bloom</span></button>`;
  }).join("");
}
$("#labels").addEventListener("click", (e) => {
  const b = e.target.closest("[data-bed]");
  if (b) openList(+b.dataset.bed);
});

// Now that everything it uses is defined
layout();
addEventListener("resize", layout);

/* ---- finding a plant */
function plantAt(ev) {
  const r = canvas.getBoundingClientRect();
  const px = ((ev.clientX - r.left) / r.width) * 2 - 1, py = 1 - ((ev.clientY - r.top) / r.height) * 2;
  let best = -1, bestZ = 9, bestD = 9;
  plants.forEach((p, i) => {
    const hx = p.size * 0.32 * r.height / r.width, hy = p.size * 0.5;
    const d = ((px - p.x) / hx) ** 2 + ((py - p.y - p.size * 0.42) / hy) ** 2;
    if (d < 1 && (p.z < bestZ - 1e-4 || (Math.abs(p.z - bestZ) < 1e-4 && d < bestD))) { best = i; bestZ = p.z; bestD = d; }
  });
  return best;
}
const tip = $("#tip");
canvas.addEventListener("pointermove", (ev) => {
  const i = plantAt(ev);
  hover = i;
  canvas.style.cursor = i < 0 ? "" : "pointer";
  if (i < 0 || ev.pointerType === "touch") { tip.hidden = true; return; }
  const p = plants[i];
  tip.hidden = false;
  tip.style.left = `${Math.min(ev.clientX + 14, innerWidth - 350)}px`;
  tip.style.top = `${Math.min(ev.clientY + 16, innerHeight - 70)}px`;
  tip.innerHTML = `<span class="st">${esc(where(p))}</span> · ${ticks(p.m.change)}<br>${p.status === 0
    ? `wilted: <i>${esc(p.m.killed_by)}</i> ${killedHow[p.m.how] ?? "failed"}` : p.status === 1 ? "in bloom: no test noticed" : "a stone: didn't compile"}`;
});
canvas.addEventListener("pointerleave", () => { tip.hidden = true; hover = -1; });
canvas.addEventListener("click", (ev) => { const i = plantAt(ev); if (i >= 0) openPlant(i); });

/* ---- the card */
function openPlant(i) {
  chosen = i;
  const p = plants[i], m = p.m, bed = p.bed;
  $("#beds").hidden = true;
  $("#card").hidden = false;
  $("#card-where").textContent = `${home(bed)} · ${bed.program}:${m.line}:${m.col} · mutant ${m.id} of ${bed.mutants.length} · ${m.op}`;
  $("#card-title").innerHTML = ticks(m.change);
  const tag = p.status === 1 ? `<span class="tag bloom">In bloom</span>` : p.status === 2 ? `<span class="tag stone">Stone</span>`
    : `<span class="tag ${m.how === "timeout" ? "timeout" : m.how === "error" ? "error" : "wilt"}">Wilted</span>`;
  $("#card-fate").innerHTML = `${tag} ${fate(p)}`;
  $("#card-diff").innerHTML = m.before.map((l) => `<div class="del">- ${esc(l)}</div>`).join("") + m.after.map((l) => `<div class="add">+ ${esc(l)}</div>`).join("");
  const [a, b] = m.lines, from = Math.max(1, a - 5), to = Math.min(bed.source.length, b + 5);
  const src = $("#card-source");
  src.start = from;
  src.innerHTML = bed.source.slice(from - 1, to).map((l, k) => `<li${from + k >= a && from + k <= b ? ' class="hit"' : ""}>${esc(l) || " "}</li>`).join("");
  $("#card-link").href = `${bed.blob}${bed.program}#L${a}${b > a ? `-L${b}` : ""}`;
  history.replaceState(null, "", `#bed=${encodeURIComponent(bed.id)}&m=${m.id}`);
}
function step(d, bloomOnly = false) {
  if (chosen < 0) return;
  for (let k = 1; k <= plants.length; k++) {
    const i = (chosen + d * k + plants.length * k) % plants.length;
    if (!bloomOnly || plants[i].status === 1) return openPlant(i);
  }
}
$("#prev").addEventListener("click", () => step(-1));
$("#next").addEventListener("click", () => step(1));
$("#next-bloom").addEventListener("click", () => step(1, true));
function closeAll() {
  $("#card").hidden = true; $("#beds").hidden = true; chosen = -1; chosenBed = -1; placeLabels();
  $("#list-toggle").setAttribute("aria-expanded", "false");
  history.replaceState(null, "", location.pathname);
}
document.addEventListener("click", (e) => { if (e.target.closest("[data-close]")) closeAll(); });
document.addEventListener("keydown", (e) => {
  if (e.target.closest("input")) return;
  if (e.key === "Escape") closeAll();
  if (e.key === "ArrowRight") step(1);
  if (e.key === "ArrowLeft") step(-1);
});

/* ---- the list: every plant as text, and the way in without a GPU */
function openList(b = -1) {
  chosen = -1; chosenBed = b; placeLabels();
  $("#card").hidden = true;
  $("#beds").hidden = false;
  $("#list-toggle").setAttribute("aria-expanded", "true");
  if (b >= 0) $(`#bed-${b}`)?.scrollIntoView({ block: "start" });
}
$("#list-toggle").addEventListener("click", () => ($("#beds").hidden ? openList() : closeAll()));
$("#bed-list").innerHTML = beds.map((bed, b) => `<h3 id="bed-${b}">${esc(bed.program)} <small>${esc(home(bed))}</small></h3>
  <p class="about">${esc(bed.about)}. Mutation score ${bed.score}%: ${bed.killed} wilted, ${bed.survived} in bloom${bed.invalid ? `, ${bed.invalid} stones` : ""}.</p>
  <ul>${plants.filter((p) => p.b === b).map((p) => `<li><button type="button" data-plant="${plants.indexOf(p)}">
    <span>line ${p.m.line}</span><span class="st ${p.status === 1 ? "bloom" : "wilt"}">${fateWord(p)}</span><code>${ticks(p.m.change)}</code></button></li>`).join("")}</ul>`).join("");
$("#bed-list").addEventListener("click", (e) => { const b = e.target.closest("[data-plant]"); if (b) openPlant(+b.dataset.plant); });
if (!stage) openList();

function openFromHash() {
  const want = location.hash.match(/bed=([^&]+)&m=(\d+)/);
  if (!want) return;
  const i = plants.findIndex((p) => p.bed.id === decodeURIComponent(want[1]) && p.m.id === +want[2]);
  if (i >= 0 && i !== chosen) openPlant(i);
}
openFromHash();
addEventListener("hashchange", openFromHash);

// For tools/look.mjs, which checks the page in a real browser.
window.__garden = { plants, beds, openPlant, get frames() { return frames; }, get stage() { return stage; }, get hover() { return hover; }, get chosen() { return chosen; } };
