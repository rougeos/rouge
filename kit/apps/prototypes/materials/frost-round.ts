// The frost's design round (T061): the looks the owner flips between (today's materials and the
// candidates A, B and C of material.ts), what each surface is painted with under each look, and a
// candidate's values as the round's sliders change them. Nothing here is a default: the tokens
// (kit/design/theme.css) stay as they are until the owner has chosen.
import { t, type Text } from "@rouge-kit/intl";
import { BAR, CANDIDATES, POPUP, material, type Candidate } from "./material.ts";

//
// Types.
//

export type FrostLook = "today" | "a" | "b" | "c";
export type FrostCandidate = Exclude<FrostLook, "today">;
export type FrostSurface = "menu" | "toolbar" | "sidebar" | "menuBar";
/** What the round shows: the four surfaces, or the desktop with its windows. */
export type FrostView = "surfaces" | "windows";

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
];

/** Each look in a phrase, shown beside the switch. */
export const FROST_PHRASES: Readonly<Record<FrostLook, Text>> = {
  today: t`Today: white frost at 80% over 30 pt, no saturation; the sidebar opaque`,
  a: t`A: macOS's menu as measured: a gray tint, 24 pt, saturation 1.8`,
  b: t`B: today's white tint with macOS's blur and saturation`,
  c: t`C: more see-through: 60% tint, 30 pt, saturation 1.8`,
};

const values = (c: Candidate): FrostValues => ({ base: c.base, tint: c.opacity, blur: c.radius, saturation: c.saturation });

/** The candidates' values as measured and proposed (material.ts), before any slider moves. */
export const FROST_START: FrostTunings = {
  a: values(CANDIDATES[1]!),
  b: values(CANDIDATES[2]!),
  c: values(CANDIDATES[3]!),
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

/** The values of `surface` under `look`: today's, or the candidate's as tuned. */
export function frostValues(look: FrostLook, tunings: FrostTunings, surface: FrostSurface): FrostValues {
  return look === "today" ? TODAY[surface] : tunings[look];
}

/** The paint of `surface` under `look`. */
export function frostPaint(look: FrostLook, tunings: FrostTunings, surface: FrostSurface) {
  const v = frostValues(look, tunings, surface);
  return material(v.base, v.tint, v.blur, v.saturation);
}
