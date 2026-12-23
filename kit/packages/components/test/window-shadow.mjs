// A drawn window's shadow on drawn pixels (T490), from the snapshot of "Window shadow: outside the
// window only" (src/Window.canvas.tsx), in light and dark:
//
//   node test/window-shadow.mjs <snapshot folder> [scale]
//
// - Outside: the plate is darker below the window than at its own corner, where no shadow reaches,
//   for a window that is opaque and for one made of the material, the same for both. A window
//   without its shadow (a box that clips its content loses it) fails here.
// - Inside: a window made of the material is the color of the same material alone, with no shadow.
//   A shadow painted under the window, and seen through it, fails here.
// The exit status is the number of failed checks.
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { readPng, at } from "./picture.mjs";

const [dir, scaleArg = "1"] = process.argv.slice(2);
const scale = Number(scaleArg);
let failed = 0;
const check = (name, ok, detail) => { if (!ok) failed++; console.log(`${ok ? "PASS" : "FAIL"} ${name}: ${detail}`); };

const file = readdirSync(dir).find((f) => /window-shadow-outside-the-window-only\.tree\.json$/.test(f));
if (!file) { console.log(`FAIL window-shadow: no "Window shadow: outside the window only" entry in ${dir}`); process.exit(1); }
const slug = file.replace(/\.tree\.json$/, "");
const tree = JSON.parse(readFileSync(join(dir, file), "utf8"));
const [ox, oy] = tree.bounds;
const byId = {};
(function walk(n) { if (n.id) byId[n.id] = n; for (const c of n.children ?? []) walk(c); })(tree);
const box = (id) => { const n = byId[id]; if (!n) throw new Error(`${id} not in ${file}`); return [n.bounds[0] - ox, n.bounds[1] - oy, n.bounds[2], n.bounds[3]]; };

/** The mean color of a box of the picture, in points. */
function mean(pic, [x, y, w, h]) {
  const x0 = Math.round(x * scale), x1 = Math.round((x + w) * scale), y0 = Math.round(y * scale), y1 = Math.max(y0 + 1, Math.round((y + h) * scale));
  const s = [0, 0, 0];
  for (let yy = y0; yy < y1; yy++) for (let xx = x0; xx < x1; xx++) { const p = at(pic, xx, yy); for (let k = 0; k < 3; k++) s[k] += p[k]; }
  return s.map((v) => v / ((x1 - x0) * (y1 - y0)));
}
const apart = (a, b) => Math.max(...a.map((v, k) => Math.abs(v - b[k])));
const f = (v) => v.map((x) => x.toFixed(1)).join(" ");

for (const look of ["light", "dark"]) {
  const pic = readPng(join(dir, `${slug}.${look}.png`), scale);
  // How much darker the plate is `d` points below the window, over its middle half, than at the plate's corner.
  const below = (id, d) => {
    const [x, y, w, h] = box(id), [px, py] = box(`${id}-plate`);
    return mean(pic, [px + 1, py + 1, 4, 4])[0] - mean(pic, [x + w / 4, y + h + d, w / 2, 1])[0];
  };
  // The window's empty content: under its bar, clear of its corners.
  const inside = (id) => { const [x, y, w, h] = box(id); return mean(pic, [x + w / 4, y + h * 0.5, w / 2, h * 0.3]); };
  for (const focus of ["active", "inactive"]) {
    const opaque = [4, 12, 24].map((d) => below(`shadow-opaque-${focus}`, d)), material = [4, 12, 24].map((d) => below(`shadow-material-${focus}`, d));
    check(`window-shadow.${look}.${focus}.outside`, Math.min(...opaque.slice(0, 2), ...material.slice(0, 2)) >= 4 && apart(opaque, material) <= 1,
      `darker at 4, 12 and 24 pt below by ${f(opaque)} opaque, ${f(material)} on the material`);
    const got = inside(`shadow-material-${focus}`), want = inside("shadow-material-alone");
    check(`window-shadow.${look}.${focus}.none-inside`, apart(got, want) <= 1, `the content's color ${f(got)}, the material alone ${f(want)}`);
  }
}
// Not process.exit(): see window-corner.mjs.
process.exitCode = failed;
