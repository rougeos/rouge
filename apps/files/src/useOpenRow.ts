import { useCallback, useContext, useLayoutEffect, useRef, useState } from "react";
import { takePress, type Press } from "@rouge-kit/apps";
import { controller } from "@rouge-kit/react";
import { childPath } from "./accountPlaces.ts";
import type { FolderEntry, FolderSnapshot } from "./folderCache.ts";
import { FolderCacheContext } from "./useFolder.ts";
import type { NavigationController } from "./useNavigation.ts";
import { useOpenItem, type Apps, type OpenItemController } from "./useOpenItem.ts";
import { FilesWindowContext, type WindowStateController } from "./useWindowState.ts";
import type { WindowState } from "./windowState.ts";

interface Invocation {
  readonly closed: AbortSignal | undefined;
  readonly state: WindowState;
  readonly snapshot: FolderSnapshot;
  readonly home: string | undefined;
  readonly row: FolderEntry;
  readonly press: Press | undefined;
}

/** A folder the window has just gone to and not yet rendered: a column's Open visits and opens at once. */
export interface OpenFolder {
  readonly path: string;
  readonly snapshot: FolderSnapshot | undefined;
  readonly byName: ReadonlyMap<string, FolderEntry>;
}

export interface OpenRowController {
  readonly opening: OpenItemController;
  readonly invoke: (keys: readonly string[], folder?: OpenFolder) => void;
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
  const cache = useContext(FolderCacheContext);
  // The window can close before unmount, with or without a saved row.
  const closed = useContext(FilesWindowContext)?.closed;
  const isCurrent = useCallback(() => !closed?.aborted && state === get() && !!snapshot && !snapshot.error
    && (!cache || cache.get(path) === snapshot), [closed, state, get, snapshot, cache, path]);
  const opening = useOpenItem(home, path, row, apps, isCurrent);
  const queued = useRef<WindowState | undefined>(undefined);
  const [pending, setPending] = useState<Invocation>();
  const current = useRef<typeof invoke | undefined>(undefined);

  function invoke(keys: readonly string[], folder: OpenFolder = { path, snapshot, byName }) {
    if (closed?.aborted || current.current !== invoke || keys.length !== 1
      || !folder.snapshot || folder.snapshot.error) { return; }
    const next = get();
    const item = folder.byName.get(keys[0]);
    if (next?.path !== folder.path || next.selected.length !== 1 || next.selected[0] !== keys[0]
      || !item || (item.kind !== "file" && item.kind !== "directory")) return;
    // A busy row can receive its reply before this turn commits.
    if (item.kind === "file" && item === row && !opening.canOpen) return;
    // Capture at the table press, before layout. A duplicate cannot replace its press.
    if (queued.current === next) return;
    const press = item.kind === "file" ? takePress() : undefined;
    queued.current = next;
    setPending({ closed, state: next, home, row: item, snapshot: folder.snapshot, press });
  }

  useLayoutEffect(() => {
    current.current = invoke;
    return () => { current.current = undefined; };
  });
  useLayoutEffect(() => {
    if (!pending) return;
    // Consume once, including when the previous action is still in flight.
    queued.current = undefined;
    setPending(undefined);
    if (pending.closed !== closed || pending.state !== state || pending.home !== home || pending.row !== row) return;
    // A fresh listing may reuse the row object even after a replacement.
    // Refuse a held refresh as well, while the old listing is still visible.
    if (pending.snapshot !== snapshot || !isCurrent()) return;
    if (row.kind === "directory") {
      go(childPath(path, row.name));
    } else if (opening.canOpen) {
      void opening.open(pending.press);
    }
  }, [pending, closed, state, home, row, snapshot, isCurrent, path, go, opening]);

  return { opening, invoke };
});
