// Icons fitted to whole pixels, for the comparison at scale 1 (T041; docs/icons-at-1x.md).
//
// Nothing here is in use by a control: it builds the candidates the canvas compares and the
// measurement reads. Three ways to draw an icon at a given device size:
//
//   today   the drawing as it is: the 24 unit grid scaled to the device size, the stroke too.
//   width   the stroke rounded to a whole number of device pixels (at least one); nothing moves.
//   fitted  `width`, and the stems moved onto the pixel grid: every coordinate where a straight
//           stem runs or a curve turns back (a circle's side) is moved to the nearest place where
//           the stroke's edges fall on pixel edges (a 1 px stroke's centre on a half pixel; a
//           filled shape's edge on a whole pixel), and every other point is moved in proportion
//           between the two fitted coordinates around it, one axis at a time, as a font's
//           auto-hinter does. Shapes stretch or shrink by at most half a pixel between stems.
//   mixed   `fitted` for an outline with a straight stem (a horizontal or vertical run of half a
//           pixel or more) and for every filled twin; today's drawing for an outline made only of
//           curves and diagonals (a circle, a star, a check), which the whole-pixel stroke thins
//           and fitting cannot sharpen (measured on the renderer's pixels: docs/icons-at-1x.md).
//
// It also rasterises a drawing the way the renderer does to within a few percent (area coverage,
// supersampled), so the comparison can show the pixels of a scale-1 drawing on any display.
import type { Icon as IconData } from "@rouge-kit/icons";

export type FitMode = "today" | "width" | "fitted" | "mixed";

type Pt = [number, number];
export interface Subpath { pts: Pt[]; closed: boolean }

/** A drawing in device pixels, for a square of `px` pixels. */
export interface Drawing {
  px: number;
  subpaths: Subpath[];
  /** The stroke's width in device pixels; 0 when filled. */
  width: number;
  filled: boolean;
}

// ----- path data to polylines (grid units) -----

const NUM = /[+-]?(?:\d+\.?\d*|\.\d+)(?:[eE][+-]?\d+)?/y;

function tokens(d: string): (string | number)[] {
  const out: (string | number)[] = [];
  let i = 0;
  while (i < d.length) {
    const c = d[i];
    if (/[MmLlHhVvCcSsQqTtAaZz]/.test(c)) { out.push(c); i++; continue; }
    if (/[\s,]/.test(c)) { i++; continue; }
    NUM.lastIndex = i;
    const m = NUM.exec(d);
    if (!m) throw new Error(`path data: unexpected "${c}" at ${i}`);
    out.push(Number(m[0]));
    i = NUM.lastIndex;
  }
  return out;
}

/** Points along a cubic, a quadratic or an arc: enough that no chord strays from the curve by
 *  more than a hundredth of a unit at the sizes compared. */
function steps(len: number): number {
  return Math.max(4, Math.min(64, Math.ceil(len * 4)));
}

function cubic(out: Pt[], p0: Pt, p1: Pt, p2: Pt, p3: Pt) {
  const len = Math.hypot(p1[0] - p0[0], p1[1] - p0[1]) + Math.hypot(p2[0] - p1[0], p2[1] - p1[1]) + Math.hypot(p3[0] - p2[0], p3[1] - p2[1]);
  const n = steps(len);
  for (let k = 1; k <= n; k++) {
    const t = k / n, u = 1 - t;
    out.push([
      u * u * u * p0[0] + 3 * u * u * t * p1[0] + 3 * u * t * t * p2[0] + t * t * t * p3[0],
      u * u * u * p0[1] + 3 * u * u * t * p1[1] + 3 * u * t * t * p2[1] + t * t * t * p3[1],
    ]);
  }
}

