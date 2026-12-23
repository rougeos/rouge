// Where a window's frame resizes it: a port of the compositor's rule, for the canvas's resize
// areas entry (T448). It mirrors desktop/compositor/src/grips.rs (`Grips`, `grip`) and the curve
// it measures from, `sd_continuous` in desktop/compositor/src/corners.rs, line for line, with the
// same names; `cursorFor` is cursor.rs's `for_edges`; `setGripsLine` writes the values as the compositor's control socket takes them
// (`set_grips`, desktop/compositor/src/control.rs). A change to any of those must change this file
// with it: test/grips.test.mjs replays grips.rs's own unit tests against this port.
//
// The values' names are the compositor's (and its control socket's), snake case included.

//
// Types.
//

/** The values that place the grips, in points (grips.rs, `Grips`). */
export interface Grips {
  /** How far outside the visible outline the band reaches, on every edge and round the curve. */
  readonly out: number;
  /** How far inside the visible outline an edge's band reaches. */
  readonly inside: number;
  /** How far inside the curve a corner's diagonal reaches. */
  readonly corner_inside: number;
  /** Along each edge from the rectangle's corner, where the diagonal ends: undefined for the
   *  curve's span (1.25 r), at least `corner_min`. */
  readonly corner_reach: number | undefined;
  /** With `corner_reach` undefined, the least reach (a small radius's). */
  readonly corner_min: number;
}

/** A rectangle in whole points, as the compositor's `Rectangle<i32, Logical>`. */
export interface Rect {
  readonly x: number;
  readonly y: number;
  readonly w: number;
  readonly h: number;
}

export interface Point {
  readonly x: number;
  readonly y: number;
}

/** What a point of a window's frame is (decorations.rs, `Part`): a resize from some edges
 *  (xdg_toplevel's bits), or the bar. */
export type Part = { readonly kind: "edges"; readonly edges: number } | { readonly kind: "bar" };

//
// Constants.
//

/** The defaults (grips.rs, `Grips::DEFAULT`). */
export const DEFAULT_GRIPS: Grips = { out: 4, inside: 3, corner_inside: 6, corner_reach: undefined, corner_min: 12 };
export const OUT_MAX = 16;
export const INSIDE_MAX = 12;
export const CORNER_INSIDE_MAX = 24;
export const REACH_MAX = 64;

/** xdg_toplevel's resize edges. */
export const TOP = 1;
export const BOTTOM = 2;
export const LEFT = 4;
export const RIGHT = 8;

//
// The rule.
//

/** Values from the control socket, each from 0 to its maximum, or the reason they are refused
 *  (grips.rs, `Grips::new`). */
export function newGrips(out: number, inside: number, corner_inside: number, corner_reach: number | undefined, corner_min: number): Grips | string {
  const within = (name: string, v: number, max: number) =>
    Number.isFinite(v) && v >= 0 && v <= max ? undefined : `${name} is a number of points from 0 to ${max}`;
  const refused = within("out", out, OUT_MAX) ?? within("inside", inside, INSIDE_MAX)
    ?? within("corner_inside", corner_inside, CORNER_INSIDE_MAX)
    ?? (corner_reach === undefined ? undefined : within("corner_reach", corner_reach, REACH_MAX))
    ?? within("corner_min", corner_min, REACH_MAX);
  return refused ?? { out, inside, corner_inside, corner_reach, corner_min };
}

/** The signed distance from (`px`, `py`) (from the rectangle's centre) to a rounded rectangle of
 *  half sides `hx`, `hy` and nominal radius `r`: the design's continuous corner, a quarter
 *  superellipse of 1.25 r with exponent 2^1.5, or of the half shorter side with exponent 2.1435
 *  once the corner reaches it (a pill). corners.rs, `sd_continuous`. */
export function sdContinuous(px: number, py: number, hx: number, hy: number, r: number): number {
  const m = Math.min(hx, hy);
  const pill = r >= m;
  const e = pill ? m : Math.min(1.25 * r, m);
  const n = pill ? 2.14354693 : 2.82842712;
  const [qx, qy] = [hx - Math.abs(px), hy - Math.abs(py)];
  const [vx, vy] = [e - qx, e - qy];
  if (vx <= 0 || vy <= 0 || e <= 0) {
    return Math.max(-qx, -qy);
  }
  const [ax, ay] = [vx / e, vy / e];
  const f = (ax ** n + ay ** n) ** (1 / n);
  const [gx, gy] = [(ax / f) ** (n - 1), (ay / f) ** (n - 1)];
  return (e * (f - 1)) / Math.max(Math.sqrt(gx * gx + gy * gy), 1e-6);
}

