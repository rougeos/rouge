import { MAX_NAMES, matchFilters, type FileFilter, type FilterMatches } from "@rouge-kit/apps";
import { isTextName, nameBytes } from "./byteNames.ts";
import type { FolderCache, FolderSnapshot } from "./folderCache.ts";
import { folderIndex } from "./folderRows.ts";
import type { WindowState } from "./windowState.ts";

// The chooser must return the whole ordered choice within the desktop limit.
const MAX_CHOICES = 1_000;

export type Dialog = {
  readonly filters?: readonly FileFilter[];
  readonly filter?: number;
} & (
  | { readonly kind: "open"; readonly picks?: undefined; readonly allowsSeveral?: undefined }
  | { readonly kind: "open"; readonly picks: "files"; readonly allowsSeveral: boolean }
  | { readonly kind: "open"; readonly picks: "folders"; readonly allowsSeveral: false }
  | { readonly kind: "save"; readonly name: string }
);

// These are internal choices. Decline unhandled options such as
// a starting path before acquiring a listing, even from an untyped caller.
function supported(dialog: Dialog) {
  const fields = dialog.kind === "save" ? ["kind", "name"] : ["kind", "picks", "allowsSeveral"];
  if (Object.keys(dialog).some(key => key !== "filters" && key !== "filter" && !fields.includes(key))) return false;
  const strings = (items: unknown) => Array.isArray(items) && items.every(item => typeof item === "string");
  if (dialog.filters !== undefined && (!Array.isArray(dialog.filters) || !dialog.filters.every(filter =>
    filter && typeof filter.name === "string" && strings(filter.kinds) && strings(filter.patterns)))) return false;
  if (dialog.kind === "save") return typeof dialog.name === "string" && (!dialog.name || isTextName(dialog.name));
  if (dialog.kind !== "open") return false;
  if (dialog.picks === undefined) return dialog.allowsSeveral === undefined;
  if (dialog.picks === "folders") return dialog.allowsSeveral === false;
  return dialog.picks === "files" && typeof dialog.allowsSeveral === "boolean";
}

export interface DialogState extends WindowState {
  readonly name?: string;
  readonly filters: readonly FileFilter[];
  readonly filter: number | undefined;
  // Keep the shared snapshot intact for revalidation and Save conflicts.
  readonly snapshot?: FolderSnapshot;
  readonly visible?: FolderSnapshot;
  readonly isMatching: boolean;
}

export type DialogResult =
  | { readonly kind: "confirmed"; readonly target: string; readonly filter?: number }
  | { readonly kind: "confirmed"; readonly targets: readonly string[]; readonly filter?: number }
  | { readonly kind: "cancelled" }
  | { readonly kind: "unsupported" }
  | { readonly kind: "failed" };

