// The drawing of a folder's icon (design/folder-icons.md), as an SVG: made here and not kept as files,
// since its colors come from the accent. `FolderIcon` shows it, and a row does by `drawnIcons`.
//
// It is drawn on our app icons' canvas, 1024 square with the tile from 96 to 928, and every straight edge
// is on a sixteenth of that tile: on whole pixels where the tile is 16, 48, 64 or 96, and at 40 on every
// second line. For that the picture has to be a whole number of pixels too, so it is a little more than
// the canvas: an eighth of the tile on each side, where 1024 of 832 is a whole number at none of them.
// The grid and the parts it is put together from are those of a file's icon too (file-drawing.ts).
import { folderColors, selectedFolderColors } from "./folder-colors.ts";

//
// Types.
//

/** The folders with a sign of their own. */
export type FolderKind = "documents" | "downloads" | "projects" | "files" | "apps" | "config";

export interface FolderDrawing {
  /** Undefined for any other folder, which has no sign. */
  readonly kind: FolderKind | undefined;
  /** For a tile up to `SMALL_TILE`: the signs are redrawn on whole pixels. */
  readonly isSmall: boolean;
  /** On a ground in the accent: a row that is selected. */
  readonly isOnAccent: boolean;
  /** With room for a download's bar: the sign is higher. */
  readonly hasBar: boolean;
}

/** A sign, as strokes about its own middle. */
interface Sign {
  readonly regular: string;
  /** At 16, where a cell is one pixel. */
  readonly small: string;
}

export type Direction = readonly [number, number];

//
// Constants.
//

/** How large the picture is beside its tile: the rest is room for the shadow. */
export const PICTURE = 1.25;
/** The largest tile that has the small drawing, in points. */
export const SMALL_TILE = 20;

export const START = 96, END = 928, MIDDLE = 512;
export const CELL = (END - START) / 16;
/** The folder is 14 rows of the tile's 16 high. */
const TOP = START + CELL, BOTTOM = END - CELL;
/** The wall of a sign, and the light on an edge. */
export const WALL = 13, GLINT = 6;
/** The side under the front. */
const SIDE = 28;
/** Where the front's face ends and its side begins, and the front's edge beside the tab. */
const FOOT = BOTTOM - SIDE, LIP = TOP + 3 * CELL;

/** Lines of text, an arrow down, angle brackets, a cell wide. At 16 the arrow's shaft takes two pixels,
 *  and the brackets step down the pixels' diagonal. The account's own folders (T2985): a person, four
 *  tiles and two sliders. A tile or a knob is a short path whose stroke fills it. */
const SIGNS: Record<FolderKind, Sign> = {
  documents: { regular: "M-130 -104H130M-130 0H130M-130 104H26", small: "M-130 -104H130M-130 0H130M-130 104H26" },
  downloads: { regular: "M0 -108V104M-104 0L0 104L104 0", small: "M-26 -104V52M26 -104V52M-130 0H130M-78 52H78M-26 104H26" },
  projects: { regular: "M-58 -98L-152 0L-58 98M58 -98L152 0L58 98", small: "M-78 -104L-182 0L-78 104M78 -104L182 0L78 104" },
  files: {
    regular: "M-32 -84a32 32 0 1 0 64 0a32 32 0 1 0 -64 0M-10 -84h20M-91 104C-91 52 -58 26 0 26C58 26 91 52 91 104ZM-56 76H56",
    small: "M-26 -104h52v52h-52zM-78 52H78M-130 104H130",
  },
  apps: {
    regular: "M-104 -104h52v52h-52zM52 -104h52v52h-52zM-104 52h52v52h-52zM52 52h52v52h-52z",
    small: "M-130 -104h52v52h-52zM78 -104h52v52h-52zM-130 52h52v52h-52zM78 52h52v52h-52z",
  },
  config: {
    regular: "M-130 -65H130M-130 65H130M26 -65a26 26 0 1 0 52 0a26 26 0 1 0 -52 0M-78 65a26 26 0 1 0 52 0a26 26 0 1 0 -52 0",
    small: "M-130 -104H130M-130 104H130M26 -156h52v104h-52zM-78 52h52v104h-52z",
  },
};

export const N: Direction = [0, -1], E: Direction = [1, 0], S: Direction = [0, 1], W: Direction = [-1, 0];

const SIDE_LENGTH = (END - START) * PICTURE, CORNER = MIDDLE - SIDE_LENGTH / 2;
export const WHOLE = `x="${CORNER}" y="${CORNER}" width="${SIDE_LENGTH}" height="${SIDE_LENGTH}"`;

//
// Functions.
//

/** A continuous corner of `r` at (x, y), between its two edges' directions; `ry` where it is less high
 *  than it is wide, as on something lying down. */
export function corner(x: number, y: number, r: number, u: Direction, v: Direction, ry = r): string {
  const at = (a: number, b: number) => `${+(x + r * (a * u[0] + b * v[0])).toFixed(2)} ${+(y + ry * (a * u[1] + b * v[1])).toFixed(2)}`;
  return `C${at(0.62, 0)} ${at(0.384, 0.016)} ${at(0.2, 0.2)}C${at(0.016, 0.384)} ${at(0, 0.62)} ${at(0, 1)}`;
}

const panel = (l: number, top: number, r: number, foot: number, radius: number) =>
  `M${l} ${top + radius}${corner(l, top, radius, S, E)}H${r - radius}${corner(r, top, radius, W, S)}V${foot - radius}${corner(r, foot, radius, N, W)}H${l + radius}${corner(l, foot, radius, E, N)}Z`;

