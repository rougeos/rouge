// Launches that reach the app (docs/app-structure.md, "Launches"): its own start, and on Linux
// each later one, handed to its one process on the session bus. Who may send one and what it may
// carry is checked in the native module before anything here sees it (kit_core::launch).

import { log } from "./platform.ts";

/** What a launch asks: show the app; show these files or folders (absolute paths); or run one
 *  of the actions the app's declaration exports (`kit.actions`), with its text when it takes one. */
export type Launch =
  | { readonly kind: "activate" }
  | { readonly kind: "open"; readonly paths: readonly string[] }
  | { readonly kind: "action"; readonly name: string; readonly input?: string };

/** What an app does with a launch. */
export type LaunchHandler = (launch: Launch) => void;

// One list and one queue for the process's JavaScript thread, whichever copy of this module
// registers in it (as closing.ts has them).
interface Launches {
  handlers: Set<LaunchHandler>;
  /** Launches that came before any handler was registered, or while they are held, in order. */
  waiting: Launch[];
  /** Held (holdLaunches): they wait, handlers or not, until releaseLaunches. */
  isHeld: boolean;
}
const launches = (): Launches => ((globalThis as any).__kitLaunches ??= { handlers: new Set<LaunchHandler>(), waiting: [], isHeld: false });

/**
 * Calls `handler` with each launch that reaches the app. The launches that came before the first
 * handler was registered (the start's own, a call the bus held while the app started) are given
 * to it at once, in order. Returns a function that removes it, for a controller that registers it
 * in an effect.
 *
 * An app that runs without a window opens it here (its `<Window>`); for an app whose window is
 * open, the window has been brought forward already. After a close the person made before the
 * app's first render, the launches that came after it wait until the `<Window>` has been told
 * (holdLaunches), whenever the handler was registered. A handler that throws is named in one
 * line of the app's log and does not stop the others.
 */
export function onLaunch(handler: LaunchHandler): () => void {
  const l = launches();
  l.handlers.add(handler);
  if (l.isHeld) return () => void l.handlers.delete(handler);
  for (const launch of l.waiting.splice(0)) call(handler, launch);
  return () => {
    l.handlers.delete(handler);
  };
}

/** The most launches that wait for a first handler: an app that never registers one (one that
 *  only ever shows its window) holds no more than these, the oldest dropped first. */
const MAX_WAITING = 64;

/** The backend's `launch`: every handler is called, or it waits for the first. */
export function runLaunch(launch: Launch): void {
  const l = launches();
  if (l.handlers.size === 0 || l.isHeld) {
    l.waiting.push(launch);
    if (l.waiting.length > MAX_WAITING) l.waiting.shift();
    return;
  }
  for (const h of l.handlers) call(h, launch);
}

/**
 * The person closed the window before the app had drawn into it (reconciler.ts,
 * windowClosedByPerson; T569): a launch still waiting for a first handler that asked to show the
 * app (the start's own, or a call the bus held while it started the app) was answered by that
 * window, and the close stands over it. Actions still wait. Returns how many were dropped.
 */
export function dropWaitingShows(): number {
  const l = launches();
  const before = l.waiting.length;
  l.waiting = l.waiting.filter((launch) => launch.kind === "action");
  return before - l.waiting.length;
}

/** How many waiting launches ask to show the app (all but actions). */
export function waitingShows(): number {
  return launches().waiting.filter((launch) => launch.kind !== "action").length;
}

/**
 * The window the app started with was closed before it drew (T569): the `<Window>` that takes it
 * is told so first (its `onClose`, and the render that follows), then the launches that came
 * after the close are handled, in order (reconciler.ts, windowClosedByPerson and claimWindow).
 * Until then they wait, even for a handler already registered.
 */
export function holdLaunches(): void {
  launches().isHeld = true;
}

/** Ends holdLaunches: what waited goes to the handlers, in order (or on to the first one). */
export function releaseLaunches(): void {
  const l = launches();
  l.isHeld = false;
  if (l.handlers.size === 0) return;
  for (const launch of l.waiting.splice(0)) for (const h of l.handlers) call(h, launch);
}

function call(handler: LaunchHandler, launch: Launch): void {
  try {
    handler(launch);
  } catch (e) {
    log(`[react] an onLaunch handler failed: ${String((e as Error)?.stack ?? e)}`);
  }
}
