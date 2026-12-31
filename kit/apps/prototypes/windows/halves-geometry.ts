// The numbers of docking a window to a half (T2905), in points, on a screen under a 28-point menu
// bar, with the dock as settled (T780): 72 high, 8 from the bottom. The screen is as large as the
// room the entry is given, so that it is seen whole at 100%.
import { BAR_H, METRICS } from "../dock/dock-geometry.ts";

//
// Types.
//

export type Side = "left" | "right";
export type Gap = "flush" | "gap";
export interface Screen {
  readonly w: number;
  readonly h: number;
}
/** Start, top, width and height, in the area under the menu bar. */
export type Rect = readonly [number, number, number, number];

//
// Constants.
//

const DOCK = METRICS.regular;
/** The smallest screen: the dock fits in it. */
export const MIN_SCREEN: Screen = { w: 920, h: 560 };
/** The gap of the "gap" choice, around each half. */
export const GAP = 8;
/** The pointer, not the window, this close to the screen's edge shows the target. */
export const ZONE = 4;
/** How long the pointer must stay there with the "short wait" choice. */
export const WAIT_MS = 250;
/** What holds a window at the screen's edge (align.rs): this much further travel of the pointer. */
export const HOLD = 33;
/** A docked window keeps its half until the pointer has moved this far. */
export const UNDOCK_AFTER = 6;
/** When the app has drawn at a new size: a quick one, and a slow one. */
export const QUICK_MS = 60, SLOW_APP_MS = 900;
/** A quarter of the speed: the standard's Resize (0.3 s), State (0.2 s) and Appear (0.25 s). */
export const SLOW_RESIZE: [number, number] = [1.2, 0];
export const SLOW_STATE: [number, number] = [0.8, 0];
export const SLOW_APPEAR: [number, number] = [1, 0];

//
// Functions.
//

/** Where a maximized window ends (T2892): one point over the dock's drawn top edge. */
export const usableHeight = (screen: Screen) => screen.h - BAR_H - DOCK.edge - (DOCK.tile + 2 * DOCK.inset) - 1;

export function halfRect(side: Side, gap: Gap, screen: Screen): Rect {
  const g = gap === "gap" ? GAP : 0;
  const w = Math.floor((screen.w - 3 * g) / 2);
  return [side === "left" ? g : screen.w - g - w, g, w, usableHeight(screen) - 2 * g];
}

/** The side whose edge the pointer is at or past, if any. */
export const sideAt = (pointerX: number, screen: Screen): Side | undefined =>
  pointerX <= ZONE ? "left" : pointerX >= screen.w - ZONE ? "right" : undefined;

/** A window pushed past the screen's start or end edge stays on it for HOLD points of travel, then
 *  goes on from where the pointer has it, without a jump. */
export function heldAt(x: number, width: number, screen: Screen): number {
  const end = screen.w - width;
  if (x < 0) {
    return Math.min(0, x + HOLD);
  }
  return x > end ? Math.max(end, x - HOLD) : x;
}
