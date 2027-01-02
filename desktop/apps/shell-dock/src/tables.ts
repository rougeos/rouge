// What a person set for the dock (T780), in the desktop's own file (kit/docs/proposals/desktop-database.md).
// It is this package's alone to write.
import type { Store, Table } from "@rouge-kit/shell-db";
import type { FolderPath, StandardFolders } from "@rouge-kit/system";
import { DOCK_LARGEST, DOCK_SMALLEST, DOCK_USUAL } from "@rouge-kit/system/dock-settings";
import type { TrashReport } from "./foldersService.ts";

//
// Types.
//

/** `dockApps`: an app that is kept, and its place among them. */
export interface KeptRow extends Readonly<Record<string, unknown>> {
  readonly id: string;
  readonly position: number;
}

/** `dockFolders`: a folder in the dock, its place among them and how it opens. The `id` is a standard
 *  folder's word, whichever path it has, or `path:` and a path from Files, a character a byte: a name that
 *  is no text is kept as it is on the disk. */
export interface FolderRow extends Readonly<Record<string, unknown>> {
  readonly id: string;
  readonly position: number;
  readonly view: string;
}

/** The Trash as it was last known, for before Files says it again. `unknown`: Files has reported, and never
 *  how it is. */
export interface KeptTrash {
  readonly state: "empty" | "full" | "unknown";
}

/** What a press on a folder opens: large icons in a card, or a menu. */
export type FolderView = "grid" | "list";

export type FolderWord = keyof StandardFolders;

export type KeptFolder = {
  /** Its row's. */
  readonly id: string;
  readonly view: FolderView;
} & ({ readonly word: FolderWord } | { readonly path: FolderPath });

/** What came of keeping a folder, or letting it go. `full`: it was not added. */
export type KeepOutcome = "kept" | "letGo" | "full";

/** `dockSettings`: `size` in points (the words `regular` and `small` of an earlier dock too), `isHiding` as `yes` for a dock that hides, `trash` as `empty`, `unknown`, or `full` and the count, once Files has reported, `isArranged` once the person has changed which apps are kept, and
 *  `areFoldersArranged` once they have changed a folder. */
export interface SettingRow extends Readonly<Record<string, unknown>> {
  readonly id: string;
  readonly value: string;
}

//
// Constants.
//

export const DOCK_SETTINGS: Table = { name: "dockSettings", columns: "id TEXT PRIMARY KEY, value TEXT NOT NULL", file: "desktop" };

export const DOCK_TABLES: readonly Table[] = [
  { name: "dockApps", columns: "id TEXT PRIMARY KEY, position INTEGER NOT NULL", file: "desktop" },
  { name: "dockFolders", columns: "id TEXT PRIMARY KEY, position INTEGER NOT NULL, view TEXT NOT NULL", file: "desktop" },
  DOCK_SETTINGS,
];

/** The apps kept in the dock until the person changes them, in their order. They are in no file until
 *  then, so an update can add one. */
export const FIRST_KEPT: readonly string[] = [
  "Files", "Browser", "Mail", "Messages", "Calendar", "Notes", "Photos", "Music", "Videos", "Terminal", "Settings",
].map(name => `com.rougeos.${name}`);

/** As for the apps: in no file until the person changes a folder. */
const FIRST_FOLDERS: readonly KeptFolder[] = [{ id: "downloads", word: "downloads", view: "grid" }];

/** The standard folders' words. Of two that are one folder, the first is the dock's. */
const WORDS: readonly FolderWord[] = ["documents", "downloads", "projects"];

const PATH = "path:";

/** The most folders in the dock. */
export const MAX_FOLDERS = 32;

//
// Reading and writing.
//

/** The kept apps in their order, from the rows of both tables. */
export function keptOf(apps: readonly KeptRow[], settings: readonly SettingRow[]): readonly string[] {
  return isArranged(settings) ? [...apps].sort((a, b) => a.position - b.position).map(({ id }) => id) : FIRST_KEPT;
}

/** The size in whole points, or the usual one for a word that this program does not know. */
export function sizeOf(settings: readonly SettingRow[]): number {
  const value = settings.find(({ id }) => id === "size")?.value ?? "";
  if (value === "small") {
    return 40;
  }
  return /^\d+$/.test(value) ? Math.min(Math.max(Number(value), DOCK_SMALLEST), DOCK_LARGEST) : DOCK_USUAL;
}

export function setSize(store: Store, size: number): void {
  store.put("dockSettings", { id: "size", value: String(size) });
}

