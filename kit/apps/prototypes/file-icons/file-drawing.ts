// Draws a file's icon (T1128) as an SVG: a sheet of paper on the folder's grid (T1907), with one quiet
// sign for its kind. A cell of the grid is a pixel at 16, where the signs are redrawn on whole pixels.
// The picture is 1.25 times its tile, as the folder's is, and the same in light, in dark and on the accent.
import { folderColors } from "../../../packages/components/src/folder-colors.ts";

//
// Types.
//

export type FileKind = "plain" | "text" | "pdf" | "image" | "video" | "audio" | "sheet" | "slides" | "code" | "archive";

/** What colors a sign: the paper's own gray, the folder's accent, or a hue for each kind. */
export type SignLook = "gray" | "accent" | "hue";

export interface FileDrawing {
  readonly kind: FileKind;
  readonly look: SignLook;
  readonly accent: string;
  /** For a list's row, at 16. */
  readonly isSmall?: boolean;
}

interface SignColors {
  readonly floor: string;
  readonly wall: string;
  /** At 16, where a sign has no wall. */
  readonly deep: string;
}

/** Strokes a cell wide, and filled shapes, about the sign's middle. */
interface Sign {
  readonly lines?: string;
  readonly shapes?: string;
}

//
// Constants.
//

/** A sixteenth of the tile. */
const CELL = 52;
/** The sheet: 12 cells wide and 16 high, its fold 4 cells. */
const LEFT = 200, RIGHT = 824, TOP = 96, FOOT = 928, FOLD = 4 * CELL;
const MIDDLE_X = 512, MIDDLE_Y = 566;

const box = (x: number, y: number, w: number, h: number, r: number) =>
  `M${x + r} ${y}h${w - 2 * r}a${r} ${r} 0 0 1 ${r} ${r}v${h - 2 * r}a${r} ${r} 0 0 1 ${-r} ${r}h${2 * r - w}a${r} ${r} 0 0 1 ${-r} ${-r}v${2 * r - h}a${r} ${r} 0 0 1 ${r} ${-r}Z`;
const dot = (x: number, y: number, r: number) => `M${x - r} ${y}a${r} ${r} 0 1 0 ${2 * r} 0a${r} ${r} 0 1 0 ${-2 * r} 0Z`;

/** The zip's teeth, from the sheet's top edge, and its pull. */
const TEETH = [0, 1, 2, 3, 4, 5].map(i => box(i % 2 ? 0 : -CELL, TOP - MIDDLE_Y + CELL * (i + 0.5), CELL, CELL, 8)).join("");

const SIGNS: Record<FileKind, Sign> = {
  plain: {},
  text: { lines: "M-156 -130H156M-156 -26H156M-156 78H156M-156 182H26" },
  pdf: { lines: "M-190 84V-84H-150A46 46 0 0 1 -150 8H-190M-44 -84V84H-14A84 84 0 0 0 -14 -84ZM122 84V-84H196M122 0H180" },
  image: { shapes: `${dot(96, -104, 50)}M-196 132L-74 -52Q-52 -84 -30 -52L36 44L68 4Q90 -22 112 4L196 132Q200 156 172 156H-172Q-200 156 -196 132Z` },
  video: { shapes: "M-104 -136Q-104 -176 -68 -156L150 -26Q180 -4 150 18L-68 150Q-104 170 -104 130Z" },
  audio: { lines: "M-70 118V-110L134 -152V78", shapes: `${dot(-114, 118, 66)}${dot(90, 78, 66)}` },
  sheet: { lines: "M-182 -130H182V130H-182ZM-182 -26H182M-52 -130V130" },
  slides: { lines: "M-182 -150H182M-150 -150V60H150V-150M-70 164L0 60L70 164" },
  code: { lines: "M-58 -98L-152 0L-58 98M58 -98L152 0L58 98" },
  archive: { shapes: `${TEETH}${box(-68, -110, 136, 232, 48)}M-26 26V70A26 26 0 0 0 26 70V26A26 26 0 0 0 -26 26Z` },
};