/** The front with its tab, `down` lower and drawn in at both sides by `inset`. */
function front(down: number, inset: number): string {
  const l = START + inset, r = END - inset, top = TOP + down, lip = LIP + down, foot = FOOT + down;
  return `M${l} ${top + 100}${corner(l, top, 100, S, E)}H424C462 ${top} 482 ${top + 12} 502 ${top + 42}L546 ${top + 108}C567 ${top + 140} 588 ${lip} 628 ${lip}H${r - 96}${corner(r, lip, 96, W, S)}V${foot - 104}${corner(r, foot, 104, N, W)}H${l + 104}${corner(l, foot, 104, E, N)}Z`;
}

export const mask = (id: string, inner: string) => `<mask id="${id}" maskUnits="userSpaceOnUse" maskContentUnits="userSpaceOnUse" ${WHOLE}>${inner}</mask>`;

/** All but the shape moved down: over the shape itself, that is its upper edge. */
const edge = (id: string, d: string) => mask(id, `<rect ${WHOLE} fill="#fff"/><path d="${d}" transform="translate(0 ${GLINT})" fill="#000"/>`);

export const gradient = (id: string, from: number, to: number, stops: readonly (readonly [offset: number, color: string])[]) =>
  `<linearGradient id="${id}" gradientUnits="userSpaceOnUse" x1="${MIDDLE}" x2="${MIDDLE}" y1="${from}" y2="${to}">${stops.map(([offset, color]) => `<stop offset="${offset}" stop-color="${color}"/>`).join("")}</linearGradient>`;

export const blur = (id: string, down: number, deviation: number) =>
  `<filter id="${id}" filterUnits="userSpaceOnUse" x="32" y="32" width="960" height="960"><feGaussianBlur stdDeviation="${deviation}"/><feOffset dx="0" dy="${down}"/></filter>`;

export const clip = (id: string, d: string) => `<clipPath id="${id}"><path d="${d}"/></clipPath>`;

/** The picture, from the definitions its parts refer to and the parts, back to front. */
export const picture = (definitions: readonly string[], parts: readonly string[]) =>
  `<svg xmlns="http://www.w3.org/2000/svg" width="${SIDE_LENGTH}" height="${SIDE_LENGTH}" viewBox="${CORNER} ${CORNER} ${SIDE_LENGTH} ${SIDE_LENGTH}"><defs>${definitions.join("")}</defs>${parts.join("")}</svg>`;

export function folderSvg(drawing: FolderDrawing, accent: string): string {
  const { kind, isSmall, isOnAccent, hasBar } = drawing;
  const c = isOnAccent ? selectedFolderColors(accent) : folderColors(accent);
  const cover = front(0, 0), sole = front(SIDE, 2);
  const back = panel(252, TOP + CELL, END - 2, FOOT - CELL, 84);
  const paper = panel(300, TOP + 2 * CELL, END - CELL, FOOT - CELL, 40);

  // The middle of the front's face, on a whole pixel at 48 and 96; at 16 the face and its side are one.
  const middle = hasBar ? LIP + 4 * CELL : (LIP + BOTTOM) / 2 - (isSmall ? 0 : CELL / 3);
  const sign = (down: number, color: string) =>
    `<path d="${kind && SIGNS[kind][isSmall ? "small" : "regular"]}" transform="translate(${MIDDLE} ${+(middle + down).toFixed(2)})" fill="none" stroke="${color}" stroke-width="${CELL}" stroke-linecap="${isSmall ? "square" : "round"}" stroke-linejoin="${isSmall ? "miter" : "round"}"/>`;
  const floor = (color: string) => `<rect ${WHOLE} fill="${color}" mask="url(#in-sign)"/>`;

  return picture([
    blur("ground-blur", 10, 12), blur("lip-blur", -5, 12),
    gradient("back", TOP + CELL, TOP + 5 * CELL, [[0, c.backTop], [1, c.backFoot]]),
    gradient("paper", TOP + 2 * CELL, LIP + 20, [[0, c.paperTop], [1, c.paperFoot]]),
    gradient("front", TOP, FOOT, [[0, c.frontTop], [0.45, c.front], [1, c.frontFoot]]),
    edge("back-edge", back), edge("front-edge", cover), clip("in-back", back), clip("in-front", cover),
    kind ? mask("in-sign", sign(0, "#fff")) : "",
    kind && !isSmall ? mask("in-wall", sign(0, "#fff") + sign(WALL, "#000")) + gradient("floor", middle - 130, middle + 130, [[0, c.floorTop], [1, c.floorFoot]]) : "",
  ], [
    `<path d="${back}${cover}${sole}" fill="#000" fill-opacity="0.3" filter="url(#ground-blur)"/>`,
    `<path d="${back}" fill="url(#back)"/><g clip-path="url(#in-back)"><rect ${WHOLE} fill="${isOnAccent ? c.backTop : c.front}" mask="url(#back-edge)"/></g>`,
    `<path d="${paper}" fill="url(#paper)"/>`,
    `<g clip-path="url(#in-back)"><path d="${cover}" fill="${c.shade}" fill-opacity="0.46" filter="url(#lip-blur)"/></g>`,
    `<path d="${sole}" fill="${c.side}"/>`,
    `<g clip-path="url(#in-front)"><rect ${WHOLE} fill="url(#front)"/><rect ${WHOLE} fill="${c.rim}" mask="url(#front-edge)"/></g>`,
    // At 16 a wall would be a quarter of a pixel and only gray the sign, so its floor is deeper instead.
    kind && isSmall ? floor(isOnAccent ? c.floorTop : c.side) : "",
    kind && !isSmall ? `${sign(GLINT, c.lower)}${floor("url(#floor)")}<rect ${WHOLE} fill="${c.wall}" mask="url(#in-wall)"/>` : "",
  ]);
}
