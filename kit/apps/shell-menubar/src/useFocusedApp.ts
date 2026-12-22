// The app whose window has the focus, from the compositor's feed to the shell's pieces (T431):
// the menu bar's controller (kit/docs/app-structure.md).
//
// The compositor hands each piece it starts a descriptor of its own, named by ROUGE_SHELL_FEED:
// the read end of a socket, with nothing on disk, so that no other process can read it. It
// carries JSON lines: `{"feed":1}` first (the feed's version), then the current state at once
// and one line at each change, `{"focus":{"app_id":"io.rouge.Tasks","title":"Tasks"}}` or
// `{"focus":null}`. The line names the focused toplevel window, never a surface of the shell; a
// popup changes nothing; a dialog is a window of its own and is named with the app id it set. A
// slow reader is not blocked: only the latest state waits for it. A key the bar does not know is
// ignored, never an error: later versions add to the lines.
//
// What the feed says of a window (its app id, its title) is that window's claim, set by its
// client: shown, never trusted (focusedAppName.tsx). A window mapped again comes back with an
// empty app id until its client sets it: that is no app, and nothing is shown.
//
// Without the variable (the canvas, a process the compositor did not start), the bar knows of no
// focused window and shows nothing. A feed of another version is said once and not read.
//
// Threads: the descriptor is the process's, and the app's code runs in a worker thread
// (packages/cli/node/launch.mjs), which shares the process's descriptors. It is opened once, at
// its first use, as a socket on the worker's own event loop (non-blocking: no thread of Node's
// pool waits on it), and kept for the life of the process. Nothing else is opened or closed. The
// bar starts no child process, so the descriptor's close-on-exec flag does not arise.
import { Socket } from "node:net";
import { controller, log } from "@rouge-kit/react";
import { useEffect, useState } from "react";

//
// Types.
//

export interface FocusedApp {
  /** The window's app id, as its client set it (ours are reverse-DNS: `io.rouge.Tasks`). */
  readonly appId: string;
  /** The window's title; empty when it has none. */
  readonly title: string;
}

export interface FocusedAppController {
  /** The app whose window has the focus; undefined when none has, or when the bar cannot know. */
  readonly app: FocusedApp | undefined;
}

//
// Constants.
//

/** The version of the feed this bar reads. */
const FEED_VERSION = 1;

/** More than this without a line end is not a line of the feed: it is dropped, and said once. */
const MOST_PENDING = 64 * 1024;

//
// The feed, read once for the process.
//

type Listener = (app: FocusedApp | undefined) => void;

const listeners = new Set<Listener>();
let latest: FocusedApp | undefined;
let isOpened = false;

function publish(app: FocusedApp | undefined): void {
  if (app?.appId === latest?.appId && app?.title === latest?.title) {
    return;
  }
  latest = app;
  listeners.forEach((listener) => listener(app));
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
  const named = process.env.ROUGE_SHELL_FEED;
  if (named === undefined) {
    return;
  }
  const fd = Number(named);
  if (!/^\d+$/.test(named) || fd < 3) {
    log(`[menu-bar] ROUGE_SHELL_FEED is not a descriptor: ${named}`);
    return;
  }
  let socket: Socket;
  try {
    socket = new Socket({ fd, readable: true, writable: false });
  } catch (e) {
    log(`[menu-bar] the focus feed could not be opened: ${(e as Error).message}`);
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
        log(`[menu-bar] a line of the focus feed is not JSON, and lines like it are skipped: ${line.slice(0, 200)}`);
      }
      return;
    }
    if (message === null || typeof message !== "object") {
      return;
    }
    if ("feed" in message) {
      version = typeof message.feed === "number" ? message.feed : undefined;
      if (version !== FEED_VERSION) {
        log(`[menu-bar] the focus feed is version ${String(message.feed)}, this bar reads ${FEED_VERSION}: no app name is shown`);
      }
    }
    if ("focus" in message && version === FEED_VERSION) {
      publish(focusOf(message.focus));
    }
  };
  socket.setEncoding("utf8");
  socket.on("data", (chunk: string) => {
    const lines = (pending + chunk).split("\n");
    pending = lines.pop() ?? "";
    if (pending.length > MOST_PENDING) {
      log(`[menu-bar] the focus feed sent ${pending.length} characters with no line end; dropped`);
      pending = "";
    }
    lines.filter((line) => line.trim() !== "").forEach(read);
  });
  socket.on("error", (e) => log(`[menu-bar] the focus feed failed: ${e.message}`));
  socket.on("close", () => {
    log("[menu-bar] the focus feed ended: no app name is shown");
    publish(undefined);
  });
}

//
// Controller.
//

export const useFocusedApp = controller(function useFocusedApp(): FocusedAppController {
  const [app, setApp] = useState<FocusedApp | undefined>(latest);

  useEffect(() => {
    openFeed();
    setApp(latest);
    listeners.add(setApp);
    return () => {
      listeners.delete(setApp);
    };
  }, []);

  return { app };
});
