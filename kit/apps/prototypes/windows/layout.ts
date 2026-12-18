// Where things are on the window animations' desktop (T146): shared by the page and its checks.
import type { Geometry } from "./motion.ts";

export const DESK_W = 900, DESK_H = 560, MENU_H = 28;
/** The window at rest, in the desktop's points (wide enough for the Files table's name column). */
export const WIN = { x: 90, y: 64, w: 720, h: 390 };
export const TILE = 48, DOCK_GAP = 6, DOCK_PAD = 6, TILES = 4;
export const DOCK_W = TILES * TILE + (TILES - 1) * DOCK_GAP + 2 * DOCK_PAD;
export const DOCK = { x: (DESK_W - DOCK_W) / 2, y: DESK_H - 8 - (TILE + 2 * DOCK_PAD) };
/** The first tile's centre: the window opens out of it. */
export const ICON_CENTRE: [number, number] = [DOCK.x + DOCK_PAD + TILE / 2, DOCK.y + DOCK_PAD + TILE / 2];
export const GEOMETRY: Geometry = {
  w: WIN.w, h: WIN.h, icon: TILE,
  dock: [ICON_CENTRE[0] - (WIN.x + WIN.w / 2), ICON_CENTRE[1] - (WIN.y + WIN.h / 2)],
  // A launcher's result in the middle of the screen: a card the size of a dock icon there.
  center: [DESK_W / 2 - (WIN.x + WIN.w / 2), DESK_H / 2 - (WIN.y + WIN.h / 2)],
};
/** The plain wallpaper's colour (the checks find the window against it). */
export const PLAIN = "#6b7a8f";
