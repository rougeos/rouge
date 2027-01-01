// The drawing of the Trash (T2884), as an SVG on the folder's grid and of its parts (folder-drawing.ts):
// a light open bin, seen from the front and a little from above, so that one looks into it. Full, white
// paper is crumpled in it and stands a little over its rim. It is neutral in light and in dark, and lets
// a little of what is behind it through.
//
// Its mouth and its foot have the outline of an app's tile, lying down: the same continuous corner.
import { toHex } from "./folder-colors.ts";
import { blur, CELL, clip, corner, E, END, GLINT, gradient, mask, MIDDLE, N, picture, S, START, W, WALL, WHOLE } from "./folder-drawing.ts";

//
// Types.
//

/** Until the owner has chosen: frosted, so that the paper in it shows through softly, or solid with three
 *  grooves pressed into it, as a folder's sign is. */
export type TrashFront = "frosted" | "grooved";

export interface TrashDrawing {
  readonly front: TrashFront;
  readonly isFull: boolean;
  /** A file is held over it: its mouth is wider. */
  readonly isOpen: boolean;
  /** For a tile up to `SMALL_TILE`: it is redrawn on whole pixels. */
  readonly isSmall: boolean;
}

type Point = readonly [x: number, y: number];

/** A crease in paper: where it runs, how far its shade reaches to its right as one goes along it (to its
 *  left where that is negative), and how deep the shade is. */
type Crease = readonly [from: Point, to: Point, reach: number, depth: number];

/** Where a ball of paper lies, how large it is, and how it is turned. */
interface Ball {
  readonly x: number;
  readonly y: number;
  readonly radius: number;
  readonly turn: number;
  readonly isMirrored?: boolean;
}

//
// Constants.
//

/** The rim is 13 of the tile's 16 columns wide and the foot 10; it stands where an app's tile ends. */
const TOP = START + CELL, FOOT = END;
const RIM_HALF = 6.5 * CELL, FOOT_HALF = 5 * CELL;
/** Half the height of the mouth and of the foot, which lie down. */
const MOUTH = 74, OPEN_MOUTH = 98, SOLE = 62;
/** The side below the front, the rim's own side, and how wide the rim is at its sides and its front. */
const SIDE = 26, LIP = 16, RIM = 24, RIM_FRONT = 17;
/** How much of it is there: the rest is what is behind it. */
const BODY = 0.93;

/** A shade and no color, as on a file's sheet: as soft on light as on dark. */
const SHADE = "#1c2430", EDGE = 0.21;

/** Crumpled paper, about its own middle with a radius of 100. */
const OUTLINE: readonly Point[] = [[-98, 14], [-90, -36], [-60, -54], [-44, -84], [-2, -82], [32, -98], [66, -74], [76, -40], [98, -8], [90, 46], [48, 90], [-50, 92], [-90, 58]];
const CREASES: readonly Crease[] = [
  [[-60, -54], [-22, -28], -40, 0.21],
  [[-22, -28], [16, 14], 52, 0.28],
  [[76, -40], [36, -30], 50, 0.25],
  [[32, -98], [36, -30], -34, 0.16],
  [[36, -30], [16, 14], 30, 0.18],
  [[16, 14], [-54, 24], -56, 0.3],
  [[36, -30], [64, 26], -46, 0.25],
  [[16, 14], [24, 84], -46, 0.25],
  [[-90, -36], [-54, 24], 34, 0.15],
];

/** Back to front. */
const BALLS: readonly Ball[] = [
  { x: 588, y: 192, radius: 134, turn: 74 },
  { x: 372, y: 228, radius: 152, turn: -14 },
  { x: 704, y: 262, radius: 122, turn: 22, isMirrored: true },
];

/** Further down, where they are seen only through the front: larger, so that few shapes are made out. */
const BELOW: readonly Ball[] = [
  { x: 470, y: 560, radius: 236, turn: 38, isMirrored: true },
  { x: 690, y: 470, radius: 190, turn: -32 },
];

/** At 16, in cells from the tile's upper left corner. */
const SMALL = {
  outline: "M3 1H13Q14 1 14 2V4L12.6 15Q12.5 16 11.5 16H4.5Q3.5 16 3.4 15L2 4V2Q2 1 3 1Z",
  front: "M2.6 4H13.4L12 15H4Z",
  rim: "M3 1H13V2H14V4H2V2H3Z",
  mouth: "M3 2H13V3H3Z",
  grooves: "M6 6H7V13H6ZM9 6H10V13H9Z",
  paper: "M4 3V1H5V0H8V1H9V0H11V1H12V3Z",
  gaps: "M5 2H6V3H5ZM8 2H9V3H8ZM10 2H11V3H10Z",
  folds: "M7 1H8V2H7ZM10 1H11V2H10Z",
};

//
// Functions.
//

/** A neutral a little toward blue, as a file's paper is, and more so the darker it is. */
const tone = (lightness: number) => toHex([lightness, 0.003 + (1 - lightness) * 0.022, 258]);

