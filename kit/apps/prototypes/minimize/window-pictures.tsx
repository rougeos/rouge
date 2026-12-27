// The picture of a window that is on its way to the dock (T1941): the window, its shadow and what shows
// through it, made off screen. Our compositor has such a picture of every window; the page makes one
// whenever a window has come to rest.
import { type ReactNode } from "react";
import { decodedImage, renderPicture, type DecodedImage, type Picture } from "@rouge-kit/react";
import { MATERIAL_RECIPE } from "../materials/material.ts";
import { AREA_H, SCREEN_W } from "../dock/dock-geometry.ts";
import type { Rect } from "./ways.ts";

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
  readonly rgba: Uint8Array;
}

/** `whole` has the shadow in it, at SCALE. `shadow` is the shadow alone, at one pixel a point. */
interface WindowPixels {
  readonly whole: Pixels;
  readonly shadow: Pixels;
}

/** A window's picture. Its pixels stay with the page, and the renderer is given them in the one form that
 *  the chosen way draws (`wholeLook`, `stripLooks`), as it holds only so many. */
export interface WindowPicture {
  /** What it was made of: the same key, the same picture. */
  readonly key: string;
  readonly light: WindowPixels;
  readonly dark: WindowPixels;
  /** At its size in the dock. */
  readonly small: Look;
}

export interface PictureAsk {
  /** The window with chrome that has its color but no blur, as `behind` is blurred apart. */
  readonly window: ReactNode;
  /** All that is behind it on the desktop's area. */
  readonly behind: ReactNode;
  /** The window's rounded shape in one color, at its size. */
  readonly shape: ReactNode;
  /** The same shape with nothing in it but its shadow. */
  readonly shadow: ReactNode;
  readonly place: Rect;
}

//
// Constants.
//

/** Around the window, for its shadow, in points. */
export const MARGIN = 64;
/** Pixels a point. */
const SCALE = 2;
/** A window that bends is in strips of two points, and no more than this many. Its shadow is apart, in
 *  strips of five: the window's reach under each other, which would show in what is see-through. */
const STRIP = 2, MOST_STRIPS = 320, SHADOW_STRIP = 5;
/** Around the window in its strips, for the line at its edge, in points. */
export const EDGE = 1.5;
/** The width of a window in the dock, in pixels. */
const SMALL = 48 * SCALE;
/** How far past the window its blur reads. */
const REACH = 3 * MATERIAL_RECIPE.radius;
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

/** A picture's pixels with the alpha taken out of its colors, red first. */
function straight(picture: Picture): Pixels {
  const rgba = new Uint8Array(picture.pixels.length);
  for (let at = 0; at < rgba.length; at += 4) {
    const alpha = picture.pixels[at + 3]!;
    for (let c = 0; c < 3 && alpha > 0; c++) {
      rgba[at + c] = Math.min(255, Math.round((picture.pixels[at + 2 - c]! * 255) / alpha));
    }
    rgba[at + 3] = alpha;
  }
  return { width: picture.width, height: picture.height, rgba };
}

/** The part of the desktop under the window, blurred with what is around it. One pixel a point. */
function blurredBehind(behind: ReactNode, place: Rect, appearance: "light" | "dark") {
  const left = Math.max(0, place.x - REACH), top = Math.max(0, place.y - REACH);
  const width = Math.min(SCREEN_W, place.x + place.w + REACH) - left, height = Math.min(AREA_H, place.y + place.h + REACH) - top;
  const tree = (
    <view role="none" style={{ w: width, h: height }}>
      <view role="none" style={{ abs: [0, 0], w: width, h: height, opacity: AS_A_LAYER }}>
        <view role="none" style={{ abs: [-left, -top], w: SCREEN_W, h: AREA_H }}>{behind}</view>
        <view role="none" style={{ abs: [0, 0], w: width, h: height, bblur: MATERIAL_RECIPE.radius, bsat: MATERIAL_RECIPE.saturation }} />
      </view>
    </view>
  );
  return renderPicture(tree, { width, height, scale: 1, appearance }).then(picture => ({ picture, left, top }));
}

