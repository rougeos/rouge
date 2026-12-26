// Windows tinted by the wallpaper (T612), an exploration for the canvas only: six wallpapers, the
// colour a window's chrome takes from them, and how text reads on it. The note is
// docs/proposals/wallpaper-tint.md.
//
// A wallpaper here is a smooth field: a few rows of colours, each row's colours spread across the
// screen, mixed between rows and between columns (wallpaperField.tsx draws it as thin bands of
// gradients). The same field gives the samples, so what a window takes is what is drawn: the
// whole picture's mean colour, or the mean of the part under the window (a heavily blurred,
// low-resolution sample: a few hundred points), both taken in linear light, as a blur takes them.
//
// The tint keeps the surface's lightness and takes a share of the sample's hue and chroma, in
// Oklab: the chrome's grey becomes a grey leaning to the wallpaper, as light or as dark as before,
// so text keeps its contrast. macOS mixes its sample with a grey, which moves the lightness too (a
// white wallpaper makes dark windows lighter); that is left out here on purpose (the note says why).
import { contrast, over } from "../../../packages/components/src/accent-ink.ts";
import { MATERIAL_RECIPE } from "./material.ts";
import { saturate } from "./legibility.ts";

//
// Types.
//

export type WallpaperId = "warm" | "cold" | "vivid" | "gray" | "night" | "bright";
export type TintSource = "none" | "whole" | "under";
export type TintStrength = "subtle" | "medium" | "strong";
export type TintScope = "chrome" | "content";
export type TintChrome = "material" | "opaque";

/** A rectangle in screen points: x, y, width, height. */
export type Rect = readonly [number, number, number, number];

export interface Wallpaper {
  readonly id: WallpaperId;
  /** Rows of colours, top to bottom; each row's colours are spread evenly from the left edge to
   *  the right one, and the rows evenly from the top edge to the bottom one. */
  readonly rows: readonly (readonly string[])[];
}

/** The colours of one appearance's surfaces. */
export interface Tones {
  readonly l: string;
  readonly d: string;
}

//
// Constants.
//

export const WALLPAPERS: Record<WallpaperId, Wallpaper> = {
  // A dusk: amber and coral at the top, wine at the bottom.
  warm: { id: "warm", rows: [
    ["#f6c27a", "#f4a65f", "#ef8a5a", "#e86f5e", "#d95a6a"],
    ["#f0a15a", "#e9824b", "#e06843", "#cf5549", "#b8455c"],
    ["#c8623a", "#b04a35", "#9a3a36", "#84303f", "#6e2a48"],
    ["#6b2e2a", "#5a2526", "#4a1f26", "#3d1a2a", "#321730"],
  ] },
  // Ice: a pale sky at the top, deep blue water at the bottom.
  cold: { id: "cold", rows: [
    ["#dbeefa", "#c6e4f7", "#b0d8f2", "#9cc9ec", "#8bb9e4"],
    ["#9fd0e8", "#7fbfe0", "#5ea9d6", "#4a92c9", "#3c7cbb"],
    ["#4f9cc0", "#3a83ad", "#2c6b98", "#235683", "#1d466f"],
    ["#23516b", "#1c425c", "#16354d", "#112a40", "#0d2034"],
  ] },
  // Saturated: magenta, orange, violet, blue and green, every one at full strength.
  vivid: { id: "vivid", rows: [
    ["#ff2d95", "#ff5a3c", "#ffb000", "#7cd400", "#00c2a8"],
    ["#e0119a", "#b31dd6", "#5b3cff", "#1a73ff", "#00a3ff"],
    ["#ff4f6b", "#ff2db0", "#8a2be2", "#2d5bff", "#00d4c8"],
    ["#ffcf00", "#ff7a00", "#ff2a55", "#c3008f", "#5a00d6"],
  ] },
  // Fog over concrete: greys, a little warm at the left and a little cool at the right.
  gray: { id: "gray", rows: [
    ["#d9d9d6", "#d2d3d1", "#cacccb", "#c4c6c7", "#bfc1c3"],
    ["#c7c7c3", "#bcbdba", "#b3b5b4", "#abaeaf", "#a6a9ab"],
    ["#b0afaa", "#a5a5a0", "#9b9c99", "#939697", "#8e9194"],
    ["#8f8d88", "#85847f", "#7c7c79", "#75777a", "#6f7276"],
  ] },
  // A dark photo: a harbour at night, navy sky, a few warm lights low in the middle.
  night: { id: "night", rows: [
    ["#0e1420", "#111a2b", "#142036", "#18263f", "#1b2b47"],
    ["#0b1019", "#101827", "#1a2235", "#2a2a3a", "#3a2f35"],
    ["#0a0d14", "#151a24", "#4a3826", "#6b4a24", "#2a2420"],
    ["#06080c", "#0b0e14", "#1c1a18", "#2c241c", "#0f1116"],
  ] },
  // A bright photo: a shore in the sun, pale sky over white sand.
  bright: { id: "bright", rows: [
    ["#f7fbff", "#eef6fc", "#e4f1fb", "#d9ecfa", "#cfe6f8"],
    ["#fbfaf5", "#f6f4ec", "#eff0ea", "#e6eef0", "#dbe9f2"],
    ["#f9f1e0", "#f5e9d2", "#f1e2c6", "#ecdcbc", "#e6d4b0"],
    ["#f3e6cc", "#eedcb8", "#e8d2a8", "#e2c99a", "#dbbf8c"],
  ] },
};