const isInside = (r: Rect, p: Point) => p.x >= r.x && p.y >= r.y && p.x < r.x + r.w && p.y < r.y + r.h;

/** What a point of a window's frame is: a resize from some edges, the bar, or nothing of the
 *  frame's (the content, or outside the band). `rect` is the window's outline's rectangle,
 *  `radius` its corner radius in points (bounded here by half the smaller side), `bar` the bar's
 *  rectangle if it has one, `resizable` false while maximized. grips.rs, `grip`. */
export function grip(g: Grips, rect: Rect, radius: number, bar: Rect | undefined, resizable: boolean, p: Point): Part | undefined {
  const [w, h] = [rect.w, rect.h];
  if (w <= 0 || h <= 0) {
    return undefined;
  }
  const [x0, y0] = [rect.x, rect.y];
  const [x1, y1] = [x0 + w, y0 + h];
  // The outline is inside the rectangle: nothing past `out` of it.
  if (!(p.x >= x0 - g.out && p.x < x1 + g.out && p.y >= y0 - g.out && p.y < y1 + g.out)) {
    return undefined;
  }
  const inBar = bar !== undefined && isInside(bar, p);
  const barPart: Part | undefined = inBar ? { kind: "bar" } : undefined;
  if (!resizable) {
    return barPart;
  }
  const [hx, hy] = [w / 2, h / 2];
  const r = Math.min(Math.max(radius, 0), Math.min(hx, hy));
  const d = sdContinuous(p.x - x0 - hx, p.y - y0 - hy, hx, hy, r);
  // Inside the rectangle (half open, as a pixel's place is).
  const inRect = p.x >= x0 && p.x < x1 && p.y >= y0 && p.y < y1;
  // The corner squares, along each side from the rectangle's corner.
  const m = Math.min(hx, hy);
  const span = r >= m ? m : Math.min(1.25 * r, m);
  const reach = (side: number) => Math.max(Math.min(g.corner_reach ?? Math.max(1.25 * r, g.corner_min), side / 3), span);
  const [rx, ry] = [reach(w), reach(h)];
  let edges = 0;
  if (p.x < x0 + rx) {
    edges |= LEFT;
  } else if (p.x >= x1 - rx) {
    edges |= RIGHT;
  }
  if (p.y < y0 + ry) {
    edges |= TOP;
  } else if (p.y >= y1 - ry) {
    edges |= BOTTOM;
  }
  const corner = (edges & (LEFT | RIGHT)) !== 0 && (edges & (TOP | BOTTOM)) !== 0;
  const isGrip = corner
    // (Never less deep than an edge's band beside it.)
    ? (-Math.max(g.corner_inside, g.inside) <= d && d <= g.out) || (inRect && d > 0)
    : -g.inside <= d && d <= g.out;
  if (!isGrip) {
    return barPart;
  }
  if (edges === 0) {
    // A side shorter than its band (a reach of a third of a tiny side): the nearest edge.
    const near: [number, number][] = [[p.x - x0, LEFT], [x1 - p.x, RIGHT], [p.y - y0, TOP], [y1 - p.y, BOTTOM]];
    edges = near.reduce((a, b) => (Math.abs(b[0]) < Math.abs(a[0]) ? b : a))[1];
  }
  return { kind: "edges", edges };
}

/** The pointer's shape over a resize from these edges (cursor.rs, `for_edges`). */
export function cursorFor(edges: number): "nwse-resize" | "nesw-resize" | "ns-resize" | "ew-resize" {
  const [v, h] = [(edges & 3) !== 0, (edges & 12) !== 0];
  if (v && h) {
    return ((edges & TOP) !== 0) === ((edges & LEFT) !== 0) ? "nwse-resize" : "nesw-resize";
  }
  return v ? "ns-resize" : "ew-resize";
}

/** The values as the compositor's control socket takes them, to apply them word for word
 *  (control.rs, `set_grips`; `corner_reach` "curve" for the curve's span): one line of JSON,
 *  with a space after each comma and colon so that it wraps where it is shown. */
export function setGripsLine(g: Grips): string {
  const request = { cmd: "set_grips", out: g.out, inside: g.inside, corner_inside: g.corner_inside, corner_reach: g.corner_reach ?? "curve", corner_min: g.corner_min };
  return `{${Object.entries(request).map(([k, v]) => `${JSON.stringify(k)}: ${JSON.stringify(v)}`).join(", ")}}`;
}
