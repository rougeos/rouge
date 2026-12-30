// Launches that reach the app (docs/app-structure.md, "Launches"): its own start, and on Linux
// each later one, handed to its one process on the session bus. Who may send one and what it may
// carry is checked in the native module before anything here sees it (kit_core::launch).

import { knowWindow } from "./forgottenWindows.ts";
import { loadHost, log } from "./platform.ts";

/** What a launch asks: show the app; bring back windows after a restart; show these files or folders
 *  (absolute paths); follow a link of a
 *  scheme the app declares (`kit.links`), text that anybody may have written, a web page included; or
 *  run one of the actions the app's declaration exports (`kit.actions`), with its text when it takes
 *  one.
 *
 *  `restore` is the first launch of an app that had windows open when the session ended, on our desktop.
 *  `windows` has the `id`s of those to bring back, from the front to the back: show them, all in one
 *  commit, and no others (the app's other rows may still be on offer to the person). An `id` that the app
 *  no longer knows is passed over. A window without an `id` is not in the list: an app with one window
 *  gets an empty one, and shows its window. It takes the place of the start's `activate` when nobody
 *  pressed for that start, and the launches after it wait until the handler has answered and what it
 *  drew is there, 3 seconds at most. A running app is given one too, when the person takes up the
 *  offer to open what they had.
 *
 *  `isByPress`, of an `activate`: a person asked for this (it came with a press's activation token).
 *  False for a start that the system made by itself (at sign-in, after a crash), and where there
 *  are no such tokens.
 *
 *  `isInNewWindow`, of an `open`: whoever asked wants these in a window of their own, with the open
 *  ones left as they are: open a new one (one, not two, where there is none) and answer with its `id`.
 *
 *  A path is a string. One that is not UTF-8, which Linux allows, is a `Buffer` of its exact bytes:
 *  `node:fs` opens it as it is, and never make text of it to open. */
export type Launch =
  | { readonly kind: "activate"; readonly isByPress: boolean }
  | { readonly kind: "restore"; readonly windows: readonly string[] }
  | { readonly kind: "open"; readonly paths: readonly (string | Buffer)[]; readonly isInNewWindow?: boolean }
  | { readonly kind: "link"; readonly uri: string }
  | { readonly kind: "action"; readonly name: string; readonly input?: string };

/** Which window comes forward for a launch, with the keyboard: the one with this `id`, at once when it
 *  is open, else as the app opens it; `false`: none, as the app refused what was asked; nothing: the
 *  one that the handler's own changes opened, or else the one the person used last. A window that belongs
 *  to another (`<Window parent>`) comes forward only by its `id`. */
export type LaunchAnswer = string | false | void;

/** What an app does with a launch, and its answer. A handler that has to look first (is that folder
 *  still there?) returns a promise of it. After half a second the window used last comes forward. */
export type LaunchHandler = (launch: Launch) => LaunchAnswer | Promise<LaunchAnswer>;

/** Tells the backend what the handlers answered. */
type Answerer = (said: string | false | undefined) => void;

interface Waiting {
  readonly launch: Launch;
  readonly answer?: Answerer;
}

// One list and one queue for the process's JavaScript thread, whichever copy of this module
// registers in it (as closing.ts has them).
interface Launches {
  handlers: Set<LaunchHandler>;
  /** Launches that came before any handler was registered, or while they are held, in order. */
  waiting: Waiting[];
  /** Held (holdLaunches): they wait, handlers or not, until releaseLaunches. */
  isHeld: boolean;
  /** The callers of launchEnvironment that wait for their answer, by request number. */
  asked: Map<number, (environment: Readonly<Record<string, string>>) => void>;
  lastAsked: number;
}
const launches = (): Launches => ((globalThis as any).__kitLaunches ??= { handlers: new Set<LaunchHandler>(), waiting: [], isHeld: false, asked: new Map(), lastAsked: 0 });

/**
 * Calls `handler` with each launch that reaches the app. The launches that came before the first
 * handler was registered (the start's own, a call the bus held while the app started) are given
 * to it at once, in order. Returns a function that removes it, for a controller that registers it
 * in an effect.
 *
 * An app that runs without a window opens it here (its `<Window>`). In an app whose window is open,
 * an `activate` has brought it forward already, and for any other launch it comes forward by what the
 * handler answers. After a close the person made before the app's first render, the launches that came after it wait until the `<Window>` has been told
 * (holdLaunches), whenever the handler was registered. A handler that throws is named in one
 * line of the app's log and does not stop the others.
 */
