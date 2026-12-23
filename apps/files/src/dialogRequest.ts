import { isTextName } from "./byteNames.ts";
import type { FolderCache, FolderSnapshot } from "./folderCache.ts";
import type { WindowState } from "./windowState.ts";

export type Dialog = { readonly kind: "open" } | { readonly kind: "save"; readonly name: string };

export interface DialogState extends WindowState {
  readonly name?: string;
  readonly snapshot?: FolderSnapshot;
}

export type DialogResult =
  | { readonly kind: "confirmed"; readonly target: string }
  | { readonly kind: "cancelled" }
  | { readonly kind: "failed" };

// One transient view of the shared cache. The Files view owns its own Back,
// Forward and search. Dialogs never acquire a saved browser window key.
export function dialogRequest(cache: FolderCache, dialog: Dialog, caller: AbortSignal) {
  const isSaving = dialog.kind === "save";
  const listeners = new Set<() => void>();
  let resolve!: (outcome: DialogResult) => void;
  const result = new Promise<DialogResult>(done => { resolve = done; });
  let state: DialogState | undefined;
  let leave: (() => void) | undefined;

  function publish(next: DialogState | undefined) {
    state = next && Object.freeze(next);
    listeners.forEach(notify => notify());
  }

  function finish(outcome: DialogResult) {
    if (!state) {
      return;
    }
    caller.removeEventListener("abort", cancel);
    leave?.();
    leave = undefined;
    resolve(outcome);
    try {
      publish(undefined);
    } finally {
      listeners.clear();
    }
  }

  function cancel() {
    finish({ kind: "cancelled" });
  }

  function dispose() {
    finish({ kind: "failed" });
  }

  // Hold a subscription through preparation. Ignore callbacks from a
  // previous visit, even if the person has since returned to the same path.
  async function visit(path: string) {
    leave?.();
    leave = undefined;
    let stop: (() => void) | undefined;
    let prepared = false;
    const refresh = () => {
      if (prepared && state && leave === stop) {
        const snapshot = cache.get(path);
        if (snapshot && snapshot !== state.snapshot) {
          publish({ ...state, snapshot });
        }
      }
    };
    try {
      stop = cache.subscribe(path, refresh);
      leave = stop;
      await cache.prepareForOpen(path);
    } catch {
      if (leave === stop) {
        dispose();
      }
      return;
    }
    prepared = true;
    refresh();
  }

  const initial = { path: "", selected: Object.freeze([]), direction: "ascending" } as const;
  state = Object.freeze(isSaving ? { ...initial, name: dialog.name } : initial);
  if (caller.aborted) {
    cancel();
  } else {
    caller.addEventListener("abort", cancel, { once: true });
    void visit("");
  }

  return {
    result,
    cancel,
    dispose,
    get: () => state,
    subscribe(notify: () => void) {
      if (state) {
        listeners.add(notify);
      }
      return () => { listeners.delete(notify); };
    },
    update(shown: DialogState, change: Partial<WindowState> & { readonly name?: string }) {
      if (!state || state !== shown) {
        return;
      }
      const path = change.path ?? state.path;
      const moved = path !== state.path;
      const selected = change.selected ?? (moved ? [] : state.selected);
      const next = {
        path,
        selected: Object.freeze([...selected]),
        direction: change.direction ?? state.direction,
        snapshot: moved ? undefined : state.snapshot,
      };
      const updated = isSaving ? { ...next, name: change.name ?? state.name } : next;
      if (moved) {
        void visit(path);
      }
      if (state === shown) {
        publish(updated);
      }
    },
    async confirm(shown: DialogState, replace?: "replace") {
      if (!state || state !== shown || !shown.snapshot || shown.snapshot.error) {
        return;
      }
      const snapshot = shown.snapshot;
      const name = isSaving ? shown.name : shown.selected[0];
      if (!name || (isSaving ? !isTextName(name) : shown.selected.length !== 1)) {
        return;
      }
      const existing = snapshot.entries.find(row => row.name === name);
      if (!isSaving || replace) {
        if (existing?.kind !== "file") {
          return;
        }
      } else if (existing) {
        return;
      }
      // The watch may not have delivered a change yet. A changed choice
      // or listing invalidates an outstanding confirmation, including Replace.
      try {
        await cache.prepareForOpen(shown.path);
      } catch {
        if (state === shown) {
          dispose();
        }
        return;
      }
      if (state === shown && cache.get(shown.path) === snapshot) {
        finish({ kind: "confirmed", target: shown.path ? `${shown.path}/${name}` : name });
      }
    },
  };
}
