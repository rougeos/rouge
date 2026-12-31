// The drawing of a file's icon (design/file-icons.md), as an SVG: a sheet of paper with its corner folded
// and a sign for its kind, on the folder's grid and of its parts (folder-drawing.ts). A row shows it by
// `drawnIcons`. The paper is white in light, in dark and on a selected row. On a row selected in the
// accent the sheet has no edge and no shadow: a shade over an accent reads as a dark outline.
import { blur, CELL, clip, END, GLINT, gradient, mask, MIDDLE, picture, START, WALL, WHOLE } from "./folder-drawing.ts";

//
// Types.
//

/** The kinds of file with a sign of their own. */
export type FileKind = "text" | "pdf" | "image" | "video" | "audio" | "sheet" | "slides" | "code" | "archive";

export interface FileDrawing {
  /** Undefined for any other file, which is a plain sheet. */
  readonly kind: FileKind | undefined;
  /** For a tile up to `SMALL_TILE`: the sheet and its sign are redrawn on whole pixels. */
  readonly isSmall: boolean;
  /** On a ground in the accent: a row that is selected. */
  readonly isOnAccent: boolean;
}

/** A sign, about its own middle: strokes, filled shapes, or both. */
interface Sign {
  readonly strokes?: string;
  /** A cell, where it is left out. */
  readonly strokeWidth?: number;
  readonly shapes?: string;
  /** At 16, filled, in cells from the tile's upper left corner: the sheet is columns 2 to 13. */
  readonly small: string;
}

interface SignColors {
  readonly floor: string;
  readonly wall: string;
  readonly small: string;
}

//
// Constants.
//

/** The one place that a sign's color is chosen: its floor, its wall, and at 16, where it has no wall.
 *  A hue for each kind, at one lightness (the owner's choice, 2026-12-31); gray for text and any other. */
const GRAY: SignColors = { floor: "#a0a5ac", wall: "#73787f", small: "#70757c" };
const SIGN_COLORS: Partial<Record<FileKind, SignColors>> = {
  pdf: { floor: "#eb8278", wall: "#b8554c", small: "#b45249" },
  image: { floor: "#70abdc", wall: "#437dac", small: "#407aa8" },
  video: { floor: "#ae97d8", wall: "#806aa7", small: "#7d67a4" },
  audio: { floor: "#df879b", wall: "#ac5a6f", small: "#a9576c" },
  sheet: { floor: "#79b58d", wall: "#4b8661", small: "#48835e" },
  slides: { floor: "#d59466", wall: "#a46639", small: "#a16336" },
  code: { floor: "#7daeba", wall: "#50808c", small: "#4d7d89" },
  archive: { floor: "#b9a07e", wall: "#8b7353", small: "#887050" },
};

/** The sheet's edge is a shade and no color, so that it is as soft on white, on dark and on an accent. */
const SHADE = "#1c2430", EDGE = 0.34;

/** The sheet is 12 of the tile's 16 columns wide and as high as the tile, and its fold is 4 cells. */
const LEFT = START + 2 * CELL, RIGHT = END - 2 * CELL, FOLD = 4 * CELL;
/** The middle of the sheet below its fold, a little higher than halfway. */
const SIGN_MIDDLE = 566;

const SHEET = `M${LEFT} ${START + 72}C${LEFT} ${START + 26} ${LEFT + 26} ${START} ${LEFT + 72} ${START}H${RIGHT - FOLD - 24}Q${RIGHT - FOLD} ${START} ${RIGHT - FOLD + 18} ${START + 18}L${RIGHT - 18} ${START + FOLD - 18}Q${RIGHT} ${START + FOLD} ${RIGHT} ${START + FOLD + 24}V${END - 72}C${RIGHT} ${END - 26} ${RIGHT - 26} ${END} ${RIGHT - 72} ${END}H${LEFT + 72}C${LEFT + 26} ${END} ${LEFT} ${END - 26} ${LEFT} ${END - 72}Z`;
const FLAP = `M${RIGHT - FOLD - 4} ${START + 6}V${START + FOLD - 48}Q${RIGHT - FOLD - 4} ${START + FOLD + 4} ${RIGHT - FOLD + 48} ${START + FOLD + 4}H${RIGHT - 6}Z`;