function arc(out: Pt[], p0: Pt, rx: number, ry: number, rot: number, large: number, sweep: number, p1: Pt) {
  if (rx === 0 || ry === 0) { out.push(p1); return; }
  rx = Math.abs(rx); ry = Math.abs(ry);
  const phi = (rot * Math.PI) / 180, cos = Math.cos(phi), sin = Math.sin(phi);
  const dx = (p0[0] - p1[0]) / 2, dy = (p0[1] - p1[1]) / 2;
  const x1 = cos * dx + sin * dy, y1 = -sin * dx + cos * dy;
  const lam = (x1 * x1) / (rx * rx) + (y1 * y1) / (ry * ry);
  if (lam > 1) { rx *= Math.sqrt(lam); ry *= Math.sqrt(lam); }
  const num = rx * rx * ry * ry - rx * rx * y1 * y1 - ry * ry * x1 * x1;
  const den = rx * rx * y1 * y1 + ry * ry * x1 * x1;
  const co = (large === sweep ? -1 : 1) * Math.sqrt(Math.max(0, num / den));
  const cx1 = (co * rx * y1) / ry, cy1 = (-co * ry * x1) / rx;
  const cx = cos * cx1 - sin * cy1 + (p0[0] + p1[0]) / 2, cy = sin * cx1 + cos * cy1 + (p0[1] + p1[1]) / 2;
  const ang = (ux: number, uy: number, vx: number, vy: number) => Math.atan2(ux * vy - uy * vx, ux * vx + uy * vy);
  const t0 = ang(1, 0, (x1 - cx1) / rx, (y1 - cy1) / ry);
  let dt = ang((x1 - cx1) / rx, (y1 - cy1) / ry, (-x1 - cx1) / rx, (-y1 - cy1) / ry);
  if (!sweep && dt > 0) dt -= 2 * Math.PI;
  if (sweep && dt < 0) dt += 2 * Math.PI;
  // Split at every quarter turn so a circle's sides (its extremes) are points of the polyline.
  const marks = [0, 1];
  for (let q = Math.ceil(Math.min(t0, t0 + dt) / (Math.PI / 2)); q * (Math.PI / 2) < Math.max(t0, t0 + dt); q++) {
    const f = (q * (Math.PI / 2) - t0) / dt;
    if (f > 1e-6 && f < 1 - 1e-6) marks.push(f);
  }
  marks.sort((a, b) => a - b);
  const n = steps(Math.abs(dt) * Math.max(rx, ry));
  const fs = new Set<number>(marks);
  for (let k = 1; k < n; k++) fs.add(k / n);
  for (const f of [...fs].sort((a, b) => a - b)) {
    if (f === 0) continue;
    if (f === 1) { out.push(p1); continue; }
    const t = t0 + f * dt;
    const ex = rx * Math.cos(t), ey = ry * Math.sin(t);
    out.push([cos * ex - sin * ey + cx, sin * ex + cos * ey + cy]);
  }
}

