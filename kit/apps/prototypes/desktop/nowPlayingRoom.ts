// Where the now playing item sits in a bar without a camera housing when the menus are many (T606, a
// proposal for the design round): in the middle of the screen while there is room for it there,
// else at the end of what the menus leave free, beside the status items; with little room as its
// artwork and its level alone, as beside a housing; with none, not at all.
import type { BarFree } from "./useBarRoom.ts";

//
// Types.
//

export interface NowPlayingRoom {
  /** The part of the bar it may take, in points from the screen's start. */
  readonly x: number;
  readonly w: number;
  /** Where it sits in it. */
  readonly align: "middle" | "end";
  /** With its title and artist, or its artwork and level alone. */
  readonly look: "whole" | "small";
}

//
// Constants.
//

/** The widest the item is in the bar. */
export const NOW_PLAYING_MAX = 380;

/** The narrowest it is with a title: less would show a word or two of it. */
const WHOLE_MIN = 180;

/** Its artwork and its level alone, in its 8 pt sides. */
export const NOW_PLAYING_SMALL_W = 52;

//
// Functions.
//

export function nowPlayingRoomIn(free: BarFree, screenWidth: number): NowPlayingRoom | undefined {
  const middle = screenWidth / 2;
  const around = 2 * Math.min(middle - free.start, free.end - middle);
  const room = free.end - free.start;
  if (around >= WHOLE_MIN) {
    const w = Math.min(NOW_PLAYING_MAX, around);
    return { x: middle - w / 2, w, align: "middle", look: "whole" };
  }
  if (room >= WHOLE_MIN) {
    const w = Math.min(NOW_PLAYING_MAX, room);
    return { x: free.end - w, w, align: "end", look: "whole" };
  }
  return room >= NOW_PLAYING_SMALL_W ? { x: free.end - NOW_PLAYING_SMALL_W, w: NOW_PLAYING_SMALL_W, align: "end", look: "small" } : undefined;
}
