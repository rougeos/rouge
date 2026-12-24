import { randomUUID } from "node:crypto";
import { useContext, useLayoutEffect, useMemo, useRef, useState } from "react";
import { controller } from "@rouge-kit/react";
import type { fileRequests } from "./fileRequests.ts";
import type { FolderSnapshot } from "./folderCache.ts";
import { folderIndex, type folderRows } from "./folderRows.ts";
import { FolderCacheContext } from "./useFolder.ts";
import { FilesWindowContext } from "./useWindowState.ts";
import type { WindowState } from "./windowState.ts";

type Requests = Pick<ReturnType<typeof fileRequests>, "transfer">;
type Status = Awaited<ReturnType<Requests["transfer"]>>
  | { readonly kind: "choosing"; readonly id: string; readonly cancel: () => void };

export interface TransferSelectionController {
  readonly canTransfer: boolean;
  readonly status: Status | undefined;
  readonly start: (operation: "copy" | "move") => Promise<void>;
}

// The browser owns only the choice and preparation. Once admitted, the
// queue supplies progress and keeps the jobs even if this window closes.
export const useTransferSelection = controller(function useTransferSelection(
  state: WindowState, snapshot: FolderSnapshot | undefined, listing: ReturnType<typeof folderRows>, requests: Requests,
): TransferSelectionController {
  const window = useContext(FilesWindowContext);
  const cache = useContext(FolderCacheContext);
  const { path, selected } = state;
  const { rows, byName } = listing;
  const names = useMemo(() => new Set(selected), [selected]);
  const visit = useMemo(() => Symbol(), [window, cache, requests, state, snapshot, rows]);
  const [last, setLast] = useState<{ visit: symbol; status: Status }>();
  const status = last?.visit === visit ? last.status : undefined;
  const active = useRef<{ visit: symbol; status?: Status }>(undefined);
  useLayoutEffect(() => {
    active.current = { visit };
    return () => {
      const pending = active.current?.status;
      active.current = undefined;
      if (pending?.kind === "choosing") pending.cancel();
    };
  }, [visit]);

  const canTransfer = !!window?.isOpen && !!cache && !!snapshot && !snapshot.error && status?.kind !== "choosing"
    && selected.length > 0 && selected.length === names.size && selected.every(key => {
      const entry = byName.get(key);
      return entry?.kind === "file" && folderIndex(snapshot).get(key) === entry;
    });

  async function start(operation: "copy" | "move") {
    const view = active.current;
    if (!canTransfer || view?.visit !== visit || view.status !== status || !window?.isOpen
      || !snapshot || window.get() !== state || cache?.get(path) !== snapshot) return;
    const entries = selected.length === 1 ? [byName.get(selected[0])!] : rows.filter(row => names.has(row.name));
    if (entries.length !== selected.length) return;

    // Reserve before the next render. A selection can change and change
    // back before React commits, including during the last identity read.
    const controller = new AbortController();
    const cancel = () => controller.abort();
    const signal = AbortSignal.any([controller.signal, window.closed]);
    const stop = window.subscribe(cancel);
    const id = randomUUID();
    view.status = { kind: "choosing", id, cancel };
    setLast({ visit, status: view.status });
    try {
      const answer = await requests.transfer({ id }, operation, { path, listing: snapshot, entries }, signal);
      if (active.current === view && window.isOpen) {
        view.status = answer;
        setLast({ visit, status: answer });
      }
    } finally {
      stop();
    }
  }
  return { canTransfer, status, start };
});
