// The compositor's feed to the desktop's one program (kit/apps/shell), read once for the process:
// what the parts' controllers watch outside the tree (kit/docs/app-structure.md). The menu bar's are
// useFocusedApp and useBarCenter.
//
// The compositor hands the pieces that ask for it (`readsShellFeed` in the program's declaration,
// `feed = yes` in its piece file) a descriptor of their own: the read end of a socket, with
// nothing on disk, so that no other process can read it. kit-react takes it, makes it
// close-on-exec and gives the program its number through `shellFeed()` (kit/docs/shell-surfaces.md,
// "The compositor's feed"). It carries JSON lines: `{"feed":1}` first (the feed's version), then
// the current state at once and one line at each change:
//
// - `{"focus":{"app_id":"com.rougeos.Tasks","title":"Tasks"}}` or `{"focus":null}` (T431). The line
//   names the focused toplevel window, never a surface of the shell; a popup changes nothing; a
//   dialog is a window of its own and is named with the app id it set. A slow reader is not
//   blocked: only the latest state waits for it.
// - For the piece that takes the system keys (`takesSystemKeys`, `keys = system`; T555), the
//   state line also says `"capsLock"` (true while Caps Lock is on), and each system key pressed
//   is a line of its own, `{"key":"volumeUp","repeat":false}`: an event, not a state, so every one
//   comes, in order. A held level repeats (`"repeat":true`), from the compositor. Read here are
//   Caps Lock, and the volume's three keys (step 2); the other keys change nothing until their
//   levels come (kit/docs/proposals/bar-center-piece.md).
// - For the piece that has the launcher (`launcherSurface`, `launcher = …`; T972), the state line
//   also says `"launcher":"closed"` or `"opened"`, from the first on: the compositor keeps its panel
//   off the screen until its key. `"launcherOpenings":3` beside it is how often it was on the screen:
//   one that came and went between two lines is told from that. `{"launcher":"wanted"}` is a line of
//   its own, when the key found no panel ready. The program can say one thing back,
//   `{"launcher":"open","opening":3}` (`askForLauncher`), and only once it has read `"closed"`.
// - For the piece that is told how each app is (`readsAppStates`, `apps = yes`; T662), the state line
//   also has `"apps"` and `"programs"`, and the focus names one of them (desktop/compositor/README.md,
//   "How each app is"). It can say two things back: ask them whether they answer (`askApps`), and end
//   a program that is no app (`endProgram`). A part reads them joined with how their starts went:
//   @rouge-kit/shell-app-states.
//
// A field not known here is ignored, never an error: later versions add to the lines.
//
// What the feed says of a window (its app id, its title) is that window's claim, set by its
// client: shown, never trusted (focusedAppName.tsx). A window mapped again comes back with an
// empty app id until its client sets it: that is no app, and nothing is shown.
//
// Without a feed (the canvas, macOS, a process the compositor did not start), there is no focused
// window, no Caps Lock and no key. A feed of another version is said once and not
// read.
//
// Threads: the descriptor is the process's, and the app's code runs in a worker thread
// (packages/cli/node/launch.mjs), which shares the process's descriptors. It is opened once, at
// its first use, as a socket on the worker's own event loop (non-blocking: no thread of Node's
// pool waits on it), and kept for the life of the process. Nothing else is opened or closed.
import { writeSync } from "node:fs";
import { Socket } from "node:net";
import { log, shellFeed } from "@rouge-kit/react/platform";

//
// Types.
//

/** A system key the desktop acts on, by its name on the feed. */
export type SystemKey = "volumeUp" | "volumeDown" | "mute";

/** How the launcher's panel stands: on the screen or off it. */
export type LauncherState = "opened" | "closed";

/** What became of it, or that its key found none ready. */
export type LauncherEvent = LauncherState | "wanted";

export interface FocusedApp {
  /** The window's app id, as its client set it (ours are reverse-DNS: `com.rougeos.Tasks`). */
  readonly appId: string;
  /** The window's title; empty when it has none. */
  readonly title: string;
}

/** Who a program is to the compositor: an app by the id of the unit it runs in, or a program by itself
 *  by a number of the compositor's, never given again. */
export type AppKey = { readonly id: string } | { readonly program: number };

/** An app that has a connection to the compositor, or is opening. */
export interface ToldApp {
  readonly id: string;
  readonly windows: number;
  readonly answers: boolean;
  /** Since when, in milliseconds of the machine's steady clock; `isLate`: a window of it waits, 10 s on. */
  readonly opening: { readonly since: number; readonly isLate: boolean } | undefined;
}

/** A program with a window that is no app the system knows. */
export interface ToldProgram {
  readonly program: number;
  /** What its window in front says of itself: to be shown, never trusted. */
  readonly claimed: FocusedApp;
  readonly windows: number;
  readonly answers: boolean;
}

/** How each app is, all of it at each change. */
export interface ToldApps {
  readonly apps: readonly ToldApp[];
  readonly programs: readonly ToldProgram[];
  /** Whose window has the keyboard. */
  readonly focus: AppKey | undefined;
}

//
// Constants.
//

/** The version of the feed that is read here. */
const FEED_VERSION = 1;

