// A box that clips its content keeps its own shadow, as in CSS (T1047), on drawn pixels, from the
// snapshot of "Shadows: on boxes that clip their content" (src/ClippedShadow.canvas.tsx), in light
// and dark. Every arrangement is drawn twice, with a shadow (`<name>-cast`) and without
// (`<name>-plain`):
//
//   node test/clipped-shadow.mjs <snapshot folder> [scale]
//
// - shadow: the plate is darker below the box with one, and not below the other.
// - places: the box and everything in it have the same places in both.
// - inside: what is inside the box's outline is the same picture in both.
// - cut: nothing of the content shows outside the round corners.
// The exit status is the number of failed checks.
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { readPng, at } from "./picture.mjs";

const NAMES = ["column", "row", "placed", "least", "most", "bordered", "wrapped", "shaped", "floating", "squeezed"];

const [dir, scaleArg = "1"] = process.argv.slice(2);
const scale = Number(scaleArg);
let failed = 0;
const check = (name, ok, detail) => { if (!ok) failed++; console.log(`${ok ? "PASS" : "FAIL"} ${name}: ${detail}`); };

const file = readdirSync(dir).find((f) => /shadows-on-boxes-that-clip-their-content\.tree\.json$/.test(f));
if (!file) { console.log(`FAIL clipped-shadow: no "Shadows: on boxes that clip their content" entry in ${dir}`); process.exit(1); }
const slug = file.replace(/\.tree\.json$/, "");
const tree = JSON.parse(readFileSync(join(dir, file), "utf8"));
const [ox, oy] = tree.bounds;
const byId = {};
(function walk(n) { if (n.id) byId[n.id] = n; for (const c of n.children ?? []) walk(c); })(tree);
const box = (id) => { const n = byId[id]; if (!n) throw new Error(`${id} not in ${file}`); return [n.bounds[0] - ox, n.bounds[1] - oy, n.bounds[2], n.bounds[3]]; };

for (const name of NAMES) {
  const cast = box(`${name}-cast`), plain = box(`${name}-plain`);
  const parts = Object.keys(byId).filter((id) => id.startsWith(`${name}-plain-`) && id !== `${name}-plain-plate`);
  const moved = [[`${name}-cast`, cast, plain], ...parts.map((id) => {
    const [a, b] = [box(id.replace("-plain-", "-cast-")), box(id)];
    return [id, [a[0] - cast[0], a[1] - cast[1], a[2], a[3]], [b[0] - plain[0], b[1] - plain[1], b[2], b[3]]];
  })].filter(([, a, b], i) => a.some((v, k) => (i > 0 || k > 1) && Math.abs(v - b[k]) > 0.01));
  check(`clipped-shadow.${name}.places`, parts.length > 0 && moved.length === 0,
    moved.length ? moved.map(([id, a, b]) => `${id} at ${a.map((v) => v.toFixed(2))}, without a shadow ${b.map((v) => v.toFixed(2))}`).join("; ") : `${parts.length} parts of a box ${cast[2]} by ${cast[3]}`);

  for (const look of ["light", "dark"]) {
    const pic = readPng(join(dir, `${slug}.${look}.png`), scale);
    const plate = box(`${name}-plain-plate`);
    if ((plate[1] + plate[3]) * scale > pic.h) { check(`clipped-shadow.${name}.${look}`, false, `its plate ends at ${plate[1] + plate[3]} pt, below the picture's ${pic.h / scale}`); continue; }
    const ground = at(pic, Math.round((plate[0] + 2) * scale), Math.round((plate[1] + 2) * scale));
    const below = ([x, y, w, h]) => ground[0] - at(pic, Math.round((x + w / 2) * scale), Math.round((y + h + 4) * scale))[0];
    check(`clipped-shadow.${name}.${look}.shadow`, below(cast) >= 10 && Math.abs(below(plain)) <= 1, `4 pt below, ${below(cast)} levels darker than the plate; without a shadow ${below(plain)}`);

    const px = ([x, y], i, j) => at(pic, Math.round(x * scale) + i, Math.round(y * scale) + j);
    const [w, h] = [Math.round(plain[2] * scale), Math.round(plain[3] * scale)];
    const isGround = (i, j) => i < 0 || j < 0 || i >= w || j >= h || px(plain, i, j).slice(0, 3).every((v, k) => Math.abs(v - ground[k]) <= 1);
    let worst = 0, seen = 0, bled = 0, cut = 0;
    for (let j = 0; j < h; j++) for (let i = 0; i < w; i++) {
      const c = px(cast, i, j);
      if (isGround(i, j)) { cut++; if (Math.max(c[0], c[1], c[2]) - Math.min(c[0], c[1], c[2]) > 3) bled++; continue; }
      if ([-2, 2].some((d) => isGround(i + d, j) || isGround(i, j + d))) continue;
      seen++;
      const p = px(plain, i, j);
      for (let k = 0; k < 3; k++) worst = Math.max(worst, Math.abs(c[k] - p[k]));
    }
    check(`clipped-shadow.${name}.${look}.inside`, seen > 100 && worst <= 1, `${seen} pixels, ${worst} levels apart at most`);
    check(`clipped-shadow.${name}.${look}.cut`, cut > 0 && bled === 0, `${bled} of the ${cut} pixels outside the round corners have the content's color`);
  }
}
// Not process.exit(): see window-corner.mjs.
process.exitCode = failed;
