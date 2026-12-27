import { useLayoutEffect, useMemo, useReducer, useState } from "react";
import { controller } from "@rouge-kit/react";
import type { EntryDetails, FolderCache, FolderEntry, FolderSnapshot } from "./folderCache.ts";
import { VisibleDetails } from "./visibleDetails.ts";

export interface VisibleDetailsController {
  readonly details: ReadonlyMap<string, EntryDetails | "busy" | undefined>;
  readonly onRowsInView: (keys: readonly string[]) => void;
}

// Keep overlapping rows subscribed as the viewport moves. A replacement
// listing can keep both the same visible keys and the same entry objects.
export const useVisibleDetails = controller(function useVisibleDetails(
  cache: (Pick<FolderCache, "observeDetails"> & { readonly opening?: VisibleDetails }) | undefined,
  path: string, listing: FolderSnapshot | undefined, byName: ReadonlyMap<string, FolderEntry>,
): VisibleDetailsController {
  const [keys, onRowsInView] = useState<readonly string[]>();
  const [version, refresh] = useReducer((value: number) => value + 1, 0);
  const observers = useMemo(() => {
    if (!cache || !listing) return;
    const { opening } = cache;
    return opening?.path === path && opening.listing === listing
      ? opening : new VisibleDetails(cache, path, listing);
  }, [cache, path, listing]);

  useLayoutEffect(() => observers?.attach(refresh), [observers]);
  useLayoutEffect(() => {
    if (keys) observers?.update(keys, byName);
  }, [byName, keys, observers]);
  const details = useMemo(() => new Map(observers?.values), [observers, version]);
  return { details, onRowsInView };
});
