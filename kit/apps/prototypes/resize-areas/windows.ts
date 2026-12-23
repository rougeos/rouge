// The resize areas entry's desktop (T448): its size, its three windows' first places, and how a
// window is moved and resized, as the compositor's window manager does it: in whole points, the
// edges a resize started from following the pointer and the others still, never smaller than
// the window's least size. test/resize-areas.test.mjs holds the drags.
import { BOTTOM, LEFT, RIGHT, TOP, type Rect } from "./grips.ts";

//
// Types.
//

export type WindowId = "large" | "medium" | "small";

//
// Constants.
//

export const DESK_W = 820;
export const DESK_H = 560;

/** The windows' corner radius, which the rule measures from: the frame's own (WINDOW_RADIUS in
 *  packages/components/src/window-context.ts, which the library does not export; the test reads
 *  it there and holds the two equal). */
export const WINDOW_RADIUS = 18;

/** The pixels a point the tint is worked out at: the Mac's screen, at the canvas's 100%. */
export const TINT_SCALE = 2;

/** The least size a window may be resized to, as a kit app declares one (`kit.minSize`). */
export const MIN_W = 120;
export const MIN_H = 72;

/** Back to front: the last is in front. */
export const START_ORDER: readonly WindowId[] = ["large", "medium", "small"];

export const START_PLACES: Readonly<Record<WindowId, Rect>> = {
  large: { x: 48, y: 48, w: 460, h: 300 },
  medium: { x: 420, y: 220, w: 340, h: 240 },
  small: { x: 120, y: 390, w: 200, h: 120 },
};

//
// Moves.
//

/** `from` moved by the pointer's travel, its bar kept on the desk. */
export function moved(from: Rect, dx: number, dy: number): Rect {
  const x = Math.round(Math.min(Math.max(from.x + dx, 24 - from.w), DESK_W - 24));
  const y = Math.round(Math.min(Math.max(from.y + dy, 0), DESK_H - 24));
  return { ...from, x, y };
}

/** `from` resized from `edges` (xdg_toplevel's bits) by the pointer's travel: each edge named
 *  follows it, the edge across from it stays, and the window keeps its least size. */
export function resized(from: Rect, edges: number, dx: number, dy: number): Rect {
  const [x0, y0, x1, y1] = [from.x, from.y, from.x + from.w, from.y + from.h];
  const left = (edges & LEFT) !== 0 ? Math.min(Math.round(x0 + dx), x1 - MIN_W) : x0;
  const right = (edges & RIGHT) !== 0 ? Math.max(Math.round(x1 + dx), x0 + MIN_W) : x1;
  const top = (edges & TOP) !== 0 ? Math.min(Math.round(y0 + dy), y1 - MIN_H) : y0;
  const bottom = (edges & BOTTOM) !== 0 ? Math.max(Math.round(y1 + dy), y0 + MIN_H) : y1;
  return { x: left, y: top, w: right - left, h: bottom - top };
}
