import { MAX_NAMES, matchFilters, type FileAccess, type FileFilter, type FilterMatches, type FilePath } from "@rouge-kit/apps";
import type { DirectoryIdentities, identifyEntries } from "@rouge-kit/fs";
import { isNameKey, isTextName, nameBytes, nameKey } from "./byteNames.ts";
import type { FolderCache, FolderSnapshot } from "./folderCache.ts";
import { folderIndex } from "./folderRows.ts";
import type { WindowState } from "./windowState.ts";

// The chooser must return the whole ordered choice within the desktop limit.
const MAX_CHOICES = 1_000;
const DRAFT_SETTLE_MS = 250;
// How long finding a folder to begin in may hold back the first listing. A folder that does not
// answer is passed over for the Files folder.
const START_DEADLINE_MS = 500;

/** The folders to begin in, in order, when the app named none that opens. */
export type StartFolders = (signal: AbortSignal) => Promise<readonly string[]>;

export type Dialog = {
  readonly folder?: FilePath;
  readonly filters?: readonly FileFilter[];
  readonly filter?: number;
} & (
  | { readonly kind: "open"; readonly picks?: undefined; readonly allowsSeveral?: undefined }
  | { readonly kind: "open"; readonly picks: "files"; readonly allowsSeveral: boolean; readonly access?: FileAccess }
  | { readonly kind: "open"; readonly picks: "folders"; readonly allowsSeveral: boolean; readonly access?: FileAccess; readonly allowsCurrentFolder: true }
  // A local transfer always needs one selected child.
  | { readonly kind: "open"; readonly picks: "folders"; readonly allowsSeveral: false }
  | { readonly kind: "save"; readonly name?: string; readonly file?: FilePath }
);

// Reject malformed requests before acquiring a listing. A well-formed
// absolute hint can still be unavailable or outside the Files folder.
function isPath(value: unknown) {
  if (value === undefined) return true;
  if (typeof value !== "string" && !(value instanceof Uint8Array)) return false;
  const bytes = Buffer.from(value);
  return bytes.length <= 4095 && bytes[0] === 47 && !bytes.includes(0)
    && (typeof value !== "string" || bytes.toString() === value);
}

function supported(dialog: Dialog) {
  const fields = dialog.kind === "save" ? ["kind", "name", "file"] : ["kind", "picks", "allowsSeveral", "access"];
  if (dialog.kind === "open" && dialog.picks === "folders") fields.push("allowsCurrentFolder");
  if (Object.keys(dialog).some(key => key !== "folder" && key !== "filters" && key !== "filter"
    && !fields.includes(key))) return false;
  const strings = (items: unknown) => Array.isArray(items) && items.every(item => typeof item === "string");
  if (dialog.filters !== undefined && (!Array.isArray(dialog.filters) || !dialog.filters.every(filter =>
    filter && typeof filter.name === "string" && strings(filter.kinds) && strings(filter.patterns)))) return false;
  if (!isPath(dialog.folder)) return false;
  if (dialog.kind === "save") return isPath(dialog.file) && (dialog.name === undefined || dialog.name === ""
    || (typeof dialog.name === "string" && isTextName(dialog.name) && Buffer.byteLength(dialog.name) <= 255));
  if (dialog.kind !== "open") return false;
  if (dialog.picks === undefined) return dialog.allowsSeveral === undefined && !("access" in dialog);
  if (dialog.picks === "folders" && !("allowsCurrentFolder" in dialog)) {
    return dialog.allowsSeveral === false && !("access" in dialog);
  }
  if ("access" in dialog && dialog.access !== undefined && dialog.access !== "save" && dialog.access !== "read") {
    return false;
  }
  return typeof dialog.allowsSeveral === "boolean" && (dialog.picks === "files"
    || (dialog.picks === "folders" && "allowsCurrentFolder" in dialog && dialog.allowsCurrentFolder === true));
}

export interface DialogState extends WindowState {
  readonly name?: string;
  readonly access?: FileAccess;
  readonly picksFolders?: boolean;
  readonly filters: readonly FileFilter[];
  readonly filter: number | undefined;
  // Keep the shared snapshot intact for revalidation and Save conflicts.
  readonly snapshot?: FolderSnapshot;
  readonly visible?: FolderSnapshot;
  readonly isMatching: boolean;
}

export type DialogResult =
  | { readonly kind: "confirmed"; readonly target: string; readonly filter?: number; readonly access?: FileAccess }
  | { readonly kind: "confirmed"; readonly targets: readonly string[]; readonly filter?: number; readonly access?: FileAccess }
  | { readonly kind: "cancelled" }
  | { readonly kind: "unsupported" }
  | { readonly kind: "failed" };

