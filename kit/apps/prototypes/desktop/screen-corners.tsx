// Screen corners (T133): a look to try, not a decision, shared by the two desktop entries (the
// Desktop prototype's, Desktop.tsx, and the Materials desktop's, materials/cornersDesktop.tsx). The whole
// screen is clipped to a rounded rectangle with continuous-curvature corners, the windows' curve,
// black outside them as a laptop panel's bezel, and the top bar adapts to the curve in one of five
// ways. On a real system the compositor would draw the corners above every surface
// (kit/docs/screen-corners.md); here it is a mask. Square is the default, and with it a desktop is
// drawn exactly as before.
//
// The curves are the renderer's continuous corners: at nominal radius r, a quarter superellipse
// |x|^n + |y|^n = 1 of radius 1.25 r, n = 2^1.5; once 1.25 r reaches half the shape's shorter
// side (a capsule's ends), a superellipse of that half side with n = 2.1435.
import type { ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";

/** The screen's corner radius ("square": none, as today; "r16": 16 pt). */
export type CornerChoice = "square" | "r10" | "r16" | "r22";
/** The radius in points. */
export const cornerRadius = (c: CornerChoice) => (c === "square" ? 0 : Number(c.slice(1)));
/** How the top bar meets the corners:
 *  - `clear`: the bar as today, its first and last items moved in to clear the curve;
 *  - `centre`: the bar as tall as the corner, its items on the corner's centre line;
 *  - `float`: a floating strip, concentric with the screen's corners;
 *  - `capsule`: a floating strip with fully round ends (a capsule);
 *  - `black`: a black band edge to edge, the desktop under it in an area of its own with rounded
 *    corners, top and bottom. */
export type BarFit = "clear" | "centre" | "float" | "capsule" | "black";

export const CORNER_CHOICES: { value: CornerChoice; label: string }[] = [
  { value: "square", label: "Square" }, { value: "r10", label: "10" }, { value: "r16", label: "16" }, { value: "r22", label: "22" },
];
export const BAR_FITS: { value: BarFit; label: string }[] = [
  { value: "clear", label: "Items clear the curve" }, { value: "centre", label: "On the corner's center" }, { value: "float", label: "Floating strip" },
  { value: "capsule", label: "Capsule" }, { value: "black", label: "Black bar" },
];

// The renderer's continuous corner (its shaders' CONTINUOUS_K, _N and _PILL_N).
const K = 1.25, N = 2 ** 1.5, PILL_N = 2.14354693;

/** A continuous corner's curve: its extent `e` from the corner along each edge, its exponent. */
export interface Curve { e: number; n: number }

/** The curve of a corner of radius `r` on a shape whose shorter side is `side` (the screen's,
 *  or a strip's height). */
export function curveOf(r: number, side = Infinity): Curve {
  const m = side / 2;
  if (r >= m) return { e: m, n: PILL_N };
  return { e: Math.min(K * r, m), n: N };
}

/** Points of the curve, corner at the origin, the shape towards +x and +y, from the vertical
 *  edge (0, e) to the horizontal one (e, 0). */
export function curvePoints({ e, n }: Curve, steps = 96): [number, number][] {
  return Array.from({ length: steps + 1 }, (_, k) => {
    const t = (k / steps) * (Math.PI / 2);
    return [e - e * Math.cos(t) ** (2 / n), e - e * Math.sin(t) ** (2 / n)] as [number, number];
  });
}

/** Whether a point (corner frame) is inside the shape. */
export function inside({ e, n }: Curve, x: number, y: number) {
  if (x < 0 || y < 0) return false;
  if (x >= e || y >= e) return true;
  return ((e - x) / e) ** n + ((e - y) / e) ** n <= 1;
}

/** Distance from a rectangle [x0, y0, x1, y1] (corner frame) to the curve; -1 when its corner
 *  is outside the shape. */
export function clearance(c: Curve, rect: [number, number, number, number]) {
  const [x0, y0, x1, y1] = rect;
  if (!inside(c, x0, y0)) return -1;
  let d = Infinity;
  for (const [px, py] of curvePoints(c)) {
    d = Math.min(d, Math.hypot(Math.max(x0 - px, 0, px - x1), Math.max(y0 - py, 0, py - y1)));
  }
  return d;
}

/** The least distance from the shape's side at which an item `top` to `top + h` (points from
 *  the shape's top) clears the curve by its own distance from the top edge, and never less than
 *  `min` (the bar's own padding). */
export function clearInset(c: Curve, top: number, h: number, min: number) {
  if (c.e <= 0) return min;
  let x = min;
  while (clearance(c, [x, top, x + 40, top + h]) < top - 0.01) x += 0.25;
  return x;
}

/** Where a top bar sits and how far its first and last items stand from its ends; `look`:
 *  `plain` (the bar as today), `strip` (floating, rounded, a hairline all round) or `black`;
 *  `area`: with the black bar, the radius of the desktop's area under it. */
export interface BarFrame { x: number; y: number; w: number; h: number; radius: number; ps: number; pe: number; look: "plain" | "strip" | "black"; area: number }

/** A desktop's top bar today: its width and height, how far its first and last items' ink stands
 *  from its ends, and those items' heights (centred in the bar). */
export interface BarMetrics { w: number; h: number; pad: number; firstH: number; lastH: number }

// The floating strip's gap to the screen's edges (top and sides), and so its radius: the screen's
// less the gap (concentric), no more than half its height.
const FLOAT_GAP = 6;
// The capsule's least gap to the screen's edges; past it, concentric (the gap is the screen's
// radius less the capsule's).
const CAPSULE_GAP = 6;

/** The top bar's frame for a screen corner and a fit; undefined when square (the bar as today). */
export function barFrame(corner: CornerChoice, fit: BarFit, m: BarMetrics): BarFrame | undefined {
  const r = cornerRadius(corner);
  if (r === 0) return undefined;
  const screen = curveOf(r);
  const ends = (c: Curve, h: number, min: number) => ({
    ps: clearInset(c, (h - m.firstH) / 2, m.firstH, min),
    pe: clearInset(c, (h - m.lastH) / 2, m.lastH, min),
  });
  if (fit === "float" || fit === "capsule") {
    const h = m.h;
    const radius = fit === "capsule" ? h / 2 : Math.min(Math.max(r - FLOAT_GAP, 0), h / 2);
    const gap = fit === "capsule" ? Math.max(CAPSULE_GAP, r - radius) : FLOAT_GAP;
    // The items clear the strip's own ends the same way.
    return { x: gap, y: gap, w: m.w - 2 * gap, h, radius, ...ends(curveOf(radius, h), h, m.pad), look: "strip", area: 0 };
  }
  const h = fit === "centre" ? Math.max(m.h, 2 * r) : m.h;
  // (b) also starts the items no nearer the side than the corner's centre.
  const min = fit === "centre" ? Math.max(m.pad, r) : m.pad;
  return { x: 0, y: 0, w: m.w, h, radius: 0, ...ends(screen, h, min), look: fit === "black" ? "black" : "plain", area: fit === "black" ? r : 0 };
}

// The mask: whole class names per radius (Tailwind's rule), the renderer's continuous curve.
const Bezel = tiwi.view`relative bg-black`;
const Panel = tiwi.view`overflow-hidden corner-continuous ${{ r: { r10: "rounded-[10px]", r16: "rounded-[16px]", r22: "rounded-[22px]" } }}`;

/** `children` (a whole screen, `w` by `h`) clipped to the screen's corners, black outside. */
export function ScreenMask({ corner, w, h, children }: { corner: CornerChoice; w: number; h: number; children: ReactNode }) {
  if (corner === "square") return <>{children}</>;
  return (
    <Bezel testID="screen-bezel" style={{ w, h }}>
      <Panel $r={corner} testID="screen-panel" style={{ abs: [0, 0], w, h }}>{children}</Panel>
    </Bezel>
  );
}
