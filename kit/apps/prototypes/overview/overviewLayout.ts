// Where each window is drawn in the overview (T801), in three layouts:
//
// - `places`: every app has a place on the screen, a plate with its windows. A desktop at a time.
// - `columns`: every app is a column that stands on the dock's edge, every desktop is a row across.
//   All desktops at once.
// - `anew`: for comparison. Laid out from the windows' sizes and positions each time, as large as they
//   fit, with no memory of the last time: what macOS and GNOME do, as they are seen from outside.
import type { AppId } from "../dock/dock-apps.ts";
import { AREA_H, BAR_H, METRICS, SCREEN_H, SCREEN_W } from "../dock/dock-geometry.ts";
import { cellOf, gridAt, stepFor, type Grid } from "./seats.ts";
import { APP_STEPS, COLUMN_STEPS, PLACE_STEPS, TALL_STEPS, appStep, highest, openApps, roomOf, takenSeats, type OpenWindow, type Rect, type World } from "./world.ts";

//
// Types.
//

export type LayoutId = "places" | "columns" | "anew";

export interface Group {
  readonly app: AppId;
  readonly rect: Rect;
}

export interface Placed {
  /** Each window's picture. A window that is not here is not in sight. */
  readonly pictures: Readonly<Record<string, Rect>>;
  /** Each picture's title, under it: as wide as there is room, which is often wider than the picture. */
  readonly titles: Readonly<Record<string, Rect>>;
  /** Each app's plate, or the foot of its column. */
  readonly groups: readonly Group[];
  /** Each desktop's row, top to bottom. */
  readonly rows: readonly Rect[];
  /** Each desktop's small picture above the windows. */
  readonly strip: readonly Rect[];
}

//
// Constants.
//

const EDGE = 40, GAP = 16;
/** A plate's name line, and the air around its windows. */
export const HEAD = 34;
const INSET = 14;
/** Under each picture, its title. */
const TITLE = 24;
/** The title's own line, at the end of that room. */
const TITLE_LINE = 18;
/** No picture is larger than this share of its window. */
const LARGEST = 0.7;

const DOCK_TOP = SCREEN_H - METRICS.regular.edge - METRICS.regular.tile - 2 * METRICS.regular.inset;
const TOP = BAR_H + 14, BOTTOM = DOCK_TOP - 14;
const STRIP_W = 118, STRIP_H = Math.round(STRIP_W * AREA_H / SCREEN_W);
/** Under the strip and its names. */
const UNDER_STRIP = TOP + STRIP_H + 22 + 14;
/** The foot of a column: its app's icon and name. */
export const FOOT = 36;
/** A row's name. */
export const ROW_HEAD = 24;
/** The least height that a column gives a window before it takes a second one beside it. */
const COLUMN_CELL = 150;

//
// Functions.
//

/** `size` as large as it fits in the middle of `room`, with its title under it. */
function fitted(size: readonly [number, number], room: Rect): Rect {
  const [w, h] = size;
  const scale = Math.min(LARGEST, room[2] / w, (room[3] - TITLE) / h);
  return [room[0] + (room[2] - w * scale) / 2, room[1] + (room[3] - TITLE - h * scale) / 2, w * scale, h * scale];
}

/** A picture's title, in the middle under it and as wide as `width`. */
const titled = (picture: Rect, width: number): Rect => [picture[0] + (picture[2] - width) / 2, picture[1] + picture[3] + TITLE - TITLE_LINE, width, TITLE_LINE];

/** One cell of a grid that fills `room`. */
function cellIn(room: Rect, grid: Grid, cell: readonly [number, number], gap: number): Rect {
  const w = (room[2] - (grid[0] - 1) * gap) / grid[0], h = (room[3] - (grid[1] - 1) * gap) / grid[1];
  return [room[0] + cell[0] * (w + gap), room[1] + cell[1] * (h + gap), w, h];
}

const sizeOf = (w: OpenWindow) => [w.rect[2], w.rect[3]] as const;

function stripOf(world: World): readonly Rect[] {
  const across = world.desktops * STRIP_W + (world.desktops - 1) * GAP;
  return Array.from({ length: world.desktops }, (_, i) => [(SCREEN_W - across) / 2 + i * (STRIP_W + GAP), TOP, STRIP_W, STRIP_H] as const);
}

function places(world: World): Placed {
  const room: Rect = [EDGE, UNDER_STRIP, SCREEN_W - 2 * EDGE, BOTTOM - UNDER_STRIP];
  const grid = gridAt(APP_STEPS, appStep(world, "places"));
  const pictures: Record<string, Rect> = {}, titles: Record<string, Rect> = {};
  const groups: Group[] = [];
  for (const [app, seat] of Object.entries(takenSeats(world, "places")) as [AppId, number][]) {
    const own = roomOf(app, world.desktop);
    const slots = world.slots[own] ?? {};
    const windows = world.windows.filter(w => w.app === app && w.desktop === world.desktop);
    if (windows.length === 0) {
      continue;
    }
    const one = cellIn(room, grid, cellOf(APP_STEPS, seat), GAP);
    const isTall = world.tall.includes(own);
    const plate: Rect = isTall ? [one[0], one[1], one[2], 2 * one[3] + GAP] : one;
    groups.push({ app, rect: plate });
    const inside: Rect = [plate[0] + INSET, plate[1] + HEAD, plate[2] - 2 * INSET, plate[3] - HEAD - 6];
    const steps = isTall ? TALL_STEPS : PLACE_STEPS;
    const inner = gridAt(steps, stepFor(steps, highest(world, own)));
    for (const w of windows) {
      const cell = cellIn(inside, inner, cellOf(steps, slots[w.id]!), 10);
      pictures[w.id] = fitted(sizeOf(w), cell);
      titles[w.id] = titled(pictures[w.id]!, cell[2]);
    }
  }
  return { pictures, titles, groups, rows: [], strip: stripOf(world) };
}

