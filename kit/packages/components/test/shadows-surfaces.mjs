// T490, a trial that never lands: two snapshot folders compared: every picture that differs, how
// much, and inside which named nodes.
//   node shadows-surfaces.mjs <before> <after> <scale> <label> [--nodes]
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { readPng } from "./picture.mjs";
const [a, b, s, label, nodes] = process.argv.slice(2), scale = Number(s);
let same = 0, differ = 0;
for (const f of readdirSync(a).filter((f) => f.endsWith(".png")).sort()) {
  if (!existsSync(join(b, f))) { console.log(`${label} MISSING ${f}`); continue; }
  if (readFileSync(join(a, f)).equals(readFileSync(join(b, f)))) { same++; continue; }
  const p = readPng(join(a, f), scale), q = readPng(join(b, f), scale);
  if (p.w !== q.w || p.h !== q.h) { console.log(`${label} SIZE ${f}`); continue; }
  const d = new Uint8Array(p.w * p.h), hist = new Map();
  let n = 0, max = 0, sum = 0, lighter = 0;
  for (let i = 0; i < d.length; i++) {
    const e = [0, 1, 2].map((k) => q.px[i * 4 + k] - p.px[i * 4 + k]), m = Math.max(...e.map(Math.abs));
    d[i] = m; if (m) { n++; sum += m; if (e[1] > 0) lighter++; if (m > max) max = m; hist.set(m, (hist.get(m) ?? 0) + 1); }
  }
  if (!n) { same++; continue; }
  differ++;
  const top = [...hist].sort((x, y) => y[1] - x[1]).slice(0, 5).map(([v, c]) => `${v}:${c}`).join(" ");
  console.log(`${label} DIFF ${f}: ${n} px (${(100 * n / d.length).toFixed(2)}%) max ${max} mean ${(sum / n).toFixed(1)} lighter ${(100 * lighter / n).toFixed(0)}% most ${top}`);
  if (!nodes || !f.endsWith(".light.png") && !f.endsWith(".dark.png")) continue;
  const tf = join(a, f.replace(/\.(light|dark)\.png$/, ".tree.json"));
  if (!existsSync(tf)) continue;
  const tree = JSON.parse(readFileSync(tf, "utf8")), [ox, oy] = tree.bounds;
  (function walk(t) {
    if (["window", "menu", "dialog", "listbox", "tooltip", "listBox", "menubar"].includes(t.role)) {
      const [x, y, w, h] = t.bounds, x0 = Math.max(0, Math.round((x - ox + 3) * scale)), y0 = Math.max(0, Math.round((y - oy + 3) * scale)), x1 = Math.min(p.w, Math.round((x - ox + w - 3) * scale)), y1 = Math.min(p.h, Math.round((y - oy + h - 3) * scale));
      let c = 0, m = 0, su = 0, all = 0;
      for (let yy = y0; yy < y1; yy++) for (let xx = x0; xx < x1; xx++) { const v = d[yy * p.w + xx]; all++; if (v) { c++; su += v; if (v > m) m = v; } }
      if (all) console.log(`${label}   in ${t.role} "${String(t.label ?? t.id ?? "").slice(0, 40)}" ${w}x${h}: ${(100 * c / all).toFixed(0)}% max ${m} mean of changed ${(su / Math.max(1, c)).toFixed(1)}`);
    }
    for (const c of t.children ?? []) walk(c);
  })(tree);
}
console.log(`${label} SUM ${differ} differ, ${same} the same`);
