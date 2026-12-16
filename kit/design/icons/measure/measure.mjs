// Rasterises every concept icon of every set with resvg and measures alignment, size and weight.
//
//   node measure.mjs <pkgDir> <out.json>
//
// <pkgDir> is a folder where the Iconify JSON packages and @resvg/resvg-js are installed with npm
// (see README.md). Output: one JSON file with per-icon numbers, per-set summaries, and a 16 px
// render of each icon (alpha bytes) for the alignment view of the comparison page.
//
// What is measured, per icon, at a target size S (16 and 20 px):
//   - The ink's bounding box, from a 10x render thresholded at 50% alpha, in px at S: how far its
//     centre is from the icon box's centre (dx, dy), and how much of the box it spans (extent:
//     the larger of width and height over S).
//   - The alpha-weighted centroid (the optical centre of mass), as an offset from the box centre.
//   - Coverage: the sum of alpha of the S-px render over S*S (visual weight).
//   - Crispness: of the pixels touched by ink at S, the share that are at least 90% opaque.
//   - Line weight estimate (outline drawings): 2 * ink area / ink perimeter on the 10x render,
//     which equals the stroke width for thin strokes; reported in px at S. Also the stroke-width
//     written in the SVG, where the set draws with strokes, scaled to px at S.
import { createRequire } from 'node:module';
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { concepts, sets } from './concepts.mjs';
import { resolveSet, svgDoc } from './load.mjs';

const [pkgDir, outPath] = process.argv.slice(2);
if (!pkgDir || !outPath) { console.error('usage: node measure.mjs <pkgDir> <out.json>'); process.exit(2); }
const { Resvg } = createRequire(join(pkgDir, 'package.json'))('@resvg/resvg-js');

function render(icon, px) {
  const r = new Resvg(svgDoc(icon, px), { fitTo: { mode: 'width', value: px } }).render();
  const a = new Uint8Array(r.width * r.height), rgba = r.pixels; // `pixels` copies on each access
  for (let i = 0; i < a.length; i++) a[i] = rgba[i * 4 + 3];
  return { w: r.width, h: r.height, a };
}

function measure(icon, S) {
  const lo = render(icon, S);
  const K = 10, hi = render(icon, S * K), N = S * K;
  let x0 = N, y0 = N, x1 = -1, y1 = -1, sum = 0, cx = 0, cy = 0, area = 0, perim = 0;
  for (let y = 0; y < N; y++) for (let x = 0; x < N; x++) {
    const v = hi.a[y * N + x];
    if (v) { sum += v; cx += v * (x + 0.5); cy += v * (y + 0.5); }
    if (v >= 128) {
      area++;
      if (x < x0) x0 = x; if (x > x1) x1 = x; if (y < y0) y0 = y; if (y > y1) y1 = y;
      const n = (xx, yy) => xx < 0 || yy < 0 || xx >= N || yy >= N || hi.a[yy * N + xx] < 128;
      if (n(x - 1, y) || n(x + 1, y) || n(x, y - 1) || n(x, y + 1)) perim++;
    }
  }
  if (x1 < 0) return null;
  const bx0 = x0 / K, by0 = y0 / K, bx1 = (x1 + 1) / K, by1 = (y1 + 1) / K;
  let cov = 0, touched = 0, solid = 0;
  for (const v of lo.a) { cov += v; if (v >= 26) touched++; if (v >= 230) solid++; }
  const r2 = (v) => Math.round(v * 100) / 100;
  return {
    bbox: [bx0, by0, bx1, by1].map(r2),
    dx: r2((bx0 + bx1) / 2 - S / 2), dy: r2((by0 + by1) / 2 - S / 2),
    extent: r2(Math.max(bx1 - bx0, by1 - by0) / S),
    gx: r2(cx / sum / K - S / 2), gy: r2(cy / sum / K - S / 2),
    coverage: r2((100 * cov) / 255 / (S * S)),
    crisp: r2(touched ? (100 * solid) / touched : 0),
    line: r2((2 * area) / Math.max(perim, 1) / K),
    // The 16 px render itself: 256 alpha bytes, base64, for the page's pixel-grid view.
    px: S === 16 ? Buffer.from(lo.a).toString('base64') : undefined,
  };
}

function svgStroke(icon, S) {
  const m = [...icon.body.matchAll(/stroke-width="([\d.]+)"/g)].map((x) => +x[1]);
  if (!m.length) return null;
  return Math.round((Math.max(...m) * S * 100) / icon.width) / 100;
}

