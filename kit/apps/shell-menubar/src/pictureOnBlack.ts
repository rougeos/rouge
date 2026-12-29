// An app's picture for the bar, which is black. Many apps send a dark one, for a light bar: it is then
// drawn by its shape alone, in the bar's ink, as macOS draws every such picture. Any other is
// drawn as it was sent.
import type { DecodedPixels } from "@rouge-kit/react";

/** The part of white's light that a pixel gives to be seen on black: a contrast of 3 to 1. */
const SEEN = 0.1;
/** A picture is seen that has this part of its ink so light. */
const PART = 1 / 8;
/** The bar's ink: white at 90%. */
const INK = 0.9;

export function pictureOnBlack(pixels: DecodedPixels): DecodedPixels {
  const { width, height, rgba } = pixels;
  let ink = 0;
  let seen = 0;
  for (let i = 0; i < rgba.length; i += 4) {
    const alpha = rgba[i + 3]!;
    ink += alpha;
    // (The square is near enough to the light that a value stands for.)
    const light = (0.2126 * rgba[i]! ** 2 + 0.7152 * rgba[i + 1]! ** 2 + 0.0722 * rgba[i + 2]! ** 2) / 255 ** 2;
    if (light >= SEEN) {
      seen += alpha;
    }
  }
  if (seen >= ink * PART) {
    return pixels;
  }
  const shape = new Uint8Array(rgba.length).fill(255);
  for (let i = 3; i < rgba.length; i += 4) {
    shape[i] = Math.round(rgba[i]! * INK);
  }
  return { width, height, rgba: shape };
}
