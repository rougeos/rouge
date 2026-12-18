// Blur on drawn pixels (T061), from the snapshots of the "Lab/Blur test" entries
// (apps/prototypes/materials/blur-test.canvas.tsx):
//
//   node test/blur.mjs <snapshot folder> [scale]
//
// - By radius: a backdrop blur over a sharp black and white edge spreads it as a Gaussian of the
//   radius (the radius is the standard deviation, as in CSS): the edge's 10 to 90% width is 2.563
//   times the radius, and the profile keeps within a few percent of the Gaussian's.
// - Over detail: the 1 pt stripes are gone under every blur and full beside it, in the strip with
//   the same fill and no blur; the element's own edge stays sharp (full contrast one device pixel
//   outside, none one pixel inside); outside its rounded corners the content is drawn untouched.
// - The element's own blur spreads its own edge the same way.
// - The cases: a bar over a scroller shows what the scroller shows now (its end), a popup in the
//   overlay layer blurs the content under it, a blur inside a clipped rounded parent stays inside
//   the parent's corners, a blur at fractional positions keeps sharp edges where layout puts them,
//   and a blurred popup over a blurred bar blurs the bar's blurred pixels.
// Prints the measured numbers beside what a Gaussian gives. The exit status is the number of
// failed checks.
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { readPng, at } from "./picture.mjs";

const [dir, scaleArg = "1", appearance = "light"] = process.argv.slice(2);
const scale = Number(scaleArg);
let failed = 0;
const check = (name, ok, detail) => { if (!ok) failed++; console.log(`${ok ? "PASS" : "FAIL"} ${name}: ${detail}`); };
const f2 = (v) => (Math.round(v * 100) / 100).toFixed(2);

function load(re) {
  const file = readdirSync(dir).find((f) => re.test(f));
  if (!file) return null;
  const slug = file.replace(/\.tree\.json$/, "");
  const tree = JSON.parse(readFileSync(join(dir, file), "utf8"));
  const pic = readPng(join(dir, `${slug}.${appearance}.png`), scale);
  const [ox, oy] = tree.bounds;
  const byId = {};
  (function walk(n) { if (n.id) byId[n.id] = n; for (const c of n.children ?? []) walk(c); })(tree);
  // A node's box in device pixels, [x0, y0, x1, y1] as fractions (not rounded).
  const box = (id) => {
    const n = byId[id];
    if (!n) throw new Error(`${id} is not in ${file}`);
    const [x, y, w, h] = n.bounds;
    return [(x - ox) * scale, (y - oy) * scale, (x - ox + w) * scale, (y - oy + h) * scale];
  };
  return { pic, box, byId };
}

// Grey level 0..1 of a pixel (the mean of the channels; the test content is black and white).
const lum = (pic, x, y) => { const p = at(pic, x, y); return (p[0] + p[1] + p[2]) / 765; };
// The same, in linear light.
const lin = (v) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4);
// The mean of each column over rows [y0, y1).
const columns = (pic, x0, x1, y0, y1) => {
  const out = [];
  for (let x = x0; x < x1; x++) { let s = 0; for (let y = y0; y < y1; y++) s += lum(pic, x, y); out.push(s / (y1 - y0)); }
  return out;
};
// max - min of a row's grey levels over [x0, x1).
const rowContrast = (pic, y, x0, x1) => {
  let lo = 1, hi = 0;
  for (let x = x0; x < x1; x++) { const v = lum(pic, x, y); lo = Math.min(lo, v); hi = Math.max(hi, v); }
  return hi - lo;
};
// The standard normal's cumulative distribution (Abramowitz and Stegun 7.1.26 through erf).
const phi = (z) => {
  const t = 1 / (1 + 0.3275911 * Math.abs(z) / Math.SQRT2);
  const e = 1 - ((((1.061405429 * t - 1.453152027) * t + 1.421413741) * t - 0.284496736) * t + 0.254829592) * t * Math.exp(-z * z / 2);
  return z >= 0 ? (1 + e) / 2 : (1 - e) / 2;
};

