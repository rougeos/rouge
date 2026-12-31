// Original artwork for the fixtures. Each page of the print proof stands in for
// a rendered page. No file reads, document parser or decoder service in this round.
import { entry } from "@rouge-kit/canvas";
import { fake, Fakes, type Fake } from "@rouge-kit/react";
import { usePdfPages } from "../usePdfPages.ts";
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

// Lettering is part of the artwork. Kit Image reads SVG paths, with no font dependency.
const TITLES = [
  "M0 0v64h18a32 32 0 0 0 0-64ZM65 67L90 0h4l25 67M74 45h37M129 0l14 64h6l16-47 15 47h5l15-64M221 67V0h3l41 64h4V-3",
  "M0 67V0h3l41 64h4V-3M101 0a29 32 0 1 0 .1 0M176 0a29 32 0 1 0 .1 0M226 67V0h3l41 64h4V-3",
  "M0 0v64h18a32 32 0 0 0 0-64ZM71 -3v43a23 24 0 0 0 46 0V-3M186 10C175-8 142-2 142 15C142 36 186 26 186 49C186 67 151 72 140 53M211-3v70M211 39l48-42M231 22l32 45",
];

const FOLIOS = [
  "M18 0h12v64",
  "M6 16C10-12 52-2 35 19L5 60H42",
  "M4 13C14-11 48 3 33 24L22 31C50 31 40 80 4 57",
];

const PROOFS = COAST.map((coast, i) => picture(600, 840, `
  <rect width="600" height="840" fill="#fffaf0"/>
  <g fill="none" stroke="#1e2436">
    <path d="M40 42H560M40 766H560" stroke-width="2"/>
    <path d="${TITLES[i]}" transform="translate(48 78)" stroke-width="12"/>
    <path d="${FOLIOS[i]}" transform="translate(432 79)" stroke-width="7"/>
    <path d="M479 143l29-64" stroke-width="4"/>
    <path d="${FOLIOS[2]}" transform="translate(518 79)" stroke-width="7"/>
  </g>
  <svg x="40" y="185" width="520" height="545" viewBox="${[120, 428, 432][i]} 0 860 900" preserveAspectRatio="xMidYMid slice">${coast}</svg>
  <path fill="#1e2436" d="M40 802v-15l10 7 10-7 10 7 10-7v15Z"/>
  ${PALETTES[i].map((ink, j) => `<rect x="${382 + 30 * j}" y="787" width="28" height="14" fill="${ink}"/>`).join("")}
`));

const LANDSCAPE = picture(864, 540, `<g transform="scale(.6)">${COAST[2]}</g>`);
const POSTCARD = picture(320, 200, `<g transform="scale(${320 / 1440})">${COAST[1]}</g>`);
const IMAGE: readonly Fake[] = [
  fake(usePreview, () => ({ document: { name: "Last light.svg", kind: "image", picture: LANDSCAPE } })),
];
const SMALL_IMAGE: readonly Fake[] = [
  fake(usePreview, () => ({ document: { name: "Postcard.svg", kind: "image", picture: POSTCARD } })),
];

function proofs(name: string, pages: readonly PreviewPage[]): readonly Fake[] {
  const { width, height } = pages[0]!;
  const sheets = new Map(pages.map((page, index) => [index + 1, page]));
  return [
    fake(usePreview, () => ({
      document: {
        name, kind: "pdf",
        opening: {
          kind: "pdf", pages: pages.length, original: { width, height, unit: "points" },
          first: undefined, onReady: () => {},
          source: { id: name, open: async () => { throw new Error("Generated proof"); } },
        },
      },
    })),
    fake(usePdfPages, () => ({
      count: pages.length, shapes: sheets, pages: sheets, thumbnails: sheets, failure: undefined,
    })),
  ];
}

const PDF = proofs("Coastal prints.pdf", PROOFS);
const WIDE_PROOF = picture(840, 600, `
  <rect width="840" height="600" fill="#fffaf0"/>
  <path d="M40 40H800M40 560H800" stroke="#1e2436" stroke-width="2"/>
  <svg x="40" y="62" width="760" height="476" viewBox="0 0 1440 900">${COAST[0]}</svg>
`);
const WIDE_PDF = proofs("Headland proofs.pdf", [WIDE_PROOF, ...PROOFS.slice(1)]);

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
