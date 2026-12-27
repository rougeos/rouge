// A state that a service of ours keeps in one file, for those who may read it, and replaces whole at
// each change: followed in the app's own process, so no helper is started.
//
// No folder is `noService`: there is no such service here. A folder without a file that is
// understood is `unknown`, which says nothing of what the file would hold. Every folder on the way is
// watched for the one name taken from it, before that name is looked at, so no change falls between
// the look and the watch, and the folder may go and come. Nothing polls.
//
// One reading at a time, so that an older one is never told after a newer one, and nothing is told
// after the end. Such a file holds names: nothing of it is ever written to a log.
import type { FSWatcher } from "node:fs";

/** After a change, before the file is read: the rest of a burst is read with it. */
const PAUSE_MS = 50;
/** macOS: how long after a read that made a watch the next one comes (standardFolders.ts). */
const AGAIN_MS = 200;

export interface StateFile<T> {
  readonly file: string;
  /** A longer file is not understood. */
  readonly maxBytes: number;
  readonly read: (text: string) => T;
}

export interface FollowedState {
  readonly end: () => void;
  /** Resolves once a reading that began after this call has been told, or at the end. */
  readonly refresh: () => Promise<void>;
}

interface Watched {
  readonly watcher: FSWatcher;
  /** The name looked for in this folder. */
  readonly name: string;
}

/** Calls `onValue` with the file's value once it is read, and with each new one. `read` gives the value
 *  of the file's text, and throws at a text that has none. The value is new when its JSON is. */
export function followStateFile<T>(
  { file, maxBytes, read: valueOf }: StateFile<T>,
  onValue: (value: T) => void, onNoService: () => void, onUnknown: () => void,
): FollowedState {
  const { constants, watch } = process.getBuiltinModule("node:fs");
  const { open, stat } = process.getBuiltinModule("node:fs/promises");
  const { dirname, join, parse, relative, sep } = process.getBuiltinModule("node:path");

  const { root } = parse(file);
  const names = relative(root, file).split(sep);
  /** By folder. */
  const watched = new Map<string, Watched>();
  let timer: ReturnType<typeof setTimeout> | undefined;
  let isReading = false;
  /** A change came during the read: what it read may be old. */
  let isDirty = false;
  let isOver = false;
  let hasNewWatch = false;
  let last: string | undefined;
  let waiting: (() => void)[] = [];

  const drop = (folder: string) => {
    watched.get(folder)?.watcher.close();
    watched.delete(folder);
  };

  const onChange = () => {
    if (isOver) return;
    if (isReading) isDirty = true;
    else timer ??= setTimeout(read, PAUSE_MS);
  };

  const observe = (folder: string, name: string) => {
    if (isOver || watched.has(folder)) return;
    try {
      const watcher = watch(folder, { persistent: false }, (_, changed) => {
        if (changed !== null && changed !== name) return;
        // What was watched under that name may be another folder now.
        for (const under of [...watched.keys()]) {
          if (under === join(folder, name) || under.startsWith(join(folder, name) + sep)) drop(under);
        }
        onChange();
      });
      watcher.on("error", () => {
        drop(folder);
        onChange();
      });
      watched.set(folder, { watcher, name });
      hasNewWatch = true;
    } catch {
      // Not there, or no right to watch it: what is there now is still read.
    }
  };

  /** The file's text, or why there is none: `noFolder` where the service's folder is not there. */
  const look = async (): Promise<{ readonly text: string } | "noFolder" | "noFile"> => {
    let folder = root;
    for (const name of names.slice(0, -1)) {
      observe(folder, name);
      folder = join(folder, name);
      try {
        if (!(await stat(folder)).isDirectory()) return "noFolder";
      } catch (error) {
        return (error as NodeJS.ErrnoException).code === "EACCES" ? "noFile" : "noFolder";
      }
    }
    observe(dirname(file), names.at(-1)!);
    try {
      const handle = await open(file, constants.O_RDONLY | constants.O_NONBLOCK);
      try {
        if (!(await handle.stat()).isFile()) return "noFile";
        const buffer = Buffer.alloc(maxBytes + 1);
        let length = 0;
        while (length < buffer.length) {
          const { bytesRead } = await handle.read(buffer, length, buffer.length - length, length);
          if (bytesRead === 0) break;
          length += bytesRead;
        }
        return length > maxBytes ? "noFile" : { text: buffer.toString("utf8", 0, length) };
      } finally {
        await handle.close();
      }
    } catch {
      return "noFile";
    }
  };

  const read = async () => {
    clearTimeout(timer);
    timer = undefined;
    isReading = true;
    isDirty = false;
    hasNewWatch = false;
    const asked = waiting;
    waiting = [];
    const found = await look();
    // The end came during the reading: those who wait for this one are not on `waiting` any more.
    if (isOver) {
      for (const resolve of asked) resolve();
      return;
    }
    let value: T | undefined;
    if (typeof found === "object") {
      try {
        value = valueOf(found.text);
      } catch {
        // Not known: nothing of the file is said anywhere.
      }
    }
    const told = found === "noFolder" ? "noFolder" : value === undefined ? "notKnown" : JSON.stringify(value);
    if (told !== last) {
      last = told;
      if (found === "noFolder") onNoService();
      else if (value === undefined) onUnknown();
      else onValue(value);
    }
    isReading = false;
    for (const resolve of asked) resolve();
    if (isOver) return;
    // Somebody waits for a reading that begins after their call, which this one did not.
    if (waiting.length > 0) void read();
    else if (isDirty) timer = setTimeout(read, PAUSE_MS);
    else if (hasNewWatch && process.platform === "darwin") timer = setTimeout(read, AGAIN_MS);
  };

  void read();
  return {
    end: () => {
      isOver = true;
      clearTimeout(timer);
      for (const folder of [...watched.keys()]) drop(folder);
      for (const resolve of waiting) resolve();
      waiting = [];
    },
    refresh: () => new Promise<void>((resolve) => {
      if (isOver) return resolve();
      waiting.push(resolve);
      if (!isReading) void read();
    }),
  };
}

/** A call's end does not wait longer for the file: what became of it, a password's included, must not
 *  hang on one. */
const REREAD_MS = 2000;

/** Resolves once each of `followed` has told a reading that began after this call (`true`), or after
 *  two seconds (`false`): what is read later is told all the same. At once where nothing follows the
 *  file. A watch that ends stops being waited for, and that is `true` too: a caller that must know
 *  looks at whether the watch is still there. */
export async function reread(followed: Iterable<FollowedState>): Promise<boolean> {
  let timer: ReturnType<typeof setTimeout> | undefined;
  const isRead = await Promise.race([
    Promise.all([...followed].map((one) => one.refresh())).then(() => true),
    new Promise<boolean>((resolve) => { timer = setTimeout(resolve, REREAD_MS, false); }),
  ]);
  clearTimeout(timer);
  return isRead;
}
