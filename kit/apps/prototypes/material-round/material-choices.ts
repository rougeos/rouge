// The choices of T1604: the material of a window's sidebar and toolbar, of the dock and of the menus,
// picked again now that the canvas shows what the desktop shows. Until T490 the canvas painted a
// window's own shadow under its material, a gray veil the desktop never had.
//
// "seen" is what the owner saw when they chose (T061, 2026-12-22): the old material with that veil,
// worked out as one plain material. A black veil that lets through the share `v` of what is behind
// turns a color `f` at opacity `o` into the color `f * o / p` at opacity `p = 1 - (1 - o) * v`. Over a
// front window's sidebar v was 0.59 in light and 0.31 in dark.
import { t, type Text } from "@rouge-kit/intl";
import { over } from "../../../packages/components/src/accent-ink.ts";
import { saturate } from "../materials/legibility.ts";
import { STRENGTH, WALLPAPERS, sample, tint, type Tones, type WallpaperId } from "../materials/wallpaper-tint.ts";

//
// Types.
//

export type MaterialId = "today" | "seen" | "between" | "solid";

/** A material's paint, as a style: what a WindowChromeContext, a menu and the dock take. */
export type Paint = Record<string, unknown>;

export interface MaterialChoice {
  readonly id: MaterialId;
  readonly name: Text;
  /** Its colors and opacities, for the caption. */
  readonly figures: Text;
  readonly color: Tones;
  readonly opacity: { readonly l: number; readonly d: number };
}

//
// Constants.
//

export const MATERIAL_CHOICES: readonly MaterialChoice[] = [
  { id: "today", name: t`Today's Desktop`, figures: t`Light: #ffffff at 80%. Dark: #1e1e1e at 76%.`, color: { l: "#ffffff", d: "#1e1e1e" }, opacity: { l: 0.8, d: 0.76 } },
  { id: "seen", name: t`As You Saw It`, figures: t`Light: #e7e7e7 at 88%. Dark: #191919 at 93%.`, color: { l: "#e7e7e7", d: "#191919" }, opacity: { l: 0.88, d: 0.93 } },
  { id: "between", name: t`In Between`, figures: t`Light: #f2f2f2 at 84%. Dark: #1b1b1b at 85%.`, color: { l: "#f2f2f2", d: "#1b1b1b" }, opacity: { l: 0.84, d: 0.85 } },
  { id: "solid", name: t`Same Color, More Solid`, figures: t`Light: #ffffff at 88%. Dark: #1e1e1e at 88%.`, color: { l: "#ffffff", d: "#1e1e1e" }, opacity: { l: 0.88, d: 0.88 } },
];

/** The blur and the saturation of what is behind: the same in all four (D226). */
const BLUR = 30, SATURATION = 2.4;
/** The screen the wallpaper's color is taken from; its shape alone matters. */
const SCREEN = [1440, 900] as const;

//
// Functions.
//

export function choiceOf(id: MaterialId): MaterialChoice {
  return MATERIAL_CHOICES.find(c => c.id === id)!;
}

/** The whole wallpaper's color, which tints the material (D238). */
function wallpaperColor(wallpaper: WallpaperId): string {
  return sample(WALLPAPERS[wallpaper], SCREEN, [0, 0, ...SCREEN]);
}

function tintedColor(choice: MaterialChoice, wallpaper: WallpaperId): Tones {
  const color = wallpaperColor(wallpaper);
  return { l: tint(choice.color.l, color, STRENGTH.strong), d: tint(choice.color.d, color, STRENGTH.strong) };
}

/** The material as the desktop paints it: tinted by the wallpaper, over the blur. */
export function materialPaint(choice: MaterialChoice, wallpaper: WallpaperId): Paint {
  const color = tintedColor(choice, wallpaper);
  const hex = (o: number) => Math.round(o * 255).toString(16).padStart(2, "0");
  return { fill: { l: `${color.l}${hex(choice.opacity.l)}`, d: `${color.d}${hex(choice.opacity.d)}` }, bblur: BLUR, bsat: SATURATION };
}

/** The same material where nothing can be blurred: over the wallpaper's one color, opaque. */
export function opaquePaint(choice: MaterialChoice, wallpaper: WallpaperId): Paint {
  const color = tintedColor(choice, wallpaper), behind = saturate(wallpaperColor(wallpaper), SATURATION);
  return { fill: { l: over(color.l, choice.opacity.l, behind), d: over(color.d, choice.opacity.d, behind) } };
}
