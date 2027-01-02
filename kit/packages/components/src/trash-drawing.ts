// The drawing of the Trash (T2884), as an SVG on the folder's grid and of its parts (folder-drawing.ts):
// a light open bin, seen from the front and a little from above, so that one looks into it. Full, white
// paper is crumpled in it and stands a little over its rim. Its wall is frosted plastic: what is behind it
// comes through a little, most down the middle, so that its sides still draw its shape; so do the paper
// in it and its own inside. It is neutral in light and in dark: what color it takes is what is behind it.
//
// Its mouth and its foot have the outline of an app's tile, lying down: the same continuous corner.
import { toHex } from "./folder-colors.ts";
import { blur, CELL, clip, corner, E, END, gradient, mask, MIDDLE, N, picture, S, START, W, WHOLE } from "./folder-drawing.ts";

//
// Types.
//

/** How much its wall lets through: as it was, slightly more, or a little more than that. */
export type TrashGlass = "solid" | "slight" | "more";

export interface TrashDrawing {
  /** Until the owner has chosen one. */
  readonly glass: TrashGlass;
  readonly isFull: boolean;
  /** For a tile up to `SMALL_TILE`: it is redrawn on whole pixels. */
  readonly isSmall: boolean;
}

type Point = readonly [x: number, y: number];

/** How much of each part of a wall is there. */
interface Wall {
  /** Down the middle of the front, and at its sides; the rest is what is behind. */
  readonly middle: number;
  readonly sides: number;
  /** The paper in it, seen through the front. */
  readonly paper: number;
  /** The shade of its floor and its back corners, seen through the front. */
  readonly hollow: number;
  /** The light that runs down its front. */
  readonly gloss: number;
  /** The front at 16. */
  readonly small: number;
}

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

/** It is lifted a point at 48 from where an app's tile ends, so that its middle is about a folder's: it
 *  is wider above than below, and looked low. */
const LIFT = CELL / 3;
/** Half the width of the rim and of the foot: the rim is 14 of the tile's 16 columns wide. */
const RIM_HALF = 7 * CELL, FOOT_HALF = 5.4 * CELL;
/** The paper is placed for a rim 13 columns wide and a bin that stands on the tile's end: it is spread
 *  and grown to fill the wider one, and lies 2.5 points at 48 lower in it. */
const SPREAD = 14 / 13, GROWTH = 1.04, SINK = (5 * CELL) / 6;
/** Half the height of the mouth and of the foot, which lie down. */
const MOUTH = 74, SOLE = 62;
/** The side below the front, the rim's own side, and how wide the rim is at its sides and its front. */
const SIDE = 26, LIP = 16, RIM = 24, RIM_FRONT = 17;
const WALLS: Readonly<Record<TrashGlass, Wall>> = {
  solid: { middle: 0.93, sides: 0.93, paper: 0.37, hollow: 0, gloss: 0, small: 1 },
  slight: { middle: 0.7, sides: 0.93, paper: 0.52, hollow: 0.09, gloss: 0.5, small: 0.8 },
  more: { middle: 0.5, sides: 0.9, paper: 0.62, hollow: 0.12, gloss: 0.6, small: 0.64 },
};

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

/** At 16, in cells from the tile's upper left corner. It is lifted by half a cell, a whole pixel at a
 *  scale of 2. The paper stands half a cell over the rim, and no lower, or it would not be read. */