/** A column gives a window a cell of its own height or more, then takes a second one beside it. */
function columnSteps(height: number): readonly Grid[] {
  const down = Math.max(1, Math.floor(height / COLUMN_CELL));
  return down === 1 ? [[1, 1], [1, 2], [2, 2], [2, 3], [3, 3]] : [[1, down], [2, down], [2, down + 1], [3, down + 1]];
}

function columns(world: World): Placed {
  const across = gridAt(COLUMN_STEPS, appStep(world, "columns"))[0];
  const height = (BOTTOM - FOOT - TOP - (world.desktops - 1) * 10) / world.desktops;
  const rows = Array.from({ length: world.desktops }, (_, i) => [EDGE - 16, TOP + i * (height + 10), SCREEN_W - 2 * (EDGE - 16), height] as const);
  const seats = takenSeats(world, "columns");
  const columnOf = (app: string, top: number, h: number) => cellIn([EDGE, top, SCREEN_W - 2 * EDGE, h], [across, 1], [seats[app]!, 0], GAP);
  const pictures: Record<string, Rect> = {}, titles: Record<string, Rect> = {};
  for (const w of world.windows) {
    const row = rows[w.desktop]!;
    const inside = columnOf(w.app, row[1] + ROW_HEAD, row[3] - ROW_HEAD - 6);
    const steps = columnSteps(inside[3]);
    const room = roomOf(w.app, w.desktop);
    const grid = gridAt(steps, stepFor(steps, highest(world, room)));
    const [column, up] = cellOf(steps, world.slots[room]![w.id]!);
    // From the foot up: a column grows as a pile does.
    const cell = cellIn(inside, grid, [column, grid[1] - 1 - up], 8);
    pictures[w.id] = fitted(sizeOf(w), cell);
    titles[w.id] = titled(pictures[w.id]!, cell[2]);
  }
  return { pictures, titles, groups: openApps(world).map(app => ({ app, rect: columnOf(app, BOTTOM - FOOT + 4, FOOT - 4) })), rows, strip: [] };
}

function anew(world: World): Placed {
  const windows = world.windows.filter(w => w.desktop === world.desktop);
  const room: Rect = [EDGE, UNDER_STRIP, SCREEN_W - 2 * EDGE, BOTTOM - UNDER_STRIP];
  const gap = 24;
  const middle = (w: OpenWindow, axis: 0 | 1) => w.rect[axis] + w.rect[axis + 2]! / 2;
  // From the top of the screen down, cut into rows of about the same width; each row from start to end.
  const down = [...windows].sort((a, b) => middle(a, 1) - middle(b, 1));
  const total = down.reduce((sum, w) => sum + w.rect[2], 0);
  let best: { readonly scale: number; readonly rows: OpenWindow[][] } = { scale: 0, rows: [] };
  for (let count = 1; count <= windows.length; count++) {
    const rows: OpenWindow[][] = Array.from({ length: count }, () => []);
    let before = 0;
    for (const w of down) {
      rows[Math.min(count - 1, Math.floor(((before + w.rect[2] / 2) / total) * count))]!.push(w);
      before += w.rect[2];
    }
    const filled = rows.filter(row => row.length > 0).map(row => row.sort((a, b) => middle(a, 0) - middle(b, 0)));
    const widest = Math.min(...filled.map(row => (room[2] - (row.length - 1) * gap) / row.reduce((sum, w) => sum + w.rect[2], 0)));
    const highestRows = filled.reduce((sum, row) => sum + Math.max(...row.map(w => w.rect[3])), 0);
    const scale = Math.min(LARGEST, widest, (room[3] - filled.length * (TITLE + 8)) / highestRows);
    if (scale > best.scale) {
      best = { scale, rows: filled };
    }
  }
  const { scale, rows } = best;
  const heights = rows.map(row => Math.max(...row.map(w => w.rect[3] * scale)) + TITLE + 8);
  let top = room[1] + (room[3] - heights.reduce((sum, h) => sum + h, 0)) / 2;
  const pictures: Record<string, Rect> = {}, titles: Record<string, Rect> = {};
  rows.forEach((row, i) => {
    let start = room[0] + (room[2] - row.reduce((sum, w) => sum + w.rect[2] * scale, 0) - (row.length - 1) * gap) / 2;
    for (const w of row) {
      const h = w.rect[3] * scale;
      pictures[w.id] = [start, top + (heights[i]! - TITLE - 8 - h) / 2, w.rect[2] * scale, h];
      titles[w.id] = titled(pictures[w.id]!, w.rect[2] * scale);
      start += w.rect[2] * scale + gap;
    }
    top += heights[i]!;
  });
  return { pictures, titles, groups: [], rows: [], strip: stripOf(world) };
}

export function placed(layout: LayoutId, world: World): Placed {
  return layout === "places" ? places(world) : layout === "columns" ? columns(world) : anew(world);
}

/** The windows that were in sight before and after, and which of them are elsewhere or of another size. */
export function compared(before: Placed, after: Placed): { readonly others: number; readonly moved: readonly string[] } {
  const both = Object.keys(after.pictures).filter(id => id in before.pictures);
  return { others: both.length, moved: both.filter(id => after.pictures[id]!.some((v, i) => Math.abs(v - before.pictures[id]![i]!) > 0.5)) };
}
