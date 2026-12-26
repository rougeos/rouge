import { loadHost, log, type NativeHost } from "@rouge-kit/react/platform";
import { toFilePath } from "./filePath.ts";
import type { ShowAnswer, ShownItem, ShowTurn } from "./showRequests.ts";

/** The one that runs, and one whose request has ended under it. */
const MAX_UNSETTLED = 2;

/**
 * Answers other apps' "Show in Files" in this one, from now on: Files' side of `showInFiles`. Called
 * once, before the app's first render: a request that came earlier waits for it, and no longer than 10
 * seconds. `handler` has 5 seconds to settle; a rejection says nothing of the item. Returns what
 * removes it: a new request then waits, and one that `handler` was called for goes on.
 */
export function serveShowRequests(handler: (request: ShownItem, turn: ShowTurn) => Promise<ShowAnswer>): () => void {
  const host = showHost();
  const turns = new Map<number, AbortController>();
  /** How many calls of `handler` have not settled, those of ended requests among them. */
  let unsettled = 0;

  const show = async (id: number, request: ShownItem) => {
    // Handlers that hang do not pile up.
    if (unsettled >= MAX_UNSETTLED) {
      host.answerShowRequest(id, "", "");
      return;
    }
    unsettled++;
    const ended = new AbortController();
    turns.set(id, ended);
    let answer: ShowAnswer | undefined;
    try {
      answer = await handler(request, {
        signal: ended.signal,
        comeForward: window => host.comeForwardToShow(id, window),
      });
    } catch (error) {
      // Its message may hold a path, which no log of this has: its name and code only.
      const { name, code } = (error ?? {}) as NodeJS.ErrnoException;
      log(`[apps] a request to show an item failed: ${String(name)}${typeof code === "string" ? ` ${code}` : ""}`);
    }
    unsettled--;
    turns.delete(id);
    host.answerShowRequest(id, answer?.kind ?? "", answer?.kind === "unconfirmed" ? answer.reason : "");
  };

  const number: number | null = host.serveShowRequests(json => {
    const event = JSON.parse(json) as { readonly event: "request" | "ended"; readonly id: number };
    if (event.event === "ended") {
      turns.get(event.id)?.abort();
      turns.delete(event.id);
      return;
    }
    // One that ended before this thread came to it is not there to take.
    const asked = host.takeShowRequest(number!, event.id);
    if (asked === null) return;
    const identified = (identity: Uint8Array) => ({ kind: "identified", identity }) as const;
    void show(event.id, {
      folder: toFilePath(asked.folder),
      name: toFilePath(asked.name),
      was: { folder: identified(asked.folderIdentity), item: identified(asked.itemIdentity) },
    });
  });
  if (number === null) {
    throw new Error("serveShowRequests: this app serves them already; call what the first call returned before another");
  }
  return () => host.stopShowRequests(number);
}

type ShowHost = Required<Pick<
  NativeHost,
  "serveShowRequests" | "stopShowRequests" | "takeShowRequest" | "comeForwardToShow" | "answerShowRequest"
>>;

function showHost(): ShowHost {
  const host = loadHost();
  if (!host.takeShowRequest) {
    throw new Error("serveShowRequests: the native module is older than @rouge-kit/apps; build it again");
  }
  return host as ShowHost;
}
