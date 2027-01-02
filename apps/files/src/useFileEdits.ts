import { useContext, useLayoutEffect, useRef, useState } from "react";
import { controller } from "@rouge-kit/react";
import { isTextName } from "./byteNames.ts";
import { isLookOnly } from "./accountPlaces.ts";
import type { FolderEntry, FolderSnapshot } from "./folderCache.ts";
import { renameTarget } from "./folderRows.ts";
import { FolderCacheContext } from "./useFolder.ts";
import type { NavigationController } from "./useNavigation.ts";
import { FilesWindowContext } from "./useWindowState.ts";
import type { FilesWindows, WindowState } from "./windowState.ts";

export type FileEditProblem = "exists" | "invalid" | "tooLong" | "stale" | "denied" | "noSpace" | "unsupported"
  | "failed" | "notSaved" | "changed" | "unverified";

export interface FileEditsController {
  readonly canCreate: boolean;
  readonly canRename: boolean;
  readonly editing: FolderEntry | "newFolder" | undefined;
  readonly isSaving: boolean;
  readonly problem: FileEditProblem | undefined;
  readonly beginCreate: () => boolean;
  readonly beginRename: (keys?: readonly string[]) => boolean;
  readonly confirm: (name: string) => void;
  readonly cancel: () => void;
  readonly clearProblem: () => void;
}

interface Editor {
  readonly origin: WindowState;
  readonly search: string;
  readonly item: FolderEntry | "newFolder";
  readonly request: ReturnType<ReturnType<FilesWindows["open"]>["beginRename"]>;
  readonly isSaving: boolean;
}

function failure(error: unknown): FileEditProblem {
  switch ((error as NodeJS.ErrnoException)?.code) {
    case "EEXIST": return "exists";
    case "EINVAL": return "invalid";
    case "ENAMETOOLONG": return "tooLong";
    case "ESTALE": case "ENOENT": case "ENOTDIR": return "stale";
    case "EACCES": case "EPERM": case "EROFS": return "denied";
    case "ENOSPC": case "EDQUOT": return "noSpace";
    case "ENOTSUP": case "EOPNOTSUPP": return "unsupported";
    default: return "failed";
  }
}

