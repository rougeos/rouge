// The drawing of the Trash (T2884), as an SVG on the folder's grid and of its parts (folder-drawing.ts),
// so that it stands in the dock beside our folders and app icons. Three ideas, until one is chosen:
//
//   bin      a metal can with a lid; full, paper holds the lid up
//   basket   an open wire basket; full, paper is heaped over its rim
//   swing    a can with a domed swing lid, in the accent like a folder; full, paper sticks out of it
//
// Full and empty differ by their outline, so that they are told apart at the smallest size and in gray.
import { folderColors } from "./folder-colors.ts";
import { blur, clip, gradient, MIDDLE, picture, START } from "./folder-drawing.ts";

//
// Types.
//

export type TrashIdea = "bin" | "basket" | "swing";

export interface TrashDrawing {
  readonly idea: TrashIdea;
  readonly isFull: boolean;
  /** A file is held over it: it shows that it takes it. */
  readonly isOpen: boolean;
  /** For a tile up to `SMALL_TILE`: the fine lines are left out and the others are heavier. */
  readonly isSmall: boolean;
}

/** A can's tones, from the light on its rim to the dark inside it. */
interface Tones {
  readonly light: string;
  readonly top: string;
  readonly body: string;
  readonly foot: string;
  readonly dark: string;
  readonly inside: string;
}

//
// Constants.
//

/** Neutral, so that it reads on a light and a dark dock and is no folder. */
const METAL: Tones = { light: "#ffffff", top: "#e3e6ea", body: "#b7bdc5", foot: "#8b929c", dark: "#676e78", inside: "#3f444c" };

const SHADOW = "#000000";

/** The outline of a ball of crumpled paper about (0, 0) with a radius of 100, and its folds. */
const BALL = "M-96 -22L-70 -70L-22 -62L4 -98L48 -68L88 -52L74 -10L100 34L62 60L40 96L-6 74L-52 90L-64 46L-100 22Z";
const FOLDS: readonly (readonly [path: string, tone: string])[] = [
  ["M-22 -62L4 -98L48 -68L10 -20Z", "#f4f5f7"],
  ["M48 -68L88 -52L74 -10L10 -20Z", "#d3d7de"],
  ["M74 -10L100 34L62 60L18 22Z", "#e4e7eb"],
  ["M-6 74L40 96L62 60L18 22Z", "#c2c7d0"],
  ["M-64 46L-52 90L-6 74L-30 26Z", "#dde0e6"],
  ["M-96 -22L-100 22L-64 46L-30 26L-42 -16Z", "#cbd0d8"],
];

//
// Functions.
//

/** A ball of paper with its middle at (x, y), turned by `turn` degrees. */
const ball = (x: number, y: number, radius: number, turn: number) =>
  `<g transform="translate(${x} ${y}) rotate(${turn}) scale(${radius / 100})"><path d="${BALL}" fill="#ffffff" stroke="#3a404a" stroke-opacity="0.45" stroke-width="${Math.min(14, 1400 / radius)}" stroke-linejoin="round"/>${FOLDS.map(([d, tone]) => `<path d="${d}" fill="${tone}"/>`).join("")}</g>`;

const shadowOf = (d: string) => `<path d="${d}" fill="${SHADOW}" fill-opacity="0.32" filter="url(#ground-blur)"/>`;

/** The tapered side of a can, from its mouth at `top` to its foot at `foot`, with round corners there. */
const tapered = (top: number, foot: number, half: number, footHalf: number) =>
  `M${MIDDLE - half} ${top}H${MIDDLE + half}L${MIDDLE + footHalf} ${foot - 66}C${MIDDLE + footHalf - 4} ${foot - 20} ${MIDDLE + footHalf - 30} ${foot} ${MIDDLE + footHalf - 76} ${foot}H${MIDDLE - footHalf + 76}C${MIDDLE - footHalf + 30} ${foot} ${MIDDLE - footHalf + 4} ${foot - 20} ${MIDDLE - footHalf} ${foot - 66}Z`;

/** Light from the start side, round the can. */
const round = (half: number) =>
  `<linearGradient id="round" gradientUnits="userSpaceOnUse" x1="${MIDDLE - half}" x2="${MIDDLE + half}" y1="0" y2="0"><stop offset="0" stop-color="#000" stop-opacity="0.16"/><stop offset="0.2" stop-color="#fff" stop-opacity="0.3"/><stop offset="0.45" stop-color="#fff" stop-opacity="0"/><stop offset="1" stop-color="#000" stop-opacity="0.26"/></linearGradient>`;

