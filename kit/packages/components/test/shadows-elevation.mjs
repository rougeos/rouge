// Every shadow token on drawn pixels (T142), from the snapshot of "Shadows: every elevation, before
// and after" (src/Shadows.canvas.tsx): for each elevation, before and after, on a dark ground, a
// wallpaper and another window's surface: how much darker the ground is right outside the
// surface's bottom edge (the outline), 4, 12 and 32 points below (the lift) than the same ground
// away from any surface, and the contrast of that edge row against the ground.
//
//   node test/shadows-elevation.mjs <snapshot folder> [scale] [--table]
//
// In dark, after: every elevation but the window's has a dark outline outside its edge (darker and
// of higher contrast against the ground than before, on every ground) and a lift at least as strong
// as before; the window's were made as large as macOS's in T155 (test/shadows-window-macos.mjs
// measures them against it): here their outline stays at least as dark as T127's, and the active
// window's lift is stronger than the inactive one's. In light: every elevation but the window's
// unchanged from before, at the edge and below; the window's light values were sized against
// macOS's too, in T155 (2026-12-22), and are judged there.
// Prints the measurements (all of them with --table); the exit status is the number of failed checks.
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { readPng, at } from "./picture.mjs";

const args = process.argv.slice(2);
const table = args.includes("--table");
const [dir, scaleArg = "1"] = args.filter((a) => !a.startsWith("--"));
const scale = Number(scaleArg);
let failed = 0;
const check = (name, ok, detail) => { if (!ok) failed++; console.log(`${ok ? "PASS" : "FAIL"} ${name}: ${detail}`); };

const ELEVATIONS = ["xs", "sm", "menu", "lg", "floating", "dialog", "window", "window-inactive"];
const GROUNDS = ["dark", "wallpaper", "window"];
const file = readdirSync(dir).find((f) => /shadows-every-elevation-before-and-after\.tree\.json$/.test(f));
if (!file) { console.log("FAIL shadows.elevation: no snapshot of \"Shadows: every elevation, before and after\""); process.exit(1); }
const slug = file.replace(/\.tree\.json$/, "");
const tree = JSON.parse(readFileSync(join(dir, file), "utf8"));
const [ox, oy] = tree.bounds;
const nodes = [];
(function walk(n) { nodes.push(n); for (const c of n.children ?? []) walk(c); })(tree);
const box = (id) => { const n = nodes.find((x) => x.id === id); if (!n) throw new Error(`${id} not in ${file}`); return n.bounds; };

// Relative luminance (sRGB, as WCAG) and its 0..255 form.
const lin = (c) => { c /= 255; return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4; };
const rel = (p) => 0.2126 * lin(p[0]) + 0.7152 * lin(p[1]) + 0.0722 * lin(p[2]);
const lum = (p) => 0.2126 * p[0] + 0.7152 * p[1] + 0.0722 * p[2];
const ratio = (a, b) => (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
/** The mean colour of a row of device pixels `d` points from the surface's bottom edge (negative: inside), over its middle half. */
function row(pic, b, d) {
  const y = Math.round((b[1] + b[3] - oy + d) * scale);
  const x0 = Math.round((b[0] - ox + b[2] * 0.25) * scale), x1 = Math.round((b[0] - ox + b[2] * 0.75) * scale);
  const s = [0, 0, 0];
  for (let x = x0; x < x1; x++) { const p = at(pic, x, y); for (let k = 0; k < 3; k++) s[k] += p[k]; }
  return s.map((v) => v / (x1 - x0));
}
/** The ground away from any surface: 10 points in from its start, at the same height (the wallpaper runs down). */
function ground(pic, g, b, d) {
  const p = box(`sh-ground-${g}`);
  return at(pic, Math.round((p[0] - ox + 10) * scale), Math.round((b[1] + b[3] - oy + d) * scale));
}

const R = {};
for (const ap of ["light", "dark"]) {
  const pic = readPng(join(dir, `${slug}.${ap}.png`), scale);
  for (const g of GROUNDS) for (const when of ["before", "after"]) for (const e of ELEVATIONS) {
    const b = box(`sh-${when}-${e}-${g}`);
    const dark = (d) => lum(ground(pic, g, b, d)) - lum(row(pic, b, d));
    R[`${ap}.${g}.${when}.${e}`] = { contrast: ratio(rel(ground(pic, g, b, 0.5)), rel(row(pic, b, 0.5))), edge: dark(0.5), d4: dark(4), d12: dark(12), d32: dark(32) };
  }
}
const f = (r) => `edge row against the ground ${r.contrast.toFixed(2)}:1, darker by ${r.edge.toFixed(1)} at the edge, ${r.d4.toFixed(1)} at 4 pt, ${r.d12.toFixed(1)} at 12 pt, ${r.d32.toFixed(1)} at 32 pt`;
if (table) {
  console.log("appearance ground elevation | before: the edge row against the ground (contrast), levels darker at 0.5/4/12/32 pt | after: the same");
  for (const ap of ["light", "dark"]) for (const g of GROUNDS) for (const e of ELEVATIONS) {
    const b = R[`${ap}.${g}.before.${e}`], a = R[`${ap}.${g}.after.${e}`];
    const c = (r) => `${r.contrast.toFixed(2)} ${[r.edge, r.d4, r.d12, r.d32].map((v) => v.toFixed(1)).join("/")}`;
    console.log(`${ap} ${g} ${e} | ${c(b)} | ${c(a)}`);
  }
}
for (const g of GROUNDS) {
  for (const e of ELEVATIONS) {
    const lb = R[`light.${g}.before.${e}`], la = R[`light.${g}.after.${e}`];
    if (!e.startsWith("window")) {
      const lsame = ["edge", "d4", "d12", "d32"].every((k) => Math.abs(la[k] - lb[k]) <= 1.5);
      check(`shadows.elevation.light-${g}.${e}.unchanged`, lsame, `after: ${f(la)}; before: ${f(lb)}`);
    }
    const b = R[`dark.${g}.before.${e}`], a = R[`dark.${g}.after.${e}`];
    if (e.startsWith("window")) {
      // The window's dark values are T155's (sized against macOS's): the outline kept from T127.
      check(`shadows.elevation.dark-${g}.${e}.outline-kept`, a.edge >= b.edge - 1 && a.contrast >= b.contrast - 0.02, `after: ${f(a)}; before: ${f(b)}`);
      continue;
    }
    // The outline: darker right outside the edge than before, by at least 6 levels where the ground
    // is light enough to show it (the dark ground, #1e1e1e, has only 30 levels to give, and a
    // 0.5 pt outline covers half a pixel at scale 1).
    const need = g === "wallpaper" ? 6 : 2;
    check(`shadows.elevation.dark-${g}.${e}.outline`, a.edge >= b.edge + need && a.contrast > b.contrast, `after: ${f(a)}; before: ${f(b)}`);
    check(`shadows.elevation.dark-${g}.${e}.lift`, a.d4 >= b.d4 - 1, `after ${a.d4.toFixed(1)}, before ${b.d4.toFixed(1)} levels darker 4 pt below`);
  }
  const A = R[`dark.${g}.after.window`], I = R[`dark.${g}.after.window-inactive`];
  check(`shadows.elevation.dark-${g}.window-over-inactive`, A.d12 > I.d12 && A.d32 > I.d32, `active ${A.d12.toFixed(1)} / ${A.d32.toFixed(1)}, inactive ${I.d12.toFixed(1)} / ${I.d32.toFixed(1)} levels darker at 12 / 32 pt`);
}
process.exitCode = failed;
