import { useContext, useLayoutEffect, useMemo, useRef, useState } from "react";
import { controller } from "@rouge-kit/react";
import type { FolderCache, FolderEntry, FolderSnapshot } from "./folderCache.ts";
import { folderIndex } from "./folderRows.ts";
import type { TrashItem } from "./homeTrash.ts";
import { FilesWindowContext } from "./useWindowState.ts";
import type { WindowState } from "./windowState.ts";

type Result = Awaited<ReturnType<FolderCache["moveToTrash" | "putBack"]>>;
type Answer = Exclude<Result, { kind: "trashed" }> | { readonly kind: "trashed" | "staleListing" | "unknown" };
export type TrashWriter = Pick<FolderCache, "get" | "openHomeTrash" | "moveToTrash" | "putBack">;

interface Operation {
  readonly owner: symbol;
  readonly undo: TrashItem | undefined;
  readonly isPending: boolean;
  readonly answer: Answer | undefined;
}

export interface TrashSelectionController {
  readonly canMove: boolean;
  readonly canUndo: boolean;
  readonly isPending: boolean;
  readonly answer: Answer | undefined;
  readonly canMoveItem: (keys: readonly string[]) => boolean;
  readonly move: (keys?: readonly string[]) => Promise<void>;
  readonly undo: () => Promise<void>;
  readonly clearAnswer: () => void;
}

// A move belongs to the selection or to the row under a context menu.
// Undo belongs to the browser, even after the listing has changed.
export const useTrashSelection = controller(function useTrashSelection(
  state: WindowState, snapshot: FolderSnapshot | undefined, byName: ReadonlyMap<string, FolderEntry>,
  cache: TrashWriter | undefined, isDisabled = false,
): TrashSelectionController {
  const window = useContext(FilesWindowContext);
  const { path, selected } = state;
  const owner = useMemo(() => Symbol(), [window, cache]);
  const visit = useMemo(() => ({ owner }), [owner, state, snapshot, byName, isDisabled]);
  const active = useRef<typeof visit>(undefined);
  useLayoutEffect(() => {
    active.current = visit;
    return () => { active.current = undefined; };
  }, [visit]);

  const [last, setLast] = useState<Operation>();
  const latest = useRef<Operation>(undefined);
  const operation = last?.owner === owner ? last : undefined;
  const isPending = !!operation?.isPending;
  const canAct = !isDisabled && !isPending && !!cache && !!window?.isOpen;
  const canUndo = canAct && !!operation?.undo;
  const canMoveItem = (keys: readonly string[]) => {
    const row = keys.length === 1 ? byName.get(keys[0]) : undefined;
    return canAct && !!row && !!snapshot && !snapshot.error && folderIndex(snapshot).get(keys[0]) === row;
  };

  const publish = (undo: TrashItem | undefined, isPending: boolean, answer?: Answer) => {
    latest.current = { owner, undo, isPending, answer };
    setLast(latest.current);
  };
  const run = async (keys?: readonly string[]) => {
    // Reserve synchronously. An earlier button cannot act on a later Undo.
    if (active.current !== visit || latest.current !== last || !cache || !window?.isOpen
      || !(keys ? canMoveItem(keys) : canUndo)) {
      return;
    }
    const name = keys?.[0];
    const isOpen = () => active.current?.owner === owner && window.isOpen;
    const isCurrent = () => isOpen()
      && (name === undefined || (active.current === visit && window.get() === state && cache.get(path) === snapshot));
    let undo = operation?.undo;
    let hasDispatched = false;
    publish(undo, true);
    let answer: Answer = { kind: "staleListing" };
    try {
      if (!isCurrent()) {
        return;
      }
      const trash = await cache.openHomeTrash();
      if (!trash) {
        answer = { kind: "noTrash" };
        return;
      }
      try {
        if (!isCurrent()) {
          return;
        }
        hasDispatched = true;
        const result = name === undefined
          ? await cache.putBack(trash, undo!, isCurrent)
          : await cache.moveToTrash(trash, path, snapshot!, name, isCurrent);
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
      if ((error as NodeJS.ErrnoException | undefined)?.code !== "ESTALE") {
        // A lost reply can follow a successful move. Undo must not then
        // bring back a different, earlier item.
        if (hasDispatched) {
          undo = undefined;
        }
        answer = { kind: "unknown" };
      }
    } finally {
      if (isOpen()) {
        publish(undo, false, answer);
      }
    }
  };
  return {
    canMove: canMoveItem(selected), canUndo, isPending, answer: operation?.answer, canMoveItem,
    move: (keys = selected) => run(keys),
    undo: () => run(),
    clearAnswer: () => {
      if (operation?.answer && latest.current === operation && active.current?.owner === owner) {
        publish(operation.undo, false);
      }
    },
  };
});
