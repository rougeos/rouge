// The pictures a window is drawn from on this page (T1941), at rest and on its way: the window with its
// shadow, made off screen once for each of its two states, and what shows through its chrome, one picture
// of the wallpaper for all of them. Our compositor has such a picture of every window; an app's elements
// drawn anew in each frame are what made the first round's page slow.
import { type ReactNode } from "react";
import { decodedImage, renderPicture, type DecodedImage, type Picture } from "@rouge-kit/react";
import { MATERIAL_RECIPE } from "../materials/material.ts";
import { WallpaperField } from "../materials/wallpaperField.tsx";
import type { Wallpaper } from "../materials/wallpaper-tint.ts";
import { AREA_H, SCREEN_W } from "../dock/dock-geometry.ts";
import type { Rect } from "./way.ts";

//
// Types.
//

/** A picture in both appearances: a component is not told which one it is drawn in, so both are there
 *  and the style shows one. */
export interface Look {
  readonly light: DecodedImage;
  readonly dark: DecodedImage;
}

interface Pixels {
  readonly width: number;
  readonly height: number;
  /** Four bytes a pixel, red first, the alpha straight. */
  readonly rgba: Uint8Array;
}

/** The wallpaper, and the same as it shows through a window. */
export interface Ground {
  readonly wallpaper: DecodedImage;
  readonly behind: DecodedImage;
  readonly behindPixels: Pixels;
}

/** A window in one state: in front, or not. */
export interface WindowLook {
  /** With MARGIN around it, for its shadow. What shows through it is not in it. */
  readonly whole: Look;
  /** At its size in the dock, with what shows through it. */
  readonly small: Look;
}

//
// Constants.
//

/** Around the window, for its shadow, in points. */
export const MARGIN = 64;
/** Pixels a point. The wallpaper has nothing finer than a point in it. */
const SCALE = 2, GROUND_SCALE = 1, BEHIND_SCALE = 0.5;
/** The width of a window in the dock, in pixels. */
const SMALL = 48 * SCALE;
/** A window's corner, in points (design/theme.css). */
const CORNER = 18;
/** Just below whole: off screen a backdrop blur is drawn only in what is drawn as one layer. */
const AS_A_LAYER = 0.999;

//
// Functions.
//

function toImage({ width, height, rgba }: Pixels): DecodedImage {
  const made = decodedImage({ width, height, rgba });
  if (made.kind !== "decoded") {
    throw new Error(`a window's picture was refused: ${made.kind}`);
  }
  return made.image;
}

/** A picture's pixels with the alpha taken out of its colors, red first. Nearly all of a window is
 *  opaque or empty, which takes one step a pixel. */
function straight({ width, height, pixels }: Picture): Pixels {
  const from = new Uint32Array(pixels.slice().buffer), to = new Uint32Array(from.length);
  for (let i = 0; i < from.length; i++) {
    const v = from[i]!, alpha = v >>> 24;
    if (alpha === 255) {
      to[i] = (v & 0xff00ff00) | ((v & 0xff) << 16) | ((v >>> 16) & 0xff);
    } else if (alpha !== 0) {
      const part = (at: number) => Math.min(255, Math.round((((v >>> at) & 0xff) * 255) / alpha));
      to[i] = (alpha << 24) | (part(0) << 16) | (part(8) << 8) | part(16);
    }
  }
  return { width, height, rgba: new Uint8Array(to.buffer) };
}

/** Whether a point of a window is inside its rounded shape. */
function isInside(x: number, y: number, w: number, h: number): boolean {
  const dx = Math.max(CORNER - x, x - (w - CORNER), 0), dy = Math.max(CORNER - y, y - (h - CORNER), 0);
  return x >= 0 && y >= 0 && x <= w && y <= h && Math.hypot(dx, dy) <= CORNER;
}

/** A window at the size it has in the dock, each pixel the mean of those it stands for (scaled down that
 *  far while it is drawn, it would shimmer), over what shows through it at `place`. */