/** The same at 16: the whole sheet, its paper a pixel inside it, and the flap, inside the paper. */
const SMALL_SHEET = `M${LEFT + CELL} ${START}H${RIGHT - FOLD}L${RIGHT} ${START + FOLD}V${END - CELL}Q${RIGHT} ${END} ${RIGHT - CELL} ${END}H${LEFT + CELL}Q${LEFT} ${END} ${LEFT} ${END - CELL}V${START + CELL}Q${LEFT} ${START} ${LEFT + CELL} ${START}Z`;
const SMALL_PAPER = `M${LEFT + CELL} ${START + CELL}H${RIGHT - FOLD}L${RIGHT - CELL} ${START + FOLD}V${END - CELL}H${LEFT + CELL}Z`;
const SMALL_FLAP = `M${RIGHT - FOLD - CELL} ${START + CELL}H${RIGHT - FOLD}L${RIGHT - CELL} ${START + FOLD}V${START + FOLD + CELL}H${RIGHT - FOLD - CELL}Z`;

const box = (x: number, y: number, w: number, h: number, r: number) =>
  `M${x + r} ${y}h${w - 2 * r}a${r} ${r} 0 0 1 ${r} ${r}v${h - 2 * r}a${r} ${r} 0 0 1 ${-r} ${r}h${2 * r - w}a${r} ${r} 0 0 1 ${-r} ${-r}v${2 * r - h}a${r} ${r} 0 0 1 ${r} ${-r}Z`;
const dot = (x: number, y: number, r: number) => `M${x - r} ${y}a${r} ${r} 0 1 0 ${2 * r} 0a${r} ${r} 0 1 0 ${-2 * r} 0Z`;

/** A zip's teeth, from the sheet's upper edge down to its pull. */
const TEETH = [0, 1, 2, 3, 4, 5].map(i => box(i % 2 ? 0 : -CELL, START - SIGN_MIDDLE + CELL * (i + 0.5), CELL, CELL, 8)).join("");

const SIGNS: Record<FileKind, Sign> = {
  text: { strokes: "M-156 -130H156M-156 -26H156M-156 78H156M-156 182H26", small: "M4 6h8v1h-8ZM4 8h8v1h-8ZM4 10h8v1h-8ZM4 12h5v1h-5Z" },
  // Three letters, which do not fit at 16: there it is the band that they would stand on.
  pdf: { strokes: "M-190 84V-84H-150A46 46 0 0 1 -150 8H-190M-44 -84V84H-14A84 84 0 0 0 -14 -84ZM122 84V-84H196M122 0H180", strokeWidth: 42, small: "M3 8h10v3h-10Z" },
  image: { shapes: `${dot(96, -104, 50)}M-196 132L-74 -52Q-52 -84 -30 -52L36 44L68 4Q90 -22 112 4L196 132Q200 156 172 156H-172Q-200 156 -196 132Z`, small: "M10 6h2v2h-2ZM4 13V11.4L6.5 8L9 11L10 10L12 12V13Z" },
  video: { shapes: "M-104 -136Q-104 -176 -68 -156L150 -26Q180 -4 150 18L-68 150Q-104 170 -104 130Z", small: "M5.5 5.6L12 9.5L5.5 13.4Z" },
  audio: { strokes: "M-70 118V-110L134 -152V78", shapes: `${dot(-114, 118, 66)}${dot(90, 78, 66)}`, small: "M6 5h6v2h-5v6h-3v-2h2ZM11 6h1v6h-3v-2h2Z" },
  sheet: { strokes: "M-182 -130H182V130H-182ZM-182 -26H182M-52 -130V130", strokeWidth: 42, small: "M4 6h2v1h-2ZM7 6h5v1h-5ZM4 8h2v2h-2ZM7 8h5v2h-5ZM4 11h2v2h-2ZM7 11h5v2h-5Z" },
  slides: { strokes: "M-182 -150H182M-150 -150V60H150V-150M-70 164L0 60L70 164", strokeWidth: 42, small: "M4 5h8v1h-8ZM5 6h1v4h4v-4h1v5h-6ZM7.2 11h1.6l1.7 2.4h-1.4l-1.1 -1.5l-1.1 1.5h-1.4Z" },
  code: { strokes: "M-58 -98L-152 0L-58 98M58 -98L152 0L58 98", small: "M6.2 5.8l.9 .9L4.9 9.5L7.1 12.3l-.9 .9L3.2 9.5ZM9.8 5.8l-.9 .9L11.1 9.5L8.9 12.3l.9 .9L12.8 9.5Z" },
  archive: { shapes: `${TEETH}${box(-68, -110, 136, 232, 48)}M-26 26V70A26 26 0 0 0 26 70V26A26 26 0 0 0 -26 26Z`, small: "M7 1h1v1h-1ZM8 2h1v1h-1ZM7 3h1v1h-1ZM8 4h1v1h-1ZM7 5h1v1h-1ZM8 6h1v1h-1ZM6 8h4v5h-4ZM7 10v2h2v-2Z" },
};