/** Path data as polylines, in the units of the path. */
export function flatten(d: string): Subpath[] {
  const t = tokens(d);
  const subs: Subpath[] = [];
  let cur: Subpath | null = null;
  let p: Pt = [0, 0], start: Pt = [0, 0], lastCtrl: Pt | null = null, lastCmd = "";
  let i = 0, cmd = "";
  const num = () => t[i++] as number;
  while (i < t.length) {
    if (typeof t[i] === "string") cmd = t[i++] as string;
    else if (cmd === "M") cmd = "L";
    else if (cmd === "m") cmd = "l";
    const rel = cmd === cmd.toLowerCase() && cmd !== "z" && cmd !== "Z";
    const C = cmd.toUpperCase();
    const at = (x: number, y: number): Pt => (rel ? [p[0] + x, p[1] + y] : [x, y]);
    const begin = () => { if (!cur) { cur = { pts: [p], closed: false }; subs.push(cur); } };
    switch (C) {
      case "M": { p = at(num(), num()); start = p; cur = { pts: [p], closed: false }; subs.push(cur); break; }
      case "L": { begin(); p = at(num(), num()); cur!.pts.push(p); break; }
      case "H": { begin(); const x = num(); p = [rel ? p[0] + x : x, p[1]]; cur!.pts.push(p); break; }
      case "V": { begin(); const y = num(); p = [p[0], rel ? p[1] + y : y]; cur!.pts.push(p); break; }
      case "C": case "S": {
        begin();
        let c1: Pt;
        if (C === "C") c1 = at(num(), num());
        else c1 = lastCtrl && /[CcSs]/.test(lastCmd) ? [2 * p[0] - lastCtrl[0], 2 * p[1] - lastCtrl[1]] : p;
        const c2 = at(num(), num()), e = at(num(), num());
        cubic(cur!.pts, p, c1, c2, e); lastCtrl = c2; p = e; lastCmd = cmd; continue;
      }
      case "Q": case "T": {
        begin();
        const q: Pt = C === "Q" ? at(num(), num()) : lastCtrl && /[QqTt]/.test(lastCmd) ? [2 * p[0] - lastCtrl[0], 2 * p[1] - lastCtrl[1]] : p;
        const e = at(num(), num());
        cubic(cur!.pts, p, [p[0] + (2 / 3) * (q[0] - p[0]), p[1] + (2 / 3) * (q[1] - p[1])], [e[0] + (2 / 3) * (q[0] - e[0]), e[1] + (2 / 3) * (q[1] - e[1])], e);
        lastCtrl = q; p = e; lastCmd = cmd; continue;
      }
      case "A": {
        begin();
        const rx = num(), ry = num(), rot = num(), large = num(), sweep = num();
        const e = at(num(), num());
        arc(cur!.pts, p, rx, ry, rot, large, sweep, e); p = e; break;
      }
      case "Z": { if (cur) { cur.closed = true; cur = null; } p = start; break; }
      default: throw new Error(`path data: command ${cmd}`);
    }
    lastCtrl = null; lastCmd = cmd;
  }
  return subs;
}

// ----- the three ways to draw -----

/** Where stems run and curves turn back, along one axis (0: x, 1: y), in device pixels. */
function stems(subs: Subpath[], axis: 0 | 1): number[] {
  const o = 1 - axis;
  const out: number[] = [];
  for (const s of subs) {
    const n = s.pts.length;
    for (let k = 0; k < n; k++) {
      const a = s.pts[k];
      const b = s.pts[(k + 1) % n];
      if (k + 1 < n || s.closed) {
        // A straight run along the other axis, at least half a pixel long.
        if (Math.abs(a[axis] - b[axis]) < 1e-4 && Math.abs(a[o] - b[o]) >= 0.5) out.push(a[axis]);
      }
      // A turn back: the point is further out than both neighbours (a circle's side, a corner).
      const prev = s.pts[k - 1] ?? (s.closed ? s.pts[n - 1] : undefined);
      const next = s.pts[k + 1] ?? (s.closed ? s.pts[0] : undefined);
      if (prev && next) {
        const dp = a[axis] - prev[axis], dn = next[axis] - a[axis];
        if (dp * dn < -1e-9) out.push(a[axis]);
      } else if (n === 1 || (prev === undefined) !== (next === undefined)) {
        // An open path's ends (and a dot) count: they are where a stroke stops.
        out.push(a[axis]);
      }
    }
  }
  return out;
}

/** Whether a drawing has a horizontal or vertical run of half a pixel or more. */
function hasStraightStem(subs: Subpath[]): boolean {
  for (const s of subs) {
    const n = s.pts.length;
    for (let k = 0; k + 1 < n || (s.closed && k < n); k++) {
      const a = s.pts[k], b = s.pts[(k + 1) % n];
      for (const axis of [0, 1] as const) {
        if (Math.abs(a[axis] - b[axis]) < 1e-4 && Math.abs(a[1 - axis] - b[1 - axis]) >= 0.5) return true;
      }
    }
  }
  return false;
}

/** The fitted place of each stem coordinate: a stroke of odd width centred on a half pixel, of
 *  even width on a whole one; a filled edge on a whole pixel. Kept in order, and never merging
 *  two stems that were a pixel or more apart. */
