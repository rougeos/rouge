import { createContext, useContext, useLayoutEffect, useState } from "react";
import type { FileAccess } from "@rouge-kit/apps";
import { controller, mayConfirm, useDisplayScale } from "@rouge-kit/react";
import type { DialogState } from "./dialogRequest.ts";
import type { FileChooser } from "./fileRequests.ts";
import type { FolderCache, FolderSnapshot } from "./folderCache.ts";
import { ThumbnailPool } from "./thumbnailQueue.ts";
import { useDialogRows, type DialogRowsController } from "./useDialogRows.ts";

interface Source {
  readonly chooser: FileChooser;
  readonly state: DialogState;
  readonly cache: FolderCache;
}

export const FileDialogContext = createContext<Source | undefined>(undefined);

// A separate queue with one batch of up to four readers at a time across
// dialogs. Give the next window a turn and check cancellation between batches.
const accessQueue = new ThumbnailPool(1);
const ACCESS_BATCH = 64;

// Single selections follow the table. A group keeps its selection and
// compares one member at a time, only in the listing it came from.
export interface FilePreview {
  readonly snapshot: FolderSnapshot;
  readonly name?: string;
}

export interface FileDialogController extends Pick<FileChooser, "hasDestinationHint" | "allowsSeveral" | "acceptLabel" | "check">,
  Pick<DialogRowsController, "navigation" | "links" | "rows" | "item" | "picture" | "onRowsInView"> {
  readonly state: DialogState;
  readonly readOnlyFiles: ReadonlySet<string> | undefined;
  readonly mayConfirm: () => boolean;
  readonly changeAccess: (access: FileAccess) => void;
  readonly changeName: (name: string) => void;
  readonly changeFilter: (filter: number | undefined) => void;
  readonly changeOrder: (direction: DialogState["direction"]) => void;
  readonly cancel: () => void;
}

// Read the scale inside the request's own Window. Only this exact render
// can edit or confirm the name, selection and destination that it shows.
export const useFileDialog = controller(function useFileDialog(preview?: FilePreview): FileDialogController {
  const source = useContext(FileDialogContext);
  if (!source) {
    throw new Error("File dialog requires a request");
  }
  const { chooser, state, cache } = source;
  const { dialog, hasDestinationHint, allowsSeveral, acceptLabel, check } = chooser;
  const pixels = Math.ceil(16 * useDisplayScale());
  const isShowing = !!preview && preview.snapshot === state.snapshot && !state.isMatching;
  const { navigation, links, rows, item, picture, onRowsInView } = useDialogRows(
    dialog, state, cache, { width: pixels, height: pixels },
    isShowing && preview.name !== undefined ? { request: dialog, snapshot: preview.snapshot, name: preview.name } : isShowing,
  );
  const { path, snapshot } = state;
  const offersAccess = !!state.access && !state.picksFolders;
  const [known, setKnown] = useState<{ snapshot: FolderSnapshot; files: ReadonlySet<string> }>();
  useLayoutEffect(() => {
    if (!offersAccess || !snapshot || snapshot.error || dialog.get()?.snapshot !== snapshot) {
      return;
    }
    const files = snapshot.entries.filter(row => row.kind === "file").map(row => row.name);
    if (!files.length) {
      return;
    }
    let cancel = () => {};
    let waiting: Promise<void> | undefined;
    const refresh = (refreshed?: Promise<void>) => {
      if (refreshed && waiting === refreshed) {
        return;
      }
      cancel();
      setKnown(undefined);
      waiting = refreshed;
      const controller = new AbortController();
      const { signal } = controller;
      const marked = new Set<string>();
      let index = 0;
      const next = () => {
        if (signal.aborted || index >= files.length || cache.get(path) !== snapshot) {
          return;
        }
        const batch = files.slice(index, index + ACCESS_BATCH);
        index += batch.length;
        return cache.readOpenAccess(path, snapshot, batch, signal).then(status => {
          if (signal.aborted || !status || cache.get(path) !== snapshot) {
            index = files.length;
            return;
          }
          status.forEach((access, key) => {
            if (access === "read") {
              marked.add(key);
            }
          });
          if (index === files.length && marked.size) {
            setKnown({ snapshot, files: marked });
          }
        }).catch(() => { index = files.length; });
      };
      cancel = () => {
        controller.abort();
        accessQueue.remove(next);
      };
      void Promise.resolve(refreshed).then(() => {
        if (!signal.aborted) {
          accessQueue.schedule(next);
        }
      });
    };
    refresh();
    const unwatch = cache.watchOpenAccess(path, snapshot, refresh);
    const stop = dialog.subscribe(() => {
      if (dialog.get()?.snapshot !== snapshot) {
        dispose();
        setKnown(undefined);
      }
    });
    function dispose() {
      stop();
      unwatch();
      cancel();
    }
    return dispose;
  }, [cache, dialog, offersAccess, path, snapshot]);
  return {
    state, hasDestinationHint, allowsSeveral, acceptLabel, check, navigation, links, rows, item, picture, onRowsInView, mayConfirm,
    readOnlyFiles: known?.snapshot === snapshot ? known?.files : undefined,
    changeAccess: access => dialog.setAccess(state, access),
    changeName: name => { dialog.update(state, { name }); },
    changeFilter: filter => dialog.setFilter(state, filter),
    changeOrder: direction => { dialog.update(state, { direction }); },
    cancel: dialog.cancel,
  };
});
