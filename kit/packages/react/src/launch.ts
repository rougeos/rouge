// Launches that reach the app (docs/app-structure.md, "Launches"): its own start, and on Linux
// each later one, handed to its one process on the session bus. Who may send one and what it may
// carry is checked in the native module before anything here sees it (kit_core::launch).

import { loadHost, log } from "./platform.ts";

/** What a launch asks: show the app; show these files or folders (absolute paths); follow a link of a
 *  scheme the app declares (`kit.links`), text that anybody may have written, a web page included; or
 *  run one of the actions the app's declaration exports (`kit.actions`), with its text when it takes
 *  one.
 *
 *  A path is a string. One that is not UTF-8, which Linux allows, is a `Buffer` of its exact bytes:
 *  `node:fs` opens it as it is, and never make text of it to open. */
export type Launch =
  | { readonly kind: "activate" }
  | { readonly kind: "open"; readonly paths: readonly (string | Buffer)[] }
  | { readonly kind: "link"; readonly uri: string }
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
  /** The callers of launchEnvironment that wait for their answer, by request number. */
  asked: Map<number, (token: string | undefined) => void>;
  lastAsked: number;
}
const launches = (): Launches => ((globalThis as any).__kitLaunches ??= { handlers: new Set<LaunchHandler>(), waiting: [], isHeld: false, asked: new Map(), lastAsked: 0 });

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

/** A launch as the backend sends it: a path that is not UTF-8 as its bytes in hexadecimal
 *  (kit_core::launch::Launch). */
export type SentLaunch =
  | Exclude<Launch, { readonly kind: "open" }>
  | { readonly kind: "open"; readonly paths: readonly (string | { readonly bytes: string })[] };

/** `sent` as the app is given it. */
export function readLaunch(sent: SentLaunch): Launch {
  if (sent.kind !== "open") return sent;
  return { kind: "open", paths: sent.paths.map(path => (typeof path === "string" ? path : Buffer.from(path.bytes, "hex"))) };
}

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

/**
 * What a program started now needs in its environment for its window to come forward with the
 * keyboard: pass it on with the program's own (`{ ...own, ...(await launchEnvironment()) }`).
 *
 * It stands for the press the app is answering, so call it first thing in the press's handler. It
 * is good for one window, for a few seconds, and only until the person presses something else;
 * a program started without it opens all the same. Never put it in a command line or a log.
 *
 * For a piece of the shell (`<ShellSurface>`). Empty from an ordinary window for now, and where
 * the desktop has no such thing (macOS).
 */
export function launchEnvironment(): Promise<Readonly<Record<string, string>>> {
  const l = launches();
  const req = ++l.lastAsked;
  return new Promise(resolve => {
    l.asked.set(req, token => resolve(token === undefined ? {} : { XDG_ACTIVATION_TOKEN: token }));
    try {
      loadHost().request(JSON.stringify({ op: "activationToken", req }));
    } catch (e) {
      log(`[react] no activation token could be asked for: ${(e as Error)?.message ?? e}`);
      answerLaunchEnvironment(req, undefined);
    }
  });
}

/** The backend's `activationtoken`: the caller that asked has its answer, once. */
export function answerLaunchEnvironment(req: number, token: string | undefined): void {
  const { asked } = launches();
  const answer = asked.get(req);
  asked.delete(req);
  answer?.(token);
}

function call(handler: LaunchHandler, launch: Launch): void {
  try {
    handler(launch);
  } catch (e) {
    log(`[react] an onLaunch handler failed: ${String((e as Error)?.stack ?? e)}`);
  }
}
