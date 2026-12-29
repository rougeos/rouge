// Where several screens stand beside each other (T372, T985): boxes in points that touch and never
// overlap, so that the pointer can go from each to the next. A screen dropped anywhere goes to the
// nearest place that keeps this, lined up with its neighbour's top, middle or bottom when it is close
// to it. Nothing here draws.

//
// Types.
//

export interface Box {
  readonly id: string;
  readonly x: number;
  readonly y: number;
  readonly w: number;
  readonly h: number;
}

export interface Point {
  readonly x: number;
  readonly y: number;
}

export type Side = "left" | "right" | "above" | "below";

//
// Constants.
//

// How far from lining up a screen still lines up, and how much of an edge two neighbours share at
// least, in points.
const LINE_UP = 90, SHARED = 160;

//
// The arrangement.
//

const overlap = (a: Box, b: Box) => a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h;

const touch = (a: Box, b: Box) => {
  const isBeside = (a.x + a.w === b.x || b.x + b.w === a.x) && a.y < b.y + b.h && b.y < a.y + a.h;
  const isStacked = (a.y + a.h === b.y || b.y + b.h === a.y) && a.x < b.x + b.w && b.x < a.x + a.w;
  return isBeside || isStacked;
};

/** `at` along an edge: kept on the neighbour, and lined up with its start, middle or end when near. */
const along = (at: number, size: number, from: number, length: number): readonly number[] => {
  const kept = Math.min(from + length - SHARED, Math.max(from - size + SHARED, at));
  const lines = [from, from + (length - size) / 2, from + length - size].map(Math.round);
  const near = lines.find((l) => Math.abs(l - kept) <= LINE_UP);
  return [near ?? Math.round(kept), ...lines];
};

const besides = (box: Box, o: Box): readonly Point[] => [
  ...along(box.y, box.h, o.y, o.h).flatMap((y) => [{ x: o.x + o.w, y }, { x: o.x - box.w, y }]),
  ...along(box.x, box.w, o.x, o.w).flatMap((x) => [{ x, y: o.y + o.h }, { x, y: o.y - box.h }]),
];

/** The place nearest to where `box` is that touches one of `others` and overlaps none. */
export const landing = (box: Box, others: readonly Box[]): Point => {
  const free = others.flatMap((o) => besides(box, o)).filter((p) => !others.some((o) => overlap({ ...box, ...p }, o)));
  const far = (p: Point) => (p.x - box.x) ** 2 + (p.y - box.y) ** 2;
  return free.reduce<Point | undefined>((best, p) => (best == null || far(p) < far(best) ? p : best), undefined) ?? { x: box.x, y: box.y };
};

/** All of them touching again, with `firstId` where it is and at the origin: after a screen was moved
 *  away from one that stood beside it, or changed size. */
export const settled = (boxes: readonly Box[], firstId: string): readonly Box[] => {
  const first = boxes.find((b) => b.id === firstId) ?? boxes[0]!;
  const placed: Box[] = [first];
  let left = boxes.filter((b) => b !== first);
  while (left.length > 0) {
    // One that already stands right, or else the nearest to the ones that do.
    const right = left.find((b) => placed.some((p) => touch(b, p)) && !placed.some((p) => overlap(b, p)));
    const next = right ?? left[0]!;
    placed.push(right ?? { ...next, ...landing(next, placed) });
    left = left.filter((b) => b !== next);
  }
  return boxes.map((b) => {
    const p = placed.find((q) => q.id === b.id)!;
    return { ...p, x: p.x - first.x, y: p.y - first.y };
  });
};

/** The screen that a box is said to stand beside: one that it touches, the main screen where it touches
 *  it, and else the one of them nearest to the main screen. */
export const neighbor = (box: Box, others: readonly Box[], main: Box): Box => {
  const far = (o: Box) => (o.x + o.w / 2 - main.x - main.w / 2) ** 2 + (o.y + o.h / 2 - main.y - main.h / 2) ** 2;
  return others.filter((o) => o.id !== box.id && touch(box, o)).sort((a, b) => far(a) - far(b))[0] ?? main;
};

/** On which side of `o` a box stands. */
export const sideOf = (box: Box, o: Box): Side =>
  box.x >= o.x + o.w ? "right" : box.x + box.w <= o.x ? "left" : box.y >= o.y + o.h ? "below" : "above";

/** The box beside `o` on a side, their middles lined up. */
export const beside = (box: Box, o: Box, side: Side): Box => ({
  ...box,
  x: Math.round(side === "right" ? o.x + o.w : side === "left" ? o.x - box.w : o.x + (o.w - box.w) / 2),
  y: Math.round(side === "below" ? o.y + o.h : side === "above" ? o.y - box.h : o.y + (o.h - box.h) / 2),
});