export const WALLPAPER_IDS: WallpaperId[] = ["warm", "cold", "vivid", "gray", "night", "bright"];

/** The share of the sample's hue and chroma a surface takes, at each step. */
export const STRENGTH: Record<TintStrength, number> = { subtle: 0.1, medium: 0.2, strong: 0.3 };

/** Content panels take this share of the chrome's tint: white stays nearly white. */
export const CONTENT_SHARE = 0.5;

/** The surfaces' own colours, as the theme's (design/theme.css): the opaque chrome tone, the
 *  material's base and the content's card. */
export const CHROME: Tones = { l: "#e5e5e5", d: "#181818" };
export const CONTENT: Tones = { l: "#ffffff", d: "#040404" };

// The sample's grid: this many points across a rectangle, and down it.
const SAMPLE_X = 24, SAMPLE_Y = 16;

//
// Colour.
//

const channels = (h: string) => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16) / 255) as [number, number, number];
const toHex = (c: readonly number[]) => "#" + c.map((v) => Math.round(Math.min(1, Math.max(0, v)) * 255).toString(16).padStart(2, "0")).join("");
const toLinear = (v: number) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4);
const toGamma = (v: number) => (v <= 0.0031308 ? v * 12.92 : 1.055 * v ** (1 / 2.4) - 0.055);

/** Oklab from sRGB, and back (Björn Ottosson's published matrices). */
function oklab(h: string): [number, number, number] {
  const [r, g, b] = channels(h).map(toLinear) as [number, number, number];
  const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
  const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
  const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
  return [
    0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
    1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s,
    0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s,
  ];
}
function fromOklab([L, a, b]: readonly number[]): string {
  const l = (L! + 0.3963377774 * a! + 0.2158037573 * b!) ** 3;
  const m = (L! - 0.1055613458 * a! - 0.0638541728 * b!) ** 3;
  const s = (L! - 0.0894841775 * a! - 1.291485548 * b!) ** 3;
  return toHex([
    4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
    -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
    -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s,
  ].map(toGamma));
}

/** `base` with `k` of `sample`'s hue and chroma, at `base`'s lightness. */
export function tint(base: string, sample: string, k: number): string {
  if (k <= 0) return base;
  const [L, a, b] = oklab(base), [, sa, sb] = oklab(sample);
  return fromOklab([L, a + (sa - a) * k, b + (sb - b) * k]);
}

/** The Oklab chroma of a colour: how far from grey. */
export function chroma(h: string): number {
  const [, a, b] = oklab(h);
  return Math.hypot(a, b);
}

//
// The field and its samples.
//

const mix = (a: readonly number[], b: readonly number[], t: number) => a.map((v, i) => v + (b[i]! - v) * t);

/** The colour of `w`'s field at `u`, `v` (0 to 1 across and down), in sRGB channels: between the
 *  rows, then between the columns, as the bands of gradients draw it. */
function at(w: Wallpaper, u: number, v: number): number[] {
  const rows = w.rows.length - 1, cols = w.rows[0]!.length - 1;
  const ry = Math.min(rows - 1, Math.floor(v * rows)), ty = v * rows - ry;
  const cx = Math.min(cols - 1, Math.floor(u * cols)), tx = u * cols - cx;
  const top = mix(channels(w.rows[ry]![cx]!), channels(w.rows[ry]![cx + 1]!), tx);
  const bottom = mix(channels(w.rows[ry + 1]![cx]!), channels(w.rows[ry + 1]![cx + 1]!), tx);
  return mix(top, bottom, ty);
}

/** One band's colours across, at `v` down the screen: a colour for each column, mixed between
 *  the rows (wallpaperField.tsx makes each band a gradient through them). */