//
// Functions.
//

/** A sign, moved down, in one color. */
function mark(sign: Sign, down: number, color: string): string {
  const { strokes, strokeWidth = CELL, shapes } = sign;
  return [
    `<g transform="translate(${MIDDLE} ${SIGN_MIDDLE + down})">`,
    strokes ? `<path d="${strokes}" fill="none" stroke="${color}" stroke-width="${strokeWidth}" stroke-linecap="round" stroke-linejoin="round"/>` : "",
    shapes ? `<path d="${shapes}" fill="${color}" fill-rule="evenodd"/>` : "",
    `</g>`,
  ].join("");
}

function smallFileSvg(sign: Sign | undefined, color: string, isOnAccent: boolean): string {
  return picture([clip("in-sheet", SMALL_SHEET)], [
    // On the accent the paper is the whole sheet: the ground is its edge.
    isOnAccent ? `<path d="${SMALL_SHEET}" fill="#fcfcfd"/>` : [
      `<path d="${SMALL_SHEET}" fill="${SHADE}" fill-opacity="${EDGE}"/>`,
      `<g clip-path="url(#in-sheet)"><rect x="${LEFT}" y="${END - CELL}" width="${RIGHT - LEFT}" height="${CELL}" fill="${SHADE}" fill-opacity="0.2"/></g>`,
      `<path d="${SMALL_PAPER}" fill="#fcfcfd"/>`,
    ].join(""),
    `<path d="${SMALL_FLAP}" fill="#c6cad1"/>`,
    sign ? `<path d="${sign.small}" transform="translate(${START} ${START}) scale(${CELL})" fill="${color}"/>` : "",
  ]);
}

export function fileSvg(drawing: FileDrawing): string {
  const { kind, isSmall, isOnAccent } = drawing;
  const sign = kind && SIGNS[kind];
  const colors = (kind && SIGN_COLORS[kind]) ?? GRAY;
  if (isSmall) {
    return smallFileSvg(sign, colors.small, isOnAccent);
  }

  return picture([
    blur("ground-blur", 12, 14), blur("flap-blur", 12, 12),
    gradient("paper", START, END, [[0, "#ffffff"], [1, "#eceef1"]]),
    // From the fold's inner corner to the middle of the fold, across it.
    `<linearGradient id="flap" gradientUnits="userSpaceOnUse" x1="${RIGHT - FOLD}" x2="${RIGHT - FOLD / 2}" y1="${START + FOLD}" y2="${START + FOLD / 2}"><stop offset="0" stop-color="#ffffff"/><stop offset="1" stop-color="#d5d8dd"/></linearGradient>`,
    clip("in-sheet", SHEET),
    sign ? mask("in-sign", mark(sign, 0, "#fff")) + mask("in-wall", mark(sign, 0, "#fff") + mark(sign, WALL, "#000")) : "",
  ], [
    isOnAccent ? "" : [
      `<path d="${SHEET}" fill="#000" fill-opacity="0.34" filter="url(#ground-blur)"/>`,
      `<path d="${SHEET}" fill="${SHADE}" fill-opacity="${EDGE}" stroke="${SHADE}" stroke-opacity="${EDGE}" stroke-width="14"/>`,
    ].join(""),
    // The sheet's side is what shows under its face.
    `<g clip-path="url(#in-sheet)"><rect ${WHOLE} fill="#c9ccd2"/><path d="${SHEET}" transform="translate(0 -16)" fill="url(#paper)"/>`,
    `<path d="${FLAP}" transform="translate(-6 0)" fill="#000" fill-opacity="0.22" filter="url(#flap-blur)"/><path d="${FLAP}" fill="url(#flap)"/></g>`,
    sign ? `${mark(sign, GLINT, "#ffffff")}<rect ${WHOLE} fill="${colors.floor}" mask="url(#in-sign)"/><rect ${WHOLE} fill="${colors.wall}" mask="url(#in-wall)"/>` : "",
  ]);
}
