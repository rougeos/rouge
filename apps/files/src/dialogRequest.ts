import { isTextName } from "./byteNames.ts";
import type { FolderCache, FolderSnapshot } from "./folderCache.ts";
import { folderIndex } from "./folderRows.ts";
import type { WindowState } from "./windowState.ts";

// The chooser must return the whole ordered choice within the desktop limit.
const MAX_CHOICES = 1_000;

export type Dialog =
  | { readonly kind: "open"; readonly picks?: undefined; readonly allowsSeveral?: undefined }
  | { readonly kind: "open"; readonly picks: "files"; readonly allowsSeveral: boolean }
  | { readonly kind: "open"; readonly picks: "folders"; readonly allowsSeveral: false }
  | { readonly kind: "save"; readonly name: string };

// These are internal choices. Decline unhandled options such as filters or
// a starting path before acquiring a listing, even from an untyped caller.
function supported(dialog: Dialog) {
  const fields = dialog.kind === "save" ? ["kind", "name"] : ["kind", "picks", "allowsSeveral"];
  if (Object.keys(dialog).some(key => !fields.includes(key))) return false;
  if (dialog.kind === "save") return typeof dialog.name === "string" && (!dialog.name || isTextName(dialog.name));
  if (dialog.kind !== "open") return false;
  if (dialog.picks === undefined) return dialog.allowsSeveral === undefined;
  if (dialog.picks === "folders") return dialog.allowsSeveral === false;
  return dialog.picks === "files" && typeof dialog.allowsSeveral === "boolean";
}

export interface DialogState extends WindowState {
  readonly name?: string;
  readonly snapshot?: FolderSnapshot;
}

export type DialogResult =
  | { readonly kind: "confirmed"; readonly target: string }
  | { readonly kind: "confirmed"; readonly targets: readonly string[] }
  | { readonly kind: "cancelled" }
  | { readonly kind: "unsupported" }
  | { readonly kind: "failed" };

// One transient view of the shared cache. The Files view owns its own Back,
// Forward and search. Dialogs never acquire a saved browser window key.
export function dialogRequest(cache: FolderCache, dialog: Dialog, caller: AbortSignal) {
  const isSaving = dialog.kind === "save";
  const allowsSeveral = !isSaving && dialog.allowsSeveral;
  const expected = !isSaving && dialog.picks === "folders" ? "directory" : "file";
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
  } else if (!supported(dialog)) {
    finish({ kind: "unsupported" });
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
      const rows = folderIndex(snapshot);
      const target = (name: string) => shown.path ? `${shown.path}/${name}` : name;
      let choice: DialogResult;
      if (isSaving) {
        const { name } = shown;
        if (!name || !isTextName(name)) return;
        const existing = rows.get(name);
        if (replace ? existing?.kind !== "file" : existing) return;
        choice = { kind: "confirmed", target: target(name) };
      } else {
        const { selected } = shown;
        if (!selected.length || selected.length > MAX_CHOICES || (!allowsSeveral && selected.length !== 1)
          || new Set(selected).size !== selected.length
          || selected.some(name => rows.get(name)?.kind !== expected)) return;
        choice = allowsSeveral
          ? { kind: "confirmed", targets: selected.map(target) }
          : { kind: "confirmed", target: target(selected[0]) };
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
        finish(choice);
      }
    },
  };
}
