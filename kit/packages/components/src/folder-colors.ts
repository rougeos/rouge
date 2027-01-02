// A folder's colors, made from the accent by one rule (design/folder-icons.md): every tone keeps the
// accent's hue and moves its lightness by a fixed step in OKLCH, as an app's tile is made from its hue.
// A warm accent turns toward yellow where it is lit and toward orange in its shade, since a yellow that
// is only darkened goes green and brown.

//
// Types.
//

type Lch = readonly [lightness: number, chroma: number, hue: number];

/** `#rrggbb` each, from the light on the front's top edge to the dark inside the folder. */
export interface FolderColors {
  readonly rim: string;
  readonly frontTop: string;
  readonly front: string;
  readonly frontFoot: string;
  readonly side: string;
  readonly backTop: string;
  readonly backFoot: string;
  readonly shade: string;
  readonly paperTop: string;
  readonly paperFoot: string;
  /** Where a sign is pressed in: its floor at the sign's top and foot, and the wall over it. */
  readonly floorTop: string;
  readonly floorFoot: string;
  readonly wall: string;
  /** The light on the edge under a sign. */
  readonly lower: string;
}

//
// Functions.
//

const toLinear = (v: number) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4);
const toEncoded = (v: number) => (v <= 0.0031308 ? 12.92 * v : 1.055 * v ** (1 / 2.4) - 0.055);
const clamp = (v: number, low: number, high: number) => Math.min(high, Math.max(low, v));

function toLch(hex: string): Lch {
  const [r, g, b] = [1, 3, 5].map(i => toLinear(parseInt(hex.slice(i, i + 2), 16) / 255)) as [number, number, number];
  const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
  const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
  const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
  const a = 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s;
  const y = 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s;
  return [0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s, Math.hypot(a, y), ((Math.atan2(y, a) * 180) / Math.PI + 360) % 360];
}

function toRgb([lightness, chroma, hue]: Lch): readonly number[] {
  const a = chroma * Math.cos((hue * Math.PI) / 180), b = chroma * Math.sin((hue * Math.PI) / 180);
  const l = (lightness + 0.3963377774 * a + 0.2158037573 * b) ** 3;
  const m = (lightness - 0.1055613458 * a - 0.0638541728 * b) ** 3;
  const s = (lightness - 0.0894841775 * a - 1.291485548 * b) ** 3;
  return [4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s, -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s, -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s];
}

/** The nearest color of that lightness and hue that a display has: only the chroma gives way. */
export function toHex([lightness, chroma, hue]: Lch): string {
  let c = chroma, rgb = toRgb([lightness, c, hue]);
  while (c > 0 && rgb.some(v => v < -1e-4 || v > 1 + 1e-4)) {
    c = Math.max(0, c - 0.002);
    rgb = toRgb([lightness, c, hue]);
  }
  return `#${rgb.map(v => Math.round(toEncoded(clamp(v, 0, 1)) * 255).toString(16).padStart(2, "0")).join("")}`;
}

export function folderColors(accent: string): FolderColors {
  const [ownLightness, chroma, hue] = toLch(accent);
  // A very dark or a very light accent would leave no room for the tones around it.
  const lightness = clamp(ownLightness, 0.54, 0.84);
  const isWarm = hue > 10 && hue < 110;
  const tone = (step: number, share: number, turn: number) => {
    const toYellow = isWarm ? clamp(92 - hue, 0, 12) : -5;
    // A yellow has far to go to orange before it turns brown; a red is at the end of the warm hues.
    const toShade = isWarm ? -clamp((hue - 25) / 4, 0, 14) : 4;
    return toHex([clamp(lightness + step, 0.12, 0.97), chroma * share, hue + (step > 0 ? toYellow : toShade) * turn]);
  };
  return {
    rim: tone(0.13, 0.55, 1),
    frontTop: tone(0.075, 0.92, 1),
    front: tone(0, 1, 0),
    frontFoot: tone(-0.06, 1, 0.5),
    side: tone(-0.21, 0.86, 1),
    backTop: tone(-0.1, 0.95, 0.7),
    backFoot: tone(-0.27, 0.8, 1),
    shade: tone(-0.42, 0.6, 1),
    paperTop: "#ffffff",
    paperFoot: toHex([0.965, Math.min(0.02, chroma * 0.12), hue]),
    floorTop: tone(-0.14, 0.95, 0.8),
    floorFoot: tone(-0.145, 0.95, 0.8),
    wall: tone(-0.25, 0.82, 1),
    lower: tone(0.05, 0.8, 1),
  };
}

/** The folder on a selected row, which is in the accent itself: the folder itself is pale, front
 *  and back, and the paper in it has a soft tone of the accent. */
export function selectedFolderColors(accent: string): FolderColors {
  const deep = folderColors(accent);
  const [, chroma, hue] = toLch(accent);
  const pale = (lightness: number, share: number) => toHex([lightness, chroma * share, hue]);
  return {
    ...deep, rim: "#ffffff", frontTop: "#ffffff", front: pale(0.975, 0.12), frontFoot: pale(0.93, 0.3), side: deep.wall,
    backTop: pale(0.95, 0.2), backFoot: pale(0.86, 0.45), paperTop: pale(0.85, 0.6), paperFoot: pale(0.79, 0.65),
    floorTop: deep.wall, floorFoot: deep.wall, wall: deep.shade, lower: "#ffffff",
  };
}
