import { useLayoutEffect, useMemo, useReducer, useState } from "react";
import { controller } from "@rouge-kit/react";
import type { EntryDetails, FolderCache, FolderEntry, FolderSnapshot } from "./folderCache.ts";

export interface VisibleDetailsController {
  readonly details: ReadonlyMap<string, EntryDetails | undefined>;
  readonly onRowsInView: (keys: readonly string[]) => void;
}

// Keep overlapping rows subscribed as the viewport moves. A replacement
// listing can keep both the same visible keys and the same entry objects.
export const useVisibleDetails = controller(function useVisibleDetails(
  cache: Pick<FolderCache, "observeDetails"> | undefined, path: string, listing: FolderSnapshot | undefined,
  byName: ReadonlyMap<string, FolderEntry>,
): VisibleDetailsController {
  const [keys, onRowsInView] = useState<readonly string[]>([]);
  const [version, refresh] = useReducer((value: number) => value + 1, 0);
  const observers = useMemo(() => ({
    active: new Map<string, () => void>(),
    values: new Map<string, EntryDetails | undefined>(),
  }), [cache, path, listing]);

  useLayoutEffect(() => () => {
    observers.active.forEach(release => release());
    observers.active.clear();
    observers.values.clear();
  }, [observers]);
  useLayoutEffect(() => {
    if (!cache || !listing) return;
    const { active, values } = observers;
    const visible = new Set(keys);
    for (const [name, release] of active) {
      if (visible.has(name) && byName.has(name)) continue;
      release();
      active.delete(name);
      if (values.delete(name)) refresh();
    }
    for (const name of keys) {
      const row = byName.get(name);
      if (!row || active.has(name)) continue;
      active.set(name, cache.observeDetails(path, listing, row, (value, isRefreshing) => {
        if (isRefreshing) values.delete(name);
        else values.set(name, value);
        refresh();
      }));
    }
  }, [cache, path, listing, byName, keys, observers]);
  const details = useMemo(() => new Map(observers.values), [observers, version]);
  return { details, onRowsInView };
});
