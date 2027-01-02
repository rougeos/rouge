// Delete Immediately and Empty Trash: the question, and what came of it
// (kit/docs/app-structure.md). It belongs to the window, whatever the window shows.
import { useContext, useRef, useState, useSyncExternalStore } from "react";
import { controller, mayConfirm } from "@rouge-kit/react";
import type { ConfirmedTrash, RemovalReason, TrashRemoval } from "./folderCache.ts";
import type { TrashItem } from "./homeTrash.ts";
import { FolderCacheContext } from "./useFolder.ts";
import type { DiscardedItem } from "./useTrash.ts";
import { FilesWindowContext } from "./useWindowState.ts";
import { TRASH_PATH } from "./windowState.ts";

export interface RemovalQuestion {
  readonly kind: "delete" | "empty";
  /** Asked for by a launch, not in Files: no button of it is Return's. */
  readonly isFromLaunch?: boolean;
  readonly items: readonly ConfirmedTrash[];
}

/** What stayed, and which question it answers. */
export interface RemovalProblem extends TrashRemoval {
  readonly kind?: RemovalQuestion["kind"];
}

export interface TrashRemovalController {
  /** This window is asking, or removing what was confirmed. */
  readonly isPending: boolean;
  /** Any window is removing: Move to Trash, Undo and Put Back wait for it. */
  readonly isRemoving: boolean;
  readonly question: RemovalQuestion | undefined;
  /** What stayed in Trash. */
  readonly problem: RemovalProblem | undefined;
  /** `listed`: the whole list, by which an item of a shared name is told apart. */
  readonly askToDelete: (items: readonly DiscardedItem[], listed: readonly DiscardedItem[]) => void;
  readonly askToEmpty: (items: readonly DiscardedItem[], isFromLaunch?: boolean) => void;
  /** `onRemoved` hears of each item that is gone for good. */
  readonly confirm: (onRemoved: (item: Pick<TrashItem, "key" | "item">) => void) => void;
  readonly cancel: () => void;
}

const never = () => () => {};
const no = () => false;

function allLeft(items: readonly ConfirmedTrash[], reason: RemovalReason): TrashRemoval {
  return { removed: [], gone: [], left: items.map(item => ({ item, reason, isPartly: false })) };
}

function asShown({ id, name, label, kind, identity }: DiscardedItem) {
  return { id, name: label ?? name, kind, identity };
}

// What tells a row from the others of its shown name: the folder it came from where that differs,
// else when it was trashed, else both.
export function twinOf(item: DiscardedItem, listed: readonly DiscardedItem[]): ConfirmedTrash["twin"] {
  const twins = listed.filter(other => other.id !== item.id && (other.label ?? other.name) === (item.label ?? item.name));
  if (!twins.length) return;
  const { folder, trashedAt } = item;
  const show = twins.every(other => other.folder !== folder) ? "folder"
    : twins.every(other => other.trashedAt !== trashedAt) ? "date" : "both";
  return { show, folder, trashedAt };
}

export const useTrashRemoval = controller(function useTrashRemoval(): TrashRemovalController {
  const reader = useContext(FolderCacheContext)?.trashReader;
  const window = useContext(FilesWindowContext);
  const isRemoving = useSyncExternalStore(reader?.subscribeRemoval ?? never, reader?.isRemovingFromTrash ?? no);
  const [question, setQuestion] = useState<RemovalQuestion>();
  const [problem, setProblem] = useState<RemovalProblem>();
  const [isPending, setPending] = useState(false);
  // Reserved at once, so that a second press does nothing.
  const busy = useRef(false);
  const asked = useRef<RemovalQuestion>(undefined);

  const finish = () => {
    busy.current = false;
    setPending(false);
  };
  const ask = async (
    kind: RemovalQuestion["kind"], shown: readonly DiscardedItem[], listed = shown, isFromLaunch?: boolean,
  ) => {
    if (busy.current || !shown.length || !reader || !window?.isOpen) return;
    busy.current = true;
    setPending(true);
    setProblem(undefined);
    const rows = shown.map(asShown);
    const unproven = () => rows.map(row => ({
      key: row.id, name: row.name, isFolder: row.kind === "directory", proof: "unsupported" as const,
    }));
    try {
      const found = await reader.confirmTrash(rows);
      const items = found?.map(item => ({ ...item, twin: twinOf(shown.find(row => row.id === item.key)!, listed) }));
      if (!window.isOpen) return;
      if (!items) {
        setProblem({ ...allLeft(unproven(), "noTrash"), kind });
      } else if (kind === "delete" && items.length && items.every(item => typeof item.proof === "string")) {
        // Nothing could be deleted, so there is nothing to ask.
        setProblem({
          removed: [], gone: [], kind,
          left: items.map(item => ({ item, reason: item.proof === "changed" ? "changed" : "failed", isPartly: false })),
        });
      } else if (items.length) {
        asked.current = { kind, items, isFromLaunch };
        setQuestion(asked.current);
        return;
      }
    } catch {
      setProblem({ ...allLeft(unproven(), "failed"), kind });
    }
    finish();
  };
  const remove = async (onRemoved: (item: Pick<TrashItem, "key" | "item">) => void) => {
    const confirmed = asked.current;
    if (!confirmed || !reader || !window?.isOpen) return;
    asked.current = undefined;
    setQuestion(undefined);
    try {
      // A window that closes stops before the next entry.
      const result = await reader.removeTrashed(confirmed.items, window.closed);
      for (const { key, proof } of result.removed) {
        if (typeof proof !== "string") onRemoved({ key, item: proof.item });
      }
      if (!window.isOpen) return;
      // A later item of the same name must not arrive already selected.
      const state = window.get();
      if (state?.path === TRASH_PATH) {
        const gone = new Set([...result.removed, ...result.gone].map(item => item.key));
        if (state.selected.some(key => gone.has(key))) {
          window.update({ selected: state.selected.filter(key => !gone.has(key)) });
        }
      }
      if (result.left.length || result.gone.length) setProblem({ ...result, kind: confirmed.kind });
    } catch {
      setProblem({ ...allLeft(confirmed.items, "unknown"), kind: confirmed.kind });
    } finally {
      finish();
    }
  };

  return {
    isPending,
    isRemoving,
    question,
    problem,
    askToDelete: (items, listed) => { void ask("delete", items, listed); },
    askToEmpty: (items, isFromLaunch) => { void ask("empty", items, items, isFromLaunch); },
    confirm: onRemoved => {
      if (!mayConfirm()) return;
      void remove(onRemoved);
    },
    cancel: () => {
      setProblem(undefined);
      if (asked.current) {
        asked.current = undefined;
        setQuestion(undefined);
        finish();
      }
    },
  };
});
