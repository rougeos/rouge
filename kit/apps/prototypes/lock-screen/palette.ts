// Colors for the lock screen's backgrounds (T205): one color in, the shades a background is drawn
// with out, as `#rrggbbaa` (the form the renderer's styles take). The backgrounds are always deep:
// the lock screen's clock and names are white, so every shade sits well under white text.

//
// Types.
//

type Rgb = readonly [number, number, number];

//
// Constants.
//

const BLACK: Rgb = [0, 0, 0];
const WHITE: Rgb = [255, 255, 255];

//
// Helpers.
//

const rgb = (hex: string): Rgb => {
  const h = hex.replace("#", "");
  return [parseInt(h.slice(0, 2), 16), parseInt(h.slice(2, 4), 16), parseInt(h.slice(4, 6), 16)];
};

const hex = (c: Rgb, alpha = 1): string =>
  `#${[...c, Math.round(alpha * 255)].map(v => Math.round(Math.min(255, Math.max(0, v))).toString(16).padStart(2, "0")).join("")}`;

const mix = (a: Rgb, b: Rgb, t: number): Rgb => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];

/** `color` toward black by `t` (0: itself, 1: black), at `alpha`. */
export const shade = (color: string, t: number, alpha = 1): string => hex(mix(rgb(color), BLACK, t), alpha);

/** `color` toward white by `t` (0: itself, 1: white), at `alpha`. */
export const tint = (color: string, t: number, alpha = 1): string => hex(mix(rgb(color), WHITE, t), alpha);

/** A pseudo-random number in [0, 1) for item `i` of a background: the same every run, so a frozen
 *  picture is the same picture. */
export const noise = (i: number, salt: number): number => {
  const x = Math.sin(i * 127.1 + salt * 311.7) * 43758.5453;
  return x - Math.floor(x);
};
