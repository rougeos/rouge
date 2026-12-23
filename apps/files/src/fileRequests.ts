import type { CheckChoice, Dialog, DialogResult } from "./dialogRequest.ts";
import type { startFiles } from "./startFiles.tsx";

type Session = Pick<Awaited<ReturnType<typeof startFiles>>, "requestDialog">;
type Request = ReturnType<Session["requestDialog"]>;

interface Pending {
  readonly signal: AbortSignal;
  request?: Request;
}

// Kit gives each call a unique ID and carries Close and service loss on
// its signal, including a cancellation that preceded delivery to Files.
export function fileRequests(session: Session) {
  const requests = new Map<string, Pending>();

  async function choose(
    dialog: Dialog & { readonly id: string }, signal: AbortSignal, check?: CheckChoice,
  ): Promise<DialogResult> {
    const { id, ...choice } = dialog;
    if (signal.aborted) {
      return { kind: "cancelled" };
    }
    if (requests.has(id)) {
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
      requests.delete(id);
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
