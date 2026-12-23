// What is playing, as the bar shows it (T555, step 3), and the now-playing values in one place. The
// design is the Desktop prototype's (T313, T194; its nowPlaying.ts, nowPlayingGrowth.tsx,
// nowPlayingExpanded.tsx and nowPlayingPanel.tsx), its values copied as the owner settled them;
// what the real data changes is said where it is (README, "Now playing").
import type { ImageSource } from "@rouge-kit/react";
import { mediaPositionAt, type MediaPosition } from "@rouge-kit/system";
import { BAR_HEIGHT } from "./topBar.tsx";

//
// Types.
//

/** The player shown, as the bar draws it: never another app's text unchecked (the system's values
 *  clean it), never empty. */
export interface NowPlaying {
  /** The song's number: another song, another number. */
  readonly song: number;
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
  readonly position: MediaPosition | undefined;
  /** The song's own picture; undefined until it has come, or with none. */
  readonly picture: ImageSource | undefined;
}

/** The colors a track's gradient is drawn in (NowPlayingArtwork). */
export type NowPlayingCover = (typeof NOW_PLAYING_COVERS)[number];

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

/** How long the last song's picture stays when the next song's has not come yet, in milliseconds:
 *  the next one then turns in once, and not the gradient first. */
export const NOW_PLAYING_HOLD_MS = 300;

/** The gradients a track can have; the first three are the prototype's. */
export const NOW_PLAYING_COVERS = [
  "ember", "harbor", "orchard", "rose", "amber", "lagoon", "iris", "brick", "moss", "sky", "plum", "slate",
] as const;

//
// Functions.
//

/** The gradient of a track: a hash of its title and its artist (FNV-1a, 32 bits), so the same song
 *  has the same one each time. */
export const nowPlayingCover = (nowPlaying: NowPlaying): NowPlayingCover => {
  let hash = 0x811c9dc5;
  for (const c of `${nowPlaying.title}\n${nowPlaying.artist ?? ""}`) {
    hash = Math.imul(hash ^ (c.codePointAt(0) ?? 0), 0x01000193) >>> 0;
  }
  // The high half folded in, since the low bits alone mix poorly; unsigned, as `^` gives a sign.
  return NOW_PLAYING_COVERS[((hash ^ (hash >>> 16)) >>> 0) % NOW_PLAYING_COVERS.length] ?? "ember";
};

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
  return mediaPositionAt(position, length, now);
};

/** m:ss, and −m:ss for what is left (a minus sign: with figures of one width a hyphen stood apart
 *  from the digits). */
export const nowPlayingTime = (seconds: number, isLeft: boolean) => {
  const s = Math.max(0, Math.floor(seconds));
  return `${isLeft ? "\u2212" : ""}${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;
};