/** The two halves of a loop that lies down, `a` to each side of (x, y) and `b` up and down: from its left
 *  end over the top, and from its right end back. */
const upper = (x: number, y: number, a: number, b: number) => `${corner(x - a, y - b, a, S, E, b)}${corner(x + a, y - b, a, W, S, b)}`;
const lower = (x: number, y: number, a: number, b: number) => `${corner(x + a, y + b, a, N, W, b)}${corner(x - a, y + b, a, E, N, b)}`;
const loop = (y: number, a: number, b: number) => `M${MIDDLE - a} ${y}${upper(MIDDLE, y, a, b)}${lower(MIDDLE, y, a, b)}Z`;

const put = ([x, y]: Point) => `${Math.round(x)} ${Math.round(y)}`;

/** A ball of paper: white, lit from above, with a soft shade on one side of each crease. */
function crumpled(id: string, { x, y, radius, turn, isMirrored }: Ball): readonly [definitions: string, part: string] {
  const cos = (radius / 100) * Math.cos((turn * Math.PI) / 180), sin = (radius / 100) * Math.sin((turn * Math.PI) / 180), flip = isMirrored ? -1 : 1;
  const at = ([a, b]: Point): Point => [x + flip * a * cos - b * sin, y + flip * a * sin + b * cos];
  const edge = `M${OUTLINE.map(point => put(at(point))).join("L")}Z`;

  const creases = CREASES.map(([from, to, reach, depth], i) => {
    const p = at(from), q = at(to), share = (reach * radius * flip) / 100 / Math.hypot(q[0] - p[0], q[1] - p[1]);
    const across = ([a, b]: Point, by: number): Point => [a - (q[1] - p[1]) * share * by, b + (q[0] - p[0]) * share * by];
    const middle: Point = [(p[0] + q[0]) / 2, (p[1] + q[1]) / 2], [x2, y2] = across(middle, 1);
    return [
      `<linearGradient id="${id}-${i}" gradientUnits="userSpaceOnUse" x1="${Math.round(middle[0])}" y1="${Math.round(middle[1])}" x2="${Math.round(x2)}" y2="${Math.round(y2)}"><stop offset="0" stop-color="#47505e" stop-opacity="${depth}"/><stop offset="1" stop-color="#47505e" stop-opacity="0"/></linearGradient>`,
      `<path d="M${[p, q, across(q, 1), across(p, 1)].map(put).join("L")}Z" fill="url(#${id}-${i})"/>`,
    ] as const;
  });

  return [
    clip(`${id}-in`, edge)
    + `<linearGradient id="${id}" gradientUnits="userSpaceOnUse" x1="${x}" x2="${x}" y1="${y - radius}" y2="${y + radius * 0.5}"><stop offset="0" stop-color="#ffffff"/><stop offset="0.5" stop-color="${tone(0.97)}"/><stop offset="1" stop-color="${tone(0.86)}"/></linearGradient>${creases.map(([definition]) => definition).join("")}`,
    `<path d="${edge}" fill="${SHADE}" fill-opacity="0.42" filter="url(#paper-blur)"/>`
    + `<path d="${edge}" fill="none" stroke="${SHADE}" stroke-opacity="${EDGE}" stroke-width="12" stroke-linejoin="round"/>`
    + `<path d="${edge}" fill="url(#${id})" stroke="url(#${id})" stroke-width="2" stroke-linejoin="round"/><g clip-path="url(#${id}-in)">${creases.map(([, part]) => part).join("")}</g>`,
  ];
}

function smallTrashSvg({ front, isFull, isOpen }: TrashDrawing): string {
  const part = (d: string, fill: string) => `<path d="${d}" transform="translate(${START} ${START}) scale(${CELL})" ${fill}/>`;
  return picture([gradient("body", START, END, [[0, tone(0.97)], [1, tone(0.87)]])], [
    isFull ? part(SMALL.paper, `fill="none" stroke="${SHADE}" stroke-opacity="0.4" stroke-width="1"`) : "",
    part(SMALL.outline, `fill="${tone(0.66)}"`),
    part(SMALL.front, `fill="url(#body)"`),
    front === "grooved" ? part(SMALL.grooves, `fill="${tone(0.72)}"`) : "",
    part(SMALL.rim, `fill="#ffffff"`),
    part(SMALL.mouth, `fill="${tone(isOpen ? 0.4 : 0.52)}"`),
    isFull ? part(SMALL.paper, `fill="#ffffff"`) + part(SMALL.gaps, `fill="${tone(0.62)}"`) + part(SMALL.folds, `fill="${tone(0.8)}"`) : "",
  ]);
}

