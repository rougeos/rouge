import { loadHost, type AppsAnswer, type NativeHost, type NativeOpenRequest } from "@rouge-kit/react/platform";
import type { Press } from "./takePress.ts";

export interface OpenOptions {
  /** Gives the request up, for a caller that stops waiting. The promise settles at once: a file is
   *  `canceled` if it was not handed over, which it then never is, else `noAnswer`, the app having
   *  or not having it. One that was answered already keeps its answer. An app that was being started is
   *  answered in the same way: `canceled` if it had not been asked to start. */
  readonly signal?: AbortSignal;
  /** The press to open with, taken earlier with `takePress`. Without it, the one the app is answering
   *  at this call. */
  readonly press?: Press;
  /** No press of the person's goes with it, whatever they pressed last: what opens comes up behind
   *  what they are doing. For what the desktop opens by itself. */
  readonly isWithoutPress?: boolean;
  /** Of an open: the app is asked to show what is opened in a window of its own, and to leave those
   *  it has as they are (`Launch.isInNewWindow`). One that does not know the word opens as ever. */
  readonly isInNewWindow?: boolean;
  /** Of `startApp`, by one that sees that the app runs: an app reached on the bus is asked once more,
   *  and one that only its command line reaches is not started a second time (`activated`) and leaves
   *  the keyboard with the window in front. */
  readonly isAlreadyRunning?: boolean;
}

/** One request to the native module, for `count` answers. `send` gives none where the module does not
 *  have the operation. It is sent before anything is waited for: what it opens comes forward for the
 *  press that the app is answering at that moment. */
export async function ask(
  count: number,
  options: OpenOptions | undefined,
  send: (host: NativeHost, request: NativeOpenRequest) => Promise<AppsAnswer[]> | undefined,
): Promise<readonly AppsAnswer[]> {
  const signal = options?.signal;
  if (signal?.aborted) {
    return Array.from({ length: count }, () => ({ kind: "canceled" }));
  }
  const host = loadHost();
  const request = host.OpenRequest && new host.OpenRequest(count);
  const press = options?.press;
  if (press) {
    if (!request?.press) {
      throw new Error("the native module is older than @rouge-kit/apps; build it again");
    }
    request.press(press);
  }
  if (options?.isWithoutPress) {
    if (!request?.withoutPress) {
      throw new Error("the native module is older than @rouge-kit/apps; build it again");
    }
    request.withoutPress();
  }
  if (options?.isInNewWindow) {
    if (!request?.inNewWindow) {
      throw new Error("the native module is older than @rouge-kit/apps; build it again");
    }
    request.inNewWindow();
  }
  if (options?.isAlreadyRunning) {
    if (!request?.runsAlready) {
      throw new Error("the native module is older than @rouge-kit/apps; build it again");
    }
    request.runsAlready();
  }
  const asked = request && send(host, request);
  if (!asked) {
    throw new Error("the native module is older than @rouge-kit/apps; build it again");
  }
  if (!signal) {
    return asked;
  }
  return new Promise((resolve, reject) => {
    const giveUp = () => resolve(request.giveUp());
    signal.addEventListener("abort", giveUp, { once: true });
    asked.then(resolve, reject).finally(() => signal.removeEventListener("abort", giveUp));
  });
}
