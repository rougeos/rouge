// What is in a folder of the dock, the newest first, followed while it changes (T774).
//
// It is read in a thread of its own, with calls that wait. All parts of the desktop share the thread
// that draws, and Node's four file threads are for all of them: a folder that does not answer holds
// this one thread and nothing else. The thread ends when nothing was asked of it for a while.
//
// Newest is by when a file came to be on this disk, not by its last change: an old photo downloaded
// today is new here. (Its birth time; where the disk has none, its last change.)
import type { FSWatcher } from "node:fs";
import type { MessagePort, Worker } from "node:worker_threads";

//
// Types.
//

export interface FolderItem {
  /** The same through a rename. */
  readonly id: string;
  /** The name as on disk: text, or its bytes where they are no text. */
  readonly name: string | Uint8Array;
  readonly isFolder: boolean;
  readonly bornMs: number;
  /** When the file or what is known of it last changed: its content, its name, its rights. */
  readonly changedMs: number;
}

export type FolderReading =
  /** `count` is of all that is in it, `items` the newest. What is hidden is in neither. */
  | { readonly kind: "read"; readonly count: number; readonly items: readonly FolderItem[] }
  /** It is not there, or is no folder. */
  | { readonly kind: "missing" }
  /** It is there, and its content is not given to us. */
  | { readonly kind: "unreadable" };

export interface FollowedFolder {
  readonly end: () => void;
}

interface Answer {
  readonly turn: number;
  readonly reading: FolderReading;
  /** Which folder has the path now; undefined for none. */
  readonly folder: string | undefined;
}

//
// Constants.
//

/** A card holds this many; Open Folder has the rest. */
export const MOST_ITEMS = 60;

/** After a change, before the folder is read: the rest of a burst is read with it. */
const PAUSE_MS = 50;
/** Between two readings, however much changes: this long, and as many times what the last one took. A
 *  folder of 100,000 files, into which a long download goes, then costs a fifth of a processor at most. */
const APART_MS = 500, APART_TIMES = 5;
/** The thread ends when nothing was asked of it for this long. */
const IDLE_MS = 5000;

//
// The thread, one for all folders.
//

let thread: Worker | undefined;
let idle: ReturnType<typeof setTimeout> | undefined;
let lastTurn = 0;
const asked = new Map<number, (answer: Answer | undefined) => void>();

function endThread(): void {
  const ended = thread;
  thread = undefined;
  void ended?.terminate();
}

/** Undefined where no answer comes: the thread broke. */
function ask(path: string | Uint8Array): Promise<Answer | undefined> {
  clearTimeout(idle);
  if (!thread) {
    const { Worker } = process.getBuiltinModule("node:worker_threads");
    // Started from the function's text: an app is bundled in one file, with none beside it to name.
    // With none of this process's options, which may load a development server's code.
    const started = new Worker(`(${serve})(require("node:worker_threads").parentPort, ${MOST_ITEMS})`, { eval: true, execArgv: [] });
    started.unref();
    started.on("message", (answer: Answer) => settle(answer.turn, answer));
    started.on("error", () => {
      if (thread === started) {
        thread = undefined;
        [...asked.keys()].forEach(turn => settle(turn, undefined));
      }
    });
    thread = started;
  }
  const turn = ++lastTurn;
  thread.postMessage({ turn, path });
  return new Promise(resolve => asked.set(turn, resolve));
}

function settle(turn: number, answer: Answer | undefined): void {
  const resolve = asked.get(turn);
  asked.delete(turn);
  if (asked.size === 0) {
    clearTimeout(idle);
    idle = setTimeout(endThread, IDLE_MS);
    idle.unref();
  }
  resolve?.(answer);
}

