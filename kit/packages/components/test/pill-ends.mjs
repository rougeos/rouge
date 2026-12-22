// The ends of the bar's black pills on drawn pixels (T347; design/tokens.md, "The bar's black
// pills"), from the snapshot of "Pill ends (compare)", and the liquid scene's pill against the
// element's at the hand-over, from the snapshot of "Desktop: overlay from the black bar, the
// motion in stills (compare)":
//
//   node test/pill-ends.mjs <snapshot folder> [scale] [prototypes snapshot folder]
//
// - Each pill's height along its ends: for each device pixel column within an end's run, the
//   black's coverage summed down the column (in points), against the outline's exact height over
//   that column, light and dark, at the pill's size and at twice it. Today's pill
//   (`rounded-full corner-continuous`) against its superellipse of the half height m, exponent
//   2^1.1; the bar's (`corner-smoothing-bar-pill`) against |x / (1.25 m)|^2.5 + |y / m|^2 = 1. The
//   two outlines differ by 1 to 2 pt over the end, against a tolerance of `TOL`, so a bar's pill
//   drawn with today's end fails.
// - The hand-over (with the prototypes' folder): the overlay at rest, with its motion (the liquid
//   scene under the element, which adds what lies outside the element's pill) and without it (the
//   element alone): along each end, the two pictures' columns within a device pixel of each
//   other. A scene whose pill has another end than the element's adds a sliver round it.
// The exit status is the number of failed checks.
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { readPng, at } from "./picture.mjs";

const [dir, scaleArg = "1", protoDir] = process.argv.slice(2);
const scale = Number(scaleArg);
const TOL = 0.3;
let failed = 0;
const check = (name, ok, detail) => { if (!ok) failed++; console.log(`${ok ? "PASS" : "FAIL"} ${name}: ${detail}`); };

const load = (folder, pattern, what) => {
  const file = readdirSync(folder).find((f) => pattern.test(f));
  if (!file) { check(`pill-ends.found.${what}`, false, `no "${what}" entry in ${folder}`); return undefined; }
  const slug = file.replace(/\.tree\.json$/, "");
  const tree = JSON.parse(readFileSync(join(folder, file), "utf8"));
  const byId = {};
  (function walk(n) { if (n.id) byId[n.id] = n; for (const c of n.children ?? []) walk(c); })(tree);
  const pic = (mode) => readPng(join(folder, `${slug}.${mode}.png`), scale);
  return { origin: tree.bounds, byId, pic };
};

const lum = (p) => 0.2126 * p[0] + 0.7152 * p[1] + 0.0722 * p[2];

// The outline's depth in from the long edge at `t` points from the tip, for an end of half
// height m that runs `run` half heights with exponent n (`sd_pill_end`), or today's
// superellipse of the half height (`sd_continuous` on a pill).
const depth = (end, m, t) => {
  if (end === "today") {
    const n = 2 ** 1.1;
    if (t >= m) return 0;
    const a = 1 - t / m;
    return m * (1 - (1 - a ** n) ** (1 / n));
  }
  const run = 1.25, n = 2.5;
  if (t >= run * m) return 0;
  const a = 1 - t / (run * m);
  return m * (1 - Math.sqrt(1 - a ** n));
};

// The black's height over device column `x` of a pill in a picture, in points: its coverage
// against the backdrop read just above the pill, summed down the column.
const columnHeight = (pic, x, y0, y1, bg) => {
  let sum = 0;
  for (let y = y0; y < y1; y++) sum += Math.min(1, Math.max(0, (bg - lum(at(pic, x, y))) / bg));
  return sum / scale;
};

