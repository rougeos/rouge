// What a person set for the dock: the size, whether it hides, the kept apps and the folders, from the desktop's database.
import { useCallback, useEffect, useMemo, useState } from "react";
import { useLiveQuery } from "@rouge-kit/live-query";
import { controller } from "@rouge-kit/react";
import { giveTables, rowsAtStart, type Store } from "@rouge-kit/shell-db";
import type { FolderPath, StandardFolders } from "@rouge-kit/system";
import type { DockChange, TrashReport } from "./foldersService.ts";
import {
  DOCK_SETTINGS, DOCK_TABLES, foldersNow, foldersOf, isHidingOf, keptOf, setFolderKept, setFolderView, setHiding, setKept, setSize, setTrash, sizeOf, trashOf,
  type FolderRow, type FolderView, type KeepOutcome, type KeptFolder, type KeptTrash, type KeptRow, type SettingRow,
} from "./tables.ts";

//
// Types.
//

export interface DockSettingsController {
  /** There from the first render on: the room the dock keeps goes by it, and no window is to move for it
   *  a moment later. Undefined only while the file cannot be read at once. */
  readonly size: number | undefined;
  /** It is away until the pointer is at the screen's edge, and keeps no room. As early as the size. */
  readonly isHiding: boolean;
  /** Whether the store is there: until then nothing else here is as the person set it. */
  readonly isRead: boolean;
  /** The ids of the kept apps, in their order; those that are not installed too. */
  readonly kept: readonly string[];
  /** Undefined until the file is read. */
  readonly folders: readonly KeptFolder[] | undefined;
  /** The folders as the store has them when it is called, which is before `folders` has them. */
  readonly foldersNow: () => readonly KeptFolder[];
  /** The size and whether it hides, as the store has them when it is called. */
  readonly settingsNow: () => { readonly size: number; readonly isHiding: boolean };
  /** What another program asks to have changed, as one write. */
  readonly onSet: (change: DockChange) => Promise<void>;
  readonly onHide: (isHiding: boolean) => void;
  readonly onKeep: (id: string, isKept: boolean) => void;
  readonly onFolderView: (id: string, view: FolderView) => void;
  /** Of the folder at a path from Files, with where the standard ones are. */
  readonly onFolderKeep: (standard: StandardFolders | undefined, path: FolderPath, isKept: boolean) => Promise<KeepOutcome>;
  /** The Trash as last known; undefined until Files has reported once. As early as the size. */
  readonly keptTrash: KeptTrash | undefined;
  readonly onTrashKeep: (report: TrashReport) => void;
}

//
// The store, one for the process.
//

let given: Promise<Store> | undefined;
/** The same once it is there. */
let opened: Store | undefined;
/** What the file held of the settings before the store had it. */
let atStart: readonly SettingRow[] | undefined;

/** The store, once what the file holds is in. The tables are there, empty, as this returns. */
function dockStore(): Promise<Store> {
  if (!given) {
    // First: from the next line on the file is the store's.
    atStart = rowsAtStart(DOCK_SETTINGS);
    given = giveTables(DOCK_TABLES);
    void given.then(store => {
      opened = store;
    });
  }
  return given;
}

//
// Controller.
//

export const useDockSettings = controller(function useDockSettings(): DockSettingsController {
  // Before the first query: it makes the tables.
  void dockStore();
  const [isRead, setIsRead] = useState(opened !== undefined);
  const apps = useLiveQuery("SELECT id, position FROM dockApps", [], ["dockApps"]) as readonly KeptRow[];
  const rows = useLiveQuery("SELECT id, position, view FROM dockFolders", [], ["dockFolders"]) as readonly FolderRow[];
  const settings = useLiveQuery("SELECT id, value FROM dockSettings", [], ["dockSettings"]) as readonly SettingRow[];

  useEffect(() => {
    let isThere = true;
    void dockStore().then(() => {
      if (isThere) {
        setIsRead(true);
      }
    });
    return () => {
      isThere = false;
    };
  }, []);

  const kept = useMemo(() => keptOf(apps, settings), [apps, settings]);
  const folders = useMemo(() => foldersOf(rows, settings), [rows, settings]);
  const onSet = useCallback(({ size, isHiding }: DockChange) => dockStore().then(store => store.together(() => {
    if (size !== undefined) {
      setSize(store, size);
    }
    if (isHiding !== undefined) {
      setHiding(store, isHiding);
    }
  })), []);
  const onHide = useCallback((isHiding: boolean) => void dockStore().then(store => setHiding(store, isHiding)), []);
  const onKeep = useCallback((id: string, isKept: boolean) => void dockStore().then(store => setKept(store, id, isKept)), []);
  const onFolderView = useCallback((id: string, view: FolderView) => void dockStore().then(store => setFolderView(store, id, view)), []);
  const onFolderKeep = useCallback(
    (standard: StandardFolders | undefined, path: FolderPath, isKept: boolean) => dockStore().then(store => setFolderKept(store, standard, path, isKept)), [],
  );
  const onTrashKeep = useCallback((report: TrashReport) => void dockStore().then(store => setTrash(store, report)), []);
  const known = isRead ? settings : atStart;
  return {
    size: known && sizeOf(known),
    isHiding: isHidingOf(known ?? []),
    isRead,
    kept,
    folders: isRead ? folders : undefined,
    foldersNow: () => (opened ? foldersNow(opened) : []),
    settingsNow: () => {
      const rows = opened?.all<SettingRow>("dockSettings") ?? atStart ?? [];
      return { size: sizeOf(rows), isHiding: isHidingOf(rows) };
    },
    onSet,
    onHide,
    onKeep,
    onFolderView,
    onFolderKeep,
    keptTrash: trashOf(known ?? []),
    onTrashKeep,
  };
});