export function onLaunch(handler: LaunchHandler): () => void {
  const l = launches();
  l.handlers.add(handler);
  if (l.isHeld) return () => void l.handlers.delete(handler);
  for (const waiting of l.waiting.splice(0)) give([handler], waiting);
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
  | Exclude<Launch, { readonly kind: "open" | "activate" }>
  | { readonly kind: "activate"; readonly isByPress?: boolean }
  | { readonly kind: "open"; readonly paths: readonly (string | { readonly bytes: string })[]; readonly isInNewWindow?: boolean };

/** `sent` as the app is given it. */
export function readLaunch(sent: SentLaunch): Launch {
  if (sent.kind === "activate") return { kind: "activate", isByPress: sent.isByPress === true };
  if (sent.kind !== "open") return sent;
  return { ...sent, paths: sentPaths(sent.paths) };
}

/** The paths of a launch or of a drop as the app is given them. */
export function sentPaths(paths: readonly (string | { readonly bytes: string })[]): (string | Buffer)[] {
  return paths.map(path => (typeof path === "string" ? path : Buffer.from(path.bytes, "hex")));
}

/** The backend's `launch`: every handler is called, or it waits for the first. `answer` is told what they
 *  answer, once. Whether a handler was there. */
export function runLaunch(launch: Launch, answer?: Answerer): boolean {
  if (launch.kind === "restore") launch.windows.forEach(knowWindow);
  const l = launches();
  if (l.handlers.size === 0 || l.isHeld) {
    l.waiting.push({ launch, answer });
    if (l.waiting.length > MAX_WAITING) l.waiting.shift();
    return l.handlers.size > 0;
  }
  give([...l.handlers], { launch, answer });
  return true;
}

/**
 * The person closed the window before the app had drawn into it (reconciler.ts,
 * windowClosedByPerson; T569): a launch still waiting for a first handler that asked to show the
 * app (the start's own, or a call the bus held while it started the app) was answered by that
 * window, and the close stands over it. Actions still wait, and a `restore`, which is about other
 * windows too. Returns how many were dropped.
 */
export function dropWaitingShows(): number {
  const l = launches();
  const before = l.waiting.length;
  l.waiting = l.waiting.filter(({ launch }) => launch.kind === "action" || launch.kind === "restore");
  return before - l.waiting.length;
}

/** How many waiting launches ask to show the app (all but actions). */
export function waitingShows(): number {
  return launches().waiting.filter(({ launch }) => launch.kind !== "action").length;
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
  for (const waiting of l.waiting.splice(0)) give([...l.handlers], waiting);
}

/**
 * What a program started now needs in its environment for its window to come forward with the
 * keyboard: pass it on with the program's own (`{ ...own, ...(await launchEnvironment()) }`).
 *
 * It stands for the press the app is answering, so call it first thing in the press's handler. It
 * is good for one window, for a few seconds, and only until the person presses something else;
 * a program started without it opens all the same. Never put it in a command line or a log.
 *
 * From a piece of the desktop's shell on, no window has the keyboard until the program's is there, for five
 * seconds at most. `canOpenNothing` is for a press that may open none, as a row of another program's menu:
 * the keyboard stays where it is.
 *
 * Empty where the desktop has no such thing (macOS).
 */
export function launchEnvironment({ canOpenNothing }: { readonly canOpenNothing?: boolean } = {}): Promise<Readonly<Record<string, string>>> {
  const l = launches();
  const req = ++l.lastAsked;
  return new Promise(resolve => {
    l.asked.set(req, resolve);
    try {
      loadHost().request(JSON.stringify({ op: "activationToken", req, canOpenNothing }));
    } catch (e) {
      log(`[react] no activation token could be asked for: ${(e as Error)?.message ?? e}`);
      answerLaunchEnvironment(req, {});
    }
  });
}

/** The backend's `activationtoken`: the caller that asked has its answer, once. */
export function answerLaunchEnvironment(req: number, environment: Readonly<Record<string, string>>): void {
  const { asked } = launches();
  const answer = asked.get(req);
  asked.delete(req);
  answer?.(environment);
}

/** Calls the handlers, and answers with the first that has something to say. One that fails says nothing,
 *  and does not stop the others. */
function give(handlers: readonly LaunchHandler[], { launch, answer }: Waiting): void {
  const failed = (e: unknown) => log(`[react] an onLaunch handler failed: ${String((e as Error)?.stack ?? e)}`);
  const said = handlers.map(handler => {
    try {
      const answered = handler(launch);
      return answered instanceof Promise ? answered.catch(failed) : answered;
    } catch (e) {
      return failed(e);
    }
  });
  void Promise.all(said).then(all => answer?.(all.find(one => typeof one === "string" || one === false) as string | false | undefined));
}