function shrunk({ width, height, rgba }: Pixels, place: Rect, behind: Pixels): Pixels {
  const by = (place.w * SCALE) / SMALL;
  const w = Math.max(1, Math.round(width / by)), h = Math.max(1, Math.round(height / by));
  const out = new Uint8Array(w * h * 4);
  for (let y = 0; y < h; y++) {
    const y0 = Math.floor((y * height) / h), y1 = Math.max(y0 + 1, Math.floor(((y + 1) * height) / h));
    for (let x = 0; x < w; x++) {
      const x0 = Math.floor((x * width) / w), x1 = Math.max(x0 + 1, Math.floor(((x + 1) * width) / w));
      // Red, green and blue with the alpha in them, and the alpha.
      const sum = [0, 0, 0, 0];
      for (let sy = y0; sy < y1; sy++) {
        for (let sx = x0; sx < x1; sx++) {
          const from = (sy * width + sx) * 4, alpha = rgba[from + 3]!;
          for (let c = 0; c < 3; c++) {
            sum[c]! += rgba[from + c]! * alpha;
          }
          sum[3]! += alpha;
        }
      }
      const count = (y1 - y0) * (x1 - x0);
      const px = ((x0 + x1) / 2) / SCALE - MARGIN, py = ((y0 + y1) / 2) / SCALE - MARGIN;
      if (isInside(px, py, place.w, place.h)) {
        const bx = Math.min(behind.width - 1, Math.max(0, Math.floor((place.x + px) * BEHIND_SCALE)));
        const under = (Math.min(behind.height - 1, Math.max(0, Math.floor((place.y + py) * BEHIND_SCALE))) * behind.width + bx) * 4;
        const through = 255 * count - sum[3]!;
        for (let c = 0; c < 3; c++) {
          sum[c]! += behind.rgba[under + c]! * through;
        }
        sum[3] = 255 * count;
      }
      const to = (y * w + x) * 4;
      for (let c = 0; c < 3 && sum[3]! > 0; c++) {
        out[to + c] = Math.round(sum[c]! / sum[3]!);
      }
      out[to + 3] = Math.round(sum[3]! / count);
    }
  }
  return { width: w, height: h, rgba: out };
}

export async function makeGround(wallpaper: Wallpaper): Promise<Ground> {
  const field = <WallpaperField wallpaper={wallpaper} w={SCREEN_W} h={AREA_H} />;
  const size = { width: SCREEN_W, height: AREA_H };
  const blurred = (
    <view role="none" style={{ w: SCREEN_W, h: AREA_H }}>
      <view role="none" style={{ abs: [0, 0], w: SCREEN_W, h: AREA_H, opacity: AS_A_LAYER }}>
        {field}
        <view role="none" style={{ abs: [0, 0], w: SCREEN_W, h: AREA_H, bblur: MATERIAL_RECIPE.radius, bsat: MATERIAL_RECIPE.saturation }} />
      </view>
    </view>
  );
  const [plain, behind] = await Promise.all([renderPicture(field, { ...size, scale: GROUND_SCALE }), renderPicture(blurred, { ...size, scale: BEHIND_SCALE })]);
  const behindPixels = straight(behind);
  return { wallpaper: toImage(straight(plain)), behind: toImage(behindPixels), behindPixels };
}

/** `window`: it at the size of `place`, its chrome with its color but no blur. */
export async function makeWindowLook(window: ReactNode, place: Rect, ground: Ground): Promise<WindowLook> {
  const size = { width: place.w + 2 * MARGIN, height: place.h + 2 * MARGIN };
  const tree = (
    <view role="none" style={{ w: size.width, h: size.height }}>
      <view role="none" style={{ abs: [MARGIN, MARGIN], w: place.w, h: place.h }}>{window}</view>
    </view>
  );
  const make = async (appearance: "light" | "dark") => {
    const picture = await renderPicture(tree, { ...size, scale: SCALE, appearance });
    if (!picture.pixels.some(v => v !== 0)) {
      throw new Error("a window's picture came out empty: something in it threw");
    }
    const pixels = straight(picture);
    return { whole: toImage(pixels), small: toImage(shrunk(pixels, place, ground.behindPixels)) };
  };
  const light = await make("light"), dark = await make("dark");
  return { whole: { light: light.whole, dark: dark.whole }, small: { light: light.small, dark: dark.small } };
}

/** Lets the renderer's copies go. What shows one keeps it until its next render. */
export const release = (look: WindowLook) => [look.whole, look.small].forEach(({ light, dark }) => { light.release(); dark.release(); });
