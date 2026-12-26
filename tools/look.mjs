// node tools/look.mjs SITE_DIR OUT_DIR
// Opens the built page in a real Chrome (CHROME=path, with playwright-core),
// with WebGL on the CPU, and checks what a visitor would: the garden draws,
// a survivor has its flower where the data says it grows, pointing at a plant
// names it, and clicking opens its card with the right fate and source line.
// Pictures of each step go to OUT_DIR.
import { createServer } from "node:http";
import { readFile, mkdir, writeFile } from "node:fs/promises";
import { extname, join, resolve } from "node:path";
import { chromium } from "playwright-core";

const site = resolve(process.argv[2] ?? "_site"), out = resolve(process.argv[3] ?? "shots");
await mkdir(out, { recursive: true });
const TYPES = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".json": "application/json", ".svg": "image/svg+xml", ".cob": "text/plain" };
const server = createServer(async (req, res) => {
  const path = decodeURIComponent(new URL(req.url, "http://x").pathname);
  try {
    const body = await readFile(join(site, path.endsWith("/") ? `${path}index.html` : path));
    res.writeHead(200, { "content-type": TYPES[extname(path)] ?? "text/html" }).end(body);
  } catch { res.writeHead(404).end("not found"); }
});
await new Promise((ok) => server.listen(0, "127.0.0.1", ok));
const url = `http://127.0.0.1:${server.address().port}/`;

const browser = await chromium.launch({
  executablePath: process.env.CHROME,
  args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"],
});
const results = [];
let bad = 0;
const check = (what, pass, detail = "") => {
  results.push({ what, pass, detail });
  if (!pass) bad++;
  console.log(`${pass ? "ok  " : "FAIL"} ${what}${detail ? `: ${detail}` : ""}`);
};

async function visit(width, height, name) {
  const page = await browser.newPage({ viewport: { width, height } });
  const problems = [];
  page.on("pageerror", (e) => problems.push(String(e)));
  page.on("console", (m) => { if (m.type() === "error") problems.push(m.text()); });
  await page.goto(url);
  const t = Date.now();
  try {
    await page.waitForFunction(() => window.__garden && (window.__garden.frames > 3 || !window.__garden.stage), null, { timeout: 240000 });
  } catch (e) {
    await page.screenshot({ path: join(out, `${name}-stuck.png`) }).catch(() => {});
    const frames = await page.evaluate(() => window.__garden?.frames ?? "no garden").catch((x) => String(x));
    console.log(`FAIL ${name}: the page never drew 4 frames (frames: ${frames}); errors: ${problems.join(" | ") || "none"}`);
    throw e;
  }
  console.log(`     ${name}: 4 frames in ${((Date.now() - t) / 1000).toFixed(1)}s`);
  return { page, problems, name };
}

// ---- a desktop window
const { page, problems } = await visit(1440, 900, "desktop");
check("the page drew with WebGL", await page.evaluate(() => !!window.__garden.stage), problems.join(" | "));
await page.evaluate(() => { const w = document.querySelector("#wind"); w.value = 0; w.dispatchEvent(new Event("input")); });
await page.waitForTimeout(1500);
await page.screenshot({ path: join(out, "garden.png") });
await page.screenshot({ path: join(out, "garden.jpg"), type: "jpeg", quality: 70 });

// Read the picture back and look where the data says some flowers are.
const seen = await page.evaluate(() => {
  const g = window.__garden, [w, h] = g.stage.size, px = g.stage.read();
  const at = (x, y) => { const i = (Math.round((y + 1) / 2 * (h - 1)) * w + Math.round((x + 1) / 2 * (w - 1))) * 4; return [px[i], px[i + 1], px[i + 2]]; };
  const near = (a, b, d) => a.every((v, k) => Math.abs(v - b[k]) < d);
  const EYE = [0.62, 0.36, 0.08];
  const pick = (status) => g.plants.map((p, i) => ({ p, i })).filter(({ p }) => p.status === status).sort((a, b) => a.p.z - b.p.z).slice(0, 12);
  // The eye of a survivor's flower is at the top of a straight stem: 0.76 of its size.
  const bloom = pick(1).map(({ p }) => near(at(p.x, p.y + p.size * 0.76), EYE, 0.16));
  const wilt = pick(0).map(({ p }) => near(at(p.x, p.y + p.size * 0.76), EYE, 0.16));
  // The sky at the top, the soil in a bed
  const sky = at(0, 0.95), sum = (a) => a[0] + a[1] + a[2];
  return { bloom: bloom.filter(Boolean).length, of: bloom.length, wiltEyes: wilt.filter(Boolean).length, wiltOf: wilt.length, sky, size: [w, h], bright: sum(sky) };
});
check("survivors have a flower where the data puts them", seen.bloom >= Math.ceil(seen.of * 0.75), `${seen.bloom} of ${seen.of} front survivors show an eye`);
check("killed plants have no open flower there", seen.wiltEyes <= Math.floor(seen.wiltOf * 0.25), `${seen.wiltEyes} of ${seen.wiltOf} front killed plants show an eye`);
check("the sky is drawn", seen.bright > 1.5, `sky ${seen.sky.map((v) => v.toFixed(2)).join(", ")} in a ${seen.size.join("x")} picture`);