/** Whether it is away until the pointer is at the screen's edge. */
export const isHidingOf = (settings: readonly SettingRow[]): boolean => settings.find(({ id }) => id === "isHiding")?.value === "yes";

export function setHiding(store: Store, isHiding: boolean): void {
  store.put("dockSettings", { id: "isHiding", value: isHiding ? "yes" : "no" });
}

/** Undefined until Files has reported once: until then the dock shows no Trash. */
export function trashOf(settings: readonly SettingRow[]): KeptTrash | undefined {
  const word = settings.find(({ id }) => id === "trash")?.value.split(" ")[0];
  return word === undefined ? undefined : { state: word === "empty" || word === "full" ? word : "unknown" };
}

/** What Files says is kept: the word and the count, and nothing else. A report that does not say how the
 *  Trash is leaves what was known. */
export function setTrash(store: Store, report: TrashReport): void {
  const known = report.state === "full" ? `full ${report.count}` : report.state === "empty" ? "empty" : undefined;
  const kept = store.get<SettingRow>("dockSettings", "trash")?.value;
  const value = known ?? kept ?? "unknown";
  if (value !== kept) {
    store.put("dockSettings", { id: "trash", value });
  }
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
  return !areFoldersArranged(settings) ? FIRST_FOLDERS : [...rows].sort((a, b) => a.position - b.position).flatMap((row): KeptFolder[] => {
    const { id } = row, view = row.view === "list" ? "list" : "grid", word = WORDS.find(one => one === id);
    return word ? [{ id, word, view }] : id.startsWith(PATH) ? [{ id, path: Buffer.from(id.slice(PATH.length), "latin1"), view }] : [];
  });
}

/** The same as the store has them at this moment: what a query shows comes later. */
export const foldersNow = (store: Store): readonly KeptFolder[] => foldersOf(store.all<FolderRow>("dockFolders"), store.all<SettingRow>("dockSettings"));

/** Where a kept folder is, from Files, a character a byte: what two of them are compared by. Undefined for a
 *  standard folder that is not there, or not known yet. */
export function placeOf(folder: KeptFolder, standard: StandardFolders | undefined): string | undefined {
  const at = "word" in folder ? standard?.[folder.word] : folder.path;
  return at === undefined ? undefined : Buffer.from(at).toString("latin1");
}

/** Keeps the folder at `path`, after the others, or lets it go for good, by whichever name it is there. One
 *  of the first that is kept is written too: it stays when a later program has others. */
export function setFolderKept(store: Store, standard: StandardFolders | undefined, path: FolderPath, isKept: boolean): KeepOutcome {
  const place = Buffer.from(path).toString("latin1");
  const there = () => foldersNow(store).filter(folder => placeOf(folder, standard) === place);
  if (!isKept && there().length === 0) {
    return "letGo";
  }
  let outcome: KeepOutcome = isKept ? "kept" : "letGo";
  store.together(() => {
    arrangeFolders(store);
    if (!isKept) {
      there().forEach(({ id }) => store.remove("dockFolders", id));
    } else if (there().length === 0) {
      // Those of a kind that this program does not know have their places too.
      const positions = store.all<FolderRow>("dockFolders").map(({ position }) => position);
      if (positions.length >= MAX_FOLDERS) {
        outcome = "full";
        return;
      }
      const word = WORDS.find(one => placeOf({ id: one, word: one, view: "grid" }, standard) === place);
      store.put("dockFolders", { id: word ?? `${PATH}${place}`, position: Math.max(-1, ...positions) + 1, view: "grid" });
    }
  });
  return outcome;
}

export function setFolderView(store: Store, id: string, view: FolderView): void {
  store.together(() => {
    arrangeFolders(store);
    const row = store.get<FolderRow>("dockFolders", id);
    if (row) {
      store.put("dockFolders", { ...row, view });
    }
  });
}

function arrangeFolders(store: Store): void {
  if (!areFoldersArranged(store.all<SettingRow>("dockSettings"))) {
    FIRST_FOLDERS.forEach(({ id, view }, position) => store.put("dockFolders", { id, position, view }));
    store.put("dockSettings", { id: "areFoldersArranged", value: "yes" });
  }
}

const isArranged = (settings: readonly SettingRow[]): boolean => settings.some(({ id }) => id === "isArranged");
const areFoldersArranged = (settings: readonly SettingRow[]): boolean => settings.some(({ id }) => id === "areFoldersArranged");