/** An edge's 10 to 90% width (device pixels) in a profile, and where it crosses 50%. */
function spread(profile, toLinear = false) {
  const p = toLinear ? profile.map(lin) : profile;
  const n = p.length, k = Math.max(2, Math.floor(n / 20));
  const lo = p.slice(0, k).reduce((a, b) => a + b, 0) / k, hi = p.slice(n - k).reduce((a, b) => a + b, 0) / k;
  const cross = (f) => {
    const t = lo + (hi - lo) * f;
    for (let i = 1; i < n; i++) if (p[i - 1] < t && p[i] >= t) return i - 1 + (t - p[i - 1]) / (p[i] - p[i - 1]);
    return NaN;
  };
  return { width: cross(0.9) - cross(0.1), mid: cross(0.5), lo, hi, norm: p.map((v) => (v - lo) / (hi - lo || 1)) };
}

// ---------------------------------------------------------------- by radius

// The middle rows of an element over (or of) the edge, across four radii either side of the edge
// (at least 20 pt): its 10 to 90% width against a Gaussian's, and its profile against the Gaussian's.
function edgeAt(name, pic, b, r) {
  const [x0, y0, x1, y1] = b;
  const cx = (x0 + x1) / 2, reach = Math.max(4 * r, 20) * scale;
  const cy = Math.round((y0 + y1) / 2), half = Math.round(8 * scale);
  const prof = columns(pic, Math.round(cx - reach), Math.round(cx + reach), cy - half, cy + half);
  const s = spread(prof), sl = spread(prof, true);
  const sigma = s.width / 2.5631 / scale, sigmaLin = sl.width / 2.5631 / scale;
  let worst = 0;
  if (r > 0) for (let i = 0; i < s.norm.length; i++) worst = Math.max(worst, Math.abs(s.norm[i] - phi((i - s.mid) / (r * scale))));
  const ends = `ends ${f2(s.lo)} and ${f2(s.hi)}`;
  if (r === 0) return check(`${name}.0`, s.width <= 1.01, `no blur: 10-90% width ${f2(s.width)} px; ${ends}`);
  check(`${name}.${r}`, Math.abs(sigma - r) <= Math.max(1, r * 0.15) && worst <= 0.06,
    `measured sigma ${f2(sigma)} pt (sRGB) / ${f2(sigmaLin)} pt (linear light), expected ${r}; 10-90% width ${f2(s.width / scale)} pt, a Gaussian's ${f2(2.5631 * r)}; largest gap to the Gaussian's profile ${f2(worst * 100)}%; ${ends}`);
}

const radius = load(/blur-test-backdrop-blur-by-radius\.tree\.json$/);
if (!radius) check("blur.radius.found", false, `no "Blur test: backdrop blur by radius" entry in ${dir}`);
else for (const r of [0, 4, 8, 20, 30, 60]) edgeAt("blur.radius", radius.pic, radius.box(`edge-blur-${r}`), r);

const self = load(/blur-test-element-blur-by-radius\.tree\.json$/);
if (!self) check("blur.self.found", false, `no "Blur test: element blur by radius" entry in ${dir}`);
else for (const r of [0, 4, 8, 20, 30]) edgeAt("blur.self", self.pic, self.box(`self-blur-${r}`), r);

// ---------------------------------------------------------------- over detail

