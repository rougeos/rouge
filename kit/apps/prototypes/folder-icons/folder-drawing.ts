// Draws the folder (T1907) as an SVG in the colors of an accent, so that it can follow the accent a
// person chooses. Every straight edge is on a grid of 52 units from 96, a sixteenth of an app's tile:
// it falls on whole pixels at 16, 48, 64 and 96, and at 40 on every second line.
//
// The material is that of the app icons (design/app-icons.md): faces lit from above, a side below
// them, a soft shadow.
import { folderColors, selectedFolderColors, type FolderColors } from "./folder-colors.ts";

//
// Types.
//

export type FolderKind = "plain" | "documents" | "downloads" | "projects";

/** How a mark is made: pressed into the front, cut through it to the paper, or pressed small into its
 *  lower start corner. */
export type MarkLook = "pressed" | "cut" | "corner";

export interface FolderDrawing {
  readonly kind: FolderKind;
  readonly mark: MarkLook;
  readonly accent: string;
  /** How much of an app's sixteen rows the folder takes. */
  readonly rows: 12 | 14;
  /** For a list's row, at 16: the marks are redrawn on its pixels, and always in the middle. */
  readonly isSmall?: boolean;
  /** On a row that is selected, in the accent. */
  readonly isSelected?: boolean;
  /** Where the mark goes while a download's bar is on the folder: over it, or away. */
  readonly bar?: "under" | "middle";
}

type MarkedKind = Exclude<FolderKind, "plain">;

/** A mark as strokes about its own middle, and how far it reaches to each side. */
interface Mark {
  readonly d: string;
  readonly half: number;
}

type Direction = readonly [number, number];

//
// Constants.
//

export const CELL = 52;
const START = 96, END = 928, MIDDLE = 512;
/** The side under the front, the wall of a pressed mark, and the light on an edge. */
const SIDE = 28, WALL = 13, GLINT = 6;
/** The corner's mark, beside the one in the middle; its margin is the same to the side and below. */
const CORNER_SCALE = 0.67, CORNER_MARGIN = 2 * CELL;

const N: Direction = [0, -1], E: Direction = [1, 0], S: Direction = [0, 1], W: Direction = [-1, 0];

/** Files' own signs for these places: lines of text, an arrow down, angle brackets. One stroke, a cell wide. */
const MARKS: Record<MarkedKind, Mark> = {
  documents: { d: "M-130 -104H130M-130 0H130M-130 104H26", half: 156 },
  downloads: { d: "M0 -108V104M-104 0L0 104L104 0", half: 130 },
  projects: { d: "M-58 -98L-152 0L-58 98M58 -98L152 0L58 98", half: 178 },
};

/** The same at 16, where a cell is one pixel: the arrow's shaft takes two, and the brackets step down the pixels' diagonal. */
const SMALL_MARKS: Record<MarkedKind, Mark> = {
  documents: MARKS.documents,
  downloads: { d: "M-26 -104V52M26 -104V52M-130 0H130M-78 52H78M-26 104H26", half: 156 },
  projects: { d: "M-78 -104L-182 0L-78 104M78 -104L182 0L78 104", half: 208 },
};

//
// Functions.
//

/** A continuous corner of `r` at (x, y), between its two edges' directions. */
function corner(x: number, y: number, r: number, u: Direction, v: Direction): string {
  const p = (a: number, b: number) => `${+(x + r * (a * u[0] + b * v[0])).toFixed(2)} ${+(y + r * (a * u[1] + b * v[1])).toFixed(2)}`;
  return `C${p(0.62, 0)} ${p(0.384, 0.016)} ${p(0.2, 0.2)}C${p(0.016, 0.384)} ${p(0, 0.62)} ${p(0, 1)}`;
}

const panel = (l: number, top: number, r: number, foot: number, radius: number) =>
  `M${l} ${top + radius}${corner(l, top, radius, S, E)}H${r - radius}${corner(r, top, radius, W, S)}V${foot - radius}${corner(r, foot, radius, N, W)}H${l + radius}${corner(l, foot, radius, E, N)}Z`;

/** The front with its tab, drawn in at both sides by `inset`. */
function front(top: number, foot: number, inset: number): string {
  const l = START + inset, r = END - inset, lip = top + 3 * CELL;
  return `M${l} ${top + 100}${corner(l, top, 100, S, E)}H424C462 ${top} 482 ${top + 12} 502 ${top + 42}L546 ${top + 108}C567 ${top + 140} 588 ${lip} 628 ${lip}H${r - 96}${corner(r, lip, 96, W, S)}V${foot - 104}${corner(r, foot, 104, N, W)}H${l + 104}${corner(l, foot, 104, E, N)}Z`;
}

