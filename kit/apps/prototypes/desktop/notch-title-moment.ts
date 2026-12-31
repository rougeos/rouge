// One moment of a new song's title coming down out of the notch or going back into it, worked out
// from the springs the notch moves on, for the frame-by-frame view of T614's round (the owner,
// 2026-12-27: "Can you add a slider so that I can see a specific frame of the animation?"). The
// renderer cannot stop a motion half-way, so the view draws what each part is at that moment.
import { springAt } from "../windows/motion.ts";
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

/** How far each part is at a moment. */
export interface NotchTitleMoment {
  /** The black and all that travels with it, 0 inside the bar to 1 out: what the pill holds, whose
   *  blur and fade clear as far, and the artwork and the level that come down out of the bar. */
  readonly grown: number;
  /** How much of the bar's own artwork and level shows, 0 to 1. */
  readonly item: number;
  /** The old artwork's flip in the bar, 0 to 1. */
  readonly flip: number;
}

//
// Constants.
//

/** The black's spring at each speed, in seconds: `transition`, `motion-resize`, `spring-smooth`. */
export const NOTCH_TITLE_PACES: Record<NotchTitlePace, number> = { quick: 0.15, standard: 0.3, slow: 0.5 };
/** On the way back, when the bar's artwork and level start to show again, as a share of the
 *  black's time: once they are back inside the bar, at the trailing edge, as the card's are. */
export const NOTCH_TITLE_ITEM_BACK = 0.4;
/** Their fade (nowPlayingFade.tsx, the notch's grow). */
const ITEM_FADE = 0.1;
/** Each half of the artwork's flip: when it starts and its spring (nowPlayingArtwork.tsx). */
const HALF = 0.16;
const HALF_SPRING = 0.15;

export const notchTitleMoment = (hold: NotchTitleHold, pace: NotchTitlePace): NotchTitleMoment => {
  const t = Math.max(0, hold.at / 1000);
  const spring = (d: number, at: number) => (at <= 0 ? 0 : springAt([d, 0], at));
  const black = spring(NOTCH_TITLE_PACES[pace], t);
  if (hold.isReturning) return { grown: 1 - black, item: spring(ITEM_FADE, t - NOTCH_TITLE_ITEM_BACK * NOTCH_TITLE_PACES[pace]), flip: 1 };
  return { grown: black, item: 1 - spring(ITEM_FADE, t), flip: t < HALF ? spring(HALF_SPRING, t) / 2 : 0.5 + spring(HALF_SPRING, t - HALF) / 2 };
};
