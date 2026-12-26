import { entry } from "@rouge-kit/canvas";
import { decodedImage, fake, Fakes, type DecodedImage } from "@rouge-kit/react";
import { Preview } from "../../../../apps/preview/src/preview.tsx";
import { useDocument, type DocumentController } from "../../../../apps/preview/src/useDocument.ts";
import { resolveShotLocale } from "./locale.ts";

//
// Constants.
//

const SUPPORTED_LOCALES = ["en"] as const;
type ShotLocale = (typeof SUPPORTED_LOCALES)[number];

const DOCUMENT_PATHS: Record<ShotLocale, string> = {
  en: "/Pictures/Alpine ridge.png",
};

// Matches Preview's drawn WindowFrame (contentSize + 16w, + 52h) inside 960x640 with 24pt padding.
const CONTENT_SIZE = { width: 896, height: 540 } as const;
const ARTWORK_WIDTH = 1792;
const ARTWORK_HEIGHT = 1080;

//
// Artwork.
//

function clampByte(value: number): number {
  return value <= 0 ? 0 : value >= 255 ? 255 : Math.round(value);
}

function mix(a: number, b: number, t: number): number {
  return a + (b - a) * t;
}

function smoothstep(edge0: number, edge1: number, x: number): number {
  const t = Math.max(0, Math.min(1, (x - edge0) / (edge1 - edge0)));
  return t * t * (3 - 2 * t);
}

/** Deterministic minimalist alpine twilight landscape generated purely in memory. */
function generateAlpineArtwork(width: number, height: number): Uint8Array {
  const rgba = new Uint8Array(width * height * 4);
  const sunX = 0.66;
  const sunY = 0.34;
  const horizonY = 0.72;
  const aspect = width / height;

  // Precompute four layered mountain ridge profiles across x so per-pixel work stays fast.
  const farRidge = new Float32Array(width);
  const midRidge = new Float32Array(width);
  const nearRidge = new Float32Array(width);
  const shoreRidge = new Float32Array(width);

  for (let x = 0; x < width; x++) {
    const u = x / width;
    farRidge[x] = 0.50
      - 0.085 * Math.sin(u * Math.PI * 1.85 + 0.35)
      - 0.032 * Math.sin(u * Math.PI * 4.6 + 1.2)
      - 0.012 * Math.cos(u * Math.PI * 9.5 + 0.4);
    midRidge[x] = 0.58
      - 0.072 * Math.sin(u * Math.PI * 1.65 + 2.1)
      - 0.028 * Math.cos(u * Math.PI * 5.2 + 0.6)
      - 0.010 * Math.sin(u * Math.PI * 11.3 + 2.3);
    nearRidge[x] = 0.66
      - 0.056 * Math.cos(u * Math.PI * 1.45 - 0.5)
      - 0.024 * Math.sin(u * Math.PI * 4.1 + 2.7)
      - 0.008 * Math.cos(u * Math.PI * 8.9 + 1.1);
    shoreRidge[x] = horizonY
      - 0.018 * Math.sin(u * Math.PI * 2.2 + 1.6)
      - 0.006 * Math.cos(u * Math.PI * 6.4);
  }

  for (let y = 0; y < height; y++) {
    const v = (y + 0.5) / height;
    const skyT = Math.min(1, v / horizonY);

    // Base sky palette: deep slate-blue zenith -> cool twilight -> soft amber horizon.
    const zenithR = 26, zenithG = 39, zenithB = 64;
    const midSkyR = 68, midSkyG = 90, midSkyB = 128;
    const lowSkyR = 232, lowSkyG = 184, lowSkyB = 136;

    let baseSkyR: number;
    let baseSkyG: number;
    let baseSkyB: number;
    if (skyT < 0.58) {
      const k = smoothstep(0, 0.58, skyT);
      baseSkyR = mix(zenithR, midSkyR, k);
      baseSkyG = mix(zenithG, midSkyG, k);
      baseSkyB = mix(zenithB, midSkyB, k);
    } else {
      const k = smoothstep(0.58, 1, skyT);
      baseSkyR = mix(midSkyR, lowSkyR, k);
      baseSkyG = mix(midSkyG, lowSkyG, k);
      baseSkyB = mix(midSkyB, lowSkyB, k);
    }

    for (let x = 0; x < width; x++) {
      const u = (x + 0.5) / width;
      const dx = (u - sunX) * aspect;
      const dy = v - sunY;
      const dist = Math.hypot(dx, dy);

      // Warm atmospheric glow and crisp sun disc.
      const glow = Math.exp(-dist * 3.4) * 0.52 + Math.exp(-dist * 9.5) * 0.35;
      const sunDisc = 1 - smoothstep(0.056, 0.061, dist);

      let r = baseSkyR + glow * 74 + sunDisc * 48;
      let g = baseSkyG + glow * 52 + sunDisc * 42;
      let b = baseSkyB + glow * 20 + sunDisc * 28;

      // Subtle high-altitude cirrus veil.
      const veil = Math.exp(-Math.pow((v - 0.27 - 0.02 * Math.sin(u * 6.5)) / 0.045, 2))
        * (0.5 + 0.5 * Math.sin(u * 14 + v * 9)) * 0.07;
      r = mix(r, 248, veil);
      g = mix(g, 232, veil);
      b = mix(b, 218, veil);

      const farY = farRidge[x];
      const midY = midRidge[x];
      const nearY = nearRidge[x];
      const shoreY = shoreRidge[x];

      if (v >= shoreY) {
        // Calm alpine lake reflecting the twilight sky and sun column.
        const waterT = smoothstep(shoreY, 1, v);
        const ripple = Math.sin(v * 230 + u * 18) * 0.008 + Math.sin(v * 95 - u * 11) * 0.005;
        const sunColumn = Math.exp(-Math.pow((u - sunX + ripple) / (0.045 + waterT * 0.085), 2))
          * (1 - waterT * 0.55);
        r = mix(74, 24, waterT) + sunColumn * 148;
        g = mix(92, 34, waterT) + sunColumn * 108;
        b = mix(118, 52, waterT) + sunColumn * 62;

        // Soft mist hugging the shoreline.
        const mist = Math.exp(-(v - shoreY) * 28) * 0.22;
        r = mix(r, 216, mist);
        g = mix(g, 186, mist);
        b = mix(b, 162, mist);
      } else if (v >= nearY) {
        const depth = smoothstep(nearY, shoreY, v);
        const rim = Math.exp(-(v - nearY) * 140) * Math.exp(-Math.abs(u - sunX) * 2.2) * 0.25;
        r = mix(34, 22, depth) + rim * 120;
        g = mix(46, 30, depth) + rim * 88;
        b = mix(66, 46, depth) + rim * 64;
      } else if (v >= midY) {
        const depth = smoothstep(midY, nearY, v);
        const rim = Math.exp(-(v - midY) * 120) * Math.exp(-Math.abs(u - sunX) * 2.0) * 0.22;
        r = mix(64, 48, depth) + rim * 135;
        g = mix(78, 62, depth) + rim * 96;
        b = mix(106, 86, depth) + rim * 68;
      } else if (v >= farY) {
        const depth = smoothstep(farY, midY, v);
        const haze = smoothstep(farY, midY + 0.05, v) * 0.24;
        const rim = Math.exp(-(v - farY) * 110) * Math.exp(-Math.abs(u - sunX) * 1.8) * 0.24;
        r = mix(112, 92, depth) + rim * 115 + haze * 40;
        g = mix(118, 102, depth) + rim * 86 + haze * 30;
        b = mix(144, 128, depth) + rim * 62 + haze * 20;
      }

      // Deterministic 1-bit triangular dither to keep sky and water gradients band-free.
      const hash = (((x * 374761393 + y * 668265263) ^ 0x5bf03635) >>> 0) / 4294967295;
      const dither = (hash - 0.5) * 1.2;
      const idx = (y * width + x) * 4;
      rgba[idx] = clampByte(r + dither);
      rgba[idx + 1] = clampByte(g + dither);
      rgba[idx + 2] = clampByte(b + dither);
      rgba[idx + 3] = 255;
    }
  }
  return rgba;
}

