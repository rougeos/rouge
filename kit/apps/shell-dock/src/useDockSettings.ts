// What a person set for the dock: the size and the kept apps, from the desktop's database.
import { useCallback, useEffect, useMemo, useState } from "react";
import { useLiveQuery } from "@rouge-kit/live-query";
import { controller } from "@rouge-kit/react";
import { giveTables, type Store } from "@rouge-kit/shell-db";
import type { DockSize } from "./dockGeometry.ts";
import { DOCK_TABLES, keptOf, setKept, sizeOf, type KeptRow, type SettingRow } from "./tables.ts";

//
// Types.
//

export interface DockSettingsController {
  /** Undefined until the file is read: the room the dock keeps goes by the size, and no window is to
   *  move for it a moment later. */
  readonly size: DockSize | undefined;
  /** The ids of the kept apps, in their order; those that are not installed too. */
  readonly kept: readonly string[];
  readonly onKeep: (id: string, isKept: boolean) => void;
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
  const onKeep = useCallback((id: string, isKept: boolean) => void dockStore().then(store => setKept(store, id, isKept)), []);
  return { size: isRead ? sizeOf(settings) : undefined, kept, onKeep };
});