// Point at a survivor near the front, then click it.
async function pointAt(status) {
  const spot = await page.evaluate((status) => {
    const g = window.__garden, p = g.plants.filter((q) => q.status === status).sort((a, b) => a.z - b.z)[3];
    return { x: (p.x + 1) / 2 * innerWidth, y: (1 - (p.y + p.size * 0.45)) / 2 * innerHeight };
  }, status);
  await page.mouse.move(spot.x, spot.y);
  await page.waitForTimeout(300);
  return page.evaluate(() => {
    const g = window.__garden, p = g.plants[g.hover], tip = document.querySelector("#tip");
    return { hover: g.hover, status: p?.status, where: p && `${p.bed.program.split("/").pop()}:${p.m.line}`, killedBy: p?.m.killed_by, tip: tip.hidden ? "" : tip.textContent };
  });
}
const b = await pointAt(1);
check("pointing at a plant names it", b.hover >= 0 && b.tip.includes(b.where), `${b.tip}`);
await page.screenshot({ path: join(out, "pointing.png") });
await page.mouse.down(); await page.mouse.up();
await page.waitForTimeout(400);
const card = await page.evaluate(() => ({
  open: !document.querySelector("#card").hidden, fate: document.querySelector("#card-fate").textContent,
  where: document.querySelector("#card-where").textContent, hit: document.querySelectorAll("#card-source li.hit").length,
  diff: document.querySelector("#card-diff").textContent, link: document.querySelector("#card-link").href,
}));
check("clicking opens its card", card.open && card.hit > 0 && card.diff.includes("+"), `${card.where} | ${card.fate}`);
check("the card says what became of it", b.status === 1 ? card.fate.includes("Every test passed") : card.fate.includes("Killed by"), card.fate);
await page.screenshot({ path: join(out, "card-bloom.png") });
await page.keyboard.press("Escape");

const k = await pointAt(0);
check("a wilted plant names the test that killed it", k.status !== 0 || k.tip.includes(k.killedBy), k.tip);
await page.mouse.down(); await page.mouse.up();
await page.waitForTimeout(400);
const card2 = await page.evaluate(() => document.querySelector("#card-fate").textContent);
check("its card names the test too", k.status !== 0 || card2.includes(k.killedBy), card2);
await page.screenshot({ path: join(out, "card-wilt.png") });
await page.screenshot({ path: join(out, "card-wilt.jpg"), type: "jpeg", quality: 60 });
await page.keyboard.press("Escape");

// Only one operator, then only survivors
await page.click('[data-op="0"]');
await page.waitForTimeout(500);
await page.screenshot({ path: join(out, "only-ror.png") });
await page.click('[data-op="0"]');
await page.click('[data-show="bloom"]');
await page.waitForTimeout(500);
await page.screenshot({ path: join(out, "only-bloom.png") });
await page.click('[data-show="all"]');
await page.click("#list-toggle");
await page.waitForTimeout(300);
check("the list has every plant", await page.evaluate(() => document.querySelectorAll("#bed-list [data-plant]").length === window.__garden.plants.length));
await page.screenshot({ path: join(out, "list.png") });
// A link to a plant opens its card
const linked = await page.evaluate(() => { const p = window.__garden.plants.find((q) => q.status === 1); return `#bed=${p.bed.id}&m=${p.m.id}`; });
await page.goto("about:blank");
await page.goto(url + linked);
await page.waitForFunction(() => window.__garden && window.__garden.chosen >= 0, null, { timeout: 60000 });
check("a link to a plant opens it", true, linked);
check("no errors in the console", problems.length === 0, problems.slice(0, 5).join(" | "));
await page.close();

// ---- a phone
const phone = await visit(390, 844, "phone");
await phone.page.waitForTimeout(800);
await phone.page.screenshot({ path: join(out, "phone.png") });
await phone.page.screenshot({ path: join(out, "phone.jpg"), type: "jpeg", quality: 60 });
check("the phone page draws without errors", phone.problems.length === 0, phone.problems.slice(0, 3).join(" | "));
await phone.page.close();

await writeFile(join(out, "report.json"), JSON.stringify({ url, results }, null, 1));
if (process.env.LOOK_PRINT) {
  const { readdir } = await import("node:fs/promises");
  for (const f of (await readdir(out)).filter((f) => f.endsWith(".jpg"))) {
    const b64 = (await readFile(join(out, f))).toString("base64");
    for (let i = 0; i < b64.length; i += 4000) console.log(`SHOT ${f} ${b64.slice(i, i + 4000)}`);
  }
}
await browser.close();
server.close();
process.exit(bad ? 1 : 0);
