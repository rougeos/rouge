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

interface View {
  readonly visit: symbol;
  readonly display: symbol;
  readonly snapshot: FolderSnapshot | undefined;
  status?: Status;
  pending?: AbortController;
}

export interface TransferSelectionController {
  readonly canTransfer: boolean;
  readonly status: Status | undefined;
  readonly start: (operation: "copy" | "move") => Promise<void>;
  readonly clearProblem: () => void;
}

// The browser owns only the choice and preparation. Once admitted, the
// queue supplies progress and keeps the jobs even if this window closes.
export const useTransferSelection = controller(function useTransferSelection(
  state: WindowState, snapshot: FolderSnapshot | undefined, listing: ReturnType<typeof folderRows>, requests: Requests | undefined,
): TransferSelectionController {
  const window = useContext(FilesWindowContext);
  const cache = useContext(FolderCacheContext);
  const { path, selected } = state;
  const { rows, byName } = listing;
  const names = useMemo(() => new Set(selected), [selected]);
  const visit = useMemo(() => Symbol(), [window, cache, requests, state]);
  const display = useMemo(() => Symbol(), [visit, snapshot, rows]);
  const [last, setLast] = useState<{ display: symbol; status: Status }>();
  const status = last?.display === display ? last.status : undefined;
  const latest = useRef<string>(undefined);
  const active = useRef<View>(undefined);
  useLayoutEffect(() => {
    active.current = { visit, display, snapshot };
    return () => {
      const pending = active.current?.pending;
      active.current = undefined;
      // A prior Cancel or window close keeps its own abort reason.
      pending?.abort(display);
    };
  }, [visit, display, snapshot]);

  const canTransfer = !!window?.isOpen && !!requests && !!cache && !("volumeOpening" in cache)
    && !!snapshot && !snapshot.error && status?.kind !== "choosing"
    && selected.length > 0 && selected.length === names.size && selected.every(key => {
      const entry = byName.get(key);
      return entry?.kind === "file" && folderIndex(snapshot).get(key) === entry;
    });

  async function start(operation: "copy" | "move") {
    const view = active.current;
    if (!canTransfer || view?.display !== display || view.status !== status || !window?.isOpen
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
    latest.current = id;
    view.pending = controller;
    view.status = { kind: "choosing", id, cancel };
    setLast({ display, status: view.status });
    try {
      const answer = await requests.transfer({ id }, operation, { path, listing: snapshot, entries }, signal);
      const current = active.current;
      if (current?.visit !== visit || !window.isOpen || latest.current !== id) return;
      if (current === view) {
        current.status = answer;
      } else {
        // Explain only a listing change. A job can already belong to the
        // queue while the reply is still in flight.
        if (signal.reason !== display || current.snapshot === snapshot
          || (answer.kind !== "canceled" && answer.kind !== "staleListing")) return;
        current.status = { kind: "staleListing" };
      }
      setLast({ display: current.display, status: current.status });
    } finally {
      view.pending = undefined;
      stop();
    }
  }
  function clearProblem() {
    const view = active.current;
    if (view?.display === display && view.status === status && status?.kind !== "choosing") {
      view.status = undefined;
      setLast(undefined);
    }
  }
  return { canTransfer, status, start, clearProblem };
});
