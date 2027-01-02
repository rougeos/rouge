import { useContext, useEffect, useMemo, useState } from "react";
import type { TableSort } from "@rouge-kit/components";
import { useLocale } from "@rouge-kit/intl";
import { controller } from "@rouge-kit/react";
import type { EntryDetails, FolderEntry, FolderSnapshot } from "./folderCache.ts";
import { folderRows } from "./folderRows.ts";
import { FolderCacheContext } from "./useFolder.ts";
import { useListOrder } from "./useListOrder.ts";
import type { WindowStateController } from "./useWindowState.ts";

interface Request {
  readonly path: string;
  readonly column: "modified" | "size";
  readonly direction: TableSort["direction"];
  readonly isStopped?: boolean;
}

export interface ListSortController {
  readonly sort: TableSort;
  readonly rows: readonly FolderEntry[];
  readonly byName: ReadonlyMap<string, FolderEntry>;
  readonly details?: ReadonlyMap<string, EntryDetails | undefined>;
  readonly status?: "ready" | "partial" | "stopped" | Request["column"];
  readonly changeSort: (sort: TableSort) => void;
}

// Name is always available. Only mark a detail heading as active when the
// rows are actually in that order. A stopped pass releases its subscription
// so either window can explicitly try again without waiting for the other.
export const useListSort = controller(function useListSort(
  view: WindowStateController, listing: FolderSnapshot | undefined, search: string,
  initialColumn?: Request["column"],
): ListSortController {
  const { path, direction } = view.state;
  const cache = useContext(FolderCacheContext);
  const [choice, choose] = useState<Request | undefined>(() => initialColumn
    ? { path, column: initialColumn, direction: "descending" } : undefined);
  const request = choice?.path === path ? choice : undefined;
  const isStopped = request?.isStopped;
  const order = useListOrder(cache, path, request && !isStopped ? listing : undefined, search,
    request?.column ?? "modified", request?.direction ?? "descending");
  useEffect(() => {
    if (choice && !request) choose(undefined);
    else if (request && listing && order.kind === "stopped") choose({ ...request, isStopped: true });
  }, [choice, request, listing, order.kind]);

  // The names are in the order of the app's language, which can change.
  const { language } = useLocale();
  const names = useMemo(() => folderRows(listing, direction, search), [listing, direction, search, language]);
  const sorted = request && "rows" in order ? order : undefined;
  const sort: TableSort = sorted && request
    ? { column: request.column, direction: request.direction } : { column: "name", direction };
  const changeSort = (next: TableSort) => {
    const { column } = next;
    if (column === "name") {
      choose(undefined);
      view.update({ direction: next.direction });
    } else if (column === "modified" || column === "size") {
      const reverse = request?.column === column && !isStopped && request.direction === "descending";
      choose({ path, column, direction: reverse ? "ascending" : "descending" });
    }
  };
  return {
    sort, rows: sorted?.rows ?? names.rows, byName: names.byName, details: sorted?.details,
    status: !request ? undefined : isStopped || order.kind === "stopped" ? "stopped"
      : order.kind === "pending" ? request.column : order.kind,
    changeSort,
  };
});
