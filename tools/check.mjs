// node tools/check.mjs SITE_DIR
// What CI checks on a built page without a browser: every COBOL program in
// cob/ compiles with the cobgl the page carries, and the garden's data has
// what app.js reads, with every bed's counts adding up.
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";

const site = resolve(process.argv[2] ?? "_site");
const { compile } = await import(join(site, "cobgl", "cobgl.js"));
const read = (f) => readFileSync(join(site, f), "utf8");
const cob = (n) => read(`cob/${n}.cob`);
let bad = 0;
const ok = (what, f) => {
  try { const said = f(); console.log(`ok   ${what}${said ? `: ${said}` : ""}`); }
  catch (e) { bad++; console.log(`FAIL ${what}: ${e.line ? `line ${e.line}: ` : ""}${e.message}`); }
};

ok("SOIL compiles", () => { compile(cob("SOIL"), { memory: true, dials: true, file: "SOIL" }); });
for (const [v, p] of [["STEM", "BLOOM"], ["POLLEN", "MOTE"]]) {
  ok(`${v} and ${p} compile`, () => {
    const vertex = compile(cob(v), { memory: true, dials: true, file: v });
    if (!vertex.passes) throw new Error(`${v} isn't a vertex program`);
    compile(cob(p), { memory: true, dials: true, file: p, from: vertex });
    return vertex.dials.map((d) => d.name).join(", ");
  });
}
ok("the garden's data", () => {
  const g = JSON.parse(read("data/garden.json"));
  if (!g.beds?.length) throw new Error("no beds");
  if (g.beds.length > 16) throw new Error(`${g.beds.length} beds; SOIL has room for 16`);
  let n = 0;
  for (const b of g.beds) {
    const count = (s) => b.mutants.filter((m) => m.status === s).length;
    if (count("killed") !== b.killed || count("survived") !== b.survived || count("invalid") !== b.invalid)
      throw new Error(`${b.id}: the counts don't match its mutants`);
    if (!b.source?.length || !b.blob) throw new Error(`${b.id} has no source or link`);
    for (const m of b.mutants) {
      if (!m.change || !m.before || !m.after || !m.lines) throw new Error(`${b.id} #${m.id} is missing what it changed`);
      if (m.status === "killed" && !m.killed_by) throw new Error(`${b.id} #${m.id} was killed by no test`);
      if (m.lines[1] > b.source.length) throw new Error(`${b.id} #${m.id} is past the end of its program`);
    }
    n += b.mutants.length;
  }
  if (n > 2048) throw new Error(`${n} mutants; the garden has room for 2048`);
  return `${n} plants in ${g.beds.length} beds, ${g.killed} killed, ${g.survived} survived, score ${g.score}%`;
});
process.exit(bad ? 1 : 0);
