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

/** `dockFolders`: a folder in the dock, its place among them and how it opens. The `id` is a standard
 *  folder's word, whichever path it has. */
export interface FolderRow extends Readonly<Record<string, unknown>> {
  readonly id: string;
  readonly position: number;
  readonly view: string;
}

/** What a press on a folder opens: large icons in a card, or a menu. */
export type FolderView = "grid" | "list";

export interface KeptFolder {
  readonly word: "downloads";
  readonly view: FolderView;
}

/** `dockSettings`: `size`, `isHiding` as `yes` for a dock that hides, `isArranged` once the person has changed which apps are kept, and
 *  `areFoldersArranged` once they have changed a folder. */
export interface SettingRow extends Readonly<Record<string, unknown>> {
  readonly id: string;
  readonly value: string;
}

//
// Constants.
//

export const DOCK_TABLES: readonly Table[] = [
  { name: "dockApps", columns: "id TEXT PRIMARY KEY, position INTEGER NOT NULL", file: "desktop" },
  { name: "dockFolders", columns: "id TEXT PRIMARY KEY, position INTEGER NOT NULL, view TEXT NOT NULL", file: "desktop" },
  { name: "dockSettings", columns: "id TEXT PRIMARY KEY, value TEXT NOT NULL", file: "desktop" },
];

/** The apps kept in the dock until the person changes them, in their order. They are in no file until
 *  then, so an update can add one. */
export const FIRST_KEPT: readonly string[] = [
  "Files", "Browser", "Mail", "Messages", "Calendar", "Notes", "Photos", "Music", "Videos", "Terminal", "Settings",
].map(name => `com.rougeos.${name}`);

/** As for the apps: in no file until the person changes a folder. */
const FIRST_FOLDERS: readonly KeptFolder[] = [{ word: "downloads", view: "grid" }];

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

/** Whether it is away until the pointer is at the screen's edge. */
export const isHidingOf = (settings: readonly SettingRow[]): boolean => settings.find(({ id }) => id === "isHiding")?.value === "yes";

export function setHiding(store: Store, isHiding: boolean): void {
  store.put("dockSettings", { id: "isHiding", value: isHiding ? "yes" : "no" });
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

/** The folders in their order. One of a kind that this program does not know is left as it is, and out. */
export function foldersOf(rows: readonly FolderRow[], settings: readonly SettingRow[]): readonly KeptFolder[] {
  return !areFoldersArranged(settings) ? FIRST_FOLDERS : [...rows].sort((a, b) => a.position - b.position).flatMap(({ id, view }) => {
    return id === "downloads" ? [{ word: id, view: view === "list" ? view : "grid" }] : [];
  });
}

export function setFolderView(store: Store, word: KeptFolder["word"], view: FolderView): void {
  store.together(() => {
    arrangeFolders(store);
    const row = store.get<FolderRow>("dockFolders", word);
    if (row) {
      store.put("dockFolders", { ...row, view });
    }
  });
}

/** For good: an update does not bring it back. */
export function removeFolder(store: Store, word: KeptFolder["word"]): void {
  store.together(() => {
    arrangeFolders(store);
    store.remove("dockFolders", word);
  });
}

function arrangeFolders(store: Store): void {
  if (!areFoldersArranged(store.all<SettingRow>("dockSettings"))) {
    FIRST_FOLDERS.forEach(({ word, view }, position) => store.put("dockFolders", { id: word, position, view }));
    store.put("dockSettings", { id: "areFoldersArranged", value: "yes" });
  }
}

const isArranged = (settings: readonly SettingRow[]): boolean => settings.some(({ id }) => id === "isArranged");
const areFoldersArranged = (settings: readonly SettingRow[]): boolean => settings.some(({ id }) => id === "areFoldersArranged");
