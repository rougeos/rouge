// The resize areas made visible, as the compositor's tint draws them (desktop/compositor/src/
// grips_show.rs): each pixel asked of the rule (cornerTips.ts, `windowPart`: grips.ts's `grip`,
// with or without the corners' tips) at its centre, an edge's band blue and a corner's diagonal
// orange; the pixels of a colour joined into rectangles, so that a window's tint is a few hundred
// boxes rather than a hundred thousand. The window is a shaped one (a kit app's: no bar of the
// compositor's, no buttons of its own), so nothing is left out of the tint but what the rule
// leaves out. test/tint.test.mjs asks every pixel again.
import { windowPart } from "./cornerTips.ts";
import type { Grips } from "./grips.ts";

//
// Types.
//

/** What a press at a pixel does: resize from one edge, or from a corner's two. */
export type TintKind = "edge" | "corner";

/** A box of pixels of one kind, in points from the window's top-left corner. */
export interface TintBox {
  readonly x: number;
  readonly y: number;
  readonly w: number;
  readonly h: number;
  readonly kind: TintKind;
}

//
// The tint.
//

/** What the compositor's tint draws at the pixel whose centre is (x, y), in points from the
 *  window's top-left corner (grips_show.rs, `color`). */
export function tintAt(g: Grips, w: number, h: number, radius: number, hasTips: boolean, x: number, y: number): TintKind | undefined {
  const part = windowPart(g, w, h, radius, hasTips, x, y);
  if (part?.kind !== "edges") {
    return undefined;
  }
  // Two bits: a corner's diagonal; one: an edge.
  return (part.edges & (part.edges - 1)) !== 0 ? "corner" : "edge";
}

/** A window's tint at `scale` pixels a point, as boxes: the rows along the top and the bottom
 *  edges whole, and between them the columns along the sides, each as deep as any grip can be
 *  from its edge (grips_show.rs, `strips`); each row's runs of a kind, and a run the same as the
 *  one above it joined to it. */
export function tintBoxes(g: Grips, w: number, h: number, radius: number, hasTips: boolean, scale: number): TintBox[] {
  if (w <= 0 || h <= 0) {
    return [];
  }
  // The first pixel whose centre is at or past `v` (points).
  const first = (v: number) => Math.ceil(v * scale - 0.5);
  const centre = (i: number) => (i + 0.5) / scale;
  const [i0, i1] = [first(-g.out), first(w + g.out)];
  const [j0, j1] = [first(-g.out), first(h + g.out)];
  // How far inside an edge a grip can be: its band, or a corner's square, a point to spare.
  const deep = Math.max(g.inside, g.corner_inside, g.corner_reach ?? 0, g.corner_min, 1.25 * radius) + 1;
  const [left, right] = [Math.min(first(deep), i1), Math.max(first(w - deep), i0)];
  // The boxes still growing downward, by their run, and those finished.
  let growing = new Map<string, { i: number; end: number; j: number; kind: TintKind }>();
  const boxes: TintBox[] = [];
  const finish = (b: { i: number; end: number; j: number; kind: TintKind }, j: number) =>
    boxes.push({ x: b.i / scale, y: b.j / scale, w: (b.end - b.i) / scale, h: (j - b.j) / scale, kind: b.kind });
  for (let j = j0; j < j1; j++) {
    const y = centre(j);
    const isAcross = y < deep || y >= h - deep || left >= right;
    const spans = isAcross ? [[i0, i1]] : [[i0, left], [right, i1]];
    const next = new Map<string, { i: number; end: number; j: number; kind: TintKind }>();
    for (const [from, to] of spans) {
      let run: { i: number; kind: TintKind } | undefined;
      for (let i = from; i <= to; i++) {
        const kind = i < to ? tintAt(g, w, h, radius, hasTips, centre(i), y) : undefined;
        if (run && kind !== run.kind) {
          const key = `${run.i},${i},${run.kind}`;
          const above = growing.get(key);
          growing.delete(key);
          next.set(key, above ?? { i: run.i, end: i, j, kind: run.kind });
          run = undefined;
        }
        if (kind && !run) {
          run = { i, kind };
        }
      }
    }
    for (const b of growing.values()) {
      finish(b, j);
    }
    growing = next;
  }
  for (const b of growing.values()) {
    finish(b, j1);
  }
  return boxes;
}
