import type { ActiveRequest, FilePath, FileRequest, FileRequestServer, PinnedChoice, PinResult } from "@rouge-kit/apps";
import { mayConfirm } from "@rouge-kit/react";
import type { CheckChoice, Dialog, DialogResult } from "./dialogRequest.ts";
import type { SelectedFiles } from "./folderCache.ts";
import { entryBytes } from "./homeTrash.ts";
import type { startFiles } from "./startFiles.tsx";

type Session = Pick<Awaited<ReturnType<typeof startFiles>>, "requestDialog" | "cache">;
type Request = ReturnType<Session["requestDialog"]>;

interface Pending {
  readonly signal: AbortSignal;
  request?: Request;
}

// Close and service loss abort the caller. Kit can reuse an ended ID
// before the previous request has finished unwinding.
export function fileRequests(session: Session) {
  const requests = new Map<string, Pending>();

  async function choose(
    dialog: Dialog & { readonly id: string }, signal: AbortSignal, check?: CheckChoice, app?: FileRequest["app"],
  ): Promise<DialogResult> {
    const { id, ...choice } = dialog;
    if (signal.aborted) {
      return { kind: "cancelled" };
    }
    if (requests.get(id)?.signal.aborted === false) {
      return { kind: "failed" };
    }
    const pending: Pending = { signal };
    requests.set(id, pending);
    try {
      pending.request = session.requestDialog(choice, signal, check, app);
      const result = await pending.request.result;
      // Close can arrive between a local confirmation and its delivery.
      return result.kind === "confirmed" && signal.aborted ? { kind: "cancelled" } : result;
    } catch {
      return { kind: "failed" };
    } finally {
      if (requests.get(id) === pending) requests.delete(id);
    }
  }

  // Look up the dialog at presentation time. An abort clears the state
  // synchronously even if result delivery is still queued.
  function dialog(id: string): Omit<Request, "dispose" | "result"> | undefined {
    const request = requests.get(id)?.request;
    return request?.get() ? request : undefined;
  }

  function active() {
    const ids: string[] = [];
    for (const [id, pending] of requests) {
      if (!pending.signal.aborted && (!pending.request || pending.request.get())) {
        ids.push(id);
      }
    }
    return ids;
  }

  // Only an in-process caller can choose a transfer destination. Its signal
  // retires the source visit up to admission. The queue owns accepted jobs.
  async function transfer(
    { id, folder }: { readonly id: string; readonly folder?: FilePath },
    operation: "copy" | "move", source: SelectedFiles, signal: AbortSignal,
  ): ReturnType<Session["cache"]["startCopies"]> {
    const selected = { path: source.path, listing: source.listing, entries: [...source.entries] };
    let picked: { path: string; identity: Uint8Array; attempt: AbortSignal } | undefined;
    const result = await choose({ id, folder, kind: "open", picks: "folders", allowsSeveral: false }, signal,
      async ({ path, names, identities }, attempt) => {
        if (attempt.aborted || signal.aborted) return false;
        const { directory, entries: [item] } = identities;
        // Finish even an unprovable choice so the caller gets a refusal.
        picked = directory.kind === "identified" && directory.identity.length
          && item?.kind === "identified" && item.identity.length
          ? { path: path ? path + "/" + names[0] : names[0], identity: new Uint8Array(item.identity), attempt }
          : undefined;
        return true;
      });
    if (signal.aborted || result.kind === "cancelled") return { kind: "canceled" };
    if (result.kind === "failed") return { kind: "failed", code: "EIO" };
    if (result.kind !== "confirmed" || !picked) return { kind: "unsupported" };
    if (picked.attempt.aborted || !("target" in result) || result.target !== picked.path) return { kind: "staleListing" };

    const { cache } = session;
    const { path, identity } = picked;
    let unsubscribe: (() => void) | undefined;
    const release = () => {
      const stop = unsubscribe;
      unsubscribe = undefined;
      stop?.();
    };
    try {
      // Hold the listing through admission even if it exceeds the idle cache budget.
      unsubscribe = cache.subscribe(path, () => {});
      signal.addEventListener("abort", release, { once: true });
      if (signal.aborted) return { kind: "canceled" };
      await cache.prepareForOpen(path);
      if (signal.aborted) return { kind: "canceled" };
      const listing = cache.get(path);
      if (!listing || listing.error) return { kind: "staleListing" };
      const target = { path, listing, chosenIdentity: identity };
      return await (operation === "copy"
        ? cache.startCopies(selected, target, signal)
        : cache.startMoves(selected, target, signal));
    } catch {
      return signal.aborted ? { kind: "canceled" } : { kind: "failed", code: "EIO" };
    } finally {
      signal.removeEventListener("abort", release);
      release();
    }
  }

  return { choose, active, dialog, transfer };
}

let nextWindow = 0;

// Kit supplies the installed app name. The caller's cleaned title and
// button label are plain text only. The parent belongs to the window alone.
export interface FileChooser extends Pick<FileRequest, "id" | "app" | "title" | "acceptLabel" | "parent" | "isModal"> {
  readonly kind: "open" | "save";
  readonly allowsSeveral: boolean;
  readonly hasDestinationHint: boolean;
  readonly check: { readonly kind: "checking" } | Exclude<PinResult, { kind: "pinned" | "superseded" }> | undefined;
  readonly dialog: Omit<Request, "dispose" | "result">;
  /** Use as the Window key. Kit can reuse the request id before unmount. */
  readonly windowKey: number;
  /** Pass to that Window as onShown. */
  readonly presented: () => void;
}