// One transient view of the shared cache. The Files view owns its own Back,
// Forward and search. Dialogs never acquire a saved browser window key.
export function dialogRequest(cache: FolderCache, dialog: Dialog, caller: AbortSignal, match = matchFilters) {
  const isSaving = dialog.kind === "save";
  const allowsSeveral = !isSaving && dialog.allowsSeveral;
  const expected = !isSaving && dialog.picks === "folders" ? "directory" : "file";
  const listeners = new Set<() => void>();
  let resolve!: (outcome: DialogResult) => void;
  const result = new Promise<DialogResult>(done => { resolve = done; });
  let state: DialogState | undefined;
  let leave: (() => void) | undefined;

  const filters = dialog.filters ?? [];
  let pending: AbortController | undefined;
  let matches: FilterMatches[] = [];
  let applyOnMatch = false;

  function filtered(snapshot: FolderSnapshot, index: number | undefined): FolderSnapshot {
    if (index === undefined || snapshot.error) return snapshot;
    let row = 0;
    const entries = snapshot.entries.filter(entry => {
      if (entry.kind !== "file") return true;
      const name = row++;
      return matches[Math.floor(name / MAX_NAMES)]?.fits(name % MAX_NAMES, index);
    });
    return Object.freeze({ entries: Object.freeze(entries) });
  }

  function publish(next: DialogState | undefined) {
    state = next && Object.freeze(next);
    listeners.forEach(notify => notify());
  }

  // Only a deliberate filter change narrows the selection. While matching,
  // the visible rows are provisional and cannot tell us which names to keep.
  function applyFilter(current: DialogState, filter: number | undefined) {
    const visible = current.snapshot && filtered(current.snapshot, filter);
    applyOnMatch = current.isMatching && filter !== undefined;
    const selected = applyOnMatch || !visible || filter === undefined
      ? current.selected
      : Object.freeze(current.selected.filter(name => folderIndex(visible).has(name)));
    publish({ ...current, filter, visible, selected });
  }

  function finish(outcome: DialogResult) {
    if (!state) {
      return;
    }
    pending?.abort();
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

  // Match the files in listing order, before any sorting or search. One
  // answer covers every menu choice. Keep folders navigable while waiting.
  async function load(snapshot: FolderSnapshot) {
    pending?.abort();
    matches = [];
    if (!state) return;
    const files = filters.length && !snapshot.error ? snapshot.entries.filter(entry => entry.kind === "file") : [];
    if (!files.length) {
      applyOnMatch = false;
      publish({ ...state, snapshot, visible: snapshot, isMatching: false });
      return;
    }
    pending = new AbortController();
    const { signal } = pending;
    publish({ ...state, snapshot, visible: filtered(snapshot, state.filter), isMatching: true });
    const batches: FilterMatches[] = [];
    try {
      for (let start = 0; start < files.length; start += MAX_NAMES) {
        if (signal.aborted) return;
        const names = files.slice(start, start + MAX_NAMES).map(({ name }) => name.startsWith("\0") ? nameBytes(name) : name);
        const result = await match(names, filters, { signal });
        if (signal.aborted) return;
        if (result.kind === "canceled") return dispose();
        batches.push(result.matches);
      }
    } catch {
      if (!signal.aborted) dispose();
      return;
    }
    if (state?.snapshot !== snapshot || signal.aborted) return;
    matches = batches;
    if (applyOnMatch) return applyFilter({ ...state, isMatching: false }, state.filter);
    // A refresh must never silently shrink a multi-file choice.
    publish({ ...state, visible: filtered(snapshot, state.filter), isMatching: false });
  }

  // Hold a subscription through preparation. Ignore callbacks from a
  // previous visit, even if the person has since returned to the same path.
  async function visit(path: string) {
    applyOnMatch = false;
    pending?.abort();
    leave?.();
    leave = undefined;
    let stop: (() => void) | undefined;
    let prepared = false;
    const refresh = () => {
      if (prepared && state && leave === stop) {
        const snapshot = cache.get(path);
        if (snapshot && snapshot !== state.snapshot) {
          void load(snapshot);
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

  const hint = dialog.filter;
  const filter = hint !== undefined && Number.isInteger(hint) && hint >= 0 && hint < filters.length
    ? hint : filters.length ? 0 : undefined;
  const initial = { path: "", selected: Object.freeze([]), direction: "ascending", filters, filter, isMatching: false } as const;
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
    // An explicit All Files choice uses no filter, even if the app supplied some.
    setFilter(shown: DialogState, filter: number | undefined) {
      if (!state || shown !== state || state.filter === filter) return;
      if (filter !== undefined && (!Number.isInteger(filter) || filter < 0 || filter >= filters.length)) return;
      applyFilter(state, filter);
    },
    update(shown: DialogState, change: Partial<WindowState> & { readonly name?: string }) {
      if (!state || state !== shown) {
        return;
      }
      const path = change.path ?? state.path;
      const moved = path !== state.path;
      const selected = change.selected ?? (moved ? [] : state.selected);
      const next = {
        ...state,
        path,
        selected: Object.freeze([...selected]),
        direction: change.direction ?? state.direction,
        visible: moved ? undefined : state.visible,
        isMatching: !moved && state.isMatching,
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
      if (!state || state !== shown || shown.isMatching || !shown.snapshot || shown.snapshot.error) {
        return;
      }
      const snapshot = shown.snapshot;
      const target = (name: string) => shown.path ? `${shown.path}/${name}` : name;
      let choice: DialogResult;
      if (isSaving) {
        const { name } = shown;
        if (!name || !isTextName(name)) return;
        const existing = folderIndex(snapshot).get(name);
        if (replace ? existing?.kind !== "file" : existing) return;
        choice = { kind: "confirmed", target: target(name) };
      } else {
        if (!shown.visible) return;
        const rows = folderIndex(shown.visible);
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
        finish(shown.filter === undefined ? choice : { ...choice, filter: shown.filter });
      }
    },
  };
}