const detail = load(/blur-test-over-detail-and-of-the-element\.tree\.json$/);
if (!detail) check("blur.detail.found", false, `no "Blur test: over detail" entry in ${dir}`);
else {
  const { pic, box } = detail;
  for (const r of [0, 4, 8, 20, 30]) {
    const [x0, y0, x1, y1] = box(`detail-blur-${r}`);
    const [sx0, , sx1] = box(`detail-strip-${r}`);
    const X0 = Math.ceil(x0) + 2 * scale, X1 = Math.floor(x1) - 2 * scale;
    // The stripes (the cell's top 48 pt; the element starts 12 pt down).
    const yIn = Math.ceil(y0) + Math.round(16 * scale), yOut = Math.floor(y0) - 1;
    const under = rowContrast(pic, yIn, X0 + 16 * scale, X1 - 16 * scale);
    const strip = rowContrast(pic, yIn, Math.ceil(sx0) + 2 * scale, Math.floor(sx1) - 2 * scale);
    const outside = rowContrast(pic, yOut, X0, X1);
    const firstIn = rowContrast(pic, Math.ceil(y0), X0 + 16 * scale, X1 - 16 * scale);
    // The 1 pt stripes have a period of 2 pt: a Gaussian of r pt keeps exp(-2 pi^2 r^2 / 4) of them.
    const keep = Math.exp(-2 * Math.PI ** 2 * r * r / 4);
    if (r === 0) {
      check("blur.detail.0", under >= 0.7 && strip >= 0.7, `no blur: stripes' contrast ${f2(under)} under the element, ${f2(strip)} in the strip`);
      continue;
    }
    check(`blur.detail.${r}.stripes`, under <= Math.max(0.05, keep + 0.05) && strip >= 0.7,
      `stripes' contrast under the blur ${f2(under)} (a Gaussian keeps ${keep.toExponential(1)}), beside it with the same fill and no blur ${f2(strip)}`);
    check(`blur.detail.${r}.edge`, outside >= 0.7 && firstIn <= 0.25,
      `contrast one pixel above the element ${f2(outside)}, in its first pixel row ${f2(firstIn)}`);
    // Outside the rounded corner (16 pt) at the top start: the stripes untouched. They are
    // vertical, so each pixel there should equal the one above the element in its column.
    const R = 16 * scale;
    let worst = 0, n = 0;
    for (let dy = 0; dy < R; dy++) for (let dx = 0; dx < R; dx++) {
      // The curve's antialiased band and inside. The blur's own mask is a little softer than a
      // fill's at scale 2 (up to about 2 px off the curve, against a fill's 1.5), so a point of
      // band at every scale, and a pixel more.
      if (Math.hypot(R - (dx + 0.5), R - (dy + 0.5)) < R + scale + 1) continue;
      const x = Math.round(x0) + dx;
      worst = Math.max(worst, Math.abs(lum(pic, x, Math.round(y0) + dy) - lum(pic, x, yOut))); n++;
    }
    check(`blur.detail.${r}.corner`, n > 0 && worst <= 0.02, `outside the 16 pt corner (${n} pixels, from ${scale + 1} px off the curve) the largest difference from the stripes above the element is ${f2(worst * 100)}%`);
  }
}

// ---------------------------------------------------------------- cases