// Capture identities when the person starts editing. Even after a conflict,
// only the original request may apply a corrected name.
export const useFileEdits = controller(function useFileEdits(
  state: WindowState, snapshot: FolderSnapshot | undefined, navigation: NavigationController,
  byName: ReadonlyMap<string, FolderEntry>,
): FileEditsController {
  const window = useContext(FilesWindowContext);
  const cache = useContext(FolderCacheContext);
  const edits = cache && !("volumeOpening" in cache) ? cache.edits : undefined;
  const { path, selected } = state;
  const { search } = navigation;
  const row = renameTarget(byName, selected);
  const [editor, setEditor] = useState<Editor>();
  const [problem, setProblem] = useState<FileEditProblem>();
  const result = useRef<{ path: string; search: string; old?: FolderEntry; next: string } | undefined>(undefined);
  const latest = useRef<Editor | undefined>(undefined);
  const mounted = useRef<typeof begin | undefined>(undefined);
  const canCreate = !!window?.isOpen && !!edits && !isLookOnly(path) && !!snapshot && !snapshot.error && !editor && !problem;
  const canRename = canCreate && !!row;

  // Claim the request synchronously. Return, focus loss and dismissal can
  // all arrive before the first change reaches the screen.
  function show(next?: Editor, reason?: FileEditProblem) {
    latest.current = next;
    setEditor(next);
    setProblem(reason);
  }

  useLayoutEffect(() => {
    mounted.current = begin;
    return () => { mounted.current = undefined; };
  });
  useLayoutEffect(() => {
    show();
    return () => {
      latest.current?.request.cancel();
      latest.current = undefined;
      result.current = undefined;
    };
  }, [window, cache]);

  useLayoutEffect(() => {
    if (!editor || latest.current !== editor) return;
    // On success the cache can drop the old row before the window selects
    // its replacement. Let the operation finish that handoff itself.
    const lostRow = editor.item !== "newFolder" && (row?.name !== editor.item.name || row.kind !== editor.item.kind);
    const invalid = editor.origin !== state || !snapshot || snapshot.error || lostRow;
    if (editor.origin.path !== path || editor.search !== search || (!editor.isSaving && invalid)) {
      editor.request.cancel();
      show();
    }
  }, [editor, state, path, search, snapshot, row]);

  useLayoutEffect(() => {
    const finished = result.current;
    if (!finished || editor) return;
    result.current = undefined;
    // Only the navigation handlers for the newly selected row are current.
    if (window?.isOpen && finished.path === path && finished.search === search &&
      selected.length === 1 && selected[0] === finished.next) {
      navigation.recordEdit(finished.old, finished.next);
    }
  }, [editor, window, path, search, selected, navigation]);

  function begin(item: Editor["item"] | undefined) {
    if (!item || !canCreate || !edits || !snapshot ||
      mounted.current !== begin || latest.current || !window?.isOpen) return false;
    try {
      if (window.get() !== state || cache?.get(path) !== snapshot) return false;
      // A secondary press keeps the old selection until Rename is chosen.
      // The request and editor must then follow the same saved selection.
      let origin = state;
      if (item !== "newFolder" && item !== row) {
        navigation.select([item.name]);
        origin = window.get();
        if (origin.path !== path || origin.selected.length !== 1 || origin.selected[0] !== item.name ||
          cache.get(path) !== snapshot) {
          return false;
        }
      }
      const request = item === "newFolder" ? window.beginCreateFolder(edits, snapshot)
        : window.beginRename(edits, snapshot, item.name);
      show({ item, request, origin, search, isSaving: false });
      void request.ready.catch(error => {
        if (latest.current?.request === request && window.isOpen) show(undefined, failure(error));
      });
      return true;
    } catch (error) {
      show(undefined, failure(error));
      return false;
    }
  }

  function cancel() {
    if (!editor || latest.current !== editor || editor.isSaving || mounted.current !== begin) return;
    editor.request.cancel();
    show();
  }

  async function confirm(name: string) {
    if (!editor || latest.current !== editor || editor.isSaving || !window?.isOpen || mounted.current !== begin) return;
    const old = editor.item === "newFolder" ? undefined : editor.item;
    if (old && name === (old.label ?? old.name)) return cancel();
    // Never turn an escaped byte in a display label into literal text by
    // carrying it along in a partial edit. The source stays the exact key.
    if (!isTextName(name) || (old?.name.startsWith("\0") && /\\x[\da-f]{2}|⟨[\da-f]+⟩/i.test(name))) {
      return setProblem("invalid");
    }
    try {
      if (window.get() !== editor.origin) return cancel();
    } catch {
      editor.request.cancel();
      return show(undefined, "stale");
    }
    const saving = { ...editor, isSaving: true };
    show(saving);
    try {
      const status = await editor.request.confirm(name);
      if (latest.current !== saving || !window.isOpen) return;
      if (status === "selected") {
        result.current = { path, search, old, next: name };
        show();
      } else if (status === "superseded") {
        show();
      } else {
        // Confirmation alone proves the write, never a saved selection.
        show(undefined, status === "confirmed" ? "notSaved" : status);
      }
    } catch (error) {
      if (latest.current !== saving || !window.isOpen) return;
      const reason = failure(error);
      const retry = reason === "exists" || reason === "invalid" || reason === "tooLong";
      show(retry ? editor : undefined, reason);
    }
  }

  return {
    canCreate, canRename, editing: editor?.item, isSaving: !!editor?.isSaving, problem,
    beginCreate: () => begin("newFolder"),
    beginRename: (keys = selected) => begin(renameTarget(byName, keys)),
    confirm, cancel,
    clearProblem: () => { if (mounted.current === begin) setProblem(undefined); },
  };
});
