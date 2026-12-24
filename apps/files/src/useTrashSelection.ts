import { useContext, useLayoutEffect, useMemo, useRef, useState } from "react";
import { controller } from "@rouge-kit/react";
import type { FolderCache, FolderEntry, FolderSnapshot } from "./folderCache.ts";
import { folderIndex } from "./folderRows.ts";
import type { TrashItem } from "./homeTrash.ts";
import { FilesWindowContext } from "./useWindowState.ts";
import type { WindowState } from "./windowState.ts";

type Result = Awaited<ReturnType<FolderCache["moveToTrash" | "putBack"]>>;
type Answer = Exclude<Result, { kind: "trashed" }> | { readonly kind: "trashed" | "staleListing" | "unknown" };

interface Operation {
  readonly owner: symbol;
  readonly undo: TrashItem | undefined;
  readonly answer: Answer | undefined;
}

export interface TrashSelectionController {
  readonly canMove: boolean;
  readonly canUndo: boolean;
  readonly isPending: boolean;
  readonly answer: Answer | undefined;
  readonly move: () => Promise<void>;
  readonly undo: () => Promise<void>;
}

// A move belongs to the selected row. Its Undo belongs to the browser,
// even when the move itself has already changed the listing.
export const useTrashSelection = controller(function useTrashSelection(
  state: WindowState, snapshot: FolderSnapshot | undefined, byName: ReadonlyMap<string, FolderEntry>,
  cache: Pick<FolderCache, "get" | "openHomeTrash" | "moveToTrash" | "putBack">,
): TrashSelectionController {
  const window = useContext(FilesWindowContext);
  const { path, selected } = state;
  const row = selected.length === 1 ? byName.get(selected[0]) : undefined;
  const owner = useMemo(() => Symbol(), [window, cache]);
  const visit = useMemo(() => ({ owner }), [owner, state, snapshot, row]);
  const active = useRef<typeof visit>(undefined);
  useLayoutEffect(() => {
    active.current = visit;
    return () => { active.current = undefined; };
  }, [visit]);

  const [last, setLast] = useState<Operation>();
  const latest = useRef<Operation>(undefined);
  const operation = last?.owner === owner ? last : undefined;
  const isPending = !!operation && !operation.answer;
  const canUndo = !isPending && !!operation?.undo;
  const canMove = !isPending && !!window && !!row && !!snapshot && !snapshot.error
    && folderIndex(snapshot).get(selected[0]) === row;

  const publish = (undo: TrashItem | undefined, answer?: Answer) => {
    latest.current = { owner, undo, answer };
    setLast(latest.current);
  };
  const run = async (restore: boolean) => {
    // Reserve synchronously. An earlier button cannot act on a later Undo.
    if (active.current !== visit || latest.current !== last || !window?.isOpen || !(restore ? canUndo : canMove)) return;
    const isOpen = () => active.current?.owner === owner && window.isOpen;
    const isCurrent = () => isOpen()
      && (restore || (active.current === visit && window.get() === state && cache.get(path) === snapshot));
    let undo = operation?.undo;
    publish(undo);
    let answer: Answer = { kind: "staleListing" };
    try {
      if (!isCurrent()) return;
      const trash = await cache.openHomeTrash();
      if (!trash) {
        answer = { kind: "noTrash" };
        return;
      }
      try {
        if (!isCurrent()) return;
        const result = restore
          ? await cache.putBack(trash, undo!, isCurrent)
          : await cache.moveToTrash(trash, path, snapshot!, row!.name, isCurrent);
        if (result.kind === "trashed") {
          undo = result.undo;
          answer = { kind: "trashed" };
        } else {
          if (result.kind === "restored" || result.kind === "restoreChanged" || result.kind === "restoreUnverified"
            || result.kind === "trashChanged" || result.kind === "trashUnverified") {
            undo = undefined;
          }
          answer = result;
        }
      } finally {
        await trash.directory.close().catch(() => {});
      }
    } catch (error) {
      if ((error as NodeJS.ErrnoException | undefined)?.code !== "ESTALE") answer = { kind: "unknown" };
    } finally {
      if (isOpen()) publish(undo, answer);
    }
  };
  return { canMove, canUndo, isPending, answer: operation?.answer, move: () => run(false), undo: () => run(true) };
});
