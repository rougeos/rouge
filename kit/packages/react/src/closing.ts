// The app's last moment as its process ends (docs/app-structure.md, "When the process ends").
//
// An app writes as the person works, and relies on nothing here: a crash, a kill or a power cut
// give no such moment. What this gives is a short time, the same on every platform, to finish a
// write the app holds (a debounced draft), when its last window closes, when it is asked to quit
// and when the system ends it. The process ends when every handler has settled, or at the bound
// (200 ms from the event; kit_core::backend::CLOSING_BOUND), whatever the app is doing then.

import { log } from "./platform.ts";

/** Why the process is about to end: the person closed the app's last window; the app was asked
 *  to quit with its windows open (its Quit command, the Dock, its own call); or the system ended
 *  it (the session ending, an update restarting it, a terminal closed). An app that runs without
 *  a window (`kit.runsWithoutWindow`) never gets `closed`: its window's close leaves its process.
 *  Nor does its Quit command end it (`quit`): that closes its windows. */
export type ClosingReason = "closed" | "quit" | "ended";

/** What an app runs as its process ends. It may return a promise; the wait ends when it settles. */
export type ClosingHandler = (reason: ClosingReason) => void | Promise<void>;

// One list for the process's JavaScript thread, whichever copy of this module registers in it
// (an app's bundle and the canvas's control server each carry their own).
const handlers = (): Set<ClosingHandler> => ((globalThis as any).__kitClosing ??= new Set<ClosingHandler>());

/**
 * Runs `handler` once as the app's process is about to end, with why. Returns a function that
 * removes it again, for a controller that registers it in an effect.
 *
 * Several handlers may be registered; all are called, and the process ends when all have settled
 * or at the bound. A handler that throws or rejects is named in one line of the app's log and
 * does not stop the others. Not called when one of several windows closes, nor after a crash, a
 * kill, a failed start or a power cut.
 */
export function onClosing(handler: ClosingHandler): () => void {
  handlers().add(handler);
  return () => {
    handlers().delete(handler);
  };
}

/** The backend's `closing`: every handler is called, and `done` once all have settled. */
export function runClosing(reason: ClosingReason, done: () => void): void {
  const settled = [...handlers()].map(async (h) => {
    try {
      await h(reason);
    } catch (e) {
      log(`[react] an onClosing handler failed: ${String((e as Error)?.stack ?? e)}`);
    }
  });
  void Promise.all(settled).then(done);
}
