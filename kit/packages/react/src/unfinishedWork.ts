// An app's work that a quit would cut short, and the quit itself (docs/app-structure.md, "Work under
// way"; T858). The backend holds a quit the person asks for while there is some, and tells the app.

import { createContext } from "react";
import { isCommandLogo, loadHost } from "./platform.ts";
import type { KeyPress } from "./reconciler.ts";
import { hasShellSurfaces, type Surface } from "./surfaces.ts";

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
  /** Command-Q asks the app to quit though nothing in it names Quit, as on a Mac (D63, T3030): in an
   *  ordinary window on our desktop. Never in a piece of the desktop, nor a dialog over another
   *  program's window. */
  readonly isQuitByKey: boolean;
  /** Opens the app's own page of Settings: an app that declares `kit.hasSettings`, on our desktop.
   *  Its Settings command and Command-comma run this where the app handles neither. */
  readonly settings?: (() => void) | undefined;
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
  get isQuitByKey() {
    return isQuitByKeyHere();
  },
  get settings() {
    return process.env.KIT_HAS_SETTINGS === "1" && isQuitByKeyHere() ? openSettingsPage : undefined;
  },
});

/** The Settings command of an app that has settings. Where that does not open them, the log says so and
 *  nothing is drawn: after the person's press it is not expected. */
const openSettingsPage = (): void => {
  const host = loadHost();
  const request = host.OpenRequest && new host.OpenRequest(1);
  const say = (why: string) => console.warn(`kit: Settings was not opened: ${why}`);
  if (!request || !host.openOwnSettings) {
    say("the native module is older than the app");
    return;
  }
  // (Sent before anything is waited for: the press is the one being answered now.)
  host.openOwnSettings("", request).then(([answer]) => {
    if (answer?.kind !== "delivered") say(answer?.kind ?? "no answer");
  }, (error: unknown) => say(String(error)));
};

/** Whether this process is an app on our desktop: a piece of the desktop, which draws shell
 *  surfaces, has no window to quit from, and no Settings command of its own. */
const isQuitByKeyHere = (): boolean =>
  process.platform === "linux" && !hasShellSurfaces() && (process.env.XDG_CURRENT_DESKTOP ?? "").split(":").includes("Rouge");

/** The dialogs over other programs' windows: Command-Q there would close this app's other windows,
 *  which are not the ones in front. */
const othersDialogs = new Set<Surface>();

/** Says that `surface` is such a dialog; returns the function that takes it back. */
export function holdOthersDialog(surface: Surface): () => void {
  othersDialogs.add(surface);
  return () => {
    othersDialogs.delete(surface);
  };
}

/** Command-comma in a window without commands of its own, in an app that has settings: only where
 *  Command is the shortcut key, as the standard shortcut table has it. Returns whether it was that. */
export function settingsByKey(e: KeyPress, surface: Surface | undefined): boolean {
  if (!e.cmd || e.alt || e.shift || e.key !== "," || !isCommandLogo() || e.ctrl || process.env.KIT_HAS_SETTINGS !== "1" || !isQuitByKeyHere() || (surface && othersDialogs.has(surface))) return false;
  // (Once for a key held down, which is taken all the same.)
  if (!e.repeat) openSettingsPage();
  return true;
}

/** A key that nothing in a window without commands of its own took (@rouge-kit/commands decides in one
 *  with them): Command-Q asks the app to quit. Returns whether it was that. `e.cmd` is the platform's
 *  shortcut modifier, Command or Control. */
export function quitByKey(e: KeyPress, surface: Surface | undefined): boolean {
  if (!e.cmd || e.alt || e.shift || e.repeat || e.key.toLowerCase() !== "q" || (isCommandLogo() && e.ctrl) || !isQuitByKeyHere() || (surface && othersDialogs.has(surface))) return false;
  send({ op: "quit", asks: true });
  return true;
}
