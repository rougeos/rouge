import { useLayoutEffect, useMemo, useState } from "react";
import type { QuickLookItem } from "@rouge-kit/components";
import { controller } from "@rouge-kit/react";
import type { FolderCache, FolderEntry } from "./folderCache.ts";
import { quickLookSource } from "./quickLookSource.ts";
import type { WindowState } from "./windowState.ts";

export interface QuickLookItemController {
  readonly item: QuickLookItem | undefined;
}

interface Showing {
  readonly source: ReturnType<typeof quickLookSource>;
  readonly path: string;
  readonly entry: FolderEntry;
  readonly item: QuickLookItem;
}

export const useQuickLookItem = controller(function useQuickLookItem(
  cache: Pick<FolderCache, "openForQuickLook">,
  thumbnails: Parameters<typeof quickLookSource>[1],
  state: WindowState | undefined,
  byName: ReadonlyMap<string, FolderEntry>,
  kind: string,
  isShowing: boolean,
): QuickLookItemController {
  // Pass the stable session cache and this view's thumbnail queue
  // directly. Replacing either starts a new showing.
  const source = useMemo(() => quickLookSource(cache, thumbnails), [cache, thumbnails]);
  const [showing, setShowing] = useState<Showing>();
  const path = state?.path ?? "";
  const entry = isShowing && state?.selected.length === 1 ? byName.get(state.selected[0]) : undefined;

  // Selecting can abort an earlier open. Only a committed view can do
  // that. Recheck on every commit so a thumbnail can arrive on its own.
  useLayoutEffect(() => () => source.close(), [source]);
  useLayoutEffect(() => {
    const item = source.select(path, entry, kind);
    if (item !== showing?.item) {
      setShowing(item && entry ? { source, path, entry, item } : undefined);
    }
  });

  const item = showing && showing.source === source && showing.path === path
    && showing.entry === entry && showing.item.kind === kind ? showing.item : undefined;
  return { item };
});
