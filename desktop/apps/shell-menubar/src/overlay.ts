// The overlay of a system change in the middle of the bar (T555): what a change is, and the
// overlay's values, in one place. The design is the one settled with the owner in the Desktop
// prototype (T194; the owner, 2026-12-22: "Ok that's much better. Ship it."; its values in
// apps/prototypes/desktop/bar-center.ts, its rules in useBarCenter.ts there). It shows four
// changes: Caps Lock, which the compositor's feed says (@rouge-kit/shell-feed); the sound output's
// volume and mute (step 2), from the system's values (@rouge-kit/system); and the brightness of the
// display and of the keyboard's light, as the power service answers a key (T1262). The microphone
// and the output come later (kit/docs/proposals/bar-center-piece.md), and the now-playing
// indicator after them.
import { PLAIN_BAR } from "./barShape.ts";

//
// Types.
//

/** A system change the overlay shows. A volume's level is the output's as read back: 1 is full,
 *  above 1 amplified (drawn full). A light's level is the service's answer, 0 to 1. */
export type SystemChange =
  | { readonly kind: "capsLock"; readonly isOn: boolean }
  | { readonly kind: "volume"; readonly level: number; readonly isMuted: boolean }
  | { readonly kind: "brightness"; readonly level: number }
  | { readonly kind: "keyboard"; readonly level: number };

/** A place in points: its start and top, its width and height. */
export interface OverlayBox {
  readonly x: number;
  readonly y: number;
  readonly w: number;
  readonly h: number;
}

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

/** The surface's thickness: the bar's 28 and, under it, the room for what grows out of the
 *  middle: the now-playing panel's 8 + 90 (the proposal's section 3), the larger of the two, so
 *  that the surface is measured at its final size. Only the bar's 28 is kept from windows. */
export const BAR_SURFACE_HEIGHT = PLAIN_BAR.height + 8 + 90;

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

/** An overlay with a level (the volume, a light) stays 1.5 s after the last change (the prototype's
 *  `BAR_STAY_LEVEL_MS`, T194's). */
export const OVERLAY_STAY_LEVEL_MS = 1500;

/** The volume keys' steps between silent and full: 16, as the classic overlay's segments (the
 *  prototype's `BAR_STEPS`). */
export const VOLUME_STEPS = 16;

/** A brightness key's step: a sixteenth of the range, in the power service's hundredths of a
 *  percent. */
export const LIGHT_STEP_BPS = 625;

//
// Functions.
//

/** Where the pill rests, and where it grows from and goes back to in the bar (half its size, in the
 *  bar's middle, behind the camera housing where there is one), on a surface of this width with a bar
 *  of this height. */
export const overlayBoxes = (width: number, barHeight: number): { readonly rest: OverlayBox; readonly start: OverlayBox } => {
  const { w, h, gap } = OVERLAY_PILL;
  const x = Math.round((width - w) / 2);
  return { rest: { x, y: barHeight + gap, w, h }, start: { x: x + w / 4, y: (barHeight - h / 2) / 2, w: w / 2, h: h / 2 } };
};

/** How long a change keeps the overlay out after it: a level 1.5 s, words 2 s. */
export const overlayStay = (change: SystemChange) => (change.kind === "capsLock" ? OVERLAY_STAY_WORDS_MS : OVERLAY_STAY_LEVEL_MS);

/** What says the overlay's content is another one, to cross-fade to: the kind for a level (a new
 *  level of the volume moves in place), the state for words. */
export const overlayContentKey = (change: SystemChange) => (change.kind === "capsLock" ? `caps-${change.isOn ? "on" : "off"}` : change.kind);

/** What a line of the compositor's says of a level, from 0 to 10,000 (the lock's line and personal
 *  setup's); undefined for one that says nothing of it. */
export function changeOfLevel({ level: kind, at, muted }: Readonly<Record<string, unknown>>): SystemChange | undefined {
  if (typeof at !== "number" || !Number.isSafeInteger(at) || at < 0 || at > 10_000 || typeof muted !== "boolean") {
    return undefined;
  }
  const level = at / 10_000;
  return kind === "volume" ? { kind, level, isMuted: muted } : kind === "brightness" || kind === "keyboard" ? { kind, level } : undefined;
}
