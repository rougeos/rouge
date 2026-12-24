import type { ActiveRequest, FileRequest, FileRequestServer, PinnedChoice, PinResult } from "@rouge-kit/apps";
import type { CheckChoice, Dialog, DialogResult } from "./dialogRequest.ts";
import { entryBytes } from "./homeTrash.ts";
import type { startFiles } from "./startFiles.tsx";

type Session = Pick<Awaited<ReturnType<typeof startFiles>>, "requestDialog">;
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
    dialog: Dialog & { readonly id: string }, signal: AbortSignal, check?: CheckChoice,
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
      pending.request = session.requestDialog(choice, signal, check);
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

  return { choose, active, dialog };
}

// Kit supplies the installed app name. The caller's cleaned title and
// button label are plain text only. The parent belongs to the window alone.
export interface FileChooser extends Pick<FileRequest, "id" | "app" | "title" | "acceptLabel" | "parent" | "isModal"> {
  readonly kind: "open" | "save";
  readonly allowsSeveral: boolean;
  readonly check: { readonly kind: "checking" } | Exclude<PinResult, { kind: "pinned" | "superseded" }> | undefined;
  readonly dialog: Omit<Request, "dispose" | "result">;
  /** Called for the first frame of this window, never a sibling's. */
  readonly presented: () => void;
}

export function fileRequestServer(session: Awaited<ReturnType<typeof startFiles>>) {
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
    serves: ["openFiles", "openSeveralFiles", "save", "filters"],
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
      if (pending.get(id)?.signal.aborted === false || kind === "saveSeveral"
        || (kind === "open" && request.picks !== "files")) {
        throw new Error("Unsupported file request");
      }
      const { filters, filter } = request;
      const allowsSeveral = kind === "open" && request.allowsSeveral;
      const fields: Dialog = kind === "open"
        ? { kind, folder, filters, filter, picks: "files", allowsSeveral }
        : { kind, folder, filters, filter, name: request.name, file: request.file };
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
        const answer = files.choose({ id, ...fields }, turn.signal, check);
        const dialog = files.dialog(id);
        if (dialog) {
          chooser = {
            id, kind, allowsSeveral, app, title, acceptLabel, parent, isModal, dialog, check: undefined,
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
        return { kind: "chosen", choice, filter: result.filter };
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
