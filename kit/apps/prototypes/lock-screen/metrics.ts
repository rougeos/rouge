// The lock screen prototype's sizes (T205), shared by its pieces.
import type { AvatarMeasure } from "@rouge-kit/lock-look";

/** A picture's size: the tile it sits in picks one by how many people there are. */
export type AvatarSize = "huge" | "large" | "medium" | "small" | "tiny" | "bar";

/** Diameter, initials' size and their line (macOS's for the size, D98), in points. */
export const AVATAR: Record<AvatarSize, AvatarMeasure> = {
  huge: { d: 128, text: 48, line: 59 },
  large: { d: 96, text: 36, line: 44 },
  medium: { d: 72, text: 27, line: 33 },
  small: { d: 56, text: 21, line: 25 },
  tiny: { d: 32, text: 13, line: 16 },
  /** In layout D, beside the bar at the top right, in a ring as tall as the bar (T310). */
  bar: { d: 24, text: 10, line: 12 },
};

/** A user tile's width for each picture size: the picture and room for a name of about 14
 *  characters at 14 pt under it. */
export const TILE_W: Record<AvatarSize, number> = { huge: 176, large: 144, medium: 120, small: 104, tiny: 100, bar: 24 };

/** The gap between tiles in a row. */
export const TILE_GAP = 16;

/** The picture size for a row of `n` people on a screen `w` wide: as large as fits with room of
 *  96 pt at each side; beyond what the smallest fits, the row shows `rowCapacity` and a "more". */
export const rowSize = (n: number, w: number): AvatarSize =>
  (["large", "medium", "small"] as const).find(s => n * TILE_W[s] + (n - 1) * TILE_GAP <= w - 192) ?? "small";

/** How many tiles of the smallest size fit in a row on a screen `w` wide. */
export const rowCapacity = (w: number): number => Math.floor((w - 192 + TILE_GAP) / (TILE_W.small + TILE_GAP));

/** The part of a row of `n` people that is drawn when they do not all fit in `cap` tiles: a window
 *  that follows the chosen one, with a "more" tile at each end that has people beyond it. `slots`
 *  counts the tiles drawn, the "more" tiles included. */
export interface RowWindow {
  readonly start: number;
  readonly count: number;
  readonly before: number;
  readonly after: number;
  readonly slots: number;
}

export const rowWindow = (n: number, chosen: number, cap: number): RowWindow => {
  if (n <= cap) {
    return { start: 0, count: n, before: 0, after: 0, slots: n };
  }
  // Both ends hold a "more" tile in the middle of the list; at either end the list's own end
  // takes that slot back for one more person.
  const middle = cap - 2;
  const start = Math.min(Math.max(0, chosen - Math.floor(middle / 2)), n - middle);
  const atStart = start === 0;
  const atEnd = start + middle >= n;
  const count = atStart || atEnd ? cap - 1 : middle;
  const s = atStart ? 0 : atEnd ? n - count : start;
  const after = n - s - count;
  return { start: s, count, before: s, after, slots: count + (s > 0 ? 1 : 0) + (after > 0 ? 1 : 0) };
};

/** The x of slot `i` of a row of `slots` tiles of `size`, centered on a screen `w` wide. */
export const slotX = (i: number, slots: number, size: AvatarSize, w: number): number => {
  const rowW = slots * TILE_W[size] + (slots - 1) * TILE_GAP;
  return (w - rowW) / 2 + i * (TILE_W[size] + TILE_GAP);
};
