// Where things are on the window animations' desktop (T146, T1116): shared by the page and its
// checks. A whole screen, 1440 by 900 points: the menu bar, and under it the desktop's area, whose
// points every place below is in. The dock is the dock round's (T780), so the icon the window opens
// out of is where that dock puts it.
import { AREA_H, BAR_H, METRICS, SCREEN_H, SCREEN_W, dockPlace, layoutDock } from "../dock/dock-geometry.ts";
import type { Wallpaper } from "../materials/wallpaper-tint.ts";
import type { Geometry } from "./motion.ts";

export const DESK_W = SCREEN_W, DESK_H = SCREEN_H, MENU_H = BAR_H;
/** The window at rest: Files' own size, in front of the one behind. */
export const WIN = { x: 392, y: 132, w: 980, h: 600 };
/** The window behind it (Messages), which has the focus while Files is closed. */
export const BEHIND = { x: 64, y: 52, w: 760, h: 540 };

export const DOCK_METRICS = METRICS.regular;
/** The dock's items, in order: the apps kept, one more that runs, and two folders. */
export const DOCK_IDS: readonly string[] = [
  "apps", "separator-start",
  "files", "browser", "mail", "messages", "calendar", "notes", "photos", "music", "terminal", "settings", "agents",
  "separator-end", "folder-downloads", "folder-invoices",
];
const dock = layoutDock(DOCK_IDS, DOCK_METRICS);
const [dockX, dockY] = dockPlace(dock, DOCK_METRICS);
export const DOCK = { x: dockX, y: dockY, w: dock.width, h: dock.height };
/** The middle of Files' icon: the window opens out of it. */
export const ICON_CENTER: [number, number] = [dockX + dock.starts.files! + DOCK_METRICS.tile / 2, dockY + DOCK_METRICS.inset + DOCK_METRICS.tile / 2];

export const GEOMETRY: Geometry = {
  w: WIN.w, h: WIN.h, icon: DOCK_METRICS.tile,
  dock: [ICON_CENTER[0] - (WIN.x + WIN.w / 2), ICON_CENTER[1] - (WIN.y + WIN.h / 2)],
  // A launcher's result in the middle of the screen: a card the size of a dock icon there.
  center: [DESK_W / 2 - (WIN.x + WIN.w / 2), AREA_H / 2 - (WIN.y + WIN.h / 2)],
};

/** The plain wallpaper's color (the checks find the window against it). */
export const PLAIN = "#6b7a8f";
export const PLAIN_WALLPAPER: Wallpaper = { id: "gray", rows: [[PLAIN, PLAIN], [PLAIN, PLAIN]] };