export function fileRequestServer(session: Session) {
  const files = fileRequests(session);
  const pending = new Map<string, { signal: AbortSignal; isWaitingForPerson: boolean }>();
  const listeners = new Set<() => void>();
  let views: readonly FileChooser[] = [];

  function publish(next: readonly FileChooser[]) {
    views = next;
    for (const notify of listeners) {
      try {
        notify();
      } catch {
        // A broken subscriber cannot settle or abandon another app's request.
      }
    }
  }

  const server: FileRequestServer = {
    serves: ["openFiles", "openSeveralFiles", "openFolders", "openSeveralFolders", "save", "filters", "access"],
    active() {
      const active: ActiveRequest[] = [];
      for (const [id, state] of pending) {
        if (!state.signal.aborted) active.push({ id, isWaitingForPerson: state.isWaitingForPerson });
      }
      return active;
    },
    async choose(request, turn) {
      const { id, kind, folder, app, title, acceptLabel, parent, isModal } = request;
      if (turn.signal.aborted) return { kind: "canceled" };
      if (pending.get(id)?.signal.aborted === false || (kind !== "save" && kind !== "open")
        || ("access" in request && request.access !== undefined
          && (kind !== "open" || (request.access !== "read" && request.access !== "save")))
        || (kind === "open" && request.picks !== "files" && request.picks !== "folders")) {
        throw new Error("Unsupported file request");
      }
      const { filters, filter } = request;
      const allowsSeveral = kind === "open" && request.allowsSeveral;
      const fields: Dialog = kind === "save"
        ? { kind, folder, filters, filter, name: request.name, file: request.file }
        : request.picks === "folders"
          ? { kind, folder, filters, filter, picks: "folders", allowsSeveral, access: request.access, allowsCurrentFolder: true }
          : { kind, folder, filters, filter, picks: "files", allowsSeveral, access: request.access };
      const state = { signal: turn.signal, isWaitingForPerson: false };
      pending.set(id, state);

      let chooser: FileChooser | undefined;
      function showCheck(check: FileChooser["check"]) {
        if (!chooser?.dialog.get() || chooser.check === check) return;
        const before = chooser;
        const after = { ...before, check };
        chooser = after;
        publish(views.map(view => view === before ? after : view));
      }

      // A changed selection can already be checking another attempt when an
      // earlier pin answers. Only the current attempt can release or deliver.
      let current: { signal: AbortSignal; choice?: PinnedChoice; isRejected: boolean } | undefined;
      function release() {
        if (!current) return;
        const { signal, isRejected } = current;
        signal.removeEventListener("abort", release);
        current = undefined;
        if (!isRejected) turn.releaseChoice();
        showCheck(undefined);
      }
      const check: CheckChoice = async ({ path, names, identities }, signal, refreshChangedSave) => {
        const attempt: typeof current = { signal, isRejected: false };
        current = attempt;
        signal.addEventListener("abort", release, { once: true });
        const pin = turn.pinChoice({
          folder: session.cache.folderBytes(path),
          folderIdentity: identities.directory,
          items: names.map((name, i) => ({ name: entryBytes(name), identity: identities.entries[i] })),
        });
        if (attempt === current) showCheck({ kind: "checking" });
        const result = await pin;
        if (attempt !== current || signal.aborted) return false;
        if (result.kind !== "pinned") {
          attempt.isRejected = true;
          if (kind === "save" && result.kind === "changed") {
            await refreshChangedSave();
            if (attempt !== current) return false;
          }
          showCheck(result.kind === "superseded" ? undefined : result);
          return false;
        }
        attempt.choice = result.choice;
        return true;
      };

      try {
        const answer = files.choose({ id, ...fields }, turn.signal, check, app);
        const dialog = files.dialog(id);
        if (dialog) {
          chooser = {
            id, kind, allowsSeveral, app, title, acceptLabel, parent, isModal, check: undefined,
            hasDestinationHint: kind === "save" && (folder !== undefined || request.file !== undefined),
            windowKey: ++nextWindow,
            dialog: {
              ...dialog,
              async confirm(shown, action) {
                if (!mayConfirm() || !state.isWaitingForPerson || pending.get(id) !== state) return;
                return dialog.confirm(shown, action);
              },
            },
            presented() {
              if (dialog.get()) state.isWaitingForPerson = true;
            },
          };
          dialog.subscribe(() => {
            if (dialog.get()) return;
            // A closed window is still handing off until choose settles.
            state.isWaitingForPerson = false;
            publish(views.filter(view => view !== chooser));
          });
          publish([...views, chooser]);
        }
        const result = await answer;
        if (turn.signal.aborted || result.kind === "cancelled") return { kind: "canceled" };
        if (result.kind !== "confirmed" || !current?.choice) throw new Error("File dialog did not finish");
        const { signal, choice } = current;
        signal.removeEventListener("abort", release);
        current = undefined;
        const chosen = { kind: "chosen", choice, filter: result.filter } as const;
        return result.access ? { ...chosen, access: result.access } : chosen;
      } finally {
        if (pending.get(id) === state) pending.delete(id);
        release();
      }
    },
  };
  return {
    server,
    get: () => views,
    subscribe(notify: () => void) {
      listeners.add(notify);
      return () => { listeners.delete(notify); };
    },
  };
}