function fitKeys(xs: number[], width: number, filled: boolean): [number, number][] {
  const off = filled ? 0 : Math.round(width) % 2 === 1 ? 0.5 : 0;
  const sorted = [...new Set(xs.map((x) => Math.round(x * 1000) / 1000))].sort((a, b) => a - b);
  const keys: [number, number][] = [];
  for (const x of sorted) {
    if (keys.length && x - keys[keys.length - 1][0] < 0.05) continue;
    let s = Math.round(x - off) + off;
    const last = keys[keys.length - 1];
    if (last && s <= last[1]) s = x - last[0] >= 0.75 ? last[1] + 1 : last[1];
    keys.push([x, s]);
  }
  return keys;
}

function warp(keys: [number, number][], v: number): number {
  if (!keys.length) return v;
  if (v <= keys[0][0]) return v + keys[0][1] - keys[0][0];
  const last = keys[keys.length - 1];
  if (v >= last[0]) return v + last[1] - last[0];
  let lo = 0;
  while (keys[lo + 1][0] < v) lo++;
  const [a0, a1] = keys[lo], [b0, b1] = keys[lo + 1];
  return a1 + ((v - a0) * (b1 - a1)) / (b0 - a0);
}

/**
 * The drawing of `icon` in a square of `px` device pixels, one of the three ways. `stroke` is the
 * outline's width in grid units (the control's: 1.75 in most).
 */
export function drawing(icon: IconData, px: number, stroke: number, filled: boolean, mode: FitMode): Drawing {
  if (mode === "mixed") {
    const fit = (filled && (icon as { f?: string }).f !== undefined) || hasStraightStem(drawing(icon, px, stroke, filled, "today").subpaths);
    return drawing(icon, px, stroke, filled, fit ? "fitted" : "today");
  }
  const f = filled ? (icon as { f?: string }).f : undefined;
  const grid = (icon as { v?: number }).v ?? 24;
  const k = px / grid;
  const subpaths = flatten(f ?? icon.o).map((s) => ({ closed: s.closed, pts: s.pts.map(([x, y]) => [x * k, y * k] as Pt) }));
  const isFill = f !== undefined;
  const exact = isFill ? 0 : stroke * k;
  const width = mode === "today" || isFill ? exact : Math.max(1, Math.round(exact));
  if (mode !== "fitted") return { px, subpaths, width, filled: isFill };
  const kx = fitKeys(stems(subpaths, 0), width, isFill);
  const ky = fitKeys(stems(subpaths, 1), width, isFill);
  return {
    px,
    width,
    filled: isFill,
    subpaths: subpaths.map((s) => ({ closed: s.closed, pts: s.pts.map(([x, y]) => [warp(kx, x), warp(ky, y)] as Pt) })),
  };
}

/** A drawing as path data in device pixels (a grid of `px` units), for the `icon` element. */
export function pathData(d: Drawing): string {
  const r = (v: number) => Math.round(v * 1000) / 1000;
  return d.subpaths.map((s) => "M" + s.pts.map(([x, y]) => `${r(x)} ${r(y)}`).join("L") + (s.closed ? "Z" : "")).join(" ");
}

// ----- rasterising -----

