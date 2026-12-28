// Where everything in the dock is (T780), in points: the sizes for each choice, and each item's
// place from the dock's start edge. Plain arithmetic, so that a window that is minimized knows the
// place it travels to before the dock has made room for it.
import type { DockSize } from "./dock-choices.ts";

//
// Types.
//

export interface DockMetrics {
  /** An icon's tile, square. */
  readonly tile: number;
  /** Between two tiles, and on each side of a separator. */
  readonly gap: number;
  /** From the dock's edge to a tile, on every side. Under the tiles it holds the running mark. */
  readonly inset: number;
  /** The tile's own corner and the inset, so that the two corners share a center. */
  readonly radius: number;
  /** From the dock to the screen's bottom edge. */
  readonly edge: number;
}

export interface DockLayout {
  readonly width: number;
  readonly height: number;
  /** Each item's start edge, from the dock's own. */
  readonly starts: Readonly<Record<string, number>>;
}

//
// Constants.
//

export const SCREEN_W = 1440, SCREEN_H = 900, BAR_H = 28;
/** The desktop's area, under the menu bar. */
export const AREA_H = SCREEN_H - BAR_H;

export const METRICS: Record<DockSize, DockMetrics> = {
  regular: { tile: 48, gap: 12, inset: 12, radius: 23, edge: 8 },
  small: { tile: 40, gap: 10, inset: 10, radius: 19, edge: 8 },
};

/** A separator's id starts with this; it is one point wide. */
export const SEPARATOR = "separator";

//
// Functions.
//

/** The dock that holds `ids`, in their order. */
export function layoutDock(ids: readonly string[], m: DockMetrics): DockLayout {
  const starts: Record<string, number> = {};
  const end = ids.reduce((x, id) => {
    starts[id] = x;
    return x + (id.startsWith(SEPARATOR) ? 1 : m.tile) + m.gap;
  }, m.inset);
  return { width: end - m.gap + m.inset, height: m.tile + 2 * m.inset, starts };
}

/** What the dock keeps of the screen's height when it is always there: a zoomed window ends above
 *  it, with the same room between them as there is under the dock. */
export const reservedHeight = (m: DockMetrics) => m.tile + 2 * m.inset + 2 * m.edge;

/** The dock's top start corner in the area. */
export const dockPlace = (layout: DockLayout, m: DockMetrics): [number, number] => [(SCREEN_W - layout.width) / 2, AREA_H - m.edge - layout.height];
