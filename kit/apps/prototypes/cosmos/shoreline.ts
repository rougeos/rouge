import { decodedImage } from "@rouge-kit/react";
import type { Page } from "./types.ts";

// Original illustrations for the journal. Each palette uses the same stretch
// of coast with a different sun, tide and silhouette.
const INKS = {
  dawn: [0x8eb6be, 0xfad7a7, 0xffedbd, 0xa29e91, 0x677d7a, 0x435c5a, 0x193e3c, 0x80a3a0, 0x3c737a],
  fog: [0xadbdc0, 0xf0eade, 0xfcfceb, 0xb4b9b8, 0x8a9b9b, 0x516668, 0x163339, 0xa5b7b8, 0x638593],
  dusk: [0x7f87a7, 0xf7b590, 0xffefb8, 0xbe857a, 0x8d6170, 0x574b68, 0x292842, 0xb58780, 0x545e83],
};

const width = 1440;
const height = 544;

export function shoreline(scene: Page["scene"]) {
  const inks = INKS[scene];
  const rgba = new Uint8Array(width * height * 4);
  const sun = scene === "dusk" ? 542 : 925;
  const horizon = scene === "fog" ? 268 : 303;
  let seed = horizon;
  const random = () => (seed = (1664525 * seed + 1013904223) >>> 0) / 4294967296;
  function paint(x: number, y: number, a: number, b = a, t = 0) {
    const grain = (random() - 0.5) * 21;
    let offset = (y * width + x) * 4;
    for (const shift of [16, 8, 0]) {
      const base = a >> shift & 255;
      const tint = b >> shift & 255;
      rgba[offset++] = Math.min(255, Math.max(0, base + (tint - base) * t + grain));
    }
    rgba[offset] = 255;
  }

  for (let y = 0; y < height; y++) {
    const offset = y - horizon;
    const glint = sun + (random() - 0.5) * (100 + offset * 0.9);
    const ray = 3 + random() * 54;
    for (let x = 0; x < width; x++) {
      if (offset < 0) {
        if ((x - sun) ** 2 + (y - 167) ** 2 <= 66 ** 2) paint(x, y, inks[2]);
        else paint(x, y, inks[0], inks[1], y / horizon);
      } else {
        paint(x, y, inks[7], inks[8], offset / (height - horizon));
        if (Math.abs(x - glint) < ray) paint(x, y, inks[7], inks[2], 0.85 - offset * 0.002);
      }
    }
    if (offset >= 0) {
      for (let i = 0; i < 7; i++) {
        const x = Math.floor(random() * (width - 120));
        const length = random() * 110;
        for (let j = 0; j < length; j++) paint(x + j, y, inks[8], inks[7], random() * 0.5);
      }
    }
  }

  for (let layer = 0; layer < 4; layer++) {
    const shore = [horizon, horizon + 32, horizon + 82, height][layer];
    const phase = layer * 9 + sun / 121;
    for (let x = 0; x < width; x++) {
      const distance = layer % 2 ? x : width - x;
      const uplift = [120, 155, 183, 403][layer] - distance * [0.12, 0.23, 0.45, 0.68][layer];
      const ridge = Math.floor(shore - uplift + 19 * Math.sin(phase + x / 67)
        + 8 * Math.sin(x / 23 + phase) + 2 * Math.sin(x / 3) + random() * 3);
      for (let y = ridge; y < shore; y++) paint(x, y, inks[layer + 3]);
      if (layer < 2 || ridge >= shore - 10 || random() > 0.18) continue;
      const size = Math.floor((layer === 3 ? 48 : 13) * (0.25 + random()));
      for (let i = 0; i < size; i++) {
        const radius = Math.round(i * (0.1 + random() * 0.1));
        for (let j = -radius; j <= radius; j++) {
          if (x + j >= 0 && x + j < width) paint(x + j, ridge - size + i, inks[layer + 3]);
        }
      }
    }
  }
  // Cut a pair of cream sails against the water.
  const boat = 828;
  const base = horizon + 120;
  for (let y = 0; y < 54; y++) {
    for (let x = -Math.floor(y * 0.43); x <= y * 0.29; x++) {
      if (x < -1 || (x > 1 && y > 10)) paint(boat + x, base - 54 + y, 0xfff5dd);
    }
  }
  for (let y = 0; y < 6; y++) {
    for (let x = -27 + y; x < 22 - y; x++) paint(boat + x, base + 2 + y, inks[6]);
  }
  const picture = decodedImage({ width, height, rgba });
  if (picture.kind !== "decoded") throw new Error("Invalid journal image");
  return picture.image;
}
