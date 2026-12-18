// The window's shadow on drawn pixels (T127), from the snapshot of "Window shadows: dark, before and
// after" (src/Shadows.canvas.tsx): below each window's bottom edge, over a dark and a mid backdrop,
// how much darker the backdrop is than the same backdrop far from any window.
//
//   node test/shadows-window.mjs <snapshot folder> [scale]
//
// In dark: the shadow is there (the backdrop darkened just outside the edge and further below),
// stronger than before, and the active window's stronger than the inactive one's; a thin outline
// right outside the edge parts the window from a dark backdrop. In light: unchanged from before.
// Prints the measured darkening; the exit status is the number of failed checks.
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { readPng, at } from "./picture.mjs";

const [dir, scaleArg = "1"] = process.argv.slice(2);
const scale = Number(scaleArg);
let failed = 0;
const check = (name, ok, detail) => { if (!ok) failed++; console.log(`${ok ? "PASS" : "FAIL"} ${name}: ${detail}`); };

const file = readdirSync(dir).find((f) => /window-shadows-dark-before-and-after\.tree\.json$/.test(f));
if (!file) { console.log("FAIL shadows.window: no snapshot of \"Window shadows: dark, before and after\""); process.exit(1); }
const slug = file.replace(/\.tree\.json$/, "");
const tree = JSON.parse(readFileSync(join(dir, file), "utf8"));
const [ox, oy] = tree.bounds;
const nodes = [];
(function walk(n) { nodes.push(n); for (const c of n.children ?? []) walk(c); })(tree);
const box = (id) => { const n = nodes.find((x) => x.id === id); if (!n) throw new Error(`${id} not in ${file}`); return n.bounds; };

// Luminance 0..255 (Rec. 709 weights on the sRGB values).
const lum = (p) => 0.2126 * p[0] + 0.7152 * p[1] + 0.0722 * p[2];
/** The mean luminance of a row of device pixels `d` points under the window's bottom edge, over its middle half. */
function under(pic, b, d) {
  const y = Math.round((b[1] + b[3] - oy + d) * scale);
  const x0 = Math.round((b[0] - ox + b[2] * 0.25) * scale), x1 = Math.round((b[0] - ox + b[2] * 0.75) * scale);
  let s = 0;
  for (let x = x0; x < x1; x++) s += lum(at(pic, x, y));
  return s / (x1 - x0);
}
/** The backdrop away from the windows: 30 points in from its start, at the window's middle height. */
function backdrop(pic, tone, b) {
  const p = box(`shadow-backdrop-${tone}`);
  return lum(at(pic, Math.round((p[0] - ox + 30) * scale), Math.round((b[1] - oy + b[3] / 2) * scale)));
}

const results = {};
for (const appearance of ["dark", "light"]) {
  const pic = readPng(join(dir, `${slug}.${appearance}.png`), scale);
  for (const tone of ["dark", "mid"]) {
    for (const when of ["before", "after"]) {
      for (const state of ["active", "inactive"]) {
        const b = box(`shadow-${when}-${state}-${tone}`);
        const bg = backdrop(pic, tone, b);
        // Right outside the edge (the outline), and 12 and 40 points below (the lift).
        const r = { edge: bg - under(pic, b, 0.5), near: bg - under(pic, b, 12), far: bg - under(pic, b, 40) };
        results[`${appearance}.${tone}.${when}.${state}`] = r;
      }
    }
  }
}
const f = (r) => `outside the edge ${r.edge.toFixed(1)}, 12 pt below ${r.near.toFixed(1)}, 40 pt below ${r.far.toFixed(1)} levels darker`;
for (const tone of ["dark", "mid"]) {
  const R = (w, s) => results[`dark.${tone}.${w}.${s}`];
  check(`shadows.window.dark-${tone}.present`, R("after", "active").near >= (tone === "dark" ? 4 : 20) && R("after", "inactive").near >= (tone === "dark" ? 2 : 10),
    `active: ${f(R("after", "active"))}; inactive: ${f(R("after", "inactive"))}`);
  check(`shadows.window.dark-${tone}.stronger-than-before`, R("after", "active").near > R("before", "active").near + 1 && R("after", "inactive").near > R("before", "inactive").near + 1,
    `before, active: ${f(R("before", "active"))}; before, inactive: ${f(R("before", "inactive"))}`);
  check(`shadows.window.dark-${tone}.active-over-inactive`, R("after", "active").near > R("after", "inactive").near && R("after", "active").far > R("after", "inactive").far,
    `active ${R("after", "active").near.toFixed(1)} / ${R("after", "active").far.toFixed(1)}, inactive ${R("after", "inactive").near.toFixed(1)} / ${R("after", "inactive").far.toFixed(1)}`);
  check(`shadows.window.dark-${tone}.outline`, R("after", "active").edge > R("before", "active").edge + (tone === "dark" ? 3 : 10),
    `right outside the edge: after ${R("after", "active").edge.toFixed(1)}, before ${R("before", "active").edge.toFixed(1)} levels darker than the backdrop`);
  const L = (w, s) => results[`light.${tone}.${w}.${s}`];
  const same = ["active", "inactive"].every((s) => ["near", "far"].every((k) => Math.abs(L("after", s)[k] - L("before", s)[k]) <= 1.5));
  check(`shadows.window.light-${tone}.unchanged`, same,
    `after, active: ${f(L("after", "active"))}; before: ${f(L("before", "active"))}; after, inactive: ${f(L("after", "inactive"))}; before: ${f(L("before", "inactive"))}`);
}
process.exitCode = failed;
