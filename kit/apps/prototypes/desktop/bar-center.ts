// The middle of the black bar as one system (T194; the owner, 2026-12-22: "we will need to build
// this as a unified system with the now playing, as they are mutually exclusive"): at any moment it
// holds nothing, the now-playing indicator (T313), or the overlay of a system change (T344's pill).
// This file holds what the system changes are, the made-up devices, and every value of the
// system's in one place: the ones taken from the accepted prototypes, named after where they come
// from, and the ones that are new in this round, marked as proposals.
import type { ReactNode } from "react";
import { LIQUID_MOTION } from "./liquid-motion.ts";
import { NOW_PLAYING_GROW, type NowPlayingGrow } from "./nowPlaying.ts";
import type { NowPlayingBox } from "./nowPlayingGrowth.tsx";

//
// Types.
//

/** Where sound goes: made up (no maker's names), each with the kind of icon it is drawn with. */
export interface OutputDevice {
  readonly id: string;
  readonly name: string;
  readonly kind: "speakers" | "headphones" | "speaker" | "display";
}

/** A system change, as the system would report it to the shell (T197 lists what the base gives). */
export type SystemChange =
  | { readonly kind: "volume"; readonly level: number; readonly isMuted: boolean }
  | { readonly kind: "brightness"; readonly level: number }
  | { readonly kind: "keyboard"; readonly level: number }
  | { readonly kind: "microphone"; readonly isMuted: boolean }
  | { readonly kind: "output"; readonly device: OutputDevice }
  | { readonly kind: "capsLock"; readonly isOn: boolean };

/** One report of a change: each key press is a new one (its serial), so a key held at the top of
 *  the volume, which changes nothing, still keeps the overlay out. */
export interface SystemReport {
  readonly serial: number;
  readonly change: SystemChange;
}

/** How the indicator hands the middle of the bar over to an overlay: it grows into the overlay's
 *  pill (the recommendation), or steps aside while the pill grows as it does when nothing plays. */
export type BarHandOver = "becomes" | "aside";

/** A change while the now-playing panel is out: shown in the panel's lower row (the
 *  recommendation), or held until the panel has gone back. */
export type BarWhilePanel = "inPanel" | "waits";

/** What the middle of the bar asks of the now-playing indicator (in the bar, or around a notch)
 *  when the two are one system. Without it, the indicator is as T313 left it. */
export interface NowPlayingInCenter {
  /** Given away to a system change's overlay: the item fades out as it does into the panel,
   *  moving toward `to` (the overlay's box) or where it stands (undefined), and the panel stays
   *  in; undefined, it is not away. */
  readonly away: { readonly to: NowPlayingBox | undefined } | undefined;
  /** The panel held out, as if the pointer stayed over it (the entry's switch). */
  readonly isPanelHeld: boolean;
  /** What the panel shows under its head, in place of the position. */
  readonly panelFooter: ReactNode;
  /** The box an overlay grows from to take the item's place (a pill around the item, the bar's
   *  height), told each time it is read. */
  readonly onItemBox: (box: NowPlayingBox) => void;
  readonly onExpandedChange: (isExpanded: boolean) => void;
}

//
// Constants.
//

/** The keys' steps for a level: 16, as the classic overlay's segments (T194, first round). */
export const BAR_STEPS = 16;

/** The overlay's pill at rest: the liquid pill's size and place, 232 by 44, 8 pt under the bar
 *  (T226, kept by T344). */
export const BAR_PILL = { w: LIQUID_MOTION.width, h: LIQUID_MOTION.height, gap: LIQUID_MOTION.gap } as const;

/** The bar's height (the desktop's, T133). */
export const BAR_H = 28;

/** How the pill grows and goes back: the now-playing motion as the owner settled it (T313,
 *  2026-12-21: "0.3s is the right duration, with bounce 0.15 and 50% overlap"), which T344 took
 *  for the overlay. The indicator's item moves and fades on the same values when it hands over. */
export const BAR_GROW: NowPlayingGrow = NOW_PLAYING_GROW;

/** How long an overlay with a level stays after the last change, and the least it rests once out
 *  (T194's 1.5 s and T344's 1 s at rest, both kept). */
export const BAR_STAY_LEVEL_MS = 1500;
export const BAR_REST_MS = 1000;

/** New, a proposal: an overlay of words (the microphone, caps lock, the output) stays 2 s, since
 *  words take longer to read than a level. */
export const BAR_STAY_WORDS_MS = 2000;

/** New, a proposal: under reduced motion, the pill does not grow; it fades in at its place over
 *  0.1 s and out over 0.2 s, with no blur, and the item fades the same way where it stands. */
export const BAR_REDUCED_GROW: NowPlayingGrow = {
  ...NOW_PLAYING_GROW,
  hasBlur: false,
  opening: { out: 100, in: 100, inAt: 0 },
  closing: { out: 200, in: 100, inAt: 100 },
};

/** The entry's made-up key repeat (a prototype's, not the system's: the system's repeat is the
 *  keyboard's setting): a held key steps once, then again after 400 ms, then every 100 ms. */
export const BAR_HOLD_DELAY_MS = 400;
export const BAR_HOLD_REPEAT_MS = 100;
export const BAR_HOLD_STEPS = 8;

/** The entry's two changes in quick succession: volume, then brightness 400 ms later. */
export const BAR_SEQUENCE_MS = 400;

/** The made-up outputs, in the order Output goes through them. */
export const BAR_DEVICES: readonly OutputDevice[] = [
  { id: "built-in", name: "Built-in Speakers", kind: "speakers" },
  { id: "headphones", name: "Studio Headphones", kind: "headphones" },
  { id: "kitchen", name: "Kitchen Speaker", kind: "speaker" },
  { id: "display", name: "Desk Display", kind: "display" },
];

//
// Functions.
//

/** How long a change keeps the overlay out after it. */
export const barStay = (change: SystemChange) =>
  change.kind === "volume" || change.kind === "brightness" || change.kind === "keyboard" ? BAR_STAY_LEVEL_MS : BAR_STAY_WORDS_MS;

/** What says the overlay's content is another one, to cross-fade to: the kind for a level (a new
 *  level of the same kind moves in place), the state or the device for words. */
export const barContentKey = (change: SystemChange) => {
  switch (change.kind) {
    case "volume":
    case "brightness":
    case "keyboard":
      return change.kind;
    case "microphone":
      return `microphone-${change.isMuted ? "off" : "on"}`;
    case "capsLock":
      return `caps-${change.isOn ? "on" : "off"}`;
    case "output":
      return `output-${change.device.id}`;
  }
};
