// How a window goes to its place in the dock and comes back (T1941): four ways to compare, and their
// numbers. Three of them move one picture on springs, which the renderer's own clock drives. "Pulled
// in" bends the picture, which no element can do: `pulledLine` says where each line of it is, and the
// page draws it as many thin strips (pulledWindow.tsx).
import { t, type Text } from "@rouge-kit/intl";

//
// Types.
//

export type Way = "straight" | "curved" | "pulled" | "inPlace";
export type Speed = "normal" | "slow";

/** A place on the desktop's area, in points. */
export interface Rect {
  readonly x: number;
  readonly y: number;
  readonly w: number;
  readonly h: number;
}

/** The durations of two springs with no bounce, in seconds: one for the start edge and the width, one
 *  for the top edge and the height. Where they differ, the path bends. */
export interface Springs {
  readonly across: number;
  readonly down: number;
}

/** One line across the window: how far down it is, and its two ends. */
export interface Line {
  readonly y: number;
  readonly start: number;
  readonly end: number;
}

interface Option<V extends string> {
  readonly value: V;
  readonly label: Text;
}

//
// Constants.
//

export const WAYS: Option<Way>[] = [
  { value: "curved", label: t`Curved` },
  { value: "pulled", label: t`Pulled In` },
  { value: "straight", label: t`Straight` },
  { value: "inPlace", label: t`In Place` },
];
export const SPEEDS: Option<Speed>[] = [{ value: "normal", label: t`Normal` }, { value: "slow", label: t`Slow` }];

/** How many times longer everything takes when slowed down. */
export const SLOWER: Record<Speed, number> = { normal: 1, slow: 6 };

/** To the dock, and back. Straight is the standard motion's Move (D229). In place is Appear. */
export const SPRINGS: Record<Exclude<Way, "pulled">, { readonly away: Springs; readonly back: Springs }> = {
  straight: { away: { across: 0.3, down: 0.3 }, back: { across: 0.4, down: 0.4 } },
  curved: { away: { across: 0.3, down: 0.4 }, back: { across: 0.42, down: 0.32 } },
  inPlace: { away: { across: 0.2, down: 0.2 }, back: { across: 0.25, down: 0.25 } },
};
/** The whole of "pulled in", in seconds, each way. */
export const PULL = { away: 0.45, back: 0.45 };

/** Opacity of a picture that waits: too little to change a pixel, and yet drawn, so that its first frame
 *  on the way has nothing left to prepare. Under 1/512 the renderer takes it for invisible, and a fade
 *  that starts and ends invisible lands at once. */
export const UNSEEN = 0.003;

/** A spring with no bounce is within half a point of its end, from a full window, after this many times
 *  its duration. */
const SETTLES = 1.6;

/** Of the whole of "pulled in": how much later the top edge leaves than the bottom one, and how soon the
 *  sides have bent. */
const TOP_WAITS = 0.3, BENT_BY = 0.4;

//
// Functions.
//

const ease = (x: number) => {
  const c = Math.min(1, Math.max(0, x));
  return c * c * (3 - 2 * c);
};
const mix = (a: number, b: number, k: number) => a + (b - a) * k;

/** How long a window is on its way, in milliseconds. */
export function lasts(way: Way, isAway: boolean, speed: Speed): number {
  const side = isAway ? "away" : "back";
  const seconds = way === "pulled" ? PULL[side] : SETTLES * Math.max(SPRINGS[way][side].across, SPRINGS[way][side].down);
  return Math.round(seconds * SLOWER[speed] * 1000) + 30;
}

/** "Pulled in": where the line at `v` of the window (0 its top edge, 1 its bottom edge) is at `u` of the
 *  way (0 on the desktop, 1 in the dock). The bottom edge leaves first and each line above it a little
 *  later, so the window grows longer and then shorter. Its sides bend toward the place in the dock, more
 *  the lower a line is: every line runs down between the same two curves. */
export function pulledLine(v: number, u: number, from: Rect, to: Rect): Line {
  const leaves = TOP_WAITS * (1 - Math.min(1, Math.max(0, v)));
  const y = mix(from.y + v * from.h, to.y + v * to.h, ease((u - leaves) / (1 - TOP_WAITS)));
  const depth = ease((y - from.y) / Math.max(1, to.y - from.y));
  const bend = ease(u / BENT_BY) * depth;
  return { y, start: mix(from.x, to.x, bend), end: mix(from.x + from.w, to.x + to.w, bend) };
}
