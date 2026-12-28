// What a person set for the dock: the size, the kept apps and the folders, from the desktop's database.
import { useCallback, useEffect, useMemo, useState } from "react";
import { useLiveQuery } from "@rouge-kit/live-query";
import { controller } from "@rouge-kit/react";
import { giveTables, type Store } from "@rouge-kit/shell-db";
import type { FolderPath, StandardFolders } from "@rouge-kit/system";
import type { DockSize } from "./dockGeometry.ts";
import {
  DOCK_TABLES, foldersOf, keptOf, setFolderKept, setFolderView, setKept, sizeOf,
  type FolderRow, type FolderView, type KeepOutcome, type KeptFolder, type KeptRow, type SettingRow,
} from "./tables.ts";

//
// Types.
//

export interface DockSettingsController {
  /** Undefined until the file is read: the room the dock keeps goes by the size, and no window is to
   *  move for it a moment later. */
  readonly size: DockSize | undefined;
  /** The ids of the kept apps, in their order; those that are not installed too. */
  readonly kept: readonly string[];
  /** Undefined until the file is read. */
  readonly folders: readonly KeptFolder[] | undefined;
  readonly onKeep: (id: string, isKept: boolean) => void;
  readonly onFolderView: (id: string, view: FolderView) => void;
  /** Of the folder at a path from Home, with where the standard ones are. */
  readonly onFolderKeep: (standard: StandardFolders | undefined, path: FolderPath, isKept: boolean) => Promise<KeepOutcome>;
}

//
// The store, one for the process.
//

let given: Promise<Store> | undefined;

/** The store, once what the file holds is in. The tables are there, empty, as this returns. */
function dockStore(): Promise<Store> {
  given ??= giveTables(DOCK_TABLES);
  return given;
}

//
// Controller.
//

export const useDockSettings = controller(function useDockSettings(): DockSettingsController {
  // Before the first query: it makes the tables.
  void dockStore();
  const [isRead, setIsRead] = useState(false);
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
  const onKeep = useCallback((id: string, isKept: boolean) => void dockStore().then(store => setKept(store, id, isKept)), []);
  const onFolderView = useCallback((id: string, view: FolderView) => void dockStore().then(store => setFolderView(store, id, view)), []);
  const onFolderKeep = useCallback(
    (standard: StandardFolders | undefined, path: FolderPath, isKept: boolean) => dockStore().then(store => setFolderKept(store, standard, path, isKept)), [],
  );
  return { size: isRead ? sizeOf(settings) : undefined, kept, folders: isRead ? folders : undefined, onKeep, onFolderView, onFolderKeep };
});