export function folderSvg(drawing: FolderDrawing): string {
  const { kind, mark, accent, rows, isSmall = false, isSelected = false, bar } = drawing;
  const c: FolderColors = isSelected ? selectedFolderColors(accent) : folderColors(accent);
  const top = START + ((16 - rows) / 2) * CELL, bottom = END - ((16 - rows) / 2) * CELL;
  const foot = bottom - SIDE, lip = top + 3 * CELL;
  // The middle of the front's face, but on a whole pixel at 48 and 96; at 16 that is the middle with the side.
  const middle = (lip + bottom) / 2 - (isSmall ? 0 : CELL / 3);
  const cover = front(top, foot, 0), sole = front(top + SIDE, bottom, 2);
  const back = panel(252, top + CELL, 926, foot - CELL, 84);
  const paper = panel(300, top + 2 * CELL, 876, foot - CELL, 40);

  const whole = `x="0" y="0" width="1024" height="1024"`;
  const mask = (id: string, inner: string) => `<mask id="${id}" maskUnits="userSpaceOnUse" maskContentUnits="userSpaceOnUse" ${whole}>${inner}</mask>`;
  const gradient = (id: string, y1: number, y2: number, stops: readonly (readonly [number, string])[]) =>
    `<linearGradient id="${id}" gradientUnits="userSpaceOnUse" x1="512" x2="512" y1="${y1}" y2="${y2}">${stops.map(([o, s]) => `<stop offset="${o}" stop-color="${s}"/>`).join("")}</linearGradient>`;
  const blur = (id: string, dy: number, deviation: number) =>
    `<filter id="${id}" filterUnits="userSpaceOnUse" x="32" y="32" width="960" height="960"><feGaussianBlur stdDeviation="${deviation}"/><feOffset dx="0" dy="${dy}"/></filter>`;
  /** All but the shape moved down: over the shape itself, that is its upper edge. */
  const edge = (id: string, d: string) => mask(id, `<rect ${whole} fill="#fff"/><path d="${d}" transform="translate(0 ${GLINT})" fill="#000"/>`);
  const clip = (id: string, d: string) => `<clipPath id="${id}"><path d="${d}"/></clipPath>`;

  const sign = kind === "plain" || bar === "middle" ? undefined : (isSmall ? SMALL_MARKS : MARKS)[kind];
  const isInCorner = mark === "corner" && !isSmall && !bar;
  const scale = isInCorner ? CORNER_SCALE : 1;
  const x = isInCorner && sign ? START + CORNER_MARGIN + sign.half * scale : MIDDLE;
  const y = isInCorner ? bottom - CORNER_MARGIN - 130 * scale : bar === "under" ? lip + 4 * CELL : middle;
  const line = (dy: number, color: string) =>
    `<path d="${sign?.d}" transform="translate(${+x.toFixed(2)} ${+(y + dy).toFixed(2)}) scale(${scale})" fill="none" stroke="${color}" stroke-width="${CELL}" stroke-linecap="${isSmall ? "square" : "round"}" stroke-linejoin="${isSmall ? "miter" : "round"}"/>`;

  const defs = [
    blur("ground-blur", 10, 12), blur("lip-blur", -5, 12),
    gradient("back", top + CELL, top + 5 * CELL, [[0, c.backTop], [1, c.backFoot]]),
    gradient("paper", top + 2 * CELL, lip + 20, [[0, "#ffffff"], [1, c.paperFoot]]),
    gradient("front", top, foot, [[0, c.frontTop], [0.45, c.front], [1, c.frontFoot]]),
    edge("back-edge", back), edge("front-edge", cover), clip("in-back", back), clip("in-front", cover),
    sign ? mask("in-mark", line(0, "#fff")) + mask("in-wall", line(0, "#fff") + line(WALL * scale, "#000")) + gradient("floor", y - 130 * scale, y + 130 * scale, [[0, c.floorTop], [1, c.floorFoot]]) : "",
  ].join("");

  // At 16 a wall would be a quarter of a pixel and only gray the mark, so its floor is deeper instead.
  const isCut = mark === "cut";
  const floor = isCut && !isSelected ? c.paperFoot : isSmall && !isSelected ? c.side : "url(#floor)";
  const marked = !sign ? "" : [
    isSmall ? "" : line(GLINT * scale, c.lower),
    `<rect ${whole} fill="${floor}" mask="url(#in-mark)"/>`,
    isSmall ? "" : `<rect ${whole} fill="${isCut ? c.side : c.wall}" mask="url(#in-wall)"/>`,
  ].join("");

  return [
    `<svg xmlns="http://www.w3.org/2000/svg" width="1024" height="1024" viewBox="0 0 1024 1024"><defs>${defs}</defs>`,
    `<path d="${back}${cover}${sole}" fill="#000" fill-opacity="0.3" filter="url(#ground-blur)"/>`,
    `<path d="${back}" fill="url(#back)"/><g clip-path="url(#in-back)"><rect ${whole} fill="${isSelected ? c.backTop : c.front}" mask="url(#back-edge)"/></g>`,
    `<path d="${paper}" fill="url(#paper)"/>`,
    `<g clip-path="url(#in-back)"><path d="${cover}" fill="${c.shade}" fill-opacity="0.46" filter="url(#lip-blur)"/></g>`,
    `<path d="${sole}" fill="${c.side}"/>`,
    `<g clip-path="url(#in-front)"><rect ${whole} fill="url(#front)"/><rect ${whole} fill="${c.rim}" mask="url(#front-edge)"/></g>`,
    marked,
    `</svg>`,
  ].join("");
}