export function trashSvg(drawing: TrashDrawing): string {
  const { front, isFull, isOpen, isSmall } = drawing;
  if (isSmall) {
    return smallTrashSvg(drawing);
  }

  const depth = isOpen ? OPEN_MOUTH : MOUTH, mouth = TOP + depth, sole = FOOT - SOLE;
  const bin = (foot: number) => `M${MIDDLE - RIM_HALF} ${mouth}${upper(MIDDLE, mouth, RIM_HALF, depth)}L${MIDDLE + FOOT_HALF} ${foot}${lower(MIDDLE, foot, FOOT_HALF, SOLE)}Z`;
  const whole = bin(sole), body = bin(sole - SIDE);
  const rim = loop(mouth, RIM_HALF, depth), hole = [mouth + 1, RIM_HALF - RIM, depth - RIM_FRONT] as const, inside = loop(...hole);
  // What is in it is seen over the back of the rim, and not through its front.
  const over = `M0 -8H1024V${hole[0]}H${MIDDLE + hole[1]}${lower(MIDDLE, ...hole)}H0Z`;

  // The grooves run as the front does: nearer to one another at its foot, and the middle one lower.
  const grooves = (down: number, color: string) =>
    `<path d="${[-1, 0, 1].map(i => `M${MIDDLE + i * 2.3 * CELL} ${404 - Math.abs(i) * 8 + down}L${MIDDLE + i * 1.86 * CELL} ${764 - Math.abs(i) * 6 + down}`).join("")}" fill="none" stroke="${color}" stroke-width="46" stroke-linecap="round"/>`;
  const isGrooved = front === "grooved";
  const papers = isFull ? BALLS.map((ball, i) => crumpled(`paper-${i}`, ball)) : [];
  const below = isFull && !isGrooved ? BELOW.map((ball, i) => crumpled(`below-${i}`, ball)) : [];

  return picture([
    blur("ground-blur", 10, 12), blur("rim-blur", 20, 14), blur("paper-blur", 8, 10),
    gradient("body", mouth, FOOT, [[0, tone(0.985)], [0.5, tone(0.965)], [1, tone(0.905)]]),
    gradient("side", FOOT - 2 * CELL, FOOT, [[0, tone(0.8)], [1, tone(0.68)]]),
    gradient("rim", TOP, mouth + depth, [[0, tone(0.94)], [0.5, tone(0.985)], [1, "#ffffff"]]),
    gradient("inside", TOP, mouth + depth, [[0, tone(0.76)], [1, tone(0.54)]]),
    // Round its corners the front turns away from the light.
    `<linearGradient id="turn" gradientUnits="userSpaceOnUse" x1="${MIDDLE - RIM_HALF}" x2="${MIDDLE + RIM_HALF}" y1="0" y2="0">${[[0, 0.17], [0.1, 0.07], [0.24, 0], [0.76, 0], [0.9, 0.07], [1, 0.17]].map(([offset, opacity]) => `<stop offset="${offset}" stop-color="${SHADE}" stop-opacity="${opacity}"/>`).join("")}</linearGradient>`,
    clip("in-whole", whole), clip("over-rim", over),
    // The bin lets through what is behind it, and that is not its own shadow.
    mask("beside", `<rect ${WHOLE} fill="#fff"/><path d="${whole}" fill="#000"/>`),
    isGrooved ? mask("in-grooves", grooves(0, "#fff")) + mask("in-walls", grooves(0, "#fff") + grooves(WALL, "#000")) + gradient("floor", 380, 790, [[0, tone(0.8)], [1, tone(0.835)]]) : "",
    ...[...papers, ...below].map(([definitions]) => definitions), blur("below-blur", 0, 6), gradient("fade", mouth + depth, FOOT - 2 * CELL, [[0, "#ffffff"], [0.45, "#a0a0a0"], [1, "#000000"]]), mask("fading", `<rect ${WHOLE} fill="url(#fade)"/>`), clip("in-body", body),
  ], [
    `<g mask="url(#beside)"><path d="${whole}" fill="#000" fill-opacity="0.34" filter="url(#ground-blur)"/><path d="${whole}" fill="none" stroke="${SHADE}" stroke-opacity="${EDGE}" stroke-width="13"/></g>`,
    `<g opacity="${BODY}"><path d="${whole}" fill="url(#side)"/><path d="${body}" fill="url(#body)"/>`,
    below.length > 0 ? `<g clip-path="url(#in-body)"><g mask="url(#fading)" opacity="0.4"><g filter="url(#below-blur)">${[...below, ...papers.slice(1)].map(([, part]) => part).join("")}</g></g></g>` : "",
    isGrooved ? `${grooves(GLINT, "#ffffff")}<rect ${WHOLE} fill="url(#floor)" mask="url(#in-grooves)"/><rect ${WHOLE} fill="${tone(0.67)}" mask="url(#in-walls)"/>` : "",
    `<g clip-path="url(#in-whole)"><rect ${WHOLE} fill="url(#turn)"/><path d="${rim}" fill="${SHADE}" fill-opacity="0.3" filter="url(#rim-blur)"/></g></g>`,
    `<path d="${rim}" transform="translate(0 ${LIP})" fill="${tone(0.79)}"/><path d="${rim}" fill="url(#rim)"/><path d="${inside}" fill="url(#inside)"/>`,
    papers.length > 0 ? `<g clip-path="url(#over-rim)">${papers.map(([, part]) => part).join("")}</g>` : "",
  ]);
}
