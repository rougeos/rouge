// Materials (T061): a material's paint as a style, and the material itself. Shared by the
// canvas's Materials entries, the desktop example (materialsDesktop.tsx) and its behaviour test
// app; the posters that stand in for photos are poster.tsx.
import type { Recipe } from "./legibility.ts";

/** A material's paint as a style: a fill (light and dark) at `opacity` (one value, or one per
 *  appearance) over a blur of `radius` points with the backdrop's saturation. */
export function material(base: { l: string; d: string }, opacity: number | { l: number; d: number }, radius: number, saturation: number) {
  const hex = (o: number) => Math.round(o * 255).toString(16).padStart(2, "0");
  const o = typeof opacity === "number" ? { l: opacity, d: opacity } : opacity;
  return { fill: { l: `${base.l}${hex(o.l)}`, d: `${base.d}${hex(o.d)}` }, bblur: radius, bsat: saturation };
}
// The material (the owner's choice, T061 and T1604): design/theme.css's `--color-material`
// over `backdrop-material`, as a recipe and as a style, for a preview's own surfaces and the
// desktop example's windows (a WindowChromeContext material is a style). Its values are the
// theme's; change them there first.
export const MATERIAL_RECIPE: Recipe = { base: { l: "#f2f2f2", d: "#1b1b1b" }, opacity: { l: 0.84, d: 0.85 }, radius: 30, saturation: 2.4 };
export const MATERIAL = material(MATERIAL_RECIPE.base, MATERIAL_RECIPE.opacity, MATERIAL_RECIPE.radius, MATERIAL_RECIPE.saturation);
