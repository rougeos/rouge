// A trial on the compositor's rule (T448), not yet in it: a corner's area without its square tip.
// The rule (grips.ts, `grip`) gives a corner the whole notch between the curve and the rectangle's
// corner, however far from the curve it is; at our radius the notch's tip is 6.9 points from the
// curve, past the band's 4, and shows as a small square on it. Without the tips a corner's area
// ends `out` from the curve all along it. Kept apart from the port, which stays grips.rs's.
import { grip, sdContinuous, type Grips, type Part, type Rect } from "./grips.ts";

/** What a point of a shaped window is (`grip`, with no bar, resizable), (`x`, `y`) from its
 *  top-left corner; without its corners' tips where `hasTips` is false. */
export function windowPart(g: Grips, w: number, h: number, radius: number, hasTips: boolean, x: number, y: number): Part | undefined {
  const rect: Rect = { x: 0, y: 0, w, h };
  const part = grip(g, rect, radius, undefined, true, { x, y });
  if (hasTips || part === undefined) {
    return part;
  }
  const [hx, hy] = [w / 2, h / 2];
  const d = sdContinuous(x - hx, y - hy, hx, hy, Math.min(radius, hx, hy));
  return d > g.out ? undefined : part;
}
