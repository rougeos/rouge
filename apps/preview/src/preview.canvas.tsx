// Original artwork for the fixtures, drawn as pixels: the pictures the viewer shows, and for a PDF
// a print proof in place of each rendered page. No file reads, document parser or decoder service.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { CommandWindow, useCommandRegistry } from "@rouge-kit/commands";
import type { DocumentPage } from "@rouge-kit/components";
import { decodedImage, fake, Fakes, type DecodedImage, type Fake, type ImageSource } from "@rouge-kit/react";
import { PREVIEW_KEYMAP, PREVIEW_MENUS } from "./commands.ts";
import { PdfReader } from "./pdfReader.tsx";
import { Preview } from "./preview.tsx";
import { useDocument, type DocumentController, type OpenPDF } from "./useDocument.ts";
import { usePdfPages, type PdfPagesController } from "./usePdfPages.ts";

//
// Constants.
//

const stage = (width: number, height: number) => ({
  group: "Apps/Preview", size: [width + 48, height + 48], padding: 24, background: "sunken",
} as const);

// Three views from the same headland. Keep the bytes stable as the page is magnified.
const PALETTES = [
  ["#6e72a7", "#f7ab98", "#ffdfae", "#8480a4", "#324768", "#142c46"],
  ["#1767a1", "#6fc7d5", "#fff5cd", "#3d9ea7", "#0c5674", "#102f42"],
  ["#81466d", "#f67355", "#ffcb7c", "#cb5361", "#643859", "#221f40"],
];
const rgb = (hex: string) => [1, 3, 5].map(i => parseInt(hex.slice(i, i + 2), 16));
const between = (from: number[], to: number[], part: number) => from.map((channel, i) => channel + (to[i] - channel) * part);

function image(width: number, height: number, rgba: Uint8Array) {
  const result = decodedImage({ width, height, rgba });
  if (result.kind !== "decoded") {
    throw new Error(`Cannot draw the sample artwork: ${result.kind}`);
  }
  return result.image;
}

// A headland in its view of 1440 × 900: sun, sea, two shores, a lighthouse and a sail. The sun's
// center is (590, 350) in the third palette and the sea starts at y = 509.
function headland(sheet: number, width: number, height: number) {
  const scale = width / 1440;
  const rgba = new Uint8Array(width * height * 4);
  const [sky, haze, light, water, hill, ink] = PALETTES[sheet].map(rgb);
  const blend = (at: number, color: number[], alpha: number) => {
    for (let i = 0; i < 3; i++) {
      rgba[at + i] += (color[i] - rgba[at + i]) * alpha;
    }
    rgba[at + 3] = 255;
  };
  // Corners as x, y pairs. Rows are sampled four times, and ends by their share of a pixel.
  const fill = (corners: number[], color: number[], alpha = 1) => {
    const coverage = new Float32Array(width);
    for (let row = 0; row < height; row++) {
      coverage.fill(0);
      for (let sample = 0; sample < 4; sample++) {
        const y = (row + (sample + .5) / 4) / scale;
        const crossings: number[] = [];
        for (let i = 0; i < corners.length; i += 2) {
          const x1 = corners[i], y1 = corners[i + 1];
          const x2 = corners[(i + 2) % corners.length], y2 = corners[(i + 3) % corners.length];
          if (y1 <= y !== y2 <= y) {
            crossings.push((x1 + (y - y1) / (y2 - y1) * (x2 - x1)) * scale);
          }
        }
        crossings.sort((a, b) => a - b);
        for (let i = 0; i + 1 < crossings.length; i += 2) {
          const from = Math.max(0, crossings[i]), to = Math.min(width, crossings[i + 1]);
          for (let x = Math.floor(from); x < to; x++) {
            coverage[x] += (Math.min(to, x + 1) - Math.max(from, x)) / 4;
          }
        }
      }
      for (let x = 0; x < width; x++) {
        if (coverage[x] > 0) {
          blend((row * width + x) * 4, color, alpha * coverage[x]);
        }
      }
    }
  };

  // The sky and the sea are gradients down the page; the sun and its halo lie between them.
  const sunY = [395, 164, 350][sheet];
  for (let row = 0; row < height; row++) {
    const y = (row + .5) / scale;
    const color = y < 347 ? between(sky, haze, y / 347) : y < 509 ? between(haze, light, (y - 347) / 163)
      : y < 646 ? between(haze, water, (y - 509) / 137) : between(water, hill, (y - 646) / 254);
    for (let column = 0; column < width; column++) {
      const at = (row * width + column) * 4;
      blend(at, color, 1);
      if (y < 509) {
        const distance = Math.hypot((column + .5) / scale - 590, y - sunY);
        blend(at, light, Math.max(0, .9 * (1 - distance / 390)));
        blend(at, [255, 248, 213], Math.max(0, Math.min(1, (109 - distance) * scale + .5)));
      }
    }
  }

  fill([0, 351, 120, 372, 264, 421, 452, 484, 544, 509, 0, 509], water, .55);
  fill([1440, 310, 1240, 364, 1210, 401, 1080, 408, 916, 467, 770, 510, 1440, 510], water, .55);
  fill([0, 385, 80, 391, 220, 464, 370, 510, 0, 510], hill, .6);
  fill([1440, 423, 1150, 461, 929, 510, 1440, 510], hill, .6);
  const glint = [255, 244, 188];
  for (const [x, y, w] of [[479, 516, 214], [522, 534, 165], [521, 548, 139], [551, 564, 132], [455, 582, 181], [565, 592, 165],
    [488, 611, 106], [548, 637, 90], [604, 657, 112], [517, 679, 84], [577, 696, 77], [661, 728, 48], [453, 738, 81], [519, 782, 86]]) {
    fill([x, y, x + w, y, x + w * .6, y + 6, x + w * .1, y + 5], glint, .85);
  }
  fill([1440, 375, 1351, 399, 1296, 437, 1233, 439, 1134, 419, 1034, 448, 1002, 480, 926, 519, 838, 552, 1440, 552], ink);
  fill([1120, 429, 1056, 466, 1048, 497, 1002, 532, 1018, 495, 926, 539, 1002, 480, 1034, 448, 1087, 429], hill);

  // The lighthouse and its house.
  const white = [255, 241, 205];
  const lamp = [252, 101, 70];
  fill([1108, 425, 1118, 305, 1142, 305, 1152, 425], white);
  fill([1034, 433, 1034, 401, 1109, 401, 1109, 431], white);
  fill([1122, 305, 1142, 305, 1152, 425, 1123, 425], hill);
  fill([1106, 302, 1154, 302, 1154, 309, 1106, 309], ink);
  fill([1114, 302, 1114, 277, 1146, 277, 1146, 302], ink);
  fill([1119, 283, 1131, 283, 1131, 302, 1119, 302], glint);
  fill([1107, 277, 1130, 257, 1153, 277], ink);
  fill([1028, 401, 1048, 383, 1090, 383, 1113, 401], ink);
  fill([1114, 326, 1144, 326, 1146, 344, 1113, 344], lamp);
  fill([1111, 367, 1147, 367, 1149, 385, 1110, 385], lamp);

  // The sail, its hull and its reflection.
  const x = [309, 685, 797][sheet], y = [665, 685, 663][sheet];
  fill([x, y - 122, x, y - 10, x - 66, y - 10], [255, 246, 222]);
  fill([x + 7, y - 102, x + 49, y - 10, x + 7, y - 10], [255, 246, 222]);
  fill([x - 73, y - 4, x + 63, y - 4, x + 44, y + 10, x - 55, y + 10], ink);
  fill([x - 62, y + 17, x + 42, y + 17, x + 5, y + 21], light, .6);

  // The near shores.
  fill([0, 485, 60, 491, 139, 561, 214, 660, 285, 721, 410, 777, 514, 850, 611, 900, 0, 900], ink);
  fill([1440, 684, 1366, 707, 1302, 759, 1201, 809, 1188, 842, 995, 900, 1440, 900], ink);
  return image(width, height, rgba);
}

