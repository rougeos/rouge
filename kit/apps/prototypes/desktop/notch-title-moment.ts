// One moment of a new song's title growing out of the notch or going back into it, worked out from
// the springs and the curve the notch moves on, for the frame-by-frame view of T614's round (the
// owner, 2026-12-27: "Can you add a slider so that I can see a specific frame of the animation?").
// The renderer cannot stop a motion half-way, so the view draws what each part is at that moment.
import { bezierAt, springAt } from "../windows/motion.ts";
import type { NotchTitlePace } from "./barFillet.tsx";
import type { NowPlayingTrack } from "./nowPlaying.ts";

//
// Types.
//

/** A moment held still: how long after the start of the way out or of the way back. */
export interface NotchTitleHold {
  /** Milliseconds since that way began. */
  readonly at: number;
  readonly isReturning: boolean;
  /** The song before this one, whose artwork leaves the bar on the way out. */
  readonly from: NowPlayingTrack;
}

/** How far each part is, 0 as the bar rests to 1 as the title shows. */
export interface NotchTitleMoment {
  /** The black: its size, and the inside curves' fade. */
  readonly grown: number;
  /** The title's fade. */
  readonly content: number;
  /** The fade of the artwork and the level in the bar, and how far they have moved down. */
  readonly away: number;
  readonly drop: number;
  /** The old artwork's flip in the bar, 0 to 1. */
  readonly flip: number;
}

//
// Constants.
//

/** The black's spring at each speed, in seconds: `transition`, `motion-resize`, `spring-smooth`. */
const PACES: Record<NotchTitlePace, number> = { quick: 0.15, standard: 0.3, slow: 0.5 };
/** The title's fade (`duration-200` beside `enter-fade`), and the bar's (nowPlayingFade.tsx). */
const CONTENT = 0.2;
const AWAY = 0.1;
/** The move down in the bar: the notch's grow, a timed curve (nowPlayingMover.tsx, `strong`). It
 *  is written to take 0.3 s and plays in 0.15 s: that style's curve and its time are two variants,
 *  and the curve's brings `transition`'s own time with it. Here it is as it plays. */
const DROP = 0.15;
const DROP_CURVE: [number, number, number, number] = [0.8, -0.001, 0.2, 1];
/** Each half of the artwork's flip: when it starts and its spring (nowPlayingArtwork.tsx). */
const HALF = 0.16;
const HALF_SPRING = 0.15;

export const notchTitleMoment = (hold: NotchTitleHold, pace: NotchTitlePace): NotchTitleMoment => {
  const t = Math.max(0, hold.at / 1000);
  const way = (v: number) => (hold.isReturning ? 1 - v : v);
  const spring = (d: number, at: number) => springAt([d, 0], at);
  return {
    grown: way(spring(PACES[pace], t)),
    content: way(spring(CONTENT, t)),
    away: way(spring(AWAY, t)),
    drop: way(t >= DROP ? 1 : bezierAt(DROP_CURVE, t / DROP)),
    flip: hold.isReturning ? 1 : t < HALF ? spring(HALF_SPRING, t) / 2 : 0.5 + spring(HALF_SPRING, t - HALF) / 2,
  };
};
