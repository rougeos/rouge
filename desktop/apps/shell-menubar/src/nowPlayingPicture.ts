// The song's picture (T677): when two are the same, and one of them made for the place it is drawn
// in. The system gives a square of 128 pixels; drawn as it is in 16 points it would shimmer, since
// the renderer has no smaller levels of a picture (kit/docs/images.md, "Decoded pixels"). So it is
// averaged down to the place's own pixels, once for each place.
import type { DecodedPixels } from "@rouge-kit/react";

/** Whether two pictures are the same to the eye: an album's songs send the same one each. */
export const isSamePicture = (a: DecodedPixels, b: DecodedPixels) => {
  if (a.width !== b.width || a.height !== b.height || a.rgba.length !== b.rgba.length) {
    return false;
  }
  // By hand: a callback for each of 65,536 bytes takes some milliseconds.
  for (let i = 0; i < a.rgba.length; i++) {
    if (a.rgba[i] !== b.rgba[i]) {
      return false;
    }
  }
  return true;
};

/** A square picture at `side` pixels, each the mean of what it covers (the color by its alpha); the
 *  picture itself where it has no more than that. */
export const pictureAt = (pixels: DecodedPixels, side: number): DecodedPixels => {
  const { width, rgba } = pixels;
  if (side >= width) {
    return pixels;
  }
  const out = new Uint8Array(side * side * 4);
  const step = width / side;
  for (let y = 0; y < side; y++) {
    for (let x = 0; x < side; x++) {
      let red = 0;
      let green = 0;
      let blue = 0;
      let alpha = 0;
      // The part of each source pixel that lies under this one, across and down.
      for (let sy = Math.floor(y * step); sy < (y + 1) * step && sy < width; sy++) {
        const down = Math.min(sy + 1, (y + 1) * step) - Math.max(sy, y * step);
        for (let sx = Math.floor(x * step); sx < (x + 1) * step && sx < width; sx++) {
          const i = (sy * width + sx) * 4;
          const a = down * (Math.min(sx + 1, (x + 1) * step) - Math.max(sx, x * step)) * rgba[i + 3]!;
          red += rgba[i]! * a;
          green += rgba[i + 1]! * a;
          blue += rgba[i + 2]! * a;
          alpha += a;
        }
      }
      const at = (y * side + x) * 4;
      if (alpha > 0) {
        out[at] = Math.round(red / alpha);
        out[at + 1] = Math.round(green / alpha);
        out[at + 2] = Math.round(blue / alpha);
        out[at + 3] = Math.round(alpha / (step * step));
      }
    }
  }
  return { width: side, height: side, rgba: out };
};
