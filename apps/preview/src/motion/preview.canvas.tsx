// Original artwork for the fixtures. Each page of the print proof stands in for
// a rendered page. No file reads, document parser or decoder service in this round.
import { entry } from "@rouge-kit/canvas";
import type { DocumentPage } from "@rouge-kit/components";
import { decodedImage, fake, Fakes, type Fake, type ImageSource } from "@rouge-kit/react";
import { usePdfPages, type PdfPagesController } from "../usePdfPages.ts";
import { Preview } from "./preview.tsx";
import { usePreview, type PreviewPage } from "./usePreview.ts";

//
// Constants.
//

const stage = (width: number, height: number) => ({
  group: "Apps/Preview", size: [width + 48, height + 48], padding: 24, background: "sunken",
} as const);

const picture = (width: number, height: number, art: string): PreviewPage => ({
  width, height,
  bytes: new TextEncoder().encode(`<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}">${art}</svg>`),
});

// Three views from the same headland. Keep the bytes stable as the page is magnified.
const PALETTES = [
  ["#6e72a7", "#f7ab98", "#ffdfae", "#8480a4", "#324768", "#142c46"],
  ["#1767a1", "#6fc7d5", "#fff5cd", "#3d9ea7", "#0c5674", "#102f42"],
  ["#81466d", "#f67355", "#ffcb7c", "#cb5361", "#643859", "#221f40"],
];
const COAST = PALETTES.map(([sky, haze, light, water, hill, ink], i) => `
  <defs>
    <linearGradient id="sky" x2="0" y2="1">
      <stop stop-color="${sky}"/><stop offset=".68" stop-color="${haze}"/><stop offset="1" stop-color="${light}"/>
    </linearGradient>
    <linearGradient id="sea" x2="0" y2="1">
      <stop stop-color="${haze}"/><stop offset=".35" stop-color="${water}"/><stop offset="1" stop-color="${hill}"/>
    </linearGradient>
    <radialGradient id="halo">
      <stop stop-color="${light}" stop-opacity=".9"/><stop offset="1" stop-color="${light}" stop-opacity="0"/>
    </radialGradient>
  </defs>
  <path fill="url(#sky)" d="M0 0H1440V510H0Z"/>
  <g fill="#fff8d5" transform="translate(590 ${[395, 164, 350][i]})">
    <circle r="390" fill="url(#halo)"/><circle r="109"/>
  </g>
  <g fill="${light}" opacity=".42">
    <path d="M-40 168Q95 160 166 182L390 192H-40ZM367 207H500L355 215H172Z"/>
    <path d="M1380 91L1490 106H941L1090 99Q1175 81 1241 92Q1300 60 1380 91M1139 120L785 126L1252 128Z"/>
    <path d="M1120 301L789 308L956 310ZM240 375L718 382L474 386Z"/>
  </g>
  <path fill="${water}" opacity=".55" d="M0 351L120 372L173 411L264 421L356 462L452 484L544 509H0ZM1440 310L1240 364L1210 401L1080 408L916 467L821 478L770 510H1440Z"/>
  <path fill="${hill}" opacity=".6" d="M0 385L80 391L113 432L220 464L257 487L370 510H0ZM1440 423L1150 461L929 510H1440Z"/>
  <path fill="url(#sea)" d="M0 509H1440V900H0Z"/>
  <g fill="#fff4bc" opacity=".85">
    <path d="M479 516h214l-91 5 66 5-178 1 99-6ZM522 534l165 2-55 3H484ZM521 548l139-2-39 6-121 2ZM551 564h132l-64 3h-86Z"/>
    <path d="M455 582l181-4-18 6ZM565 592h165l-92 3ZM488 611h106l57 4h-89ZM548 637h90l-37 4h-76ZM604 657h112l-76 4Z"/>
    <path d="M517 679h84l-26 4h-85ZM577 696h48l29 3h-93ZM661 728h48l-38 2ZM453 738h81l-37 4h-62ZM519 782h86l-75 4Z"/>
  </g>
  <path fill="${hill}" opacity=".5" d="M0 576H395L0 585ZM968 598H1440V611ZM170 683H488L219 694ZM647 764H1094L997 772ZM0 837L995 845H0Z"/>
  <path fill="${ink}" d="M1440 375L1351 399L1296 437L1257 428L1233 439L1134 419L1105 432L1087 429L1034 448L1002 480L936 497L926 519L881 529L838 552H1440Z"/>
  <path fill="${hill}" d="M1120 429L1056 466L1048 497L1002 532L1018 495L976 525L926 539L979 510L1002 480L1034 448L1087 429Z"/>
  <g transform="translate(1130 425)">
    <path fill="#fff1cd" d="M-22 0L-12 -120H12L22 0ZM-96 8V-24H-21V6Z"/>
    <path fill="${hill}" d="M-8 -120H12L22 0H-7ZM-68 -24H-21V4H-68Z"/>
    <path fill="${ink}" d="M-24 -123H24V-116H-24ZM-16 -123V-148H16V-123H11V-142H-11V-123ZM-23 -148L0 -168L23 -148ZM-102 -24L-82 -42H-40L-17 -24ZM-87 9V-13H-80V9ZM-1 -167V-180H1V-167ZM-15 -86H-10V-74H-15ZM-17 -48H-12V-36H-17Z"/>
    <path fill="#fc6546" d="M-16 -99H14L16 -81H-17ZM-19 -58H17L19 -40H-20Z"/>
    <path fill="#fff4bc" d="M-11 -142H1V-123H-11Z"/>
  </g>
  <g transform="translate(${[309, 685, 797][i]} ${[665, 685, 663][i]})">
    <path fill="#fff6de" d="M0 -122V-10H-66ZM7 -102L49 -10H7Z"/>
    <path fill="${ink}" d="M-73 -4H63L44 10H-55ZM1 -132H5V-2H1Z"/>
    <path fill="${light}" opacity=".6" d="M-62 17H42L5 21ZM-36 25H8L31 29H-29ZM-19 41H22L-6 45Z"/>
  </g>
  <g fill="${ink}">
    <path d="M238 261q17-3 29 8q16-23 46-19q-28 6-44 30q-11-12-31-19ZM343 209q15-1 22 7q11-13 34-11q-20 3-34 18q-8-10-22-14ZM360 314q14-3 26 5q10-14 27-14q-14 6-26 21q-9-9-27-12Z"/>
    <path d="M0 485L60 491L74 535L139 561L193 614L214 660L258 683L285 721L410 777L430 811L514 850L611 900H0ZM1440 684L1366 707L1302 759L1296 774L1201 809L1188 842L995 900H1440Z"/>
  </g>
`);

