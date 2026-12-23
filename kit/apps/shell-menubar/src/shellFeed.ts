// The compositor's feed to the menu bar, read once for the process: what the bar's controllers
// (useFocusedApp, useBarCenter) watch outside the tree (kit/docs/app-structure.md).
//
// The compositor hands the pieces that ask for it (`readsShellFeed` in the bar's declaration,
// `feed = yes` in its piece file) a descriptor of their own: the read end of a socket, with
// nothing on disk, so that no other process can read it. The launcher takes it, makes it
// close-on-exec and gives the bar its number through `shellFeed()` (kit/docs/shell-surfaces.md,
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
//   comes, in order. A held level repeats (`"repeat":true`), from the compositor. This bar reads
//   Caps Lock, the volume's three keys (step 2) and the media keys (step 3); the other keys change
//   nothing until their levels come (kit/docs/proposals/bar-center-piece.md).
//
// A field the bar does not know is ignored, never an error: later versions add to the lines.
//
// What the feed says of a window (its app id, its title) is that window's claim, set by its
// client: shown, never trusted (focusedAppName.tsx). A window mapped again comes back with an
// empty app id until its client sets it: that is no app, and nothing is shown.
//
// Without a feed (the canvas, macOS, a process the compositor did not start), the bar knows of
// no focused window, no Caps Lock and no key. A feed of another version is said once and not
// read.
//
// Threads: the descriptor is the process's, and the app's code runs in a worker thread
// (packages/cli/node/launch.mjs), which shares the process's descriptors. It is opened once, at
// its first use, as a socket on the worker's own event loop (non-blocking: no thread of Node's
// pool waits on it), and kept for the life of the process. Nothing else is opened or closed.
import { Socket } from "node:net";
import { log, shellFeed } from "@rouge-kit/react";

//
// Types.
//

/** A system key this bar acts on, by its name on the feed. */
export type SystemKey = "volumeUp" | "volumeDown" | "mute" | "play" | "next" | "previous";

export interface FocusedApp {
  /** The window's app id, as its client set it (ours are reverse-DNS: `com.rougeos.Tasks`). */
  readonly appId: string;
  /** The window's title; empty when it has none. */
  readonly title: string;
}

//
// Constants.
//

/** The version of the feed this bar reads. */
const FEED_VERSION = 1;

/** The keys this bar acts on; a key line naming another is skipped. */
const SYSTEM_KEYS: ReadonlySet<string> = new Set<SystemKey>(["volumeUp", "volumeDown", "mute", "play", "next", "previous"]);

/** More than this without a line end is not a line of the feed: it is dropped, and said once. */
const MOST_PENDING = 64 * 1024;


//
// The feed, read once for the process.
//

const focusListeners = new Set<(app: FocusedApp | undefined) => void>();
const capsLockListeners = new Set<(isOn: boolean | undefined) => void>();
const keyListeners = new Set<(key: SystemKey, isRepeat: boolean) => void>();
let focus: FocusedApp | undefined;
let capsLock: boolean | undefined;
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
    log(`[menu-bar] the compositor's feed could not be opened: ${(e as Error).message}`);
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
        log(`[menu-bar] a line of the compositor's feed is not JSON, and lines like it are skipped: ${line.slice(0, 200)}`);
      }
      return;
    }
    if (message === null || typeof message !== "object") {
      return;
    }
    if ("feed" in message) {
      version = typeof message.feed === "number" ? message.feed : undefined;
      if (version !== FEED_VERSION) {
        log(`[menu-bar] the compositor's feed is version ${String(message.feed)}, this bar reads ${FEED_VERSION}: no app name is shown`);
      }
    }
    if (version !== FEED_VERSION) {
      return;
    }
    if ("focus" in message) {
      publishFocus(focusOf(message.focus));
    }
    if (typeof message.capsLock === "boolean") {
      publishCapsLock(message.capsLock);
    }
    if (typeof message.key === "string" && SYSTEM_KEYS.has(message.key)) {
      const key = message.key as SystemKey;
      const isRepeat = message.repeat === true;
      keyListeners.forEach((listener) => listener(key, isRepeat));
    }
  };
  socket.setEncoding("utf8");
  socket.on("data", (chunk: string) => {
    const lines = (pending + chunk).split("\n");
    pending = lines.pop() ?? "";
    if (pending.length > MOST_PENDING) {
      log(`[menu-bar] the compositor's feed sent ${pending.length} characters with no line end; dropped`);
      pending = "";
    }
    lines.filter((line) => line.trim() !== "").forEach(read);
  });
  socket.on("error", (e) => log(`[menu-bar] the compositor's feed failed: ${e.message}`));
  socket.on("close", () => {
    log("[menu-bar] the compositor's feed ended: no app name is shown");
    publishFocus(undefined);
    publishCapsLock(undefined);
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

/** Each system key the bar acts on, as it is pressed or repeats (an event, not a state); returns
 *  the way to stop. */
export function watchSystemKeys(listener: (key: SystemKey, isRepeat: boolean) => void): () => void {
  openFeed();
  keyListeners.add(listener);
  return () => keyListeners.delete(listener);
}