let cachedImage: DecodedImage | undefined;

function samplePicture(): DecodedImage {
  if (cachedImage && cachedImage.toJSON() !== null) {
    return cachedImage;
  }
  const rgba = generateAlpineArtwork(ARTWORK_WIDTH, ARTWORK_HEIGHT);
  const made = decodedImage({ width: ARTWORK_WIDTH, height: ARTWORK_HEIGHT, rgba });
  if (made.kind !== "decoded") {
    throw new Error(`website-shots: preview artwork pixels refused (${made.kind})`);
  }
  cachedImage = made.image;
  return cachedImage;
}

const LOCALE = resolveShotLocale(SUPPORTED_LOCALES);
const DOCUMENT_PATH = DOCUMENT_PATHS[LOCALE];

const FAKES = [
  fake(useDocument, function useMarketingPreviewDocument(): DocumentController {
    return {
      kind: "picture",
      image: samplePicture(),
      format: "png",
      original: { width: ARTWORK_WIDTH, height: ARTWORK_HEIGHT, unit: "pixels" },
      page: 1,
      pages: 1,
    };
  }),
];

//
// Entries.
//

export const PreviewShot = entry("Preview", () => (
  <Fakes fakes={FAKES}>
    <Preview
      path={DOCUMENT_PATH}
      contentSize={CONTENT_SIZE}
      displayScale={2}
      testID="website-preview"
    />
  </Fakes>
), { group: "Website", size: [960, 640], padding: 24, background: "sunken" });
