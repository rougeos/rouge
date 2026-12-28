// What a person set for the dock (T780), in the desktop's own file (kit/docs/proposals/desktop-database.md).
// It is this package's alone to write.
import type { Store, Table } from "@rouge-kit/shell-db";
import type { DockSize } from "./dockGeometry.ts";

//
// Types.
//

/** `dockApps`: an app that is kept, and its place among them. */
export interface KeptRow extends Readonly<Record<string, unknown>> {
  readonly id: string;
  readonly position: number;
}

/** `dockSettings`: `size`, and `isArranged` once the person has changed which apps are kept. */
export interface SettingRow extends Readonly<Record<string, unknown>> {
  readonly id: string;
  readonly value: string;
}

//
// Constants.
//

export const DOCK_TABLES: readonly Table[] = [
  { name: "dockApps", columns: "id TEXT PRIMARY KEY, position INTEGER NOT NULL", file: "desktop" },
  { name: "dockSettings", columns: "id TEXT PRIMARY KEY, value TEXT NOT NULL", file: "desktop" },
];

/** The apps kept in the dock until the person changes them, in their order. They are in no file until
 *  then, so an update can add one. */
export const FIRST_KEPT: readonly string[] = [
  "Files", "Browser", "Mail", "Messages", "Calendar", "Notes", "Photos", "Music", "Videos", "Terminal", "Settings",
].map(name => `com.rougeos.${name}`);

//
// Reading and writing.
//

/** The kept apps in their order, from the rows of both tables. */
export function keptOf(apps: readonly KeptRow[], settings: readonly SettingRow[]): readonly string[] {
  return isArranged(settings) ? [...apps].sort((a, b) => a.position - b.position).map(({ id }) => id) : FIRST_KEPT;
}

/** The size, or the first one for a word that this program does not know. */
export function sizeOf(settings: readonly SettingRow[]): DockSize {
  return settings.find(({ id }) => id === "size")?.value === "small" ? "small" : "regular";
}

/** Keeps an app, after the others, or keeps it no more. The first such change writes them all. */
export function setKept(store: Store, id: string, isKept: boolean): void {
  store.together(() => {
    if (!isArranged(store.all<SettingRow>("dockSettings"))) {
      FIRST_KEPT.forEach((first, position) => store.put("dockApps", { id: first, position }));
      store.put("dockSettings", { id: "isArranged", value: "yes" });
    }
    if (!isKept) {
      store.remove("dockApps", id);
    } else if (store.get("dockApps", id) === undefined) {
      const last = Math.max(-1, ...store.all<KeptRow>("dockApps").map(({ position }) => position));
      store.put("dockApps", { id, position: last + 1 });
    }
  });
}

const isArranged = (settings: readonly SettingRow[]): boolean => settings.some(({ id }) => id === "isArranged");