/** The coverage (0 to 1) of each device pixel, row by row, from `ss` × `ss` samples a pixel. */
export function raster(d: Drawing, ss = 8): Float32Array {
  const n = d.px * ss;
  const hit = new Uint8Array(n * n);
  if (d.filled) {
    // Non-zero winding along each sample row.
    const xs: [number, number][] = [];
    for (let row = 0; row < n; row++) {
      const y = (row + 0.5) / ss;
      xs.length = 0;
      for (const s of d.subpaths) {
        const m = s.pts.length;
        for (let k = 0; k < m; k++) {
          const a = s.pts[k], b = s.pts[(k + 1) % m];
          if ((a[1] <= y) !== (b[1] <= y)) xs.push([a[0] + ((y - a[1]) * (b[0] - a[0])) / (b[1] - a[1]), b[1] > a[1] ? 1 : -1]);
        }
      }
      xs.sort((p, q) => p[0] - q[0]);
      let w = 0;
      for (let k = 0; k < xs.length; k++) {
        const before = w;
        w += xs[k][1];
        if (before !== 0 && k > 0) {
          const from = Math.max(0, Math.ceil(xs[k - 1][0] * ss - 0.5)), to = Math.min(n - 1, Math.floor(xs[k][0] * ss - 0.5));
          for (let c = from; c <= to; c++) hit[row * n + c] = 1;
        }
      }
    }
  } else {
    // Round caps and joins: the union of a capsule around every segment.
    const r = d.width / 2, r2 = r * r;
    for (const s of d.subpaths) {
      const m = s.pts.length;
      const segs = s.closed ? m : Math.max(1, m - 1);
      for (let k = 0; k < segs; k++) {
        const a = s.pts[k], b = s.pts[(k + 1) % m] ?? a;
        const x0 = Math.max(0, Math.floor((Math.min(a[0], b[0]) - r) * ss)), x1 = Math.min(n - 1, Math.ceil((Math.max(a[0], b[0]) + r) * ss));
        const y0 = Math.max(0, Math.floor((Math.min(a[1], b[1]) - r) * ss)), y1 = Math.min(n - 1, Math.ceil((Math.max(a[1], b[1]) + r) * ss));
        const dx = b[0] - a[0], dy = b[1] - a[1], ll = dx * dx + dy * dy;
        for (let row = y0; row <= y1; row++) {
          const py = (row + 0.5) / ss;
          for (let c = x0; c <= x1; c++) {
            const i = row * n + c;
            if (hit[i]) continue;
            const px = (c + 0.5) / ss;
            let t = ll > 0 ? ((px - a[0]) * dx + (py - a[1]) * dy) / ll : 0;
            t = t < 0 ? 0 : t > 1 ? 1 : t;
            const ex = a[0] + t * dx - px, ey = a[1] + t * dy - py;
            if (ex * ex + ey * ey <= r2) hit[i] = 1;
          }
        }
      }
    }
  }
  const out = new Float32Array(d.px * d.px);
  for (let row = 0; row < n; row++) for (let c = 0; c < n; c++) if (hit[row * n + c]) out[((row / ss) | 0) * d.px + ((c / ss) | 0)] += 1;
  for (let i = 0; i < out.length; i++) out[i] /= ss * ss;
  return out;
}

// ----- measures -----

/** Of the pixels the ink touches (above 10 %), the share at least 90 % opaque. */
export function crisp(cov: ArrayLike<number>): number {
  let touched = 0, opaque = 0;
  for (let i = 0; i < cov.length; i++) {
    if (cov[i] > 0.1) { touched++; if (cov[i] >= 0.9) opaque++; }
  }
  return touched ? opaque / touched : 0;
}

/** Each straight stem's edges, in device pixels from the nearest pixel edge (0 on the grid, 0.5
 *  halfway): the stroke's two edges for an outline, the edge itself for a fill. */
export function stemOffsets(d: Drawing): number[] {
  const out: number[] = [];
  const off = (v: number) => Math.abs(v - Math.round(v));
  for (const s of d.subpaths) {
    const m = s.pts.length;
    const segs = s.closed ? m : m - 1;
    for (let k = 0; k < segs; k++) {
      const a = s.pts[k], b = s.pts[(k + 1) % m];
      for (const axis of [0, 1] as const) {
        const o = 1 - axis;
        if (Math.abs(a[axis] - b[axis]) < 1e-4 && Math.abs(a[o] - b[o]) >= 1) {
          if (d.filled) out.push(off(a[axis]));
          else out.push(off(a[axis] - d.width / 2), off(a[axis] + d.width / 2));
        }
      }
    }
  }
  return out;
}