/** The window over what shows through it, with straight alpha. */
async function windowPixels(ask: PictureAsk, appearance: "light" | "dark"): Promise<WindowPixels> {
  const { window, behind, shape, shadow, place } = ask;
  const size = { width: place.w + 2 * MARGIN, height: place.h + 2 * MARGIN };
  const framed = (child: ReactNode) => (
    <view role="none" style={{ w: size.width, h: size.height }}>
      <view role="none" style={{ abs: [MARGIN, MARGIN], w: place.w, h: place.h }}>{child}</view>
    </view>
  );
  const [front, mask, soft, back] = await Promise.all([
    renderPicture(framed(window), { ...size, scale: SCALE, appearance }),
    renderPicture(framed(shape), { ...size, scale: SCALE, appearance }),
    renderPicture(framed(shadow), { ...size, scale: 1, appearance }),
    blurredBehind(behind, place, appearance),
  ]);
  if (!front.pixels.some(v => v !== 0)) {
    throw new Error("a window's picture came out empty: something in it threw");
  }
  const rgba = new Uint8Array(front.pixels.length);
  for (let py = 0, at = 0; py < front.height; py++) {
    const by = Math.min(back.picture.height - 1, Math.max(0, Math.floor(py / SCALE - MARGIN + place.y - back.top)));
    for (let px = 0; px < front.width; px++, at += 4) {
      const alpha = front.pixels[at + 3]!;
      // How much of what is behind shows here: only inside the window's own shape.
      const through = ((255 - alpha) * mask.pixels[at + 3]!) / 255;
      const all = alpha + through;
      if (all === 0) {
        continue;
      }
      const bx = Math.min(back.picture.width - 1, Math.max(0, Math.floor(px / SCALE - MARGIN + place.x - back.left)));
      const under = (by * back.picture.width + bx) * 4;
      // Both are blue, green, red, with their alpha multiplied in.
      for (let c = 0; c < 3; c++) {
        rgba[at + c] = Math.min(255, Math.round(((front.pixels[at + 2 - c]! + (back.picture.pixels[under + 2 - c]! * through) / 255) * 255) / all));
      }
      rgba[at + 3] = Math.round(all);
    }
  }
  return { whole: { width: front.width, height: front.height, rgba }, shadow: straight(soft) };
}

/** `count` strips from the top down, without the outermost `off` pixels on every side. */
function cutInStrips({ width, height, rgba }: Pixels, count: number, off: number): DecodedImage[] {
  const w = width - 2 * off, h = height - 2 * off;
  return Array.from({ length: count }, (_, i) => {
    const top = off + Math.floor((i * h) / count), bottom = off + Math.floor(((i + 1) * h) / count);
    const strip = new Uint8Array(w * (bottom - top) * 4);
    for (let y = top; y < bottom; y++) {
      strip.set(rgba.subarray((y * width + off) * 4, (y * width + off + w) * 4), (y - top) * w * 4);
    }
    return toImage({ width: w, height: bottom - top, rgba: strip });
  });
}

/** The same picture at the size it has in the dock, each pixel the mean of those it stands for: scaled
 *  down that far while it is drawn, it would shimmer. */
function shrunk({ width, height, rgba }: Pixels, windowWidth: number): Pixels {
  const by = (windowWidth * SCALE) / SMALL;
  const w = Math.max(1, Math.round(width / by)), h = Math.max(1, Math.round(height / by));
  const out = new Uint8Array(w * h * 4);
  for (let y = 0; y < h; y++) {
    const y0 = Math.floor((y * height) / h), y1 = Math.max(y0 + 1, Math.floor(((y + 1) * height) / h));
    for (let x = 0; x < w; x++) {
      const x0 = Math.floor((x * width) / w), x1 = Math.max(x0 + 1, Math.floor(((x + 1) * width) / w));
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
      const to = (y * w + x) * 4;
      for (let c = 0; c < 3 && sum[3]! > 0; c++) {
        out[to + c] = Math.round(sum[c]! / sum[3]!);
      }
      out[to + 3] = Math.round(sum[3]! / ((y1 - y0) * (x1 - x0)));
    }
  }
  return { width: w, height: h, rgba: out };
}

export async function makeWindowPicture(key: string, ask: PictureAsk): Promise<WindowPicture> {
  const light = await windowPixels(ask, "light");
  // One appearance at a time, so that the page is not held for both at once.
  await new Promise(done => setTimeout(done, 0));
  const dark = await windowPixels(ask, "dark");
  return { key, light, dark, small: { light: toImage(shrunk(light.whole, ask.place.w)), dark: toImage(shrunk(dark.whole, ask.place.w)) } };
}

/** For a window that moves as one piece. */
export const wholeLook = (picture: WindowPicture): Look => ({ light: toImage(picture.light.whole), dark: toImage(picture.dark.whole) });

/** For one that bends: the strips of the window and those of its shadow, each from the top down. */
export function stripLooks(picture: WindowPicture): { readonly window: readonly Look[]; readonly shadow: readonly Look[] } {
  const cut = (of: keyof WindowPixels, count: number, off: number): Look[] => {
    const dark = cutInStrips(picture.dark[of], count, off);
    return cutInStrips(picture.light[of], count, off).map((light, i) => ({ light, dark: dark[i]! }));
  };
  const high = picture.light.shadow.height;
  return {
    window: cut("whole", Math.min(MOST_STRIPS, Math.ceil((high - 2 * (MARGIN - EDGE)) / STRIP)), (MARGIN - EDGE) * SCALE),
    shadow: cut("shadow", Math.ceil(high / SHADOW_STRIP), 0),
  };
}

/** Lets the renderer's copies go. What shows one keeps it until its next render. */
export const release = (looks: readonly Look[]) => looks.forEach(look => { look.light.release(); look.dark.release(); });