if (dir) {
  const shapes = load(dir, /pill-ends-compare\.tree\.json$/, "Pill ends (compare)");
  if (shapes) {
    for (const mode of ["light", "dark"]) {
      const pic = shapes.pic(mode);
      for (const [id, end] of [["pe-0-1x-today", "today"], ["pe-0-1x-bar", "bar"], ["pe-0-zoom-bar", "bar"], ["pe-1-1x-today", "today"], ["pe-1-1x-bar", "bar"], ["pe-1-zoom-bar", "bar"]]) {
        const node = shapes.byId[id];
        if (!node) { check(`pill-ends.${id}`, false, "not in the tree"); continue; }
        const [bx, by, bw, bh] = [node.bounds[0] - shapes.origin[0], node.bounds[1] - shapes.origin[1], node.bounds[2], node.bounds[3]];
        const m = bh / 2;
        const y0 = Math.floor(by * scale) - 2, y1 = Math.ceil((by + bh) * scale) + 2;
        const bg = lum(at(pic, Math.round((bx + bw / 2) * scale), y0 - 2));
        let worst = 0, where = 0, apart = 0;
        const reach = Math.ceil(1.25 * m * scale);
        for (let k = 0; k < reach; k++) {
          for (const side of [-1, 1]) {
            const x = side < 0 ? Math.floor(bx * scale) + k : Math.ceil((bx + bw) * scale) - 1 - k;
            // The column's exact height: the outline's, averaged over the column's width.
            const t0 = side < 0 ? x / scale - bx : bx + bw - (x + 1) / scale;
            let want = 0, today = 0;
            for (let s = 0; s < 8; s++) {
              const t = t0 + (s + 0.5) / (8 * scale);
              want += t <= 0 ? 0 : (bh - 2 * depth(end, m, t)) / 8;
              today += t <= 0 ? 0 : (bh - 2 * depth(end === "today" ? "bar" : "today", m, t)) / 8;
            }
            const got = columnHeight(pic, x, y0, y1, bg);
            const gap = Math.abs(got - want);
            if (gap > worst) { worst = gap; where = t0; }
            apart = Math.max(apart, Math.abs(today - want));
          }
        }
        check(`pill-ends.${id}.${mode}`, worst <= TOL && apart >= 3 * TOL,
          `the end's column heights within ${worst.toFixed(2)} pt of the ${end === "today" ? "superellipse of the half height" : "bar's end"} (worst ${where.toFixed(2)} pt from the tip; tolerance ${TOL}); the other end is up to ${apart.toFixed(2)} pt away`);
      }
    }
  }
}

if (protoDir) {
  const stills = load(protoDir, /overlay-from-the-black-bar-the-motion-in-stills-compare\.tree\.json$/, "Desktop: overlay from the black bar, the motion in stills (compare)");
  if (stills) {
    for (const mode of ["light", "dark"]) {
      const pic = stills.pic(mode);
      for (const kind of ["volume", "muted", "brightness"]) {
        const a = stills.byId[`still-rest-${kind}`], b = stills.byId[`still-flat-${kind}`];
        if (!a || !b) { check(`pill-ends.hand-over.${kind}`, false, "the pills are not in the tree"); continue; }
        const box = (n) => [n.bounds[0] - stills.origin[0], n.bounds[1] - stills.origin[1], n.bounds[2], n.bounds[3]];
        const [ax, ay, aw, ah] = box(a), [bx, by] = box(b);
        const dx = Math.round((bx - ax) * scale), dy = Math.round((by - ay) * scale);
        const m = ah / 2;
        const y0 = Math.floor(ay * scale) - 2, y1 = Math.ceil((ay + ah) * scale) + 2;
        let worst = 0;
        const reach = Math.ceil(1.25 * m * scale) + 2;
        for (let k = -2; k < reach; k++) {
          for (const side of [-1, 1]) {
            const x = side < 0 ? Math.floor(ax * scale) + k : Math.ceil((ax + aw) * scale) - 1 - k;
            // The local backdrop, under the pill in the picture without motion.
            const bg = Math.max(1, lum(at(pic, x + dx, y1 + dy + 2)));
            let diff = 0;
            for (let y = y0; y < y1; y++) diff += Math.abs(lum(at(pic, x, y)) - lum(at(pic, x + dx, y + dy))) / bg;
            worst = Math.max(worst, diff);
          }
        }
        check(`pill-ends.hand-over.${kind}.${mode}`, worst <= 1,
          `the scene's pill at rest and the element's alone differ by at most ${worst.toFixed(2)} device px in a column along the ends (at most 1)`);
      }
    }
  }
}
process.exit(failed);
