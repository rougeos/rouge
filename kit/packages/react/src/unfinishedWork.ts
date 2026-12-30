// An app's work that a quit would cut short, and the quit itself (docs/app-structure.md, "Work under
// way"; T858). The backend holds a quit the person asks for while there is some, and tells the app.

import { createContext } from "react";
import { loadHost } from "./platform.ts";

/** What the app is doing that a quit would cut short. */
export interface UnfinishedWork {
  /** One line in the person's language: what, and how many. Never the name of a file, a folder, a
   *  disk or a person: any program on the computer can read it. */
  readonly summary: string;
  /** The `id` of the `<Window>` it is in, when it is one window's own. Only the close of that one, and of
   *  the last one, then waits for the app. Without it the close of every window does. */
  readonly windowId?: string;
  /** The person asked the app to quit. Nothing has been taken down: the app shows its question, or
   *  finishes, and calls `quit()` when it is ready to end. Called again if the person asks again. */
  readonly onQuitRequest: () => void;
}

/** What the platform does itself for a window's Quit and Close Window commands, where the app handles
 *  neither (@rouge-kit/commands). */
export interface WindowActions {
  /** Asks the app to quit, as a Mac's Quit does. */
  readonly quit: () => void;
  /** Closes the window, as its close control does. */
  readonly close: () => void;
  /** The app runs without a window (`kit.runsWithoutWindow`): its Quit only closes its windows, and
   *  Command-Q asks for that though the app's shortcut table has no Quit (T2754). Not in a dialog
   *  over another program's window. */
  readonly isQuitByClose: boolean;
}

// One value for the process's JavaScript thread, whichever copy of this module sets it (as
// closing.ts has its handlers).
const kept = (): { work: UnfinishedWork | undefined } => ((globalThis as any).__kitUnfinished ??= { work: undefined });
const send = (request: object): string => loadHost().request(JSON.stringify(request));

/**
 * Says what the app is doing that a quit would cut short, all of it in one value, or `undefined` when
 * there is nothing any more. The last call wins. While it is set, a quit the person asks for calls
 * `onQuitRequest` and the app goes on; so does the close of the last window of an app that ends with
 * its window. A signal does not ask: the app stops safely at once (`onClosing`, `ended`).
 *
 * Returns whether the app may start that work: `false` once the app is quitting, which it may not
 * have been told yet. Then nothing is kept, and the app starts nothing. Call it before each piece of
 * work, the same summary too. With `undefined` it is always `true`.
 */
export function setUnfinishedWork(work: UnfinishedWork | undefined): boolean {
  const k = kept();
  // Sent before it is kept: if the host throws, the next call sends it again. Work is sent each
  // time, since the app may have begun to quit after the last answer.
  if ((work || k.work) && send({ op: "unfinished", summary: work?.summary ?? null, window: work?.windowId }) === "false") return false;
  k.work = work;
  return true;
}

/** Ends the app now, without a question. `onClosing` runs with `quit`. */
export function quit(): void {
  send({ op: "quit" });
}

/** The backend's `quitrequest`. The work may have ended since it was asked: then nothing holds it. */
export function runQuitRequest(): void {
  const { work } = kept();
  if (work) work.onQuitRequest();
  else quit();
}

/** Closes the window whose element is `root`, as the person does; without one, the window they used
 *  last. */
export const closeWindow = (root?: number): void => void send({ op: "closeWindow", root });

/** The actions of the window around the caller: its `<Window>`'s; outside of any, those of the window
 *  the person used last. The canvas gives its entries none, so that a prototype's Close does not close
 *  the canvas. */
export const WindowActionsContext = createContext<WindowActions | undefined>({
  quit: () => send({ op: "quit", asks: true }),
  close: () => closeWindow(),
  // (Read at each use: the launcher sets it, from the declaration.)
  get isQuitByClose() {
    return process.env.KIT_RUNS_WITHOUT_WINDOW === "1";
  },
});
