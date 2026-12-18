// Icons at scale 1, checked on drawn pixels (T041): the "As drawn" row of the "Icons at 1x"
// entries, rendered by the renderer at scale 1 (black on white), against the model the entry's
// magnified pictures come from (src/icon-fit.ts).
//
//   node test/icons-at-1x-drawn.mjs <snapshot folder at scale 1>
//
// Checks, for each size's entry:
// - the model follows the renderer: the mean difference in coverage over an icon's pixels is at
//   most 0.06 (0 to 1), and the share of touched pixels that are fully opaque within 0.15;
// - fitting does what it says, on the renderer's own pixels: for the icons made of straight
//   stems, the fitted drawing's crisp share is at least 0.7 and above today's.
// Prints one line per icon and a summary; the exit status is the number of failed checks.
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import * as icons from "@rouge-kit/icons";
import { readPng, devBox, at } from "./picture.mjs";
import { drawing, raster, crisp } from "../src/icon-fit.ts";

const [dir] = process.argv.slice(2);
const STRAIGHT = new Set(["plus", "panel-left", "folder", "calendar", "file", "trash"]);
const camel = (n) => n.replace(/-([a-z0-9])/g, (_, x) => x.toUpperCase());
let failed = 0;
const fail = (msg) => { failed++; console.log(`FAIL ${msg}`); };

const slugs = readdirSync(dir).filter((f) => /icons-at-1x-\d+-px\.tree\.json$/.test(f)).map((f) => f.replace(/\.tree\.json$/, ""));
if (!slugs.length) fail(`no "Icons at 1x" entries in ${dir}`);
for (const slug of slugs) {
  const tree = JSON.parse(readFileSync(join(dir, `${slug}.tree.json`), "utf8"));
  const pic = readPng(join(dir, `${slug}.light.png`), 1);
  const [ox, oy] = tree.bounds;
  const found = [];
  (function walk(n) { if (n.role === "image" && /^\w+:[\w-]+@\d+$/.test(n.label ?? "")) found.push(n); for (const c of n.children ?? []) walk(c); })(tree);
  const got = {};
  for (const n of found) {
    const [mode, rest] = n.label.split(":");
    const [full, size] = rest.split("@");
    const filled = full.endsWith("-filled");
    const name = filled ? full.slice(0, -7) : full;
    const px = Number(size);
    const icon = icons[camel(name)];
    const d = drawing(icon, px, 1.75, filled, mode);
    const model = raster(d);
    const [x0, y0, x1, y1] = devBox(pic, [n.bounds[0] - ox, n.bounds[1] - oy, n.bounds[2], n.bounds[3]]);
    if (x1 - x0 !== px || y1 - y0 !== px) { fail(`${n.label}: drawn box ${x1 - x0}×${y1 - y0}, not ${px}×${px}`); continue; }
    const drawn = new Float32Array(px * px);
    let diff = 0;
    for (let y = 0; y < px; y++) for (let x = 0; x < px; x++) {
      const p = at(pic, x0 + x, y0 + y);
      const c = Math.max(0, Math.min(1, (255 - (p[0] + p[1] + p[2]) / 3) / 255));
      drawn[y * px + x] = c;
      diff += Math.abs(c - model[y * px + x]);
    }
    const r = { mean_diff: diff / (px * px), drawn: crisp(drawn), model: crisp(model) };
    got[n.label] = r;
    console.log(`${n.label.padEnd(34)} crisp drawn ${r.drawn.toFixed(2)} model ${r.model.toFixed(2)}  mean difference ${r.mean_diff.toFixed(3)}`);
    if (r.mean_diff > 0.06) fail(`${n.label}: the model differs from the drawing by ${r.mean_diff.toFixed(3)} on average`);
    if (Math.abs(r.drawn - r.model) > 0.15) fail(`${n.label}: crisp share drawn ${r.drawn.toFixed(2)}, model ${r.model.toFixed(2)}`);
  }
  for (const label of Object.keys(got).filter((l) => l.startsWith("fitted:"))) {
    const name = label.slice(7).split("@")[0].replace(/-filled$/, "");
    if (!STRAIGHT.has(name)) continue;
    const today = got[label.replace(/^fitted:/, "today:")];
    const fitted = got[label];
    if (!today) continue;
    if (fitted.drawn < 0.7 || fitted.drawn <= today.drawn) fail(`${label}: fitted is ${fitted.drawn.toFixed(2)} crisp on drawn pixels, today ${today.drawn.toFixed(2)}`);
  }
  const all = Object.values(got);
  console.log(`${slug}: ${all.length} icons; mean difference ${(all.reduce((s, r) => s + r.mean_diff, 0) / (all.length || 1)).toFixed(3)}`);
}
console.log(failed ? `${failed} failed` : "all passed");
process.exit(failed);
