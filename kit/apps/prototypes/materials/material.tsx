// Materials (T061): a material's paint as a style, the candidates measured against macOS, and
// posters that stand in for photos. Shared by the canvas's Materials entries, the desktop example
// (desktop.tsx) and its behaviour test app.
import { tiwi } from "@rouge-kit/style";

/** A material's paint as a style: a fill (light and dark) at `opacity` (one value, or one per
 *  appearance) over a blur of `radius` points with the backdrop's saturation. */
export function material(base: { l: string; d: string }, opacity: number | { l: number; d: number }, radius: number, saturation: number) {
  const hex = (o: number) => Math.round(o * 255).toString(16).padStart(2, "0");
  const o = typeof opacity === "number" ? { l: opacity, d: opacity } : opacity;
  return { fill: { l: `${base.l}${hex(o.l)}`, d: `${base.d}${hex(o.d)}` }, bblur: radius, bsat: saturation };
}
// The two frosted fills' colours (kit/design/theme.css), before their 80%.
export const POPUP = { l: "#ffffff", d: "#262626" };
export const BAR = { l: "#ffffff", d: "#121212" };


// No image element yet: posters of saturated blocks, type and fine lines stand in for photos.
const Swatch = tiwi.view`rounded-lg ${{
  hue: {
    red: "bg-red-500", orange: "bg-orange-400", yellow: "bg-yellow-300", green: "bg-emerald-500",
    teal: "bg-teal-400", blue: "bg-blue-600", indigo: "bg-indigo-500", pink: "bg-pink-500", black: "bg-neutral-900", white: "bg-white",
  },
}}`;
type Hue = "red" | "orange" | "yellow" | "green" | "teal" | "blue" | "indigo" | "pink" | "black" | "white";
const HUES: Hue[] = ["red", "orange", "yellow", "green", "teal", "blue", "indigo", "pink", "black", "white"];
const LINES = Array.from({ length: 24 }, (_, i) => i);

/** A poster `w` by `h`: blocks of colour, large type, and a band of 1 pt lines. */
export function Poster({ w, h, seed = 0, label = "Materials" }: { w: number; h: number; seed?: number; label?: string }) {
  const cols = Math.max(2, Math.round(w / 90)), rows = Math.max(2, Math.round(h / 90));
  const cw = w / cols, rh = h / rows;
  return (
    <view className="bg-linear-to-br from-sky-300 via-rose-200 to-amber-200" style={{ abs: [0, 0], w, h, clip: true }}>
      {Array.from({ length: cols * rows }, (_, i) => {
        const c = i % cols, r = Math.floor(i / cols), k = (i * 7 + seed * 3) % HUES.length;
        const s = 0.35 + ((i * 13 + seed) % 5) * 0.1;
        return <Swatch key={i} $hue={HUES[k]!} style={{ abs: [c * cw + cw * (1 - s) / 2, r * rh + rh * (1 - s) / 2], w: cw * s, h: rh * s }} />;
      })}
      <view className="flex flex-row" style={{ abs: [0, h * 0.42], w, h: 18 }}>
        {LINES.map((i) => <view key={i} className="flex flex-row"><view className="w-px h-[18px] bg-neutral-900" /><view className="w-[3px] h-[18px]" /></view>)}
      </view>
      <text className="text-4xl font-bold text-neutral-900" style={{ abs: [w * 0.08, h * 0.55] }}>{label}</text>
    </view>
  );
}

export interface Candidate { name: string; note: string; base: { l: string; d: string }; opacity: { l: number; d: number }; radius: number; saturation: number }

// macOS 27's menu material inside a window (NSVisualEffectView, `.menu`, within-window blending),
// measured in the macOS test VM over black, white and two mid-saturated blocks (T061): what shows
// of the backdrop is 19% in light and 31% in dark, over a grey of 0.89 (#e3e3e3) and 0.24
// (#3d3d3d); the blurred backdrop's saturation is raised about 1.7 times in light and 1.85 in
// dark; the blur's standard deviation is about 23 pt in light and 25 in dark.
export const CANDIDATES: Candidate[] = [
  { name: "Today", note: "frosted-2: white or #262626 at 80% over a 30 pt blur, no saturation", base: POPUP, opacity: { l: 0.8, d: 0.8 }, radius: 30, saturation: 1 },
  { name: "A: as macOS's menu", note: "#e3e3e3 at 81% (dark: #3d3d3d at 69%) over 24 pt, saturation 1.8: macOS's menu material as measured", base: { l: "#e3e3e3", d: "#3d3d3d" }, opacity: { l: 0.81, d: 0.69 }, radius: 24, saturation: 1.8 },
  { name: "B: today's tint, macOS's blur", note: "white at 80% (dark: #262626 at 70%) over 24 pt, saturation 1.8", base: POPUP, opacity: { l: 0.8, d: 0.7 }, radius: 24, saturation: 1.8 },
  { name: "C: more see-through", note: "white or #262626 at 60% over 30 pt, saturation 1.8", base: POPUP, opacity: { l: 0.6, d: 0.6 }, radius: 30, saturation: 1.8 },
];

// Less gray (T127), for the window chrome of the desktop example: A reads as a mid gray because its
// wash is gray (#e3e3e3) and heavy, and a busy wallpaper blurs to a gray of its own. Lighter in
// light means a white wash; less gray in dark means deeper, with more of the backdrop's color
// carried through (more saturation), not lighter. The accent's tint is mixed into the wash at
// 14% (light, #f0b100 into white) and 16% (dark, #d08700 into #161616). One blur and one
// saturation for both appearances (a material's style has one of each).
export const MORE: Candidate[] = [
  { name: "D: lighter", note: "white at 88% (dark: #161616 at 82%, deeper) over 24 pt, saturation 2", base: { l: "#ffffff", d: "#161616" }, opacity: { l: 0.88, d: 0.82 }, radius: 24, saturation: 2 },
  { name: "E: the backdrop's color", note: "white at 70% (dark: #121212 at 66%) over 30 pt, saturation 2.4: more of what is behind, and more vivid", base: { l: "#ffffff", d: "#121212" }, opacity: { l: 0.7, d: 0.66 }, radius: 30, saturation: 2.4 },
  { name: "F: a tint of the accent", note: "#fdf4db, white with 14% of the accent, at 84% (dark: #342812, #161616 with 16% of it, at 78%) over 24 pt, saturation 1.8", base: { l: "#fdf4db", d: "#342812" }, opacity: { l: 0.84, d: 0.78 }, radius: 24, saturation: 1.8 },
  { name: "G: white wash, vivid", note: "white at 80% (dark: #161616 at 76%) over 30 pt, saturation 2.4: as light as Today's frost, with the backdrop's color raised", base: { l: "#ffffff", d: "#161616" }, opacity: { l: 0.8, d: 0.76 }, radius: 30, saturation: 2.4 },
  { name: "H: lighter, opaque", note: "#f6f6f5 (dark: #1f1f1f), opaque, no blur: the opaque chrome (#ececec, dark #262626) made lighter, as the proposal for windows without a material", base: { l: "#f6f6f5", d: "#1f1f1f" }, opacity: { l: 1, d: 1 }, radius: 0, saturation: 1 },
];