const side = (d: string) => `<path d="${d}" fill="url(#side)"/><path d="${d}" fill="url(#round)"/>`;

/** A can with a lid. Full, the paper in it holds the lid up and tilted; open, the lid stands further up. */
function binSvg({ isFull, isOpen, isSmall }: TrashDrawing): string {
  const t = METAL;
  const top = 340, body = tapered(top, 928, 292, 238);
  const lift = isOpen ? -130 : isFull ? -128 : 0;
  const turn = isOpen ? -18 : isFull ? -11 : 0;
  const lid = `<g transform="translate(0 ${lift}) rotate(${turn} ${MIDDLE} 300)">`
    + `<path d="M424 236V210C424 184 444 168 470 168H554C580 168 600 184 600 210V236H552V216H472V236Z" fill="${t.foot}"/>`
    + `<rect x="168" y="232" width="688" height="112" rx="48" fill="url(#lid)"/><rect x="168" y="232" width="688" height="112" rx="48" fill="url(#round)"/>`
    + `<rect x="200" y="246" width="624" height="${isSmall ? 28 : 16}" rx="8" fill="#fff" fill-opacity="0.75"/></g>`;
  const paper = isFull ? ball(372, 306, 130, -14) + ball(656, 308, 122, 30) + ball(520, 262, 156, 8) : "";
  const ribs = [-132, 0, 132].map(x => `<path d="M${MIDDLE + x} 446L${MIDDLE + x * 0.86} 824" stroke="${t.dark}" stroke-width="${isSmall ? 62 : 44}" stroke-linecap="round" fill="none"/>${isSmall ? "" : `<path d="M${MIDDLE + x + 30} 450L${MIDDLE + x * 0.86 + 30} 820" stroke="#fff" stroke-opacity="0.55" stroke-width="12" stroke-linecap="round" fill="none"/>`}`).join("");
  return picture([
    blur("ground-blur", 12, 14), gradient("side", top, 928, [[0, t.top], [0.45, t.body], [1, t.foot]]),
    gradient("lid", 232, 344, [[0, t.light], [0.4, t.top], [1, t.foot]]), round(330),
  ], [
    shadowOf(body),
    isFull || isOpen ? `<ellipse cx="${MIDDLE}" cy="${top}" rx="292" ry="46" fill="${t.inside}"/>` : "",
    paper,
    side(body), ribs,
    `<rect x="208" y="${top - 8}" width="608" height="48" rx="24" fill="${t.top}"/><rect x="208" y="${top + 24}" width="608" height="16" rx="8" fill="${t.dark}" fill-opacity="0.5"/>`,
    lid,
  ]);
}

