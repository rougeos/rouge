// Continuous corners against an exact rendering of the curve they should follow.
//
//   node test/corners-vs-reference.mjs <snapshot folder> <resvg binary> [scale] [--max px]
//        [--arcs-unchanged <earlier snapshot folder>]
//
// The curve (kit/design/tokens.md, "Corners"): at a nominal radius r each corner is a quarter
// superellipse |x|^n + |y|^n = 1 with n = 2^1.5, spanning e = 1.25 r along each edge (clamped to
// half the shorter side); a pill (r at least half the shorter side) spans that half with
// n = 2^1.1. For each labelled box of the "Corner outlines" entry this writes the exact outline
// as an SVG path (each corner a 400-point polyline), renders it with resvg at the box's device
// size, and compares the two pictures: for every row through the top corners and every column
// through the side corners, where the edge lies (the covered share of the run), ours against
// the exact outline (resvg measured the same way is the control). It prints the largest edge
// deviation per box, in device pixels, and exits non-zero when one exceeds --max (default 0.25).
import { readFileSync, writeFileSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { execFileSync } from "node:child_process";
import { readPng, devBox, at, round } from "./picture.mjs";

const args = process.argv.slice(2);
const maxAt = args.indexOf("--max");
const limit = maxAt >= 0 ? Number(args.splice(maxAt, 2)[1]) : 0.25;
const arcsAt = args.indexOf("--arcs-unchanged");
const arcsAgainst = arcsAt >= 0 ? args.splice(arcsAt, 2)[1] : null;
const [dir, resvg, scaleArg = "2"] = args;
const scale = Number(scaleArg);
const slug = "components-foundations--corner-outlines";
const tree = JSON.parse(readFileSync(join(dir, `${slug}.tree.json`), "utf8"));
const pic = readPng(join(dir, `${slug}.light.png`), scale);
const [ox, oy] = tree.bounds;
const tmp = mkdtempSync(join(tmpdir(), "corners-"));

/** The exact outline of a w x h box (device px) with continuous corners of nominal radius r. */
export function outline(w, h, r) {
  const m = Math.min(w, h) / 2;
  const pill = r >= m;
  const e = pill ? m : Math.min(1.25 * r, m);
  const n = pill ? 2 ** 1.1 : 2 ** 1.5;
  const pts = [];
  // Corner centres, clockwise from the top left, and the quadrant each corner sweeps.
  const corners = [[e, e, Math.PI, 1.5 * Math.PI], [w - e, e, 1.5 * Math.PI, 2 * Math.PI], [w - e, h - e, 0, 0.5 * Math.PI], [e, h - e, 0.5 * Math.PI, Math.PI]];
  for (const [cx, cy, a0, a1] of corners) {
    for (let k = 0; k <= 400; k++) {
      const t = a0 + ((a1 - a0) * k) / 400;
      const c = Math.cos(t), s = Math.sin(t);
      pts.push([cx + e * Math.sign(c) * Math.abs(c) ** (2 / n), cy + e * Math.sign(s) * Math.abs(s) ** (2 / n)]);
    }
  }
  return { pts, d: `M${pts.map((p) => p.map((v) => v.toFixed(4)).join(",")).join("L")}Z` };
}

/** Distance from point q to the closed polyline pts. */
function distance(q, pts) {
  let best = Infinity;
  for (let i = 0; i < pts.length; i++) {
    const a = pts[i], b = pts[(i + 1) % pts.length];
    const ab = [b[0] - a[0], b[1] - a[1]], aq = [q[0] - a[0], q[1] - a[1]];
    const t = Math.max(0, Math.min(1, (aq[0] * ab[0] + aq[1] * ab[1]) / (ab[0] * ab[0] + ab[1] * ab[1] || 1)));
    best = Math.min(best, Math.hypot(aq[0] - ab[0] * t, aq[1] - ab[1] * t));
  }
  return best;
}

const cover = (p, bg, fg) => Math.min(1, Math.max(0, (bg - (p[0] + p[1] + p[2]) / 3) / (bg - fg)));
const rows = [];
(function walk(n) {
  if (n.role === "image" && /^corner@/.test(n.label ?? "")) {
    const label = n.label.slice(7);
    const r = label === "pill" ? 1e6 : Number(label.slice(1));
    const box = [n.bounds[0] - ox, n.bounds[1] - oy, n.bounds[2], n.bounds[3]];
    const [x0, y0, x1, y1] = devBox(pic, box);
    const w = x1 - x0, h = y1 - y0;
    const shape = outline(w, h, r * scale);
    const svg = join(tmp, "c.svg"), png = join(tmp, "c.png");
    writeFileSync(svg, `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}"><rect width="${w}" height="${h}" fill="#fff"/><path d="${shape.d}" fill="#000"/></svg>`);
    execFileSync(resvg, ["-w", String(w), "-h", String(h), svg, png]);
    const ref = readPng(png, 1);
    const bg = (at(pic, x0 - 2, y0 - 2).slice(0, 3).reduce((a, b) => a + b) / 3);
    const fg = (at(pic, x0 + (w >> 1), y0 + (h >> 1)).slice(0, 3).reduce((a, b) => a + b) / 3);
    const reach = Math.ceil(Math.min(Math.min(w, h) / 2, r >= Math.min(w, h) / 2 ? 1e9 : 1.25 * r * scale)) + 1;
    // Edge points: in each row through a corner, the edge's x is the uncovered share of the run
    // from the box's side (exact for a straight edge crossing the row); in each column, its y.
    // Each point's distance to the exact outline is the deviation; resvg's picture, measured the
    // same way, is the control (what the measurement itself contributes).
    const measure = (img, ix, iy, bgv, fgv) => {
      let worst = 0;
      const c = (x, y) => cover(at(img, ix + x, iy + y), bgv, fgv);
      for (let y = 0; y < reach; y++) for (const [yy, side] of [[y, 0], [h - 1 - y, 0], [y, 1], [h - 1 - y, 1]]) {
        let run = 0;
        for (let k = 0; k < reach; k++) run += 1 - c(side ? w - 1 - k : k, yy);
        if (run <= 0.02 || run >= reach - 0.02) continue;
        worst = Math.max(worst, distance([side ? w - run : run, yy + 0.5], shape.pts));
      }
      for (let x = 0; x < reach; x++) for (const [xx, side] of [[x, 0], [w - 1 - x, 0], [x, 1], [w - 1 - x, 1]]) {
        let run = 0;
        for (let k = 0; k < reach; k++) run += 1 - c(xx, side ? h - 1 - k : k);
        if (run <= 0.02 || run >= reach - 0.02) continue;
        worst = Math.max(worst, distance([xx + 0.5, side ? h - run : run], shape.pts));
      }
      return worst;
    };
    const worst = measure(pic, x0, y0, bg, fg);
    const control = measure(ref, 0, 0, 255, 0);
    rows.push({ box: label, device: [w, h], largest_edge_deviation_px: round(worst), resvg_control_px: round(control) });
  }
  for (const c of n.children ?? []) walk(c);
})(tree);
rmSync(tmp, { recursive: true });
for (const r of rows) console.log(JSON.stringify(r));
const worst = rows.reduce((m, r) => Math.max(m, r.largest_edge_deviation_px), 0);
console.log(`\n${rows.length} boxes at scale ${scale}; largest edge deviation ${worst} device px (limit ${limit})`);

// With --arcs-unchanged <folder>: the circular boxes (`arc@…`, no continuous choice) must be
// identical, pixel for pixel with a 3 px margin, to the same entry rendered in <folder> (for
// instance by the renderer before a change to the continuous curve).
let arcsChanged = 0;
if (arcsAgainst) {
  const before = readPng(join(arcsAgainst, `${slug}.light.png`), scale);
  (function walk(n) {
    if (/^arc@/.test(n.label ?? "")) {
      const [x0, y0, x1, y1] = devBox(pic, [n.bounds[0] - ox, n.bounds[1] - oy, n.bounds[2], n.bounds[3]]);
      let diff = 0;
      for (let y = y0 - 3; y < y1 + 3; y++) for (let x = x0 - 3; x < x1 + 3; x++) {
        const a = at(pic, x, y), b = at(before, x, y);
        if (a[0] !== b[0] || a[1] !== b[1] || a[2] !== b[2]) diff++;
      }
      console.log(JSON.stringify({ box: n.label, pixels_changed: diff }));
      arcsChanged += diff;
    }
    for (const c of n.children ?? []) walk(c);
  })(tree);
  console.log(`circular boxes: ${arcsChanged} pixels changed`);
}
process.exitCode = worst > limit || arcsChanged > 0 ? 1 : 0; // not process.exit(): see checks.mjs