/** The same at 16, in cells from the tile's top left pixel; the sheet is columns 2 to 13. */
const SMALL_SIGNS: Record<FileKind, string> = {
  plain: "",
  text: "M4 6h8v1h-8ZM4 8h8v1h-8ZM4 10h8v1h-8ZM4 12h5v1h-5Z",
  pdf: "M3 8h10v3h-10Z",
  image: "M10 6h2v2h-2ZM4 13V11.4L6.5 8L9 11L10 10L12 12V13Z",
  video: "M5.5 5.6L12 9.5L5.5 13.4Z",
  audio: "M6 5h6v2h-5v6h-3v-2h2ZM11 6h1v6h-3v-2h2Z",
  sheet: "M4 6h2v1h-2ZM7 6h5v1h-5ZM4 8h2v2h-2ZM7 8h5v2h-5ZM4 11h2v2h-2ZM7 11h5v2h-5Z",
  slides: "M4 5h8v1h-8ZM5 6h1v4h4v-4h1v5h-6ZM7.2 11h1.6l1.7 2.4h-1.4l-1.1 -1.5l-1.1 1.5h-1.4Z",
  code: "M6.2 5.8l.9 .9L4.9 9.5L7.1 12.3l-.9 .9L3.2 9.5ZM9.8 5.8l-.9 .9L11.1 9.5L8.9 12.3l.9 .9L12.8 9.5Z",
  archive: "M7 1h1v1h-1ZM8 2h1v1h-1ZM7 3h1v1h-1ZM8 4h1v1h-1ZM7 5h1v1h-1ZM8 6h1v1h-1ZM6 8h4v5h-4ZM7 10v2h2v-2Z",
};

const GRAY: SignColors = { floor: "#a0a5ac", wall: "#73787f", deep: "#70757c" };

/** One lightness for all, a hue for each. */
const HUES: Partial<Record<FileKind, SignColors>> = {
  pdf: { floor: "#eb8278", wall: "#b8554c", deep: "#b45249" },
  image: { floor: "#70abdc", wall: "#437dac", deep: "#407aa8" },
  video: { floor: "#ae97d8", wall: "#806aa7", deep: "#7d67a4" },
  audio: { floor: "#df879b", wall: "#ac5a6f", deep: "#a9576c" },
  sheet: { floor: "#79b58d", wall: "#4b8661", deep: "#48835e" },
  slides: { floor: "#d59466", wall: "#a46639", deep: "#a16336" },
  code: { floor: "#7daeba", wall: "#50808c", deep: "#4d7d89" },
  archive: { floor: "#b9a07e", wall: "#8b7353", deep: "#887050" },
};

//
// Functions.
//

function signColors({ kind, look, accent }: FileDrawing): SignColors {
  if (look === "accent") {
    const { floorFoot, wall, side } = folderColors(accent);
    return { floor: floorFoot, wall, deep: side };
  }
  return (look === "hue" ? HUES[kind] : undefined) ?? GRAY;
}

const SHEET = `M${LEFT} ${TOP + 72}C${LEFT} ${TOP + 26} ${LEFT + 26} ${TOP} ${LEFT + 72} ${TOP}H${RIGHT - FOLD - 24}Q${RIGHT - FOLD} ${TOP} ${RIGHT - FOLD + 18} ${TOP + 18}L${RIGHT - 18} ${TOP + FOLD - 18}Q${RIGHT} ${TOP + FOLD} ${RIGHT} ${TOP + FOLD + 24}V${FOOT - 72}C${RIGHT} ${FOOT - 26} ${RIGHT - 26} ${FOOT} ${RIGHT - 72} ${FOOT}H${LEFT + 72}C${LEFT + 26} ${FOOT} ${LEFT} ${FOOT - 26} ${LEFT} ${FOOT - 72}Z`;
const FLAP = `M${RIGHT - FOLD - 4} ${TOP + 6}V${TOP + FOLD - 48}Q${RIGHT - FOLD - 4} ${TOP + FOLD + 4} ${RIGHT - FOLD + 48} ${TOP + FOLD + 4}H${RIGHT - 6}Z`;

