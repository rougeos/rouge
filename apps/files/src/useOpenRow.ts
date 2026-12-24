import { useContext, useLayoutEffect, useRef, useState } from "react";
import { controller } from "@rouge-kit/react";
import type { FolderEntry, FolderSnapshot } from "./folderCache.ts";
import { FolderCacheContext } from "./useFolder.ts";
import type { NavigationController } from "./useNavigation.ts";
import { useOpenItem, type Apps, type OpenItemController } from "./useOpenItem.ts";
import type { WindowStateController } from "./useWindowState.ts";
import type { WindowState } from "./windowState.ts";

interface Invocation {
  readonly state: WindowState;
  readonly snapshot: FolderSnapshot;
  readonly home: string | undefined;
  readonly row: FolderEntry;
}

export interface OpenRowController {
  readonly opening: OpenItemController;
  readonly invoke: (keys: readonly string[]) => void;
}

// Table selects, then invokes a single row before the new selection renders.
// An explicit Open of several documents stays with useOpenSelection.
export const useOpenRow = controller(function useOpenRow(
  home: string | undefined, view: WindowStateController, snapshot: FolderSnapshot | undefined,
  byName: ReadonlyMap<string, FolderEntry>, go: NavigationController["go"], apps: Apps,
): OpenRowController {
  const { state, get } = view;
  const { path, selected } = state;
  const row = selected.length === 1 ? byName.get(selected[0]) : undefined;
  const opening = useOpenItem(home, path, row, apps);
  const cache = useContext(FolderCacheContext);
  const [pending, setPending] = useState<Invocation>();
  const current = useRef<typeof invoke | undefined>(undefined);

  function invoke(keys: readonly string[]) {
    if (current.current !== invoke || keys.length !== 1 || !snapshot || snapshot.error) return;
    const next = get();
    const item = byName.get(keys[0]);
    if (next?.path !== path || next.selected.length !== 1 || next.selected[0] !== keys[0]
      || !item || (item.kind !== "file" && item.kind !== "directory")) return;
    // A busy row can receive its reply before this turn commits.
    if (item.kind === "file" && item === row && !opening.canOpen) return;
    setPending({ state: next, home, row: item, snapshot });
  }

  useLayoutEffect(() => {
    current.current = invoke;
    return () => { current.current = undefined; };
  });
  useLayoutEffect(() => {
    if (!pending) return;
    // Consume once, including when the previous action is still in flight.
    setPending(undefined);
    if (pending.state !== state || state !== get() || pending.home !== home || pending.row !== row) return;
    // A fresh listing may reuse the row object even after a replacement.
    // Refuse a held refresh as well, while the old listing is still visible.
    if (pending.snapshot !== snapshot || (cache && cache.get(path) !== snapshot)) return;
    if (row.kind === "directory") {
      go(path ? `${path}/${row.name}` : row.name);
    } else if (opening.canOpen) {
      void opening.open();
    }
  }, [pending, state, get, home, row, snapshot, cache, path, go, opening]);

  return { opening, invoke };
});