/** The thread itself. It runs from its own text, so it names nothing of this file. */
function serve(port: MessagePort, most: number): void {
  const { isUtf8 } = process.getBuiltinModule("node:buffer");
  const { lstatSync, readdirSync, statSync } = process.getBuiltinModule("node:fs");
  const HIDDEN = 0x2e, SLASH = Buffer.from("/");

  const isFolderAt = (path: Buffer): boolean => {
    try {
      return statSync(path).isDirectory();
    } catch {
      return false; // a link to nothing
    }
  };

  const look = (path: string | Uint8Array): Omit<Answer, "turn"> => {
    const at = typeof path === "string" ? Buffer.from(path) : Buffer.from(path);
    let folder: string | undefined;
    let names: Buffer[];
    try {
      const facts = statSync(at);
      if (!facts.isDirectory()) {
        return { reading: { kind: "missing" }, folder };
      }
      folder = `${facts.dev}:${facts.ino}`;
      names = readdirSync(at, { encoding: "buffer" });
    } catch (error) {
      const { code } = error as NodeJS.ErrnoException;
      return { reading: { kind: code === "ENOENT" || code === "ENOTDIR" ? "missing" : "unreadable" }, folder };
    }
    const found: { name: Buffer; path: Buffer; ino: number; isFolder: boolean; isLink: boolean; bornMs: number; changedMs: number }[] = [];
    for (const name of names) {
      if (name[0] === HIDDEN) {
        continue;
      }
      const whole = Buffer.concat([at, SLASH, name]);
      try {
        const facts = lstatSync(whole);
        const bornMs = facts.birthtimeMs > 0 ? facts.birthtimeMs : facts.mtimeMs;
        found.push({ name, path: whole, ino: facts.ino, isFolder: facts.isDirectory(), isLink: facts.isSymbolicLink(), bornMs, changedMs: facts.ctimeMs });
      } catch {
        // Gone since the names were read.
      }
    }
    found.sort((a, b) => b.bornMs - a.bornMs || Buffer.compare(a.name, b.name));
    const seen = new Map<number, number>();
    const items = found.slice(0, most).map(({ name, path: whole, ino, isFolder, isLink, bornMs, changedMs }) => {
      // Two names of one file are two items.
      const copy = seen.get(ino) ?? 0;
      seen.set(ino, copy + 1);
      return {
        id: copy === 0 ? `${ino}` : `${ino}-${copy}`,
        name: isUtf8(name) ? name.toString() : new Uint8Array(name),
        isFolder: isFolder || (isLink && isFolderAt(whole)),
        bornMs,
        changedMs,
      };
    });
    return { reading: { kind: "read", count: found.length, items }, folder };
  };

  port.on("message", ({ turn, path }: { turn: number; path: string | Uint8Array }) => port.postMessage({ turn, ...look(path) }));
}

//
// Following.
//

/** Tells what is in the folder at `path`, now and after each change, until `end`. The path is whole. */
export function followFolder(path: string | Uint8Array, onReading: (reading: FolderReading) => void): FollowedFolder {
  const { watch } = process.getBuiltinModule("node:fs");
  let watcher: FSWatcher | undefined;
  /** The folder that is watched: another one can take its place. */
  let watched: string | undefined;
  let isOver = false, isReading = false, hasChanged = false, nextAt = -Infinity;
  let timer: ReturnType<typeof setTimeout> | undefined;

  const changed = () => {
    hasChanged = true;
    if (!isReading && timer === undefined && !isOver) {
      timer = setTimeout(() => void read(), Math.max(PAUSE_MS, nextAt - performance.now()));
    }
  };

  const startWatch = () => {
    watcher?.close();
    watcher = undefined;
    try {
      watcher = watch(typeof path === "string" ? path : Buffer.from(path), { persistent: false }, changed);
      watcher.on("error", changed);
    } catch {
      // Not there, or no watch left to give: it is read as it is at this moment.
    }
  };

  const read = async () => {
    timer = undefined;
    isReading = true;
    hasChanged = false;
    const startedAt = performance.now();
    const answer = await ask(path);
    nextAt = startedAt + Math.max(APART_MS, APART_TIMES * (performance.now() - startedAt));
    isReading = false;
    if (isOver) {
      return;
    }
    if (answer && answer.folder !== watched) {
      // Only now, that the reader has looked at it: a watch is made on the thread that draws, and a path
      // whose server is gone would hold that. Read again: something may have changed before the watch.
      watched = answer.folder;
      startWatch();
      hasChanged ||= watched !== undefined;
    }
    onReading(answer?.reading ?? { kind: "unreadable" });
    if (hasChanged) {
      changed();
    }
  };

  void read();
  return {
    end: () => {
      isOver = true;
      clearTimeout(timer);
      watcher?.close();
    },
  };
}
