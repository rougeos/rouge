import { useContext, useLayoutEffect, useMemo, useRef, useState } from "react";
import { MAX_FILES, openFiles, type OpenResult } from "@rouge-kit/apps";
import { controller } from "@rouge-kit/react";
import { isLookOnly } from "./accountPlaces.ts";
import { filePath } from "./filePath.ts";
import type { FolderEntry, FolderSnapshot } from "./folderCache.ts";
import { FolderCacheContext } from "./useFolder.ts";
import { FilesWindowContext } from "./useWindowState.ts";
import type { WindowState } from "./windowState.ts";

//
// Types.
//

interface Answer {
  readonly item: FolderEntry;
  readonly result: OpenResult;
}

type State =
  | { readonly kind: "opening" }
  | { readonly kind: "tooMany" }
  | { readonly kind: "unavailable" }
  | { readonly kind: "answers"; readonly answers: readonly Answer[] };

export interface OpenSelectionController {
  readonly canOpen: boolean;
  readonly state: State | undefined;
  readonly open: () => Promise<void>;
  readonly cancel: () => void;
}

//
// Controller.
//

// One document belongs to useOpenItem. Opening folders belongs to the browser.
export const useOpenSelection = controller(function useOpenSelection(
  home: string | undefined, visit: WindowState, snapshot: FolderSnapshot | undefined, items: readonly FolderEntry[],
): OpenSelectionController {
  // A redraw can collect the same rows in a new array. A replacement row
  // (even at the same path), a different order or navigation retires the job.
  const [rows, setRows] = useState(items);
  if (rows.length !== items.length || rows.some((row, index) => row !== items[index])) {
    setRows(items);
  }
  const window = useContext(FilesWindowContext);
  const cache = useContext(FolderCacheContext);
  const closed = window?.closed;
  const folder = visit.path;
  const target = useMemo(() => {
    if (closed?.aborted || home === undefined || isLookOnly(folder) || rows.length < 2 || rows.some(row => row.kind !== "file")) {
      return;
    }
    const files = new Map<string, FolderEntry>();
    for (const row of rows) {
      if (!files.has(row.name)) {
        files.set(row.name, row);
        if (files.size > MAX_FILES) {
          return "tooMany";
        }
      }
    }
    if (files.size > 1) {
      return [...files.values()].map(item => ({ item, path: filePath(home, folder, item.name) }));
    }
  }, [closed, home, folder, rows]);

  const [display, setDisplay] = useState<{ target: typeof target; state: State }>();
  const state = display?.target === target ? display?.state : undefined;
  const current = useRef<{
    target: typeof target;
    state?: State;
    pending?: { controller: AbortController; from: State | undefined };
  }>(undefined);
  useLayoutEffect(() => {
    current.current = { target };
    setDisplay(undefined);
    return () => {
      // Browsing retires the answers. Only Cancel gives up the handoff.
      current.current = undefined;
    };
  }, [target]);

  const canOpen = !!target && target !== "tooMany" && (!state || (state.kind === "answers"
    && state.answers.every(answer => answer.result.kind !== "noAnswer")));
  const open = async () => {
    const job = current.current;
    if (closed?.aborted || !canOpen || !job || job.target !== target || job.state !== state || job.pending) {
      return;
    }
    // A refresh may retain the old rows on screen. Check the listing only
    // at the press so an unrelated change cannot retire a submitted group.
    if (window && window.get() !== visit) return;
    if (!snapshot || snapshot.error || (cache && cache.get(folder) !== snapshot)) return;
    const controller = new AbortController();
    job.pending = { controller, from: state };
    job.state = { kind: "opening" };
    setDisplay({ target, state: job.state });
    let next: State = { kind: "unavailable" };
    try {
      const results = await openFiles(target.map(file => file.path), { signal: controller.signal });
      if (results.length === target.length) {
        next = { kind: "answers", answers: target.map(({ item }, i) => ({ item, result: results[i] })) };
      }
    } catch {
      // Delivery is unknown. Do not submit the group again.
    }
    if (!closed?.aborted && current.current === job) {
      job.pending = undefined;
      job.state = next;
      setDisplay({ target, state: next });
    }
  };

  // Only Kit knows which files were handed over before cancellation.
  const cancel = () => {
    const job = current.current;
    if (!closed?.aborted && job?.pending && job.target === target && (job.state === state || job.pending.from === state)) {
      job.pending.controller.abort();
    }
  };
  return { canOpen, state: target === "tooMany" ? { kind: "tooMany" } : state, open, cancel };
});
