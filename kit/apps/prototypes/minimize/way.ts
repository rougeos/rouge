// The way of a window to its place in the dock and back (T1941), "Curved": it gets narrow before it gets
// low, and its path bends. Everything is on springs with no bounce, which the renderer's own clock drives:
// one for the width, one for the height and for the straight path, and the bend is the difference of the
// two (movingWindow.tsx), so that it is nothing at both ends and a window called back turns smoothly.
import { t, type Text } from "@rouge-kit/intl";
import { SCREEN_W } from "../dock/dock-geometry.ts";

//
// Types.
//

/** Where the path bends to. `side`: by where the window stands. `before`: as in the first round. */
export type Bend = "side" | "before";
export type Speed = "normal" | "slow";

/** A place on the desktop's area, in points. */
export interface Rect {
  readonly x: number;
  readonly y: number;
  readonly w: number;
  readonly h: number;
}

/** The durations of the two springs, in seconds. */
export interface Springs {
  /** The width, and the end of the bend that leads. */
  readonly lead: number;
  /** The height and the straight path. */
  readonly path: number;
}

interface Option<V extends string> {
  readonly value: V;
  readonly label: Text;
}

//
// Constants.
//

export const BENDS: Option<Bend>[] = [{ value: "side", label: t`By Side` }, { value: "before", label: t`As Before` }];
export const SPEEDS: Option<Speed>[] = [{ value: "normal", label: t`Normal` }, { value: "slow", label: t`Slow` }];

/** How many times longer everything takes when slowed down. */
export const SLOWER: Record<Speed, number> = { normal: 1, slow: 6 };

export const SPRINGS: Record<"away" | "back", Springs> = {
  away: { lead: 0.3, path: 0.4 },
  back: { lead: 0.42, path: 0.32 },
};

/** How strongly the path of a window at the screen's very edge bends, in points. The two springs are
 *  never further apart than 0.155 of it: that is how far the path leaves the straight line. */
const STRONGEST = 800;

/** A spring with no bounce is within half a point of its end, from a full window, after this many times
 *  its duration. */
const SETTLES = 1.6;

//
// Functions.
//

/** How long a window is on its way, in milliseconds. */
export function lasts(isAway: boolean, speed: Speed): number {
  const { lead, path } = SPRINGS[isAway ? "away" : "back"];
  return Math.round(SETTLES * Math.max(lead, path) * SLOWER[speed] * 1000) + 30;
}

/** How the path between a window's place and its place in the dock bends, as a vector. By side, it bends
 *  outward: to the left for a window on the left of the screen, to the right for one on the right, more
 *  the further out it stands, and not at all for one in the middle. */
export function bendOf(bend: Bend, place: Rect, slot: Rect): readonly [number, number] {
  const x = place.x + place.w / 2;
  const dx = slot.x + slot.w / 2 - x, dy = slot.y + slot.h / 2 - (place.y + place.h / 2);
  if (bend === "before") {
    return [dx, 0];
  }
  const side = Math.min(1, Math.max(-1, (2 * x) / SCREEN_W - 1));
  const strength = (STRONGEST * side) / Math.max(1, Math.hypot(dx, dy));
  // At a right angle to the straight line.
  return [dy * strength, -dx * strength];
}
