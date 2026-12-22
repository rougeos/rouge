// The lines along a window's edge keep their width round the continuous corner (T168), in a
// headless agent canvas (Linux, the build machine's session), on "Window corners: edge lines":
//
//   node test/window-edge.mjs [out folder]
//
// The entry's boxes have a window frame's corner, fill and hairline and the content card with
// its hairline inside, on a flat middle gray; two of them also an outline outside the frame,
// drawn as the window's shadow draws its own in dark (a spread with no blur), black and white,
// so that one is the opposite of the hairline in either appearance. At scale 1, 2 and 3, light
// and dark, across the frame's top end corner and the card's bottom end corner, along the corner
// curve's normal at seven points from one end of the corner to the other: the width of each line
// against the same line on the straight edges, within `TOL` device pixels. The hairlines are
// measured on the box without an outline: where two lines meet on the curve, each pixel they
// both cover in part lets a little of the gray through (anti-aliasing by coverage), which this
// measure would count in the hairline. A line drawn on another curve than the box's (before
// T168, a shadow's ring on circular corners around a continuous box) is thinner in the middle of
// the corner and stands off the box near its ends: there the outline fell to 0.59, 1.06 and 1.37
// px against 1, 2 and 3.
//
// How a width is measured. Across an edge, the picture is the box's layers (fill, hairline,
// outline, background), each flat, blurred by the anti-aliasing and by sampling between pixels.
// A symmetric blur keeps a profile's sum and its first moment, so against a step from the fill
// to the background at the curve, the sum is a·w + b·o and the first moment −a·w²/2 + b·o²/2,
// with w the hairline's width, o the outline's, a and b their contrast with the fill and the
// background (read on the straight edges, where they are whole pixels): two equations for the
// two widths, whatever the anti-aliasing. Each point of the corner is the mean of nine
// crossings, 0.5° apart over ±2° of the curve's parameter: one crossing is a 1-D bilinear slice
// through the pixels, and its reading swings with the slice's sub-pixel phase (the card's line in
// light at scale 3, T061: 0.97 at 41°, 1.13 at 42°, 1.23 at 45°, the ink over the whole corner
// 0.98 of the straight edges'; dark read 1.18 at 45°). The mean keeps the line's width and loses
// the phase; a line on another curve is off over tens of degrees, so it still shows.
//
// Not measured: the window itself, whose blurred shadows lie under the outline and cannot be
// taken apart this way, and the blurred layers, which keep circular corners (the renderer's
// analytic blur has no other): under them the box's curve and the circle differ by at most
// 0.54 pt at the window's radius (0.03 r, in the corner's middle), against blurs of 2 pt or more.
// The exit status is the number of failed checks.
import { mkdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { canvas } from "@rouge-kit/canvas/control";
import { stopHeadless } from "../../canvas/node/control/session.mjs";
import { readPng, at } from "./picture.mjs";

const kit = resolve(import.meta.dirname, "../../..");
const out = resolve(process.argv[2] ?? join(kit, "build/window-edge"));
mkdirSync(out, { recursive: true });
let failed = 0;
const check = (name, ok, detail) => { if (!ok) failed++; console.log(`${ok ? "PASS" : "FAIL"} ${name}: ${detail}`); };

// The renderer's continuous corner: a superellipse |x|^n + |y|^n = 1 reaching K·r along each
// edge.
const K = 1.25, N = 2.8284271;
// The window radius and the card's (theme.css: rounded-window, rounded-window-card).
const WINDOW_R = 18, CARD_R = 10;
// Points of the corner, as the superellipse's parameter angle from the side edge.
const ANGLES = [5, 15, 30, 45, 60, 75, 85];
const PAD = 6; // within the gray plate (16 pt) round each box
// Each line's width at every point of the corner within this many device pixels of its width
// on the straight edges.
const TOL = 0.2;

// The renderer blends in sRGB (kit's windows draw with sRGB blending), so the sums are taken on
// the picture's own values: anti-aliasing then moves ink across an edge without adding any.
const lum = (p) => (p[0] + p[1] + p[2]) / 3 / 255;
/** Bilinear luminance at a point in device pixels. */
function sample(pic, x, y) {
  const x0 = Math.floor(x - 0.5), y0 = Math.floor(y - 0.5), fx = x - 0.5 - x0, fy = y - 0.5 - y0;
  const L = (a, b) => lum(at(pic, Math.min(Math.max(a, 0), pic.w - 1), Math.min(Math.max(b, 0), pic.h - 1)));
  return L(x0, y0) * (1 - fx) * (1 - fy) + L(x0 + 1, y0) * fx * (1 - fy) + L(x0, y0 + 1) * (1 - fx) * fy + L(x0 + 1, y0 + 1) * fx * fy;
}

/** The profile across the edge at (x, y), direction n, as a function of the distance from the
 *  curve (device px); and its sum and first moment against the step from the fill to the
 *  background, over the lines (`reach` px each way) and 3 px more each way. */
function crossing(pic, [x, y], [nx, ny], reach) {
  const L = (d) => sample(pic, x + d * nx, y + d * ny);
  const from = -reach - 3, to = reach + 3, F = L(from - 1), G = L(to + 1), step = 1 / 32;
  let m0 = 0, m1 = 0;
  for (let d = from + step / 2; d < to; d += step) {
    const v = L(d) - (d < 0 ? F : G);
    m0 += v * step;
    m1 += v * d * step;
  }
  return { L, F, G, m0, m1 };
}

/** The two widths (device px) from a crossing's sum and moment, given the hairline's contrast
 *  with the fill `a` and the outline's with the background `b` (no outline: b = 0). */
function widths({ m0, m1 }, a, b) {
  if (b === 0) return { w: m0 / a, o: 0 };
  // u = a·w, v = b·o: u + v = m0 and −u²/(2a) + v²/(2b) = m1, so
  // (a − b)·u² − 2a·m0·u + a·m0² − 2ab·m1 = 0; the root that gives both widths ≥ 0.
  const A = a - b, B = -2 * a * m0, C = a * m0 * m0 - 2 * a * b * m1;
  const disc = Math.sqrt(Math.max(0, B * B - 4 * A * C));
  const roots = [(-B + disc) / (2 * A), (-B - disc) / (2 * A)].map((u) => ({ w: u / a, o: (m0 - u) / b }));
  return roots.find((r) => r.w >= -0.05 && r.o >= -0.05) ?? { w: NaN, o: NaN };
}

/** A corner's place and outward normal at parameter angle `deg`: the corner at device px (cx,
 *  cy), dx and dy (+1 or −1) its outward directions, e the corner's reach in px. */
function cornerPoint(cx, cy, dx, dy, e, deg) {
  const t = (deg * Math.PI) / 180;
  const ax = Math.cos(t) ** (2 / N), ay = Math.sin(t) ** (2 / N);
  const gx = ax ** (N - 1), gy = ay ** (N - 1), g = Math.hypot(gx, gy);
  return { p: [cx - dx * (e - e * ax), cy - dy * (e - e * ay)], n: [(dx * gx) / g, (dy * gy) / g] };
}

/** The lines' widths round one corner and on the straight edges beside it, in device px. */
function measure(pic, s, [cx, cy], dx, dy, r, hasOutline) {
  const e = K * r * s, past = e + 8 * s, reach = 2 * s;
  const edges = [{ p: [cx - dx * past, cy], n: [0, dy] }, { p: [cx, cy - dy * past], n: [dx, 0] }];
  // The contrasts, from the straight edges' whole pixels: the hairline's pixel just inside the
  // curve against the fill, the outline's just outside against the background.
  let a = 0, b = 0;
  for (const { p, n } of edges) {
    const c = crossing(pic, p, n, reach);
    a += (c.L(-0.5) - c.F) / 2;
    if (hasOutline) b += (c.L(0.5) - c.G) / 2;
  }
  const straight = edges.map(({ p, n }) => widths(crossing(pic, p, n, reach), a, b));
  const ref = { w: (straight[0].w + straight[1].w) / 2, o: (straight[0].o + straight[1].o) / 2 };
  const crossAt = (deg) => { const c = cornerPoint(cx, cy, dx, dy, e, deg); return widths(crossing(pic, c.p, c.n, reach), a, b); };
  const round = ANGLES.map((deg) => {
    const each = Array.from({ length: 9 }, (_, i) => crossAt(deg - 2 + i * 0.5));
    return { deg, w: each.reduce((t, x) => t + x.w, 0) / 9, o: each.reduce((t, x) => t + x.o, 0) / 9 };
  });
  return { a, b, ref, round };
}

const fmt = (v) => (Number.isFinite(v) ? v.toFixed(2) : "?");
function judge(name, m, key, label) {
  const want = m.ref[key];
  const off = m.round.map((p) => p[key] - want);
  const worst = off.reduce((w, v) => (!(Math.abs(v) <= Math.abs(w)) ? v : w), 0);
  const detail = `${label}: ${fmt(want)} px on the straight edges; round the corner ${m.round.map((p) => `${p.deg}° ${fmt(p[key])}`).join(", ")}`;
  check(name, Math.abs(worst) <= TOL, `${detail} (within ${TOL})`);
}

const c = await canvas({ folders: [join(kit, "packages/components")], start: true });
const rows = [];
try {
  await c.open("Components/Window frame/Window corners: edge lines");
  for (const scale of [1, 2, 3]) {
    for (const look of ["light", "dark"]) {
      await c.stage({ appearance: look, scale });
      const s = scale;
      const shoot = async (id) => {
        const shot = await c.shot(`#${id}`, { pad: PAD, out: join(out, `${id}.${look}.s${scale}.png`) });
        const pic = readPng(shot.path);
        return { pic, w: pic.w / s - 2 * PAD, h: pic.h / s - 2 * PAD };
      };
      const name = `window-edge.s${scale}.${look}`;
      // The box with an outline: its top end corner (hairline inside, outline outside); the
      // outline is the opposite of the hairline, white in light and black in dark. Where the
      // two meet, each pixel of the curve that both cover in part lets a little of the gray
      // through (anti-aliasing by coverage), which this measure counts in the hairline's width
      // but not in the outline's: the hairline is judged on the box without an outline.
      const outlined = await shoot(look === "dark" ? "edge-lines-black" : "edge-lines-white");
      const frame = measure(outlined.pic, s, [(PAD + outlined.w) * s, PAD * s], 1, -1, WINDOW_R, true);
      judge(`${name}.outline`, frame, "o", "the outline outside the frame");
      const bare = await shoot("edge-lines-none");
      const hairline = measure(bare.pic, s, [(PAD + bare.w) * s, PAD * s], 1, -1, WINDOW_R, false);
      judge(`${name}.hairline`, hairline, "w", "the frame's hairline");
      // The card's bottom end corner (hairline inside).
      const card = await shoot("edge-lines-none-card");
      const cardM = measure(card.pic, s, [(PAD + card.w) * s, (PAD + card.h) * s], 1, 1, CARD_R, false);
      judge(`${name}.card`, cardM, "w", "the card's hairline");
      rows.push({ scale, look, frame, hairline, card: cardM });
    }
  }
} finally {
  const rec = c.record ?? null;
  c.close();
  if (rec) await stopHeadless(rec).catch(() => {});
}
writeFileSync(join(out, "window-edge.json"), JSON.stringify(rows, null, 1));
process.exitCode = failed;
