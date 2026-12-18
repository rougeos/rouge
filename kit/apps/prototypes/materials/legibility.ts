// How well text reads on a material (T115, T127): a material's color over a backdrop, as the
// renderer draws it (the backdrop blurred, its saturation scaled by CSS's saturate() in sRGB, then
// the fill over it at its opacity), and the contrast of primary and secondary text (black or white
// at 90% and 58%, translucent, as the theme's) on the result. A uniform backdrop is its own blur,
// so the numbers are exact for a backdrop that is one color under the whole blur, and the worst
// case of a busy one lies between them.
import { contrast, over } from "../../../packages/components/src/accent-ink.ts";

export interface Recipe { base: { l: string; d: string }; opacity: { l: number; d: number }; radius: number; saturation: number }

/** Backdrops the numbers are taken over: white, a mid gray, black, and saturated hues. */
export const BACKDROPS: { name: string; hex: string; kind: "white" | "mid" | "black" | "saturated" }[] = [
  { name: "white", hex: "#ffffff", kind: "white" },
  { name: "mid gray", hex: "#808080", kind: "mid" },
  { name: "black", hex: "#000000", kind: "black" },
  { name: "blue", hex: "#2563eb", kind: "saturated" },
  { name: "red", hex: "#ef4444", kind: "saturated" },
  { name: "yellow", hex: "#fde047", kind: "saturated" },
  { name: "green", hex: "#10b981", kind: "saturated" },
  { name: "violet", hex: "#8b5cf6", kind: "saturated" },
];

const ch = (h: string) => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16) / 255);
const hex = (c: number[]) => "#" + c.map((v) => Math.round(Math.min(1, Math.max(0, v)) * 255).toString(16).padStart(2, "0")).join("");

/** CSS saturate(k) in sRGB (Rec. 709 weights), as the renderer's backdrop stage. */
export function saturate(h: string, k: number): string {
  const [r, g, b] = ch(h) as [number, number, number];
  const [R, G, B] = [0.2126 * (1 - k), 0.7152 * (1 - k), 0.0722 * (1 - k)];
  return hex([(R + k) * r + G * g + B * b, R * r + (G + k) * g + B * b, R * r + G * g + (B + k) * b]);
}

/** The material's color over a uniform backdrop, in one appearance. */
export function onBackdrop(m: Recipe, backdrop: string, dark: boolean): string {
  const base = dark ? m.base.d : m.base.l, a = dark ? m.opacity.d : m.opacity.l;
  return over(base, a, saturate(backdrop, m.saturation));
}

export interface Legibility { primary: number; secondary: number; worst: string }

/** The lowest contrast of primary and secondary text over each kind of backdrop. */
export function legibility(m: Recipe, dark: boolean): Record<"white" | "mid" | "black" | "saturated", Legibility> {
  const ink = dark ? "#ffffff" : "#000000";
  const out = {} as Record<"white" | "mid" | "black" | "saturated", Legibility>;
  for (const b of BACKDROPS) {
    const bg = onBackdrop(m, b.hex, dark);
    const p = contrast(over(ink, 0.9, bg), bg), s = contrast(over(ink, 0.58, bg), bg);
    const was = out[b.kind];
    if (!was || s < was.secondary) out[b.kind] = { primary: Math.min(p, was?.primary ?? p), secondary: s, worst: b.name };
    else out[b.kind] = { ...was, primary: Math.min(p, was.primary) };
  }
  return out;
}

/** One line for a note: the lowest primary and secondary contrast over each kind of backdrop,
 *  with what falls under 4.5:1 marked. */
export function legibilityLine(m: Recipe, dark: boolean): string {
  const l = legibility(m, dark);
  const f = (v: number) => `${v.toFixed(1)}${v < 4.5 ? " (fails)" : ""}`;
  return (["white", "mid", "black", "saturated"] as const).map((k) => `${k} ${f(l[k].primary)} / ${f(l[k].secondary)}`).join("; ");
}
