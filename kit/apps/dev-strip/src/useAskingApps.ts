// The apps with a window that asks for attention, from the compositor's feed to the shell's pieces
// (kit/docs/shell-surfaces.md, "The compositor's feed"; T511). Such a window opened, or asked to
// come forward, without the person having asked for it: it is under the window in front, and may be
// covered whole.
//
// Each line of the feed that has the focus is the whole state: with no `attention` in it, no window
// asks. An app id is what the window's client says it is: shown, and nothing decided from it.
import { Socket } from "node:net";
import { createInterface } from "node:readline";
import { controller, log, shellFeed } from "@rouge-kit/react";
import { useEffect, useState } from "react";

export interface AskingAppsController {
  /** The apps' ids; empty when none asks, or when the strip was given no feed. */
  readonly ids: readonly string[];
}

let ids: readonly string[] = [];
let isOpened = false;
const listeners = new Set<(ids: readonly string[]) => void>();

function publish(next: readonly string[]): void {
  ids = next;
  listeners.forEach(listener => listener(next));
}

/** The ids a line names; undefined for a line that is not the windows' state (the version). */
function askingIn(line: string): readonly string[] | undefined {
  try {
    const said = JSON.parse(line) as { focus?: unknown; attention?: readonly { app_id: string }[] };
    return said.focus === undefined ? undefined : (said.attention ?? []).map(app => app.app_id || "an app with no name");
  } catch (e) {
    log(`[dev-strip] a line of the compositor's feed is skipped: ${(e as Error).message}`);
    return undefined;
  }
}

/** Opened once for the process, and kept: the descriptor is the process's. */
function openFeed(): void {
  const fd = isOpened ? undefined : shellFeed();
  isOpened = true;
  if (fd === undefined) {
    return;
  }
  const socket = new Socket({ fd, readable: true, writable: false });
  socket.on("error", e => log(`[dev-strip] the compositor's feed failed: ${e.message}`));
  socket.on("close", () => publish([]));
  createInterface({ input: socket }).on("line", line => {
    const asking = askingIn(line);
    if (asking !== undefined) {
      publish(asking);
    }
  });
}

export const useAskingApps = controller(function useAskingApps(): AskingAppsController {
  const [shown, setShown] = useState(ids);

  useEffect(() => {
    openFeed();
    listeners.add(setShown);
    setShown(ids);
    return () => void listeners.delete(setShown);
  }, []);

  return { ids: shown };
});
