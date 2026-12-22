// The frost's design round (T061): the looks the owner flips between (today's materials, T061's
// candidates A, B and C and T127's D to H, all of material.ts, as the desktop example offers them), what each surface is painted with under each look, and a
// candidate's values as the round's sliders change them. Nothing here is a default: the tokens
// (kit/design/theme.css) stay as they are until the owner has chosen.
import { t, type Text } from "@rouge-kit/intl";
import { BAR, CANDIDATES, MORE, POPUP, material, type Candidate } from "./material.ts";

//
// Types.
//

export type FrostLook = "today" | "a" | "b" | "c" | "d" | "e" | "f" | "g" | "h";
export type FrostCandidate = Exclude<FrostLook, "today">;
export type FrostSurface = "menu" | "toolbar" | "sidebar" | "menuBar";
/** What the round shows: the four surfaces, or the desktop with its windows. */
export type FrostView = "surfaces" | "windows";
/** What a window's chrome shows behind it: the wallpaper blurred (needs the compositor's blur
 *  behind a window, not built: T530), or nothing of it, as a real window today, in today's
 *  chrome gray or the material's own colour made opaque over the content's. */
export type FrostBehind = "blurred" | "gray" | "opaque";

/** A material's values: its tint's color and opacity (light and dark), its blur and the
 *  backdrop's saturation. */
export interface FrostValues {
  readonly base: { readonly l: string; readonly d: string };
  readonly tint: { readonly l: number; readonly d: number };
  readonly blur: number;
  readonly saturation: number;
}

export type FrostTunings = Readonly<Record<FrostCandidate, FrostValues>>;

//
// Constants.
//

export const FROST_LOOKS: { value: FrostLook; label: Text }[] = [
  { value: "today", label: t`Today` },
  { value: "a", label: t`A` },
  { value: "b", label: t`B` },
  { value: "c", label: t`C` },
  { value: "d", label: t`D` },
  { value: "e", label: t`E` },
  { value: "f", label: t`F` },
  { value: "g", label: t`G` },
  { value: "h", label: t`H` },
];

/** Each look in a phrase, shown beside the switch. */
export const FROST_PHRASES: Readonly<Record<FrostLook, Text>> = {
  today: t`Today: white frost at 80% over 30 pt, no saturation; the sidebar opaque`,
  a: t`A: macOS's menu as measured: a gray tint, 24 pt, saturation 1.8`,
  b: t`B: today's white tint with macOS's blur and saturation`,
  c: t`C: more see-through: 60% tint, 30 pt, saturation 1.8`,
  d: t`D: lighter: white at 88% (dark deeper), 24 pt, saturation 2`,
  e: t`E: the backdrop's color: white at 70%, 30 pt, saturation 2.4`,
  f: t`F: a tint of the accent: warm white at 84%, 24 pt, saturation 1.8`,
  g: t`G: white wash, vivid: white at 80%, 30 pt, saturation 2.4`,
  h: t`H: lighter and opaque, no blur`,
};

const values = (c: Candidate): FrostValues => ({ base: c.base, tint: c.opacity, blur: c.radius, saturation: c.saturation });

/** The candidates' values as measured and proposed (material.ts), before any slider moves. */
export const FROST_START: FrostTunings = {
  a: values(CANDIDATES[1]!),
  b: values(CANDIDATES[2]!),
  c: values(CANDIDATES[3]!),
  d: values(MORE[0]!),
  e: values(MORE[1]!),
  f: values(MORE[2]!),
  g: values(MORE[3]!),
  h: values(MORE[4]!),
};

/** The content area's dark fill today (surface-1, kit/design/theme.css), and what the round
 *  starts from: the owner's choice (2026-12-22: "For dark let's go with: G, #1e1e1e for dark tone,
 *  and #040404 for content."). Light stays white. */
export const CONTENT_DARK = "#121212";
export const CONTENT_DARK_START = -14;

/** What the round starts from: the candidates as in material.ts, but G's dark tone as the owner
 *  chose it (#161616 to #1e1e1e). Reset goes back to material.ts's. */
export const FROST_CHOSEN: FrostTunings = {
  ...FROST_START,
  g: { ...FROST_START.g, base: { ...FROST_START.g.base, d: liftTone(FROST_START.g.base.d, 8) } },
};

/** Each surface as it is drawn today: frosted-2 for the menu and the menu bar, frosted-1 for a
 *  bar that content scrolls under, and the opaque chrome tone for the sidebar. */
const TODAY: Readonly<Record<FrostSurface, FrostValues>> = {
  menu: { base: POPUP, tint: { l: 0.8, d: 0.8 }, blur: 30, saturation: 1 },
  toolbar: { base: BAR, tint: { l: 0.8, d: 0.8 }, blur: 30, saturation: 1 },
  sidebar: { base: { l: "#ececec", d: "#262626" }, tint: { l: 1, d: 1 }, blur: 0, saturation: 1 },
  menuBar: { base: POPUP, tint: { l: 0.8, d: 0.8 }, blur: 30, saturation: 1 },
};

//
// Paint.
//

/** The material's colour laid over the content's, opaque: what the chrome shows when nothing of
 *  the window is behind it. */
export function opaqueOver(values: FrostValues, content: { readonly l: string; readonly d: string }) {
  const over = (top: string, alpha: number, under: string) => {
    const channel = (i: number) => Math.round(parseInt(top.slice(i, i + 2), 16) * alpha + parseInt(under.slice(i, i + 2), 16) * (1 - alpha)).toString(16).padStart(2, "0");
    return `#${channel(1)}${channel(3)}${channel(5)}`;
  };
  return { fill: { l: over(values.base.l, values.tint.l, content.l), d: over(values.base.d, values.tint.d, content.d) } };
}

/** `hex` (#rrggbb) with `by` added to each channel, kept within 0 to 255: the same hue, lighter
 *  or darker. */
export function liftTone(hex: string, by: number) {
  const channel = (i: number) => Math.min(255, Math.max(0, parseInt(hex.slice(i, i + 2), 16) + by)).toString(16).padStart(2, "0");
  return `#${channel(1)}${channel(3)}${channel(5)}`;
}

/** How much lighter `hex` is than `from`, by their first channel (as `liftTone` made it). */
export const liftOf = (hex: string, from: string) => parseInt(hex.slice(1, 3), 16) - parseInt(from.slice(1, 3), 16);

/** The values of `surface` under `look`: today's, or the candidate's as tuned. */
export function frostValues(look: FrostLook, tunings: FrostTunings, surface: FrostSurface): FrostValues {
  return look === "today" ? TODAY[surface] : tunings[look];
}

/** The paint of `surface` under `look`. */
export function frostPaint(look: FrostLook, tunings: FrostTunings, surface: FrostSurface) {
  const v = frostValues(look, tunings, surface);
  return material(v.base, v.tint, v.blur, v.saturation);
}