// This check runs inside the still-open request. Neither the evidence nor
// a folder handle belongs in the dialog result.
export type CheckChoice = (
  choice: { readonly path: string; readonly names: readonly string[]; readonly identities: DirectoryIdentities },
  signal: AbortSignal,
  refreshChangedSave: () => Promise<void>,
) => Promise<boolean>;

interface ChoiceCheck {
  readonly identify: typeof identifyEntries;
  readonly check: CheckChoice;
}

function validSaveEvidence({ directory, entries: [item] }: DirectoryIdentities, existingFile: boolean) {
  if (!item || (directory.kind === "identified" && !directory.identity.length)) return false;
  if (!existingFile) return directory.kind !== "failed" && item.kind === "missing";
  // For a listed file Kit needs the original answer, including failed or unavailable.
  if (item.kind === "invalidName" || item.kind === "missing") return false;
  return item.kind !== "identified" || (directory.kind === "identified" && item.identity.length > 0);
}

export function hasNavigationSelection({ selected, snapshot }: DialogState) {
  return selected.some(key => !snapshot || folderIndex(snapshot).get(key)?.kind !== "file");
}

// Double-click browses a directory. Confirm chooses it, but a link
// to a directory is only ever a way to navigate.
export function isFolderChoice({ picksFolders, selected, snapshot }: DialogState) {
  return !!picksFolders && !!snapshot && selected.every(key => folderIndex(snapshot).get(key)?.kind === "directory");
}

