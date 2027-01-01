// The compositor's line to the program of personal setup, as it reads it (T2964; docs/shell-surfaces.md,
// "Personal setup's line"): the displays, the main one first, and how a level stands just after a key for it.
// It says nothing on the line.
import { Socket } from "node:net";
import { log, shellSetup } from "@rouge-kit/react/platform";
import { changeOfLevel, type SystemChange } from "./overlay.ts";

/** The line's form this program knows. */
const VERSION = 1;

let socket: Socket | undefined;
let displays: readonly string[] | undefined;
const displayListeners = new Set<(displays: readonly string[]) => void>();
const levelListeners = new Set<(change: SystemChange) => void>();

/** What a line says; undefined where it is no object. */
function wordsOf(text: string): Record<string, unknown> | undefined {
  try {
    const line: unknown = JSON.parse(text);
    return line !== null && typeof line === "object" ? line as Record<string, unknown> : undefined;
  } catch {
    return undefined;
  }
}

function openLine(): void {
  const fd = shellSetup();
  if (socket || fd === undefined) {
    return;
  }
  socket = new Socket({ fd, readable: true, writable: false });
  let pending = "";
  let version: unknown;
  socket.setEncoding("utf8");
  socket.on("data", (chunk: string) => {
    const lines = (pending + chunk).split("\n");
    pending = lines.pop()!;
    // The version is the first line.
    if (version === undefined && lines.length > 0) {
      version = wordsOf(lines.shift()!)?.setup ?? null;
      if (version !== VERSION) {
        log(`[setup] the compositor's line is of another version than ${VERSION}: no display and no level is known from it`);
      }
    }
    if (version !== VERSION) {
      return;
    }
    for (const line of lines.map(wordsOf)) {
      if (!line) {
        continue;
      }
      const { screens } = line;
      if (Array.isArray(screens) && screens.length > 0 && screens.every(s => typeof s === "string")) {
        displays = screens;
        displayListeners.forEach(listener => listener(screens));
      }
      const change = changeOfLevel(line);
      if (change) {
        levelListeners.forEach(listener => listener(change));
      }
    }
  });
  // The compositor ends this program, or is gone itself.
  socket.on("error", () => {});
}

/** The displays by name, the main one first (undefined: nothing told yet), and each change of them. */
export function watchDisplays(listener: (displays: readonly string[]) => void): { readonly now: readonly string[] | undefined; readonly stop: () => void } {
  openLine();
  displayListeners.add(listener);
  return { now: displays, stop: () => displayListeners.delete(listener) };
}

/** Each time a key has changed a level, as it stands then (an event, not a state); returns the way to stop. */
export function watchLevel(listener: (change: SystemChange) => void): () => void {
  openLine();
  levelListeners.add(listener);
  return () => levelListeners.delete(listener);
}
