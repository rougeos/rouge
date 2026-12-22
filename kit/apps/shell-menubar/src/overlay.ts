// The overlay of a system change in the middle of the bar (T555): what a change is, and the
// overlay's values, in one place. The design is the one settled with the owner in the Desktop
// prototype (T194; the owner, 2026-12-22: "Ok that's much better. Ship it."; its values in
// apps/prototypes/desktop/bar-center.ts, its rules in useBarCenter.ts there). This first step
// shows one change, Caps Lock, which the compositor's feed says (shellFeed.ts); the levels, the
// microphone and the output come with the base system's values (T556, the proposal's step 2,
// kit/docs/proposals/bar-center-piece.md), and the now-playing indicator after them.
import type { DrawnArea } from "@rouge-kit/react";
import { BAR_HEIGHT } from "./topBar.tsx";

//
// Types.
//

/** A system change the overlay shows. */
export type SystemChange = { readonly kind: "capsLock"; readonly isOn: boolean };

/** How a grow or a fade runs: its time in milliseconds, and a spring's bounce. */
export interface OverlayGrow {
  readonly duration: number;
  readonly bounce: number;
  /** When the content starts to come in once the shape grows, and how long it takes. */
  readonly contentInAt: number;
  readonly contentIn: number;
  /** How long the content takes to go when the shape goes back (it goes first). */
  readonly contentOut: number;
}

//
// Constants.
//

/** The pill at rest: 232 by 44, 8 pt under the bar (the prototype's `BAR_PILL`). */
export const OVERLAY_PILL = { w: 232, h: 44, gap: 8 } as const;

/** The largest box the middle ever draws in under the bar, centered on the screen: the widest
 *  and tallest of everything it will show, the overlay's pill (232 by 44) and the now-playing
 *  panel of the design (320 by 90, the larger; the prototype's `NOW_PLAYING_PANEL`), 8 pt under
 *  the bar, with 24 pt each side for a spring's overshoot. The surface declares the bar and this
 *  box as what it draws (`barDrawnAreas`; T573): nothing outside them is drawn. A content that
 *  grows past it is cut, and BarCenter's debug check says so. */
export const CENTER_MOST = { w: 320 + 2 * 24, h: 8 + 90 } as const;

/** The surface's thickness: the bar's 28 and, under it, the room for what grows out of the
 *  middle (CENTER_MOST), so that the surface is measured at its final size. Only the bar's 28 is
 *  kept from windows. */
export const BAR_SURFACE_HEIGHT = BAR_HEIGHT + CENTER_MOST.h;

/** How the pill grows and goes back: the now-playing motion as the owner settled it (T313,
 *  2026-12-21: "0.3s is the right duration, with bounce 0.15 and 50% overlap"), which T344 took
 *  for the overlay (the prototype's `NOW_PLAYING_GROW`): a spring of 0.3 s and 0.15 of bounce;
 *  the content comes in over 0.2 s from 0.1 s, and goes over 0.2 s first when it goes back. */
export const OVERLAY_GROW: OverlayGrow = { duration: 300, bounce: 0.15, contentInAt: 100, contentIn: 200, contentOut: 200 };

/** How long the shape is drawn at its start before it grows, so that it grows from there (the
 *  prototype's `NOW_PLAYING_START_MS`). */
export const OVERLAY_START_MS = 30;

/** How much the content blurs while it is faded out, in points (the prototype's). */
export const OVERLAY_BLUR = 6;

/** An overlay of words (Caps Lock) stays 2 s after the last change, and at least 1 s at rest once
 *  out (the prototype's `BAR_STAY_WORDS_MS` and `BAR_REST_MS`). */
export const OVERLAY_STAY_WORDS_MS = 2000;
export const OVERLAY_REST_MS = 1000;

//
// Functions.
//

/** What the surface draws on a screen `width` points wide: the bar, and the middle's largest box
 *  under it. The same two at every moment, whatever the middle shows: a change in the number of
 *  areas repaints the whole screen once (kit/docs/shell-surfaces.md). */
export const barDrawnAreas = (width: number): readonly DrawnArea[] => [
  { x: 0, y: 0, width, height: BAR_HEIGHT },
  { x: Math.round((width - CENTER_MOST.w) / 2), y: BAR_HEIGHT, width: CENTER_MOST.w, height: CENTER_MOST.h },
];

/** What says the overlay's content is another one, to cross-fade to: the state. */
export const overlayContentKey = (change: SystemChange) => `caps-${change.isOn ? "on" : "off"}`;
