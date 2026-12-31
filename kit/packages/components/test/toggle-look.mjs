// The look of a checkbox and a radio button (T1870), from the snapshots of "Checkbox" and "Radio
// group" (src/toggles.canvas.tsx), on the window, a panel, a sidebar's material and a row selected
// in the accent, light and dark:
//
//   node test/toggle-look.mjs <snapshot folder> [scale]
//   node test/toggle-look.mjs <snapshot folder> [scale] --write
//
//   - `.lit`: a checked box and radio button are lighter near the top than near the bottom (the
//     owner: "Let's go for lit no shadow"), everywhere;
//   - `.edge`: on the selected row their edge is darker than the row around them;
//   - `.off`: an unchecked one is as it was before that look, at rest and pressed: the pixels kept
//     in test/fixtures/toggle-off.json, within 3 levels of 255. `--write` keeps what is drawn now.
//
// The exit status is the number of failed checks.
import { readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { readPng, at } from "./picture.mjs";

const HERE = dirname(fileURLToPath(import.meta.url));
const FIXTURE = join(HERE, "fixtures", "toggle-off.json");
const args = process.argv.slice(2);
const shouldWrite = args.includes("--write");
const [dir, scaleArg = "1"] = args.filter(a => a !== "--write");
const scale = Number(scaleArg);
let failed = 0;
const check = (name, ok, detail) => { if (!ok) failed++; console.log(`${ok ? "PASS" : "FAIL"} ${name}: ${detail}`); };

// The control scale's regular box (scale.ts).
const BOX = 14;
const PLACES = ["window", "panel", "sidebar", "selected"];
// Where in an unchecked box its pixels are kept, in points: the middle, the top edge, the start
// edge and a point near a corner.
const KEPT = [[7, 7], [7, 0.25], [0.25, 7], [3.5, 2]];
const luma = p => (p[0] * 2126 + p[1] * 7152 + p[2] * 722) / 10000;

const fixture = (() => {
  try { return JSON.parse(readFileSync(FIXTURE, "utf8")); } catch { return {}; }
})();

for (const [kind, title, on, off] of [
  ["checkbox", "checkbox", p => `${p}-on`, p => [`${p}-off`, `${p}-off-pressed`]],
  ["radio", "radio-group", p => `${p}-radio-on`, p => [`${p}-radio-off`, `${p}-radio-held`]],
]) {
  const file = readdirSync(dir).find(f => f.endsWith(`--${title}.tree.json`));
  if (!file) { check(`toggle-look.${kind}.found`, false, `no entry ${title} in ${dir}`); continue; }
  const tree = JSON.parse(readFileSync(join(dir, file), "utf8"));
  const [ox, oy] = tree.bounds;
  const byId = new Map();
  (function walk(n) { if (n.id) byId.set(n.id, n); for (const c of n.children ?? []) walk(c); })(tree);
  for (const mode of ["light", "dark"]) {
    const pic = readPng(join(dir, file.replace(".tree.json", `.${mode}.png`)), scale);
    // A pixel of the box of the control `id`, at a point from the box's corner.
    const pixel = (id, x, y) => {
      const [rx, ry, , rh] = byId.get(id).bounds;
      return [...at(pic, Math.floor((rx - ox + x) * scale), Math.floor((ry - oy + (rh - BOX) / 2 + y) * scale))].slice(0, 3);
    };
    for (const place of PLACES) {
      const name = `toggle-look.${kind}.${place}.${mode}.${scale}x`;
      const ids = [on(place), ...off(place)];
      const missing = ids.filter(id => !byId.has(id));
      if (missing.length) { check(`${name}.found`, false, `no ${missing.join(", ")}`); continue; }
      const x = kind === "radio" ? 7 : 3.5;
      const [top, bottom] = [pixel(on(place), x, 2), pixel(on(place), x, 12)];
      check(`${name}.lit`, luma(top) - luma(bottom) >= 6, `top ${top}, bottom ${bottom}`);
      if (place === "selected") {
        const [edge, row] = [pixel(on(place), 0.25, 7), pixel(on(place), -2, 7)];
        check(`${name}.edge`, luma(row) - luma(edge) >= 6, `edge ${edge}, row ${row}`);
      }
      for (const id of off(place)) {
        const drawn = KEPT.map(([px, py]) => pixel(id, px, py));
        const key = `${scale}x.${mode}.${id}`;
        if (shouldWrite) { fixture[key] = drawn; continue; }
        const was = fixture[key];
        check(`${name}.off`, !!was && was.every((c, i) => c.every((v, j) => Math.abs(v - drawn[i][j]) <= 3)), `${JSON.stringify(drawn)}, kept ${JSON.stringify(was)}`);
      }
    }
  }
}
if (shouldWrite) { writeFileSync(FIXTURE, JSON.stringify(fixture).replaceAll('],"', '],\n"') + "\n"); }
process.exit(failed);
