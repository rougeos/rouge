// T2753: today's material and three others, each the values the compositor would need: the fill's
// color and opacity (kit/design/theme.css, `--color-material`) and how much of the wallpaper's color
// the fill takes (desktop/compositor/src/fill.rs, TINT_SHARE). The blur and saturation are the same
// in all four.
import { t, type Text } from "@rouge-kit/intl";
import { STRENGTH, sample, tint, type Wallpaper } from "../materials/wallpaper-tint.ts";
import { MATCH_WALLPAPERS } from "./match-wallpapers.ts";

//
// Types.
//

export type ChoiceId = "A" | "B" | "C" | "D";
export type WallpaperChoice = keyof typeof MATCH_WALLPAPERS;

/** A material's paint, as a style: what a WindowChromeContext, a menu and the dock take. */
export type Paint = Record<string, unknown>;

export interface Choice {
  readonly id: ChoiceId;
  readonly name: Text;
  readonly figures: Text;
  readonly l: readonly [string, number];
  readonly d: readonly [string, number];
  /** The share of the wallpaper's hue and chroma in the fill. */
  readonly share: number;
}

//
// Constants.
//

export const CHOICES: readonly Choice[] = [
  { id: "A", name: t`A: today`, figures: t`Light #f2f2f2 at 84%, dark #1b1b1b at 85%, 30% of the wallpaper's color.`, l: ["#f2f2f2", 0.84], d: ["#1b1b1b", 0.85], share: STRENGTH.strong },
  { id: "B", name: t`B: more see-through`, figures: t`Light #f2f2f2 at 72%, dark #1b1b1b at 74%, 30% of the wallpaper's color.`, l: ["#f2f2f2", 0.72], d: ["#1b1b1b", 0.74], share: STRENGTH.strong },
  { id: "C", name: t`C: more solid`, figures: t`Light #f2f2f2 at 93%, dark #1b1b1b at 93%, 30% of the wallpaper's color.`, l: ["#f2f2f2", 0.93], d: ["#1b1b1b", 0.93], share: STRENGTH.strong },
  { id: "D", name: t`D: lighter, more color`, figures: t`Light #f7f7f7 at 86%, dark #1f1f1f at 86%, 60% of the wallpaper's color.`, l: ["#f7f7f7", 0.86], d: ["#1f1f1f", 0.86], share: 0.6 },
];

export const WALLPAPER_CHOICES: { value: WallpaperChoice; label: Text }[] = [
  { value: "default", label: t`Our default` },
  { value: "bright", label: t`Bright` },
  { value: "night", label: t`Dark` },
  { value: "vivid", label: t`Colorful` },
  { value: "warm", label: t`Warm` },
  { value: "cold", label: t`Cold` },
  { value: "gray", label: t`Plain gray` },
];

//
// Functions.
//

function colorOf(wallpaper: Wallpaper): string {
  return sample(wallpaper, [1280, 760], [0, 0, 1280, 760]);
}

const alpha = (o: number) => Math.round(o * 255).toString(16).padStart(2, "0");

/** A window's and the dock's material: the compositor fills these, tinted. */
export function tintedPaint(choice: Choice, wallpaper: WallpaperChoice): Paint {
  const color = colorOf(MATCH_WALLPAPERS[wallpaper]);
  return { fill: { l: `${tint(choice.l[0], color, choice.share)}${alpha(choice.l[1])}`, d: `${tint(choice.d[0], color, choice.share)}${alpha(choice.d[1])}` }, bblur: 30, bsat: 2.4 };
}

/** A menu's: it paints its own, so it takes no color from the wallpaper (backend-rune/material.rs). */
export function plainPaint(choice: Choice): Paint {
  return { fill: { l: `${choice.l[0]}${alpha(choice.l[1])}`, d: `${choice.d[0]}${alpha(choice.d[1])}` }, bblur: 30, bsat: 2.4 };
}