const cases = load(/blur-test-scroller-popup-clip-fractions-nesting\.tree\.json$/);
if (!cases) check("blur.cases.found", false, `no "Blur test: scroller, popup, …" entry in ${dir}`);
else {
  const { pic, box } = cases;
  const meanRgb = (x0, y0, x1, y1) => {
    const s = [0, 0, 0]; let n = 0;
    for (let y = Math.ceil(y0); y < Math.floor(y1); y++) for (let x = Math.ceil(x0); x < Math.floor(x1); x++) { const p = at(pic, x, y); s[0] += p[0]; s[1] += p[1]; s[2] += p[2]; n++; }
    return s.map((v) => Math.round(v / n));
  };
  const std = (x0, y0, x1, y1) => {
    let s = 0, q = 0, n = 0;
    for (let y = Math.ceil(y0); y < Math.floor(y1); y++) for (let x = Math.ceil(x0); x < Math.floor(x1); x++) { const v = lum(pic, x, y); s += v; q += v * v; n++; }
    return Math.sqrt(Math.max(0, q / n - (s / n) ** 2));
  };

  // A bar over a scroller at its end: under the bar, the red band the end shows (not the detail above it).
  {
    const [x0, y0, x1, y1] = box("case-scroll-bar");
    const m = meanRgb(x0 + 40 * scale, y0 + 20 * scale, x1 - 40 * scale, y0 + 40 * scale);
    check("blur.cases.scroller", m[0] > 180 && m[1] < 130 && m[2] < 130, `the bar's middle is rgb(${m}) (red-500 under 10% white, blurred with the edge below it: red)`);
  }
  // A popup in the overlay layer: the checker under it is blurred away, and the popup is not empty.
  {
    // The overlay layer is not in the entry's tree: the popup is placed below its anchor, 180 by 200.
    const [ax0, , , ay1] = box("case-popup-anchor");
    const [x0, y0, x1] = [ax0, ay1, ax0 + 180 * scale];
    const [cx0, cy0] = box("case-popup");
    const checkerTop = cy0 + 52 * scale, checkerBottom = cy0 + 92 * scale;
    const inside = std(x0 + 20 * scale, checkerTop, x1 - 20 * scale, checkerBottom);
    const beside = std(x1 + 4 * scale, checkerTop, x1 + 40 * scale, checkerBottom);
    const m = meanRgb(x0 + 20 * scale, checkerTop, x1 - 20 * scale, checkerBottom);
    check("blur.cases.popup", inside <= 0.05 && beside >= 0.3 && m[0] > 60 && m[0] < 220,
      `the checker's spread under the popup ${f2(inside)}, beside it ${f2(beside)}; its mean under the popup rgb(${m}) (grey: the checker blurred, not an empty layer)`);
  }
  // Inside a clipped rounded parent (radius 48): outside the parent's corner, the window's background.
  {
    const [px0, py0] = box("case-clip-parent");
    const R = 48 * scale;
    const bg = at(pic, Math.round(px0) - 4, Math.round(py0) - 4);
    let worst = 0, n = 0;
    for (let dy = 0; dy < R; dy++) for (let dx = 0; dx < R; dx++) {
      if (Math.hypot(R - dx - 0.5, R - dy - 0.5) < R + 1.5) continue;
      const p = at(pic, Math.round(px0) + dx, Math.round(py0) + dy);
      worst = Math.max(worst, Math.abs(p[0] - bg[0]), Math.abs(p[1] - bg[1]), Math.abs(p[2] - bg[2])); n++;
    }
    const inside = std(px0 + 30 * scale, py0 + 4 * scale, px0 + 100 * scale, py0 + 20 * scale);
    check("blur.cases.clip", n > 0 && worst <= 3 && inside <= 0.05,
      `outside the parent's 48 pt corner (${n} pixels) the largest difference from the background is ${worst}/255; the stripes under the blur inside it: spread ${f2(inside)}`);
  }
  // Fractional positions: the edges land where layout puts them, to a device pixel.
  {
    const [x0, y0, x1, y1] = box("case-frac-blur");
    const yIn = Math.ceil(y0) + 2 * scale;  // inside the stripes band (the cell's top 48 pt; this starts at 30.25)
    const xs = [];
    for (let x = Math.floor(x0) - 3; x <= Math.ceil(x0) + 3; x++) xs.push(x);
    // The stripes' local contrast along the row: full outside, none inside; where it drops is the edge.
    const local = (x) => Math.abs(lum(pic, x, yIn) - lum(pic, x + 1, yIn));
    const firstQuiet = xs.find((x) => local(x) < 0.15 && local(x + 1) < 0.15 && local(x + 2) < 0.15);
    const inside = rowContrast(pic, yIn, Math.ceil(x0) + 4 * scale, Math.floor(x1) - 4 * scale);
    check("blur.cases.fractions", inside <= 0.05 && firstQuiet !== undefined && Math.abs(firstQuiet - x0) <= 1.5,
      `the element's start edge at ${f2(x0)} px; the stripes stop at ${firstQuiet} px; under it their contrast is ${f2(inside)}`);
  }
  // A blurred popup over a blurred bar: where they overlap, smooth; the popup below the bar, blurred.
  {
    const [bx0, by0, bx1, by1] = box("case-nest-bar");
    const [ax0, , , ay1] = box("case-nest-anchor");
    const [px0, py0, px1, py1] = [ax0, ay1, ax0 + 160 * scale, ay1 + 160 * scale];
    const overlap = std(Math.max(bx0, px0) + 8 * scale, Math.max(by0, py0) + 4 * scale, Math.min(bx1, px1) - 8 * scale, by1 - 4 * scale);
    const below = std(px0 + 16 * scale, by1 + 8 * scale, px1 - 16 * scale, Math.min(py1, by1 + 40 * scale));
    check("blur.cases.nested", overlap <= 0.03 && below <= 0.05, `spread where the popup is over the bar ${f2(overlap)}, under the popup below the bar ${f2(below)}`);
  }
  // Inside a parent drawn as one layer (opacity 95%): the stripes under the blur are gone.
  {
    const [x0, y0, x1] = box("case-layer-blur");
    const under = rowContrast(pic, Math.round(y0 + 16 * scale), Math.round(x0 + 16 * scale), Math.round(x1 - 16 * scale));
    check("blur.cases.layer", under <= 0.05, `the stripes' contrast under a blur inside a parent at 95% opacity ${f2(under)}`);
  }
}