export function bandStops(w: Wallpaper, v: number): [number, string][] {
  const cols = w.rows[0]!.length - 1;
  return w.rows[0]!.map((_, i) => [i / cols, toHex(at(w, i / cols, v))]);
}

/** The mean colour of `w`'s field over `rect` (clipped to the screen of `screen` points), in
 *  linear light: what a strong blur of that part gives. */
export function sample(w: Wallpaper, screen: readonly [number, number], rect: Rect): string {
  const [W, H] = screen;
  const x0 = Math.max(0, rect[0]), y0 = Math.max(0, rect[1]);
  const x1 = Math.min(W, rect[0] + rect[2]), y1 = Math.min(H, rect[1] + rect[3]);
  if (x1 <= x0 || y1 <= y0) return sample(w, screen, [0, 0, W, H]);
  const sum = [0, 0, 0];
  for (let j = 0; j < SAMPLE_Y; j++) {
    for (let i = 0; i < SAMPLE_X; i++) {
      const c = at(w, (x0 + (x1 - x0) * (i + 0.5) / SAMPLE_X) / W, (y0 + (y1 - y0) * (j + 0.5) / SAMPLE_Y) / H);
      c.forEach((v, k) => { sum[k]! += toLinear(v); });
    }
  }
  return toHex(sum.map((v) => toGamma(v / (SAMPLE_X * SAMPLE_Y))));
}

//
// The surfaces.
//

/** The sample a window takes: none, the whole picture's, or the part under the window's own. */
export function windowSample(w: Wallpaper, screen: readonly [number, number], source: TintSource, rect: Rect): string | undefined {
  if (source === "none") return undefined;
  return sample(w, screen, source === "whole" ? [0, 0, screen[0], screen[1]] : rect);
}

/** A surface's tones, light and dark, tinted by `s` at `k`. */
export function tinted(tones: Tones, s: string | undefined, k: number): Tones {
  return s ? { l: tint(tones.l, s, k), d: tint(tones.d, s, k) } : tones;
}

/** The window's chrome as a WindowChromeContext material: the material's fill (its base tinted)
 *  at its opacity over its blur and saturation, or the opaque chrome tone, tinted. */
export function chromeStyle(chrome: TintChrome, s: string | undefined, k: number): Record<string, unknown> {
  if (chrome === "opaque") return { fill: tinted(CHROME, s, k) };
  const m = MATERIAL_RECIPE, base = tinted(m.base, s, k);
  const hex = (o: number) => Math.round(o * 255).toString(16).padStart(2, "0");
  return { fill: { l: `${base.l}${hex(m.opacity.l)}`, d: `${base.d}${hex(m.opacity.d)}` }, bblur: m.radius, bsat: m.saturation };
}

/** The wash that tints a content card in this preview (the library's card has no tint yet): a
 *  colour at `WASH` over the card that takes the card's white (or #040404) to its tinted tone.
 *  The card's text takes the same wash, so it moves 3% towards the wash's colour: at 3% its
 *  contrast is within a tenth or two of a real tint's (at 10% it fell from 5.3 to 4.4 for secondary
 *  text). Where the wash would need a colour past black, the card lands a hair off its tone. */
export const WASH = 0.03;
export function washTones(s: string | undefined, k: number): Tones | undefined {
  if (!s) return undefined;
  const to = tinted(CONTENT, s, k * CONTENT_SHARE);
  const solve = (card: string, target: string) => toHex(channels(card).map((c, i) => c + (channels(target)[i]! - c) / WASH));
  return { l: solve(CONTENT.l, to.l), d: solve(CONTENT.d, to.d) };
}

//
// Legibility.
//

export interface TextContrast {
  readonly primary: number;
  readonly secondary: number;
}

/** The contrast of primary and secondary text (black or white at 90% and 58%, as the theme's) on
 *  a surface of colour `bg`. */
export function textContrast(bg: string, isDark: boolean): TextContrast {
  const ink = isDark ? "#ffffff" : "#000000";
  return { primary: contrast(over(ink, 0.9, bg), bg), secondary: contrast(over(ink, 0.58, bg), bg) };
}

/** The chrome's colour over a backdrop of one colour, as the renderer draws the material: the
 *  backdrop's saturation raised, then the tinted fill over it at its opacity. */
export function materialOver(s: string | undefined, k: number, backdrop: string, isDark: boolean): string {
  const m = MATERIAL_RECIPE, base = tinted(m.base, s, k);
  return over(isDark ? base.d : base.l, isDark ? m.opacity.d : m.opacity.l, saturate(backdrop, m.saturation));
}
