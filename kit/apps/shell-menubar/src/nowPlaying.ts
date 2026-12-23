// What is playing, as the bar shows it (T555, step 3), and the now-playing values in one place. The
// design is the Desktop prototype's (T313, T194; its nowPlaying.ts, nowPlayingGrowth.tsx,
// nowPlayingExpanded.tsx and nowPlayingPanel.tsx), its values copied as the owner settled them;
// what the real data changes is said where it is (README, "Now playing").
import { BAR_HEIGHT } from "./topBar.tsx";

//
// Types.
//

/** Where the track was at a moment, as the system gives it (T610): `seconds` at `at` (the app's
 *  own monotonic clock, `performance.now()`), moving at `rate` (0: not moving). */
export interface NowPlayingPosition {
  readonly seconds: number;
  readonly at: number;
  readonly rate: number;
}

/** The player shown, as the bar draws it: never another app's text unchecked (the system's values
 *  clean it), never empty. */
export interface NowPlaying {
  /** The title, or the player's own name where there is none. */
  readonly title: string;
  readonly artist: string | undefined;
  /** The player's own name ("Music"). */
  readonly source: string | undefined;
  readonly isPlaying: boolean;
  readonly canPlay: boolean;
  readonly canPause: boolean;
  readonly canGoNext: boolean;
  readonly canGoPrevious: boolean;
  /** The track's length in seconds; undefined for a stream, or not known. */
  readonly length: number | undefined;
  readonly position: NowPlayingPosition | undefined;
}

/** A box, in the surface's points. */
export interface NowPlayingBox {
  readonly x: number;
  readonly y: number;
  readonly w: number;
  readonly h: number;
}

//
// Constants.
//

/** How the panel grows out of the item and back: a spring of 0.3 s and bounce 0.15, the item and
 *  the panel's content fading half over each other, with a blur (the owner, 2026-12-21: "0.3s is
 *  the right duration, with bounce 0.15 and 50% overlap"; the prototype's NOW_PLAYING_GROW). */
export const NOW_PLAYING_GROW = {
  duration: 300,
  bounce: 0.15,
  /** Going out, the item fades out over 200 ms; the panel's content comes in over 200 ms from
   *  100 ms. Going back, the other way round. */
  fadeMs: 200,
  inAtMs: 100,
} as const;

/** The spring every move of the panel and the item runs on. */
export const NOW_PLAYING_SPRING: [number, number] = [NOW_PLAYING_GROW.duration / 1000, NOW_PLAYING_GROW.bounce];

/** How much the item and the panel's content blur while faded out, in points. */
export const NOW_PLAYING_BLUR = 6;

/** How long the shape is drawn at its start before it grows, so that it grows from there. */
export const NOW_PLAYING_START_MS = 30;

/** How long after the pointer leaves the panel goes back (the owner: "it takes too long to trigger
 *  when removing cursor"). */
export const NOW_PLAYING_LEAVE_MS = 90;

/** The panel's size, and the space between it and the bar. */
export const NOW_PLAYING_PANEL = { w: 320, h: 90, gap: 8 } as const;

/** How much wider the shape starts than the item, on each side: a pill around the item, the bar's
 *  height (the owner: "The pill initial size should be as if it was around our menu bar
 *  content"). */
export const NOW_PLAYING_START_PAD = 6;

/** The widest the item is in the bar, and its likely size before it is read. */
export const NOW_PLAYING_ITEM_MAX = 380;
export const NOW_PLAYING_ITEM_GUESS: readonly [number, number] = [236, 22];

/** The height of the panel's lower row: the position's, or what takes its place. */
export const NOW_PLAYING_FOOTER_H = 12;

//
// Functions.
//

/** Where the panel rests, on a surface of this width. */
export const nowPlayingPanelBox = (width: number): NowPlayingBox => ({
  x: Math.round((width - NOW_PLAYING_PANEL.w) / 2),
  y: BAR_HEIGHT + NOW_PLAYING_PANEL.gap,
  w: NOW_PLAYING_PANEL.w,
  h: NOW_PLAYING_PANEL.h,
});

/** How far into the track it is at `now` (performance.now()), clamped to the track; undefined
 *  where the length or the position is not known. */
export const nowPlayingElapsed = (nowPlaying: NowPlaying, now: number) => {
  const { length, position } = nowPlaying;
  if (length === undefined || position === undefined) {
    return undefined;
  }
  return Math.min(length, Math.max(0, position.seconds + (Math.max(0, now - position.at) / 1000) * position.rate));
};

/** m:ss, and −m:ss for what is left (a minus sign: with figures of one width a hyphen stood apart
 *  from the digits). */
export const nowPlayingTime = (seconds: number, isLeft: boolean) => {
  const s = Math.max(0, Math.floor(seconds));
  return `${isLeft ? "\u2212" : ""}${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;
};