// Made when a canvas first shows it, and kept.
function headlandResult(sheet: number, width: number, height: number): () => DocumentController {
  let pixels: DecodedImage | undefined;
  return () => ({
    kind: "picture", image: pixels ??= headland(sheet, width, height), format: "svg",
    original: { width, height, unit: "pixels" }, page: 1, pages: 1,
  });
}

// The shared column and its thumbnails take the same decoded print.
// Make these only when the canvas opens a PDF. No file or decoder is needed.
function print(sheet: number, width: number, height: number) {
  const rgba = new Uint8Array(width * height * 4);
  const colors = PALETTES[sheet].map(rgb);
  const [sky, haze, light, water, hill, ink] = colors;
  const rect = (x: number, y: number, w: number, h: number, color: number[]) => {
    const pixel = [...color, 255];
    for (let row = y; row < y + h; row++) {
      const start = (row * width + x) * 4;
      for (let at = start; at < start + 4 * w; at += 4) {
        rgba.set(pixel, at);
      }
    }
  };
  const isWide = width > height;
  const top = isWide ? 62 : 185;
  const w = width - 80;
  const h = isWide ? 476 : 545;
  const horizon = Math.round(h * .57);
  rect(0, 0, width, height, [255, 250, 240]);
  rect(40, 40, w, 2, ink);
  rect(40, height - (isWide ? 40 : 74), w, 2, ink);
  for (let y = 0; y < h; y++) {
    const mix = y < horizon ? y / horizon : 1 - (y - horizon) / (h - horizon);
    const base = y < horizon ? sky : hill;
    const end = y < horizon ? haze : water;
    rect(40, top + y, w, 1, base.map((channel, i) => channel + (end[i] - channel) * mix));
  }
  const sun = 40 + Math.round(w * .37);
  for (let y = -60; y <= 60; y++) {
    const radius = Math.round(Math.sqrt(3600 - y * y));
    rect(sun - radius, top + [194, 96, 210][sheet] + y, radius * 2, 1, light);
  }
  for (let y = 0; y < h - horizon; y++) {
    const coast = Math.round(w * (.31 + .7 * y / h + .025 * Math.sin(y / 13)));
    rect(width - 40 - coast, top + horizon + y, coast, 1, y < 44 ? hill : ink);
    if (y < 80 && y % 9 === 0) {
      rect(sun - 64 + (y * 5 % 38), top + horizon + y, 110 - y, 3, light);
    }
  }
  const tower = 40 + Math.round(w * .79);
  rect(tower, top + horizon - 91, 24, 104, [255, 248, 213]);
  rect(tower - 5, top + horizon - 96, 34, 8, ink);
  rect(tower + 4, top + horizon - 112, 16, 16, ink);
  for (let i = 0; i < 3; i++) {
    rect(tower, top + horizon - 74 + 28 * i, 24, 10, [252, 101, 70]);
  }
  if (!isWide) {
    // Each print's folio and the strip of color samples.
    for (let i = 0; i <= sheet; i++) {
      rect(50 + i * 34, 80, 20, 64, ink);
    }
    colors.forEach((color, i) => rect(382 + i * 30, 787, 28, 14, color));
  }
  return image(width, height, rgba);
}