export function fileSvg(drawing: FileDrawing): string {
  const { kind, isSmall = false } = drawing;
  const c = signColors(drawing);
  const whole = `x="-8" y="-8" width="1040" height="1040"`;
  const head = `<svg xmlns="http://www.w3.org/2000/svg" width="1040" height="1040" viewBox="-8 -8 1040 1040">`;

  if (isSmall) {
    // The edge is a shade and not a color, so that it is as soft on white, on dark and on the accent.
    const R = RIGHT, L = LEFT, slope = R - FOLD;
    const outer = `M${L + CELL} ${TOP}H${slope}L${R} ${TOP + FOLD}V${FOOT - CELL}Q${R} ${FOOT} ${R - CELL} ${FOOT}H${L + CELL}Q${L} ${FOOT} ${L} ${FOOT - CELL}V${TOP + CELL}Q${L} ${TOP} ${L + CELL} ${TOP}Z`;
    const inner = `M${L + CELL} ${TOP + CELL}H${slope}L${R - CELL} ${TOP + FOLD}V${FOOT - CELL}H${L + CELL}Z`;
    const flap = `M${slope - CELL} ${TOP + CELL}H${slope}L${R - CELL} ${TOP + FOLD}V${TOP + FOLD + CELL}H${slope - CELL}Z`;
    return `${head}<defs><clipPath id="in"><path d="${outer}"/></clipPath></defs><path d="${outer}" fill="#1c2430" fill-opacity="0.34"/><g clip-path="url(#in)"><rect x="${L}" y="${FOOT - CELL}" width="${R - L}" height="${CELL}" fill="#1c2430" fill-opacity="0.2"/></g><path d="${inner}" fill="#fcfcfd"/><path d="${flap}" fill="#c6cad1"/><path d="${SMALL_SIGNS[kind]}" transform="translate(96 96) scale(${CELL})" fill="${c.deep}"/></svg>`;
  }

  const sign = SIGNS[kind];
  const mark = (dy: number, color: string) =>
    `<g transform="translate(${MIDDLE_X} ${MIDDLE_Y + dy})">${sign.lines ? `<path d="${sign.lines}" fill="none" stroke="${color}" stroke-width="${kind === "pdf" || kind === "sheet" || kind === "slides" ? 42 : 52}" stroke-linecap="round" stroke-linejoin="round"/>` : ""}${sign.shapes ? `<path d="${sign.shapes}" fill="${color}" fill-rule="evenodd"/>` : ""}</g>`;
  const mask = (id: string, inner: string) => `<mask id="${id}" maskUnits="userSpaceOnUse" maskContentUnits="userSpaceOnUse" ${whole}>${inner}</mask>`;
  return [
    head, `<defs>`,
    `<filter id="ground" filterUnits="userSpaceOnUse" x="32" y="32" width="960" height="980"><feGaussianBlur stdDeviation="14"/><feOffset dx="0" dy="12"/></filter>`,
    `<filter id="fold" filterUnits="userSpaceOnUse" x="32" y="32" width="960" height="980"><feGaussianBlur stdDeviation="12"/><feOffset dx="-6" dy="12"/></filter>`,
    `<linearGradient id="paper" gradientUnits="userSpaceOnUse" x1="512" x2="512" y1="${TOP}" y2="${FOOT}"><stop offset="0" stop-color="#ffffff"/><stop offset="1" stop-color="#eceef1"/></linearGradient>`,
    `<linearGradient id="flap" gradientUnits="userSpaceOnUse" x1="${RIGHT - FOLD}" x2="${RIGHT - FOLD / 2}" y1="${TOP + FOLD}" y2="${TOP + FOLD / 2}"><stop offset="0" stop-color="#ffffff"/><stop offset="1" stop-color="#d5d8dd"/></linearGradient>`,
    `<clipPath id="in"><path d="${SHEET}"/></clipPath>`,
    kind === "plain" ? "" : mask("m", mark(0, "#fff")) + mask("w", mark(0, "#fff") + mark(13, "#000")),
    `</defs>`,
    `<path d="${SHEET}" fill="#000" fill-opacity="0.34" filter="url(#ground)"/>`,
    `<path d="${SHEET}" fill="#1c2430" fill-opacity="0.34" stroke="#1c2430" stroke-opacity="0.34" stroke-width="14"/>`,
    `<g clip-path="url(#in)"><rect ${whole} fill="#c9ccd2"/><path d="${SHEET}" transform="translate(0 -16)" fill="url(#paper)"/>`,
    `<path d="${FLAP}" fill="#000" fill-opacity="0.22" filter="url(#fold)"/><path d="${FLAP}" fill="url(#flap)"/></g>`,
    kind === "plain" ? "" : `${mark(6, "#ffffff")}<rect ${whole} fill="${c.floor}" mask="url(#m)"/><rect ${whole} fill="${c.wall}" mask="url(#w)"/>`,
    `</svg>`,
  ].join("");
}