// The desktop example's window chrome (T115, apps/prototypes/materials/materialsDesktop.tsx): a material
// over what is behind the window, so the wallpaper's blocks show through Files' sidebar, blurred
// (its empty end varies in colour), and Messages' title bar over Files shows Files, not the
// wallpaper: it differs from the same material on Files' own bar over the wallpaper.
const desk = load(/materials-the-desktop-s-menu-bar-and-dock\.tree\.json$/);
if (desk) {
  const { pic, box } = desk;
  const region = (x0, y0, x1, y1) => {
    const n = [], m = [0, 0, 0];
    for (let y = Math.round(y0); y < Math.round(y1); y++) for (let x = Math.round(x0); x < Math.round(x1); x++) { const p = at(pic, x, y); n.push(p); for (let k = 0; k < 3; k++) m[k] += p[k]; }
    const mean = m.map((v) => v / n.length);
    const sd = Math.sqrt(n.reduce((s, p) => s + [0, 1, 2].reduce((t, k) => t + (p[k] - mean[k]) ** 2, 0), 0) / (3 * n.length));
    return { mean, sd };
  };
  const f = box("mat-desk-files"), m = box("mat-desk-messages"), S = scale;
  const side = region(f[0] + 12 * S, f[3] - 70 * S, f[0] + 190 * S, f[3] - 12 * S);
  check("blur.desktop.sidebar-shows-behind", side.sd >= 3, `Files' sidebar end over the wallpaper: colour spread ${f2(side.sd)} (0 for an opaque chrome)`);
  // Messages' bar is the stretch over its side pane only (its content runs to the window's top
  // under a header of its own, T128), and all of that stretch is over Files: so it is set against
  // the same material where it is over the wallpaper, Files' bar between its title and its
  // controls. Both windows have the one material (materialsDesktop.tsx): only what is behind them differs.
  const overFiles = region(m[0] + 80 * S, m[1] + 8 * S, m[0] + 270 * S, m[1] + 20 * S);
  const overWall = region(f[0] + 240 * S, f[1] + 8 * S, f[0] + 330 * S, f[1] + 36 * S);
  const gap = Math.max(...[0, 1, 2].map((k) => Math.abs(overFiles.mean[k] - overWall.mean[k])));
  check("blur.desktop.bar-shows-other-window", gap >= 4, `Messages' title bar over Files ${overFiles.mean.map(Math.round)}, Files' bar over the wallpaper ${overWall.mean.map(Math.round)}: largest difference ${f2(gap)}/255`);
}

process.exitCode = failed;