// The shared column and its thumbnails take the same decoded print.
// Make these only when the canvas opens a PDF. No file or decoder is needed.
function print(sheet: number, width: number, height: number) {
  const rgba = new Uint8Array(width * height * 4);
  const colors = PALETTES[sheet].map(hex => [1, 3, 5].map(i => parseInt(hex.slice(i, i + 2), 16)));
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
  const result = decodedImage({ width, height, rgba });
  if (result.kind !== "decoded") {
    throw new Error(`Cannot draw a print proof: ${result.kind}`);
  }
  return result.image;
}

const LANDSCAPE = picture(864, 540, `<g transform="scale(.6)">${COAST[2]}</g>`);
const POSTCARD = picture(320, 200, `<g transform="scale(${320 / 1440})">${COAST[1]}</g>`);
export const IMAGE: readonly Fake[] = [
  fake(usePreview, () => ({ document: { name: "Last light.svg", kind: "image", picture: LANDSCAPE } })),
];
const SMALL_IMAGE: readonly Fake[] = [
  fake(usePreview, () => ({ document: { name: "Postcard.svg", kind: "image", picture: POSTCARD } })),
];

function proofs(name: string, isWide: boolean): readonly Fake[] {
  const sizes = PALETTES.map((_, i) => isWide && i === 0 ? { width: 840, height: 600 } : { width: 600, height: 840 });
  const shapes = new Map(sizes.map((size, i) => [i + 1, size]));
  let drawn: PdfPagesController | undefined;
  return [
    fake(usePreview, () => ({
      document: {
        name, kind: "pdf",
        opening: {
          kind: "pdf", pages: sizes.length, original: { ...sizes[0], unit: "points" },
          first: undefined, onReady: () => {},
          source: { id: name, open: async () => { throw new Error("Generated proof"); } },
        },
      },
    })),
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
}

const PDF = proofs("Coastal prints.pdf", false);
const WIDE_PDF = proofs("Headland proofs.pdf", true);

const LARGE = picture(1440, 900, COAST[2]);
const LARGE_IMAGE: readonly Fake[] = [
  fake(usePreview, () => ({ document: { name: "Headland.svg", kind: "image", picture: LARGE } })),
];

//
// Entries.
//

export const Landscape = entry("View an image", () => (
  <Fakes fakes={IMAGE}>
    <Preview availableSize={[920, 620]} testID="preview-image" />
  </Fakes>
), stage(880, 592));

export const Postcard = entry("View a small image", () => (
  <Fakes fakes={SMALL_IMAGE}>
    <Preview availableSize={[920, 620]} testID="preview-postcard" />
  </Fakes>
), stage(500, 320));

export const Prints = entry("Read a PDF", () => (
  <Fakes fakes={PDF}>
    <Preview availableSize={[920, 820]} testID="preview-pdf" />
  </Fakes>
), stage(536, 780));

export const WidePrints = entry("Read a landscape PDF", () => (
  <Fakes fakes={WIDE_PDF}>
    <Preview availableSize={[920, 820]} testID="preview-wide-pdf" />
  </Fakes>
), stage(744, 572));

export const Thumbnails = entry("Read a PDF with thumbnails", () => (
  <Fakes fakes={WIDE_PDF}>
    <Preview availableSize={[920, 820]} showsThumbnails testID="preview-pages" />
  </Fakes>
), stage(744, 572));

export const Headland = entry("View a large image in Fit", () => (
  <Fakes fakes={LARGE_IMAGE}>
    <Preview availableSize={[920, 620]} testID="preview-headland" />
  </Fakes>
), stage(920, 620));
