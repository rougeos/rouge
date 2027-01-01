// The apps of the current desktop: those that open there, in the dock's order, with where each window
// starts. Their windows are the apps' own components, at the sizes their canvas entries show them.
import { approvedIconFile } from "@rouge-kit/components/canvas-icons";
import type { AppIconFile } from "@rouge-kit/system";

//
// Types.
//

export type DesktopAppId = "files" | "notes" | "software" | "terminal" | "taskManager" | "preview";

export interface DesktopAppInfo {
  readonly id: DesktopAppId;
  readonly name: string;
  readonly icon: AppIconFile;
  /** Where its window starts, from the top start corner of the area under the menu bar. */
  readonly place: readonly [number, number];
  /** The titles of its menus in the bar. */
  readonly menus: readonly string[];
}

//
// Constants.
//

/** A file that the approved set does not have: its pixels are in appIconPixels.ts. */
const ownIcon = (file: string): AppIconFile => ({ folder: "current-desktop", file, stamp: "1" });

export const DESKTOP_APPS: readonly DesktopAppInfo[] = [
  { id: "files", name: "Files", icon: approvedIconFile("Files"), place: [56, 36], menus: ["File"] },
  { id: "software", name: "Software", icon: approvedIconFile("Store"), place: [208, 24], menus: ["File", "Edit"] },
  { id: "notes", name: "Notes", icon: approvedIconFile("Notes"), place: [560, 184], menus: ["File", "Edit"] },
  { id: "terminal", name: "Terminal", icon: approvedIconFile("Terminal"), place: [300, 120], menus: ["File", "Edit"] },
  { id: "preview", name: "Preview", icon: ownIcon("preview"), place: [280, 72], menus: ["File", "Edit"] },
  { id: "taskManager", name: "Task Manager", icon: ownIcon("task-manager"), place: [400, 160], menus: ["File", "Edit"] },
];