const stats = (xs) => {
  const v = xs.filter((x) => x != null && !Number.isNaN(x));
  if (!v.length) return null;
  const n = v.length, mean = v.reduce((a, b) => a + b, 0) / n;
  const sd = Math.sqrt(v.reduce((a, b) => a + (b - mean) ** 2, 0) / n);
  const s = [...v].sort((a, b) => a - b), q = (p) => s[Math.min(n - 1, Math.floor(p * n))];
  const r = (x) => Math.round(x * 100) / 100;
  return { n, mean: r(mean), sd: r(sd), min: r(s[0]), p10: r(q(0.1)), median: r(q(0.5)), p90: r(q(0.9)), max: r(s[n - 1]), meanAbs: r(v.reduce((a, b) => a + Math.abs(b), 0) / n), maxAbs: r(Math.max(...v.map(Math.abs))) };
};

const out = { generated: new Date().toISOString().slice(0, 10), sizes: [16, 20], sets: {} };
for (const key of Object.keys(sets)) {
  const s = sets[key];
  const perSize = {};
  for (const S of [16, 20]) {
    const { icons } = resolveSet(pkgDir, key, { size: s.sized ? S : undefined });
    const rows = {};
    for (const c of concepts) {
      const r = icons[c];
      if (!r || r.missing) { rows[c] = null; continue; }
      const o = measure(r.o, S), f = r.f ? measure(r.f, S) : null;
      rows[c] = { oName: r.oName, fName: r.fName, linear: r.linear, drawnAt: r.drawnAt, o, f, stroke: svgStroke(r.o, S) };
    }
    const present = concepts.filter((c) => rows[c]);
    const fillable = present.filter((c) => !rows[c].linear);
    const twins = fillable.filter((c) => rows[c].f);
    // A twin "keeps the outline" when every edge of its ink box is within 0.5 px (at 16 px) of the outline's.
    const tol = (0.5 * S) / 16;
    const same = twins.filter((c) => rows[c].o.bbox.every((v, i) => Math.abs(v - rows[c].f.bbox[i]) <= tol));
    const O = present.map((c) => rows[c].o), F = present.filter((c) => rows[c].f).map((c) => rows[c].f);
    const pick = (arr, k) => arr.map((m) => m[k]);
    const offCentre = O.filter((m) => Math.hypot(m.dx, m.dy) > (0.5 * S) / 16).length;
    perSize[S] = {
      rows,
      summary: {
        concepts: present.length, fillable: fillable.length, twins: twins.length, twinsSameBox: same.length,
        offCentre,
        // How far twins move from their outline: the largest edge difference of the ink boxes,
        // and of the centres, over the twins (px at S). Coverage of the filled twins over shapes.
        twinEdge: stats(twins.map((c) => Math.max(...rows[c].o.bbox.map((v, i) => Math.abs(v - rows[c].f.bbox[i]))))),
        twinShift: stats(twins.map((c) => Math.hypot(rows[c].o.dx - rows[c].f.dx, rows[c].o.dy - rows[c].f.dy))),
        twinCoverage: stats(twins.map((c) => rows[c].f.coverage)),
        dx: stats(pick(O, 'dx')), dy: stats(pick(O, 'dy')), gx: stats(pick(O, 'gx')), gy: stats(pick(O, 'gy')),
        extent: stats(pick(O, 'extent')), coverage: stats(pick(O, 'coverage')), crisp: stats(pick(O, 'crisp')),
        line: stats(pick(O, 'line')),
        // The same, over the concepts that are shapes rather than strokes (folder, bell, user...):
        // these should all look about the same size, so their spread is the optical-size spread.
        shapes: {
          extent: stats(fillable.map((c) => rows[c].o.extent)),
          coverage: stats(fillable.map((c) => rows[c].o.coverage)),
          gx: stats(fillable.map((c) => rows[c].o.gx)), gy: stats(fillable.map((c) => rows[c].o.gy)),
        },
        stroke: [...new Set(present.map((c) => rows[c].stroke).filter((x) => x != null))],
        fill: F.length ? { dx: stats(pick(F, 'dx')), dy: stats(pick(F, 'dy')), extent: stats(pick(F, 'extent')), coverage: stats(pick(F, 'coverage')), crisp: stats(pick(F, 'crisp')) } : null,
      },
    };
  }
  out.sets[key] = { label: s.label, perSize };
  const m = perSize[16].summary;
  const sh = m.shapes;
  console.log(`${s.label.padEnd(18)} n=${m.concepts} twins=${m.twins}/${m.fillable} sameBox=${m.twinsSameBox} off>0.5=${m.offCentre} dx(sd)=${m.dx.sd} dy(sd)=${m.dy.sd} shapeExtent=${sh.extent.median}±${sh.extent.sd} [${sh.extent.min}-${sh.extent.max}] shapeCov=${sh.coverage.mean}±${sh.coverage.sd} g(sd)=${sh.gx.sd}/${sh.gy.sd} crisp=${m.crisp.mean} line=${m.line.median} stroke=${m.stroke.join('/')}`);
}
writeFileSync(outPath, JSON.stringify(out));
