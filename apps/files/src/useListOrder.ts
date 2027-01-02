import { useCallback, useMemo, useSyncExternalStore } from "react";
import { useLocale } from "@rouge-kit/intl";
import { controller } from "@rouge-kit/react";
import type { EntryDetails, FolderCache, FolderEntry, FolderSnapshot } from "./folderCache.ts";
import { folderRows } from "./folderRows.ts";

export type ListOrderController = { readonly kind: "pending" | "stopped" } | {
  readonly kind: "ready" | "partial";
  readonly rows: readonly FolderEntry[];
  readonly details: ReadonlyMap<string, EntryDetails | undefined>;
};

// Only the two metadata columns need this reading. Changing direction or
// filtering within the same listing must not resubscribe or start a new pass.
export const useListOrder = controller(function useListOrder(
  cache: Pick<FolderCache, "sortReading" | "subscribeSort"> | undefined,
  path: string, listing: FolderSnapshot | undefined, search: string,
  column: "modified" | "size", direction: "ascending" | "descending",
): ListOrderController {
  const subscribe = useCallback((notify: () => void) => cache && listing
    ? cache.subscribeSort(path, listing, notify) : () => {}, [cache, path, listing]);
  const details = useSyncExternalStore(subscribe, () => cache && listing ? cache.sortReading(path, listing) : "pending");
  // Names that tie are in the order of the app's language, which can change.
  const { language } = useLocale();
  return useMemo(() => {
    if (typeof details === "string") return { kind: details };
    if (!listing) return { kind: "pending" } as const;
    return listOrder(listing, search, column, direction, details);
  }, [listing, search, column, direction, details, language]);
});

export function listOrder(
  listing: FolderSnapshot, search: string, column: "modified" | "size", direction: "ascending" | "descending",
  details: ReadonlyMap<string, EntryDetails | undefined>,
): ListOrderController {
  const key = column === "modified" ? "mtimeNs" : "size";
  const sign = direction === "ascending" ? 1 : -1;
  // Preserve natural name order for ties. Unknowns, including a folder's
  // absent file size, follow measured values in both directions.
  const rows = folderRows(listing, "ascending", search).rows.toSorted((a, b) => {
    const first = details.get(a.name)?.[key];
    const second = details.get(b.name)?.[key];
    if (first === undefined || second === undefined) {
      return Number(first === undefined) - Number(second === undefined);
    }
    return first === second ? 0 : first < second ? -sign : sign;
  });
  const isPartial = rows.some(row => !details.get(row.name));
  return { kind: isPartial ? "partial" : "ready", rows, details };
}