/** An open basket of wire: the slats let the dark inside through. Full, paper stands high over the rim. */
function basketSvg({ isFull, isOpen, isSmall }: TrashDrawing): string {
  const t = METAL;
  const top = isFull ? 420 : 300, half = 326, footHalf = 232, foot = 928, depth = isOpen ? 124 : 72;
  const body = `M${MIDDLE - half} ${top}C${MIDDLE - half} ${top + depth * 1.3} ${MIDDLE + half} ${top + depth * 1.3} ${MIDDLE + half} ${top}L${MIDDLE + footHalf} ${foot - 56}C${MIDDLE + footHalf - 30} ${foot + 20} ${MIDDLE - footHalf + 30} ${foot + 20} ${MIDDLE - footHalf} ${foot - 56}Z`;
  const count = isSmall ? 4 : 6;
  const slats = Array.from({ length: count + 1 }, (_, i) => {
    const x = -1 + (2 * i) / count;
    return `M${MIDDLE + x * (half - 20)} ${top}L${MIDDLE + x * (footHalf - 20)} ${foot - 30}`;
  }).join("");
  const hoop = (y: number, w: number) => `M${MIDDLE - w} ${y}C${MIDDLE - w} ${y + depth} ${MIDDLE + w} ${y + depth} ${MIDDLE + w} ${y}`;
  const rimColor = isOpen ? "#ffffff" : t.top;
  const paper = isFull
    ? ball(360, 340, 156, -24) + ball(668, 344, 148, 40) + ball(500, 244, 172, 6) + ball(560, 408, 130, -50) + ball(408, 420, 112, 70)
    : "";
  return picture([
    blur("ground-blur", 12, 14), gradient("side", top, foot, [[0, t.top], [1, t.foot]]), round(half), clip("in-body", body),
  ], [
    shadowOf(body),
    `<ellipse cx="${MIDDLE}" cy="${top}" rx="${half}" ry="${depth}" fill="${t.inside}"/>`,
    `<path d="M${MIDDLE - half} ${top}C${MIDDLE - half} ${top - depth * 1.3} ${MIDDLE + half} ${top - depth * 1.3} ${MIDDLE + half} ${top}" fill="none" stroke="${t.foot}" stroke-width="40"/>`,
    paper,
    `<g clip-path="url(#in-body)"><path d="${body}" fill="${t.inside}" fill-opacity="0.82"/><path d="${slats}" fill="none" stroke="url(#side)" stroke-width="${isSmall ? 70 : 48}"/><path d="${hoop(640, half)}" fill="none" stroke="${t.body}" stroke-width="${isSmall ? 56 : 34}"/><path d="${hoop(foot - 74, footHalf + 10)}" fill="none" stroke="${t.body}" stroke-width="90"/><path d="${body}" fill="url(#round)"/></g>`,
    `<path d="${hoop(top, half)}" fill="none" stroke="${rimColor}" stroke-width="${isSmall ? 80 : 60}" stroke-linecap="round"/>`,
    isSmall ? "" : `<path d="${hoop(top + 20, half - 6)}" fill="none" stroke="${t.dark}" stroke-opacity="0.45" stroke-width="12"/>`,
  ]);
}

/** A can with a domed swing lid, in the folder's colors. Full or open, its flap stands open, and full
 *  there is paper in the mouth that sticks up over the dome. */
function swingSvg({ isFull, isOpen, isSmall }: TrashDrawing, accent: string): string {
  const c = folderColors(accent);
  const top = 450, body = tapered(top, 928, 272, 226);
  const dome = `M${MIDDLE - 308} ${top + 16}C${MIDDLE - 308} ${top - 320} ${MIDDLE + 308} ${top - 320} ${MIDDLE + 308} ${top + 16}Z`;
  const mouth = "M372 388C372 270 652 270 652 388Z";
  const isUp = isFull || isOpen;
  const paper = isFull ? ball(432, 240, 116, -30) + ball(588, 220, 132, 24) + ball(512, 334, 118, 60) : "";
  return picture([
    blur("ground-blur", 12, 14), gradient("side", top, 928, [[0, c.front], [1, c.frontFoot]]),
    gradient("dome", 210, top, [[0, c.rim], [0.5, c.frontTop], [1, c.front]]), round(310),
  ], [
    shadowOf(body + dome),
    side(body),
    `<path d="${dome}" fill="url(#dome)"/><path d="${dome}" fill="url(#round)"/>`,
    `<path d="${mouth}" fill="${c.shade}"/>`,
    isUp ? `<g transform="rotate(${isOpen ? -12 : -6} 512 300)"><rect x="384" y="${isOpen ? 128 : 168}" width="256" height="${isOpen ? 172 : 136}" rx="40" fill="${c.side}"/><rect x="400" y="${isOpen ? 142 : 182}" width="224" height="${isSmall ? 30 : 20}" rx="10" fill="${c.rim}"/></g>` : `<path d="M396 376C404 300 620 300 628 376Z" fill="${c.front}"/><rect x="440" y="340" width="144" height="${isSmall ? 34 : 24}" rx="12" fill="${c.rim}"/>`,
    paper,
    isUp ? `<rect x="360" y="370" width="304" height="34" rx="17" fill="${c.rim}"/>` : "",
    `<rect x="${START + 108}" y="${top - 4}" width="616" height="60" rx="30" fill="${c.side}"/><rect x="${START + 124}" y="${top - 4}" width="584" height="${isSmall ? 30 : 18}" rx="9" fill="${c.rim}"/>`,
  ]);
}

export function trashSvg(drawing: TrashDrawing, accent: string): string {
  switch (drawing.idea) {
    case "bin":
      return binSvg(drawing);
    case "basket":
      return basketSvg(drawing);
    case "swing":
      return swingSvg(drawing, accent);
  }
}