// One transient view of the shared cache. The Files view owns its own Back,
// Forward and search. Dialogs never acquire a saved browser window key.
export function dialogRequest(
  cache: FolderCache, dialog: Dialog, caller: AbortSignal, match = matchFilters, observer?: ChoiceCheck,
  starts?: StartFolders, startDeadline = START_DEADLINE_MS,
) {
  const isSaving = dialog.kind === "save";
  const allowsSeveral = !isSaving && dialog.allowsSeveral === true;
  const expected = !isSaving && dialog.picks === "folders" ? "directory" : "file";
  const allowsCurrentFolder = "allowsCurrentFolder" in dialog && dialog.allowsCurrentFolder;
  const listeners = new Set<() => void>();
  let resolve!: (outcome: DialogResult) => void;
  const result = new Promise<DialogResult>(done => { resolve = done; });
  let state: DialogState | undefined;
  let creating = false;
  let leave: (() => void) | undefined;

  const filters = dialog.filters ?? [];
  let preparing: AbortController | undefined;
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

  let selection: { controller: AbortController; read: Promise<DirectoryIdentities | undefined> } | undefined;
  let checking: AbortController | undefined;
  let changedSave: AbortController | undefined;

  let draft: { cancel: () => void; read: () => Promise<DirectoryIdentities | undefined> } | undefined;
  let replaceable: DialogState | undefined;

  function saveDestination(next: DialogState | undefined) {
    if (!next?.snapshot || next.snapshot.error || !next.name || !isTextName(next.name)
      || Buffer.byteLength(next.name) > 255) return;
    const { name, path, snapshot } = next;
    const row = folderIndex(snapshot).get(name);
    if (!row || row.kind === "file") return { name, path, snapshot, existingFile: !!row };
  }

  function observeDraft(next: DialogState | undefined, previous: DialogState | undefined, check: ChoiceCheck) {
    if (next && next.path === previous?.path && next.name === previous.name && next.snapshot === previous.snapshot) return;
    draft?.cancel();
    draft = undefined;
    // A refresh with the same draft must not adopt the identity of a replacement.
    if (previous?.snapshot && previous.name === next?.name) return;
    const destination = saveDestination(next);
    if (!destination) return;
    const { name, path, snapshot, existingFile } = destination;
    const controller = new AbortController();
    let timer: ReturnType<typeof setTimeout> | undefined;
    let answer: Promise<DirectoryIdentities | undefined> | undefined;
    const read = () => {
      clearTimeout(timer);
      if (answer) return answer;
      answer = cache.observeSaveName(path, name, snapshot, controller.signal, check.identify).catch(() => undefined);
      void answer.then(result => {
        // Retire only this draft. The unchanged name now needs an explicit review.
        if (state && draft?.read === read && (!result || !validSaveEvidence(result, existingFile))) {
          draft = undefined;
          publish({ ...state });
        }
      });
      return answer;
    };
    draft = { read, cancel: () => { clearTimeout(timer); controller.abort(); } };
    if (previous?.snapshot) timer = setTimeout(read, DRAFT_SETTLE_MS);
    else void read();
  }

  function choiceKind({ path, selected, visible }: DialogState) {
    if (!visible || visible.error) return;
    // Kit checks the actual folder. Here only the first name under the Files folder
    // matters, so Work/.git is eligible but .hidden/Work is not.
    if (allowsCurrentFolder) {
      const top = path ? path.split("/", 1) : selected;
      if (top.some(name => !isNameKey(name)
        || (name.startsWith("\0") ? nameBytes(name)[0] === 0x2e : name.startsWith(".")))) {
        return;
      }
    }
    if (!selected.length) return allowsCurrentFolder && path ? "eligible" : undefined;
    if ((!allowsSeveral && selected.length !== 1) || new Set(selected).size !== selected.length) return;
    const rows = folderIndex(visible);
    if (!selected.every(name => rows.get(name)?.kind === expected)) return;
    return selected.length > MAX_CHOICES ? "tooMany" : "eligible";
  }

  function openChoice(shown: DialogState) {
    if (isSaving || shown !== state || shown.isMatching || !shown.snapshot
      || cache.get(shown.path, true) !== shown.snapshot) return;
    const kind = choiceKind(shown);
    if (kind === "tooMany") return { kind, limit: MAX_CHOICES } as const;
    // Narrowing an oversized selection cannot supply the missing evidence.
    if (kind) return { kind: observer && !selection ? "reselect" : kind } as const;
  }

  // Kit can report a replacement before the watch fires, even when the
  // folder still looks identical. Retire the evidence before awaiting I/O.
  async function refreshChangedSave(shown: DialogState, attempt: AbortController) {
    if (!isSaving || state !== shown || checking !== attempt || attempt.signal.aborted) return;
    draft?.cancel();
    draft = undefined;
    replaceable = undefined;
    changedSave = attempt;
    checking = undefined;
    await cache.prepareForOpen(shown.path);
    if (state === shown) publish({ ...shown });
  }

  // Only an explicit review can replace evidence lost on refresh. The
  // reviewed view still needs its own Save and, if occupied, Replace.
  function reviewFor(shown: DialogState) {
    if (!isSaving || !observer || draft || shown !== state || shown.isMatching || hasNavigationSelection(shown)) return;
    const destination = saveDestination(shown);
    if (!destination) return;
    const { name, path, snapshot } = destination;
    return async () => {
      if (state !== shown || cache.get(path) !== snapshot || (checking && !checking.signal.aborted)) return;
      const attempt = new AbortController();
      checking = attempt;
      const read = cache.observeSaveName(path, name, snapshot, attempt.signal, observer.identify).catch(() => undefined);
      const answer = await read;
      if (state !== shown || attempt.signal.aborted) return;
      checking = undefined;
      if (!answer || !validSaveEvidence(answer, destination.existingFile) || cache.get(path) !== snapshot) return;
      draft = { read: () => read, cancel: () => attempt.abort() };
      publish({ ...shown });
    };
  }

  function publish(next: DialogState | undefined, didSelect = false) {
    const previous = state;
    state = next && Object.freeze(next);
    replaceable = undefined;
    if (observer && isSaving) observeDraft(next, previous, observer);
    // A refresh or a filter switch must never take new evidence for an
    // existing name. Only an explicit selection in the shown list can.
    const clearedSelection = !!previous?.selected.length && !next?.selected.length;
    if (observer && !isSaving && (didSelect || clearedSelection || !next || next.snapshot !== previous?.snapshot)) {
      selection?.controller.abort();
      selection = undefined;
      if (next?.snapshot && (didSelect || !next.selected.length) && choiceKind(next) === "eligible") {
        const controller = new AbortController();
        const read = cache.observeChoice(next, next.snapshot, controller.signal, observer.identify).catch(() => undefined);
        selection = { controller, read };
        // A failed read retires only its own selection, even across filter changes.
        void read.then(answer => {
          if (!answer && state && selection?.controller === controller) {
            selection = undefined;
            publish({ ...state });
          }
        });
      }
    }
    // An abort listener can immediately confirm the new selection.
    checking?.abort();
    // Keep the change visible through the reload, until review or a new destination.
    if (changedSave && (!next || draft || next.name !== previous?.name || next.path !== previous?.path)) {
      const rejected = changedSave;
      changedSave = undefined;
      rejected.abort();
    }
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
    if (selection && selected.length && selected.length < current.selected.length) {
      // Project a pending or completed batch in the same order as the rows.
      const kept = new Set(selected);
      const names = current.selected;
      selection.read = selection.read.then(answer => answer && {
        directory: answer.directory,
        entries: answer.entries.filter((_, index) => kept.has(names[index])),
      });
    }
    publish({ ...current, filter, visible, selected });
  }

  function finish(outcome: DialogResult) {
    if (!state) {
      return;
    }
    preparing?.abort();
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
    // A selected link can disappear or become a regular file under the
    // same key. Never turn it or the remaining subset into a choice.
    const previous = state.snapshot;
    const selected = previous && state.selected.some(key => folderIndex(previous).get(key)?.kind === "symlink"
      && folderIndex(snapshot).get(key)?.kind !== "symlink") ? Object.freeze([]) : state.selected;
    const files = filters.length && !snapshot.error ? snapshot.entries.filter(entry => entry.kind === "file") : [];
    if (!files.length) {
      applyOnMatch = false;
      publish({ ...state, selected, snapshot, visible: snapshot, isMatching: false });
      return;
    }
    pending = new AbortController();
    const { signal } = pending;
    publish({ ...state, selected, snapshot, visible: filtered(snapshot, state.filter), isMatching: true });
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

  // The first of the folders that can be read now. Reading them is what proves it.
  async function startFolder(signal: AbortSignal) {
    if (!starts) return;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const late = new Promise<undefined>(done => { timer = setTimeout(() => done(undefined), startDeadline); });
    const find = async () => {
      for (const candidate of await starts(signal)) {
        const path = await cache.prepareFolderHint(cache.folderBytes(candidate), signal);
        if (signal.aborted) return;
        if (path !== undefined) return path;
      }
    };
    try {
      return await Promise.race([find().catch(() => undefined), late]);
    } finally {
      clearTimeout(timer);
    }
  }

  // Only present a listing once the initial destination is known. An
  // existing file supplies both parts. For a new file the separate hints
  // take priority. A byte-only leaf must never become a different name.
  async function start() {
    const pin = new AbortController();
    preparing = pin;
    function show(path: string, name: string) {
      if (pin.signal.aborted || !state) return;
      preparing = undefined;
      void visit(path);
      if (state) publish(isSaving ? { ...state, path, name } : { ...state, path });
    }
    try {
      const folder = dialog.folder === undefined ? undefined : Buffer.from(dialog.folder);
      let path: string | undefined;
      let name = isSaving ? dialog.name ?? "" : "";
      if (isSaving && dialog.file !== undefined) {
        const file = Buffer.from(dialog.file);
        const slash = file.lastIndexOf(47);
        const basename = file.subarray(slash + 1);
        const leaf = nameKey(basename);
        if (basename.length <= 255 && isNameKey(leaf)) {
          const parent = await cache.prepareFolderHint(file.subarray(0, slash), pin.signal);
          if (pin.signal.aborted) return;
          const snapshot = parent === undefined ? undefined : cache.get(parent);
          if (parent !== undefined && snapshot && !snapshot.error) {
            const row = folderIndex(snapshot).get(leaf);
            if (leaf.startsWith("\0")) return show(parent, "");
            if (row?.kind === "file") return show(parent, leaf);
            if (!row) {
              path = parent;
              name ||= leaf;
            }
          }
        }
      }
      if (folder) path = await cache.prepareFolderHint(folder, pin.signal) ?? path;
      path ??= await startFolder(pin.signal);
      show(path ?? "", name);
    } catch {
      if (!pin.signal.aborted) dispose();
    } finally {
      pin.abort();
    }
  }

  const hint = dialog.filter;
  const filter = hint !== undefined && Number.isInteger(hint) && hint >= 0 && hint < filters.length
    ? hint : filters.length ? 0 : undefined;
  const initial = { path: "", selected: Object.freeze([]), direction: "ascending", filters, filter, isMatching: false } as const;
  state = Object.freeze(isSaving ? { ...initial, name: dialog.name ?? "" } : {
    ...initial,
    ...("access" in dialog && dialog.access ? { access: dialog.access } : {}),
    ...(dialog.picks === "folders" ? { picksFolders: true } : {}),
  });
  if (caller.aborted) {
    cancel();
  } else if (!supported(dialog)) {
    finish({ kind: "unsupported" });
  } else {
    caller.addEventListener("abort", cancel, { once: true });
    if (starts || dialog.folder !== undefined || (isSaving && dialog.file !== undefined)) void start();
    else void visit("");
  }

  return {
    allowsSeveral,
    openChoice,
    reviewFor,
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
    // Changing the answer retires an in-flight pin but keeps the evidence
    // from when these files were selected.
    setAccess(shown: DialogState, access: FileAccess) {
      if (state === shown && shown.access && access !== shown.access && (access === "save" || access === "read")) {
        publish({ ...shown, access });
      }
    },
    update(shown: DialogState, change: Partial<WindowState> & { readonly name?: string }) {
      if (!state || state !== shown) {
        return;
      }
      const path = change.path ?? state.path;
      const moved = path !== state.path;
      const isEditingName = isSaving && change.name !== undefined && hasNavigationSelection(state);
      const selected = change.selected ?? (moved || isEditingName ? [] : state.selected);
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
      if (moved || preparing) {
        preparing?.abort();
        preparing = undefined;
        void visit(path);
      }
      if (state === shown) {
        publish(updated, change.selected !== undefined);
        // A listener can change the request again before this call returns.
        return updated;
      }
    },
    // Keep the operation on the request even if its view unmounts. The
    // refreshed listing alone cannot prove which folder now has this name.
    async createFolder(shown: DialogState, name: string) {
      if (!isSaving || creating || !state || shown !== state || !shown.snapshot || shown.snapshot.error
        || cache.get(shown.path) !== shown.snapshot) return false;
      creating = true;
      try {
        // Retire a pending check or Replace before touching the directory.
        publish({ ...shown });
        if (!state || state.selected !== shown.selected) return false;
        return { confirmed: await cache.createFolder(shown.path, name) };
      } finally {
        creating = false;
      }
    },
    // Only a checked Save can ask the caller to offer Replace. The answer
    // must refer to this same view, even if the next view looks identical.
    async confirm(shown: DialogState, action?: "replace" | "read"): Promise<"askReplace" | undefined> {
      if (creating || !state || state !== shown || shown.isMatching || !shown.snapshot || shown.snapshot.error) {
        return;
      }
      const snapshot = shown.snapshot;
      const target = (name: string) => !name ? shown.path : shown.path ? `${shown.path}/${name}` : name;
      let choice: DialogResult;
      let names = shown.selected;
      let existingFile = false;
      const replace = action === "replace";
      if (isSaving) {
        if ((observer && !draft) || hasNavigationSelection(shown)) return;
        const { name } = shown;
        if (!name || !isTextName(name)) return;
        const existing = folderIndex(snapshot).get(name);
        if (existing && existing.kind !== "file") return;
        existingFile = !!existing;
        if (replace && (!existingFile || (observer && replaceable !== shown))) return;
        if (!replace && existingFile && !observer) return;
        // A Replace prompt authorizes one attempt, even if the disk refuses it.
        replaceable = undefined;
        names = [name];
        choice = { kind: "confirmed", target: target(name) };
      } else {
        if (openChoice(shown)?.kind !== "eligible") return;
        // Kit represents the shown folder by one empty name, with
        // the identity observed when its listing became the choice.
        if (!names.length) names = [""];
        choice = allowsSeveral
          ? { kind: "confirmed", targets: names.map(target) }
          : { kind: "confirmed", target: target(names[0]) };
        if (shown.access) {
          // A disabled, unchecked box can only narrow the answer. The
          // desktop still decides which originals can be changed.
          choice = { ...choice, access: action === "read" ? "read" : shown.access };
        }
      }
      // The watch may not have delivered a change yet. A changed choice
      // or listing invalidates an outstanding confirmation, including Replace.
      let attempt: AbortController | undefined;
      try {
        if (observer) {
          const previous = checking;
          attempt = new AbortController();
          checking = attempt;
          previous?.abort();
          if (state !== shown || attempt.signal.aborted) return;
          const identities = await (isSaving ? draft?.read() : selection?.read);
          if (state !== shown || attempt.signal.aborted || !identities || cache.get(shown.path) !== snapshot) return;
          if (isSaving && !validSaveEvidence(identities, existingFile)) return;
          if (isSaving && existingFile && !replace) {
            // First Save flushes any typing delay before asking to replace.
            replaceable = shown;
            return "askReplace";
          }
          const picked = { path: shown.path, names, identities };
          const pin = attempt;
          if (!await observer.check(picked, pin.signal, () => refreshChangedSave(shown, pin)) || pin.signal.aborted) return;
        }
        await cache.prepareForOpen(shown.path);
      } catch {
        if (state === shown && !attempt?.signal.aborted) {
          dispose();
        }
        return;
      }
      if (!attempt?.signal.aborted && state === shown && cache.get(shown.path) === snapshot) {
        // Closing a confirmed dialog must not cancel its accepted check.
        checking = undefined;
        finish(shown.filter === undefined ? choice : { ...choice, filter: shown.filter });
      }
    },
  };
}