const SMALL = {
  outline: "M2.5 .5H13.5Q14.5 .5 14.5 1.5V3.5L13.1 14.5Q13 15.5 12 15.5H4Q3 15.5 2.9 14.5L1.5 3.5V1.5Q1.5 .5 2.5 .5Z",
  front: "M2.1 3.5H13.9L12.5 14.5H3.5Z",
  rim: "M2.5 .5H13.5V1.5H14.5V3.5H1.5V1.5H2.5Z",
  mouth: "M2.5 1.5H13.5V2.5H2.5Z",
  paper: "M3.5 2.5V1H5V0H8V1H9V0H11V1H12.5V2.5Z",
  gaps: "M5 2H6V2.5H5ZM8 2H9V2.5H8ZM10 2H11V2.5H10Z",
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

function smallTrashSvg({ glass, isFull }: TrashDrawing): string {
  const { small } = WALLS[glass];
  const part = (d: string, fill: string) => `<path d="${d}" transform="translate(${START} ${START}) scale(${CELL})" ${fill}/>`;
  return picture([gradient("body", START, END, [[0, tone(0.97)], [1, tone(0.87)]])], [
    isFull ? part(SMALL.paper, `fill="none" stroke="${SHADE}" stroke-opacity="0.4" stroke-width="1"`) : "",
    // Round the front only, where something is to come through it.
    small < 1 ? part(SMALL.outline + SMALL.front, `fill="${tone(0.66)}" fill-rule="evenodd"`) : part(SMALL.outline, `fill="${tone(0.66)}"`),
    part(SMALL.front, `fill="url(#body)" fill-opacity="${small}"`),
    part(SMALL.rim, `fill="#ffffff"`),
    part(SMALL.mouth, `fill="${tone(0.52)}"`),
    isFull ? part(SMALL.paper, `fill="#ffffff"`) + part(SMALL.gaps, `fill="${tone(0.62)}"`) + part(SMALL.folds, `fill="${tone(0.8)}"`) : "",
  ]);
}

export function trashSvg(drawing: TrashDrawing): string {
  const { glass, isFull, isSmall } = drawing;
  const wall = WALLS[glass];
  const top = START + CELL - LIFT, foot = END - LIFT;
  if (isSmall) {
    return smallTrashSvg(drawing);
  }

  const mouth = top + MOUTH, sole = foot - SOLE;
  const bin = (base: number) => `M${MIDDLE - RIM_HALF} ${mouth}${upper(MIDDLE, mouth, RIM_HALF, MOUTH)}L${MIDDLE + FOOT_HALF} ${base}${lower(MIDDLE, base, FOOT_HALF, SOLE)}Z`;
  const whole = bin(sole), body = bin(sole - SIDE);
  const rim = loop(mouth, RIM_HALF, MOUTH), hole = [mouth + 1, RIM_HALF - RIM, MOUTH - RIM_FRONT] as const, inside = loop(...hole);
  // What is in it is seen over the back of the rim, and not through its front.
  const over = `M0 -8H1024V${hole[0]}H${MIDDLE + hole[1]}${lower(MIDDLE, ...hole)}H0Z`;

  const fit = (ball: Ball): Ball => ({ ...ball, x: MIDDLE + (ball.x - MIDDLE) * SPREAD, y: ball.y - LIFT + SINK, radius: ball.radius * GROWTH });
  const papers = isFull ? BALLS.map((ball, i) => crumpled(`paper-${i}`, fit(ball))) : [];
  const below = isFull ? BELOW.map((ball, i) => crumpled(`below-${i}`, fit(ball))) : [];

  // Seen through the front: the floor, and where the back wall turns toward the front.
  const floor = sole - SIDE - 12, back = RIM_HALF - 3 * RIM, base = FOOT_HALF - 2 * RIM;
  const hollow = wall.hollow === 0 ? "" : `<g clip-path="url(#in-body)"><path d="${loop(floor, base, SOLE - RIM_FRONT)}" fill="${SHADE}" fill-opacity="${wall.hollow}" filter="url(#soft-blur)"/>`
    + `<g filter="url(#soft-blur)" fill="none" stroke="${SHADE}" stroke-opacity="${wall.hollow * 1.6}" stroke-width="30" stroke-linecap="round"><path d="M${MIDDLE - back} ${mouth + MOUTH}L${MIDDLE - base} ${floor}M${MIDDLE + back} ${mouth + MOUTH}L${MIDDLE + base} ${floor}"/></g></g>`;
  const gloss = wall.gloss === 0 ? "" : `<g clip-path="url(#in-body)"><path d="M${MIDDLE - RIM_HALF + 2 * RIM} ${mouth + MOUTH}L${MIDDLE - FOOT_HALF + 1.6 * RIM} ${sole - SIDE}" fill="none" stroke="#ffffff" stroke-opacity="${wall.gloss}" stroke-width="46" stroke-linecap="round" filter="url(#soft-blur)"/></g>`;

  return picture([
    blur("ground-blur", 10, 12), blur("rim-blur", 20, 14), blur("paper-blur", 8, 10), blur("soft-blur", 0, 15),
    gradient("body", mouth, foot, [[0, tone(0.985)], [0.5, tone(0.965)], [1, tone(0.905)]]),
    gradient("side", foot - 2 * CELL, foot, [[0, tone(0.8)], [1, tone(0.68)]]),
    gradient("rim", top, mouth + MOUTH, [[0, tone(0.94)], [0.5, tone(0.985)], [1, "#ffffff"]]),
    gradient("inside", top, mouth + MOUTH, [[0, tone(0.76)], [1, tone(0.54)]]),
    // Round its corners the front turns away from the light.
    `<linearGradient id="turn" gradientUnits="userSpaceOnUse" x1="${MIDDLE - RIM_HALF}" x2="${MIDDLE + RIM_HALF}" y1="0" y2="0">${[[0, 0.17], [0.1, 0.07], [0.24, 0], [0.76, 0], [0.9, 0.07], [1, 0.17]].map(([offset, opacity]) => `<stop offset="${offset}" stop-color="${SHADE}" stop-opacity="${opacity}"/>`).join("")}</linearGradient>`,
    clip("in-whole", whole), clip("over-rim", over),
    // How much of the wall is there, across it.
    `<linearGradient id="across" gradientUnits="userSpaceOnUse" x1="${MIDDLE - RIM_HALF}" x2="${MIDDLE + RIM_HALF}" y1="0" y2="0">${[[0, wall.sides], [0.1, (wall.sides + wall.middle) / 2], [0.25, wall.middle], [0.75, wall.middle], [0.9, (wall.sides + wall.middle) / 2], [1, wall.sides]].map(([offset, opacity]) => `<stop offset="${offset}" stop-color="#ffffff" stop-opacity="${opacity}"/>`).join("")}</linearGradient>`,
    mask("frosted", `<rect ${WHOLE} fill="url(#across)"/>`),
    // The bin lets through what is behind it, and that is not its own shadow.
    mask("beside", `<rect ${WHOLE} fill="#fff"/><path d="${whole}" fill="#000"/>`),
    ...[...papers, ...below].map(([definitions]) => definitions), blur("below-blur", 0, 6), gradient("fade", mouth + MOUTH, foot - 2 * CELL, [[0, "#ffffff"], [0.45, "#a0a0a0"], [1, "#000000"]]), mask("fading", `<rect ${WHOLE} fill="url(#fade)"/>`), clip("in-body", body),
  ], [
    `<g mask="url(#beside)"><path d="${whole}" fill="#000" fill-opacity="0.34" filter="url(#ground-blur)"/><path d="${whole}" fill="none" stroke="${SHADE}" stroke-opacity="${EDGE}" stroke-width="13"/></g>`,
    `<g mask="url(#frosted)"><path d="${whole}" fill="url(#side)"/><path d="${body}" fill="url(#body)"/></g>`,
    hollow,
    below.length > 0 ? `<g clip-path="url(#in-body)"><g mask="url(#fading)" opacity="${wall.paper}"><g filter="url(#below-blur)">${[...below, ...papers.slice(1)].map(([, part]) => part).join("")}</g></g></g>` : "",
    `<g clip-path="url(#in-whole)"><rect ${WHOLE} fill="url(#turn)"/><path d="${rim}" fill="${SHADE}" fill-opacity="0.3" filter="url(#rim-blur)"/></g>`,
    gloss,
    `<path d="${rim}" transform="translate(0 ${LIP})" fill="${tone(0.79)}"/><path d="${rim}" fill="url(#rim)"/><path d="${inside}" fill="url(#inside)"/>`,
    papers.length > 0 ? `<g clip-path="url(#over-rim)">${papers.map(([, part]) => part).join("")}</g>` : "",
  ]);
}
