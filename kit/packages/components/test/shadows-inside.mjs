// T490, a trial that never lands: how far the inside of each box of "Shadows: inside a box" is
// from the same box without a shadow, in levels of 255.
//   node shadows-inside.mjs <snapshot folder> <scale> [<another folder: the opaque ones compared>]
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { readPng, at } from "./picture.mjs";
const [dir, s, other] = process.argv.slice(2), scale = Number(s);
const TOKENS = ["menu", "floating", "dialog", "window", "window-inactive"];
const file = readdirSync(dir).find((f) => /shadows-inside-a-box\.tree\.json$/.test(f));
const slug = file.replace(/\.tree\.json$/, ""), tree = JSON.parse(readFileSync(join(dir, file), "utf8"));
const [ox, oy] = tree.bounds, boxes = {};
(function walk(n) { if (n.id) boxes[n.id] = n.bounds; for (const c of n.children ?? []) walk(c); })(tree);
/** Differences of two boxes of the same size, pixel by pixel, where `keep(dx, dy)` (points from the nearest sides). */
function diff(pa, a, pb, b, keep) {
  const w = Math.round(a[2] * scale), h = Math.round(a[3] * scale), o = (r) => [Math.round((r[0] - ox) * scale), Math.round((r[1] - oy) * scale)];
  const [ax, ay] = o(a), [bx, by] = o(b);
  let n = 0, sum = 0, max = 0, moved = 0, sign = 0;
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
    if (!keep(Math.min(x + 0.5, w - x - 0.5) / scale, Math.min(y + 0.5, h - y - 0.5) / scale)) continue;
    const p = at(pa, ax + x, ay + y), q = at(pb, bx + x, by + y);
    const d = Math.max(...[0, 1, 2].map((k) => Math.abs(p[k] - q[k])));
    n++; sum += d; if (d) moved++; if (d > max) { max = d; sign = p[1] - q[1]; }
  }
  return `mean ${(sum / n).toFixed(1)} max ${max}${sign > 0 ? " lighter" : sign < 0 ? " darker" : ""} changed ${(100 * moved / n).toFixed(0)}%`;
}
const middle = (x, y) => x >= 30 && y >= 30, body = (x, y) => (x >= 2 && y >= 25) || (y >= 2 && x >= 25), corner = (x, y) => x < 25 && y < 25;
for (const ap of ["light", "dark"]) {
  const pic = readPng(join(dir, `${slug}.${ap}.png`), scale), o = other && readPng(join(other, `${slug}.${ap}.png`), scale);
  for (const t of TOKENS) {
    const b = (how) => { const r = boxes[`si-${t}-${how}`]; if (!r) throw new Error(`si-${t}-${how}`); return r; };
    const mid = (how) => { const r = b(how); return at(pic, Math.round((r[0] - ox + r[2] / 2) * scale), Math.round((r[1] - oy + r[3] / 2) * scale)).slice(0, 3).join(","); };
    for (const how of ["own", "blur", "under"]) console.log(`INSIDE s${scale} ${ap} ${t} ${how}: middle ${mid(how)} against ${mid("none")} | middle ${diff(pic, b(how), pic, b("none"), middle)} | all but corners ${diff(pic, b(how), pic, b("none"), body)}`);
    console.log(`OPAQUE s${scale} ${ap} ${t}: inside but corners ${diff(pic, b("opaque"), pic, b("opaque-none"), body)}`);
    if (o) for (const how of ["own", "under", "opaque"]) console.log(`AGAINST-OTHER s${scale} ${ap} ${t} ${how}: corners ${diff(o, b(how), pic, b(how), corner)} | rest ${diff(o, b(how), pic, b(how), body)}`);
  }
}