export const IMAGE: readonly Fake[] = [fake(useDocument, headlandResult(2, 864, 540))];
const SMALL_IMAGE: readonly Fake[] = [fake(useDocument, headlandResult(1, 320, 200))];
const LARGE_IMAGE: readonly Fake[] = [fake(useDocument, headlandResult(2, 1440, 900))];

// One opening for each document. Its pages are the proofs, drawn once.
function proofs(name: string, isWide: boolean) {
  const sizes = PALETTES.map((_, i) => isWide && i === 0 ? { width: 840, height: 600 } : { width: 600, height: 840 });
  const shapes = new Map(sizes.map((size, i) => [i + 1, size]));
  const opening: OpenPDF = {
    kind: "pdf", pages: sizes.length, original: { ...sizes[0], unit: "points" },
    first: undefined, onReady: () => {},
    source: { id: name, open: async () => { throw new Error("Generated proof"); } },
  };
  let drawn: PdfPagesController | undefined;
  const fakes: readonly Fake[] = [
    fake(useDocument, () => opening),
    fake(usePdfPages, () => {
      if (!drawn) {
        const pages = new Map<number, DocumentPage>();
        const thumbnails = new Map<number, ImageSource>();
        sizes.forEach((size, i) => {
          const pixels = print(i, size.width, size.height);
          pages.set(i + 1, { kind: "picture", pixels, size });
          thumbnails.set(i + 1, { pixels });
        });
        drawn = { count: sizes.length, shapes, pages, thumbnails, failure: undefined };
      }
      return drawn;
    }),
  ];
  return { opening, fakes };
}

const PDF = proofs("Coastal prints.pdf", false);
const WIDE_PDF = proofs("Headland proofs.pdf", true);

//
// Component.
//

// The viewer has no way to open with its thumbnails shown, so this is its PDF reader alone, in the
// commands' place that the reader's toolbar needs.
const ReaderWithThumbnails: FC = () => {
  const registry = useCommandRegistry(PREVIEW_KEYMAP, PREVIEW_MENUS);
  return (
    <CommandWindow registry={registry} isActive={false}>
      <PdfReader opening={WIDE_PDF.opening} title="Headland proofs.pdf" isAppWindow={false} width={744} height={572}
        showsThumbnails testID="preview-pages" />
    </CommandWindow>
  );
};

//
// Entries.
//

// The content sizes are the ones the app gives such a picture or first page in its own window.
export const Landscape = entry("View an image", () => (
  <Fakes fakes={IMAGE}>
    <Preview path="/Pictures/Last light.svg" contentSize={{ width: 864, height: 540 }} testID="preview-image" />
  </Fakes>
), stage(880, 592));

export const Postcard = entry("View a small image", () => (
  <Fakes fakes={SMALL_IMAGE}>
    <Preview path="/Pictures/Postcard.svg" contentSize={{ width: 484, height: 268 }} testID="preview-postcard" />
  </Fakes>
), stage(500, 320));

export const Prints = entry("Read a PDF", () => (
  <Fakes fakes={PDF.fakes}>
    <Preview path="/Documents/Coastal prints.pdf" contentSize={{ width: 520, height: 728 }} testID="preview-pdf" />
  </Fakes>
), stage(536, 780));

export const WidePrints = entry("Read a landscape PDF", () => (
  <Fakes fakes={WIDE_PDF.fakes}>
    <Preview path="/Documents/Headland proofs.pdf" contentSize={{ width: 728, height: 520 }} testID="preview-wide-pdf" />
  </Fakes>
), stage(744, 572));

export const Thumbnails = entry("Read a PDF with thumbnails", () => (
  <Fakes fakes={WIDE_PDF.fakes}>
    <ReaderWithThumbnails />
  </Fakes>
), stage(744, 572));

export const Headland = entry("View a large image in Fit", () => (
  <Fakes fakes={LARGE_IMAGE}>
    <Preview path="/Pictures/Headland.svg" contentSize={{ width: 904, height: 568 }} testID="preview-headland" />
  </Fakes>
), stage(920, 620));
