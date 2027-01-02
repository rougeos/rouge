// Where everything in the dock is, in points (T780): the sizes the owner settled on 2026-12-28, and
// each item's place from the dock's start edge. A person chooses an icon's size (T3183).
import { DOCK_LARGEST } from "@rouge-kit/system/dock-settings";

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
}

export interface DockLayout {
  readonly width: number;
  readonly height: number;
  /** Each item's start edge, from the dock's own. */
  readonly starts: ReadonlyMap<string, number>;
}

//
// Constants.
//

/** From the dock to the screen's bottom edge. */
export const EDGE = 8;

/** Between the dock and a window that ends on it, maximized or new: the point by which a dragged window
 *  stops short of the dock too (the compositor's align.rs). */
const MEETS = 1;

/** The room over the dock for the name of an icon, which is drawn in the dock's own surface: a gap
 *  of 2, the name's 24 and its shadow. */
const NAME_ROOM = 36;

/** The drawn icons keep a margin in their file: the tile is 832 of 1024, and fills the dock's. */
export const DRAWN = 1024 / 832;

/** An icon is never smaller than this, however many there are. */
const SMALLEST_TILE = 16;

/** The keys of the lines after the launcher's button, and before the folders and the minimized windows;
 *  each is one point wide. */
export const SEPARATOR = "separator", END_SEPARATOR = "end-separator";

//
// Functions.
//

export const isSeparator = (key: string): boolean => key === SEPARATOR || key === END_SEPARATOR;

/** What the dock keeps of the screen's height: down to its own drawn top edge, so that a maximized
 *  window ends on the dock and not on the room for its shadow (the owner, 2026-12-30, T2892). */
export const reservedHeight = (size: number): number => EDGE + heightOf(metricsOf(size)) + MEETS;

/** The height of the dock's surface: that of the largest dock, with the room for a name. It is the same
 *  at every size, so that the dock moves in it and the surface is never made again. */
export const surfaceHeight = (): number => EDGE + heightOf(metricsOf(DOCK_LARGEST)) + NAME_ROOM;

/** The sizes for these items on a screen this wide: the chosen one's, or the largest at which they
 *  all fit. */
export function metricsFor(size: number, keys: readonly string[], width: number): DockMetrics {
  let tile = size;
  while (tile > SMALLEST_TILE && layoutDock(keys, metricsOf(tile)).width > width - 2 * EDGE) {
    tile -= 1;
  }
  return metricsOf(tile);
}

/** The dock that holds `keys`, in their order. */
export function layoutDock(keys: readonly string[], metrics: DockMetrics): DockLayout {
  const { tile, gap, inset } = metrics;
  const starts = new Map<string, number>();
  let end = inset;
  for (const key of keys) {
    starts.set(key, end);
    end += (isSeparator(key) ? 1 : tile) + gap;
  }
  return { width: end - gap + inset, height: heightOf(metrics), starts };
}

/** The bar itself, without the strip below it. */
export const heightOf = ({ tile, inset }: DockMetrics): number => tile + 2 * inset;

/** At 48: 12 round and between the tiles, and a corner of 23. At 40: 10 and 19. */
export function metricsOf(tile: number): DockMetrics {
  const space = Math.round(tile / 4);
  // The drawn icons' own corner is 11 at 48.
  return { tile, gap: space, inset: space, radius: Math.round(tile * 11 / 48) + space };
}