/** The keys the desktop acts on; a key line naming another is skipped. */
const SYSTEM_KEYS: ReadonlySet<string> = new Set<SystemKey>(["volumeUp", "volumeDown", "mute"]);

/** More than this without a line end is not a line of the feed: it is dropped, and said once. */
const MOST_PENDING = 64 * 1024;

//
// The feed, read once for the process.
//

const focusListeners = new Set<(app: FocusedApp | undefined) => void>();
const capsLockListeners = new Set<(isOn: boolean | undefined) => void>();
const keyListeners = new Set<(key: SystemKey, isRepeat: boolean) => void>();
const launcherListeners = new Set<(event: LauncherEvent) => void>();
const appsListeners = new Set<(told: ToldApps | undefined) => void>();
let focus: FocusedApp | undefined;
let capsLock: boolean | undefined;
let launcher: LauncherState | undefined;
let launcherOpenings: number | undefined;
let toldApps: ToldApps | undefined;
let toldAppsLine = "";
let isOpened = false;

function publishFocus(app: FocusedApp | undefined): void {
  if (app?.appId === focus?.appId && app?.title === focus?.title) {
    return;
  }
  focus = app;
  focusListeners.forEach((listener) => listener(app));
}

function publishCapsLock(isOn: boolean | undefined): void {
  if (isOn === capsLock) {
    return;
  }
  capsLock = isOn;
  capsLockListeners.forEach((listener) => listener(isOn));
}

function publishLauncher(state: LauncherState, openings: number | undefined): void {
  const hasMissedOne = state === launcher && openings !== launcherOpenings;
  const events: readonly LauncherState[] = hasMissedOne ? [state === "opened" ? "closed" : "opened", state] : state === launcher ? [] : [state];
  launcher = state;
  launcherOpenings = openings;
  events.forEach((event) => launcherListeners.forEach((listener) => listener(event)));
}

/** `line`: the same one again is no change. */
function publishApps(told: ToldApps | undefined, line: string): void {
  if (line === toldAppsLine) {
    return;
  }
  toldAppsLine = line;
  toldApps = told;
  appsListeners.forEach((listener) => listener(told));
}

function appsOf({ apps, programs, focus: value }: Record<string, unknown>): ToldApps {
  const rows = (v: unknown) => (Array.isArray(v) ? v : []) as readonly (Record<string, unknown> | null)[];
  const openingOf = (v: unknown): ToldApp["opening"] => {
    const { since, late } = (v ?? {}) as { since?: unknown; late?: unknown };
    return typeof since === "number" ? { since, isLate: late === true } : undefined;
  };
  const { id, program } = (value ?? {}) as { id?: unknown; program?: unknown };
  return {
    apps: rows(apps).flatMap((row) =>
      typeof row?.id === "string" && typeof row.windows === "number"
        ? [{ id: row.id, windows: row.windows, answers: row.answers !== false, opening: openingOf(row.opening) }]
        : []),
    programs: rows(programs).flatMap((row) =>
      typeof row?.program === "number" && typeof row.windows === "number"
        ? [{ program: row.program, claimed: focusOf(row) ?? { appId: "", title: typeof row.title === "string" ? row.title : "" }, windows: row.windows, answers: row.answers !== false }]
        : []),
    focus: typeof id === "string" ? { id } : typeof program === "number" ? { program } : undefined,
  };
}

/** The focus a line names, or undefined for a line that names none or is not understood. */
function focusOf(value: unknown): FocusedApp | undefined {
  if (value === null || typeof value !== "object") {
    return undefined;
  }
  const { app_id: appId, title } = value as { app_id?: unknown; title?: unknown };
  return typeof appId === "string" && appId !== "" ? { appId, title: typeof title === "string" ? title : "" } : undefined;
}

function openFeed(): void {
  if (isOpened) {
    return;
  }
  isOpened = true;
  const fd = shellFeed();
  if (fd === undefined) {
    return;
  }
  let socket: Socket;
  try {
    socket = new Socket({ fd, readable: true, writable: false });
  } catch (e) {
    log(`[shell-feed] the compositor's feed could not be opened: ${(e as Error).message}`);
    return;
  }
  let pending = "";
  let version: number | undefined;
  let hasSaidBadLine = false;
  const read = (line: string) => {
    let message: Record<string, unknown>;
    try {
      message = JSON.parse(line);
    } catch {
      if (!hasSaidBadLine) {
        hasSaidBadLine = true;
        log(`[shell-feed] a line of the compositor's feed is not JSON, and lines like it are skipped: ${line.slice(0, 200)}`);
      }
      return;
    }
    if (message === null || typeof message !== "object") {
      return;
    }
    if ("feed" in message) {
      version = typeof message.feed === "number" ? message.feed : undefined;
      if (version !== FEED_VERSION) {
        log(`[shell-feed] the compositor's feed is version ${String(message.feed)}, this program reads ${FEED_VERSION}: nothing of it is shown`);
      }
    }
    if (version !== FEED_VERSION) {
      return;
    }
    if ("focus" in message) {
      publishFocus(focusOf(message.focus));
    }
    if (Array.isArray(message.apps)) {
      const { apps, programs, focus: value } = message;
      const { id, program } = (value ?? {}) as { id?: unknown; program?: unknown };
      publishApps(appsOf(message), JSON.stringify([apps, programs, id, program]));
    }
    if (typeof message.capsLock === "boolean") {
      publishCapsLock(message.capsLock);
    }
    if (typeof message.key === "string" && SYSTEM_KEYS.has(message.key)) {
      const key = message.key as SystemKey;
      const isRepeat = message.repeat === true;
      keyListeners.forEach((listener) => listener(key, isRepeat));
    }
    if (message.launcher === "wanted") {
      launcherListeners.forEach((listener) => listener("wanted"));
    } else if (message.launcher === "opened" || message.launcher === "closed") {
      publishLauncher(message.launcher, typeof message.launcherOpenings === "number" ? message.launcherOpenings : undefined);
    }
  };
  socket.setEncoding("utf8");
  socket.on("data", (chunk: string) => {
    const lines = (pending + chunk).split("\n");
    pending = lines.pop() ?? "";
    if (pending.length > MOST_PENDING) {
      log(`[shell-feed] the compositor's feed sent ${pending.length} characters with no line end; dropped`);
      pending = "";
    }
    lines.filter((line) => line.trim() !== "").forEach(read);
  });
  socket.on("error", (e) => log(`[shell-feed] the compositor's feed failed: ${e.message}`));
  socket.on("close", () => {
    log("[shell-feed] the compositor's feed ended: nothing of it is shown");
    publishFocus(undefined);
    publishCapsLock(undefined);
    publishApps(undefined, "");
  });
}

//
// Watching it.
//

/** The focused app now, and each change of it; returns the way to stop. */
export function watchFocus(listener: (app: FocusedApp | undefined) => void): { readonly now: FocusedApp | undefined; readonly stop: () => void } {
  openFeed();
  focusListeners.add(listener);
  return { now: focus, stop: () => focusListeners.delete(listener) };
}

/** Caps Lock now (undefined: not known), and each change of it; returns the way to stop. */
export function watchCapsLock(listener: (isOn: boolean | undefined) => void): { readonly now: boolean | undefined; readonly stop: () => void } {
  openFeed();
  capsLockListeners.add(listener);
  return { now: capsLock, stop: () => capsLockListeners.delete(listener) };
}

/** Each system key the desktop acts on, as it is pressed or repeats (an event, not a state); returns
 *  the way to stop. */
export function watchSystemKeys(listener: (key: SystemKey, isRepeat: boolean) => void): () => void {
  openFeed();
  keyListeners.add(listener);
  return () => keyListeners.delete(listener);
}

/** How the launcher's panel stands (undefined: the compositor does not show one), and each thing that
 *  becomes of it, in order; returns the way to stop. */
export function watchLauncher(listener: (event: LauncherEvent) => void): { readonly now: LauncherState | undefined; readonly stop: () => void } {
  openFeed();
  launcherListeners.add(listener);
  return { now: launcher, stop: () => launcherListeners.delete(listener) };
}

/** How often the panel was opened, this time included: which opening of it an app is started from. */
export function launcherOpening(): number | undefined {
  return launcherOpenings;
}

/** Asks for the launcher's panel back, as an app that was started from it, at that `opening`, did not
 *  open. The compositor shows it only for the last app started, while nobody has the keyboard for it
 *  and nothing was typed meanwhile; what became of it comes to `watchLauncher`. To be called once
 *  that has said `closed`: before, it is refused. */
export function askForLauncher(opening: number | undefined): void {
  if (opening !== undefined) {
    sayBack("the launcher could not be asked for", { launcher: "open", opening });
  }
}

/** How each app is (undefined: the compositor does not say), and each change of it; returns the way to
 *  stop. For @rouge-kit/shell-app-states, which joins it with how their starts went. */
export function watchApps(listener: (told: ToldApps | undefined) => void): { readonly now: ToldApps | undefined; readonly stop: () => void } {
  openFeed();
  appsListeners.add(listener);
  return { now: toldApps, stop: () => appsListeners.delete(listener) };
}

/** Has the compositor ask the app `id` whether it answers, or every one: at a press on its icon or its
 *  menu, and once a second while a list of the apps is open. What it finds comes to `watchApps`. */
export function askApps(id?: string): void {
  sayBack("the apps could not be asked", { apps: "ask", id });
}

/** Ends a program that is no app (`ToldProgram.program`), by force after 2 s: the person's own word
 *  alone. An app is ended by `forceQuit` (@rouge-kit/system). */
export function endProgram(program: number): void {
  sayBack("a program could not be ended", { apps: "end", program });
}

/** One line to the compositor. Beside the socket that reads: a compositor that hears nothing refuses it
 *  here, and the feed goes on. `failed`: what is logged then. */
function sayBack(failed: string, line: object): void {
  const fd = shellFeed();
  if (fd === undefined) {
    return;
  }
  try {
    writeSync(fd, `${JSON.stringify(line)}\n`);
  } catch (e) {
    log(`[shell-feed] ${failed}: ${(e as Error).message}`);
  }
}
