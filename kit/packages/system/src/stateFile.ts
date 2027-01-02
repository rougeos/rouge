// A state that a service of ours keeps in one file, for those who may read it, and replaces whole at
// each change: followed in the app's own process, so no helper is started.
//
// No folder is `noService`: there is no such service here. A folder without a file that is
// understood is `unknown`, which says nothing of what the file would hold, but for a file that says
// with `whenAbsent` what its not being there means. Every folder on the way is
// watched for the one name taken from it, before that name is looked at, so no change falls between
// the look and the watch, and the folder may go and come. Nothing polls.
//
// The watch takes one reading at a time. An explicit check can pass it. An older reading never
// replaces a newer one and nothing is told after the end. Nothing from the file is ever logged.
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

/** A file that is followed, and that its service may write only once there is something to say. */
export interface FollowedFile<T> extends StateFile<T> {
  /** The value where the folder is there and the file is not. */
  readonly whenAbsent?: T;
}

export type StateReading<T> = { readonly kind: "value"; readonly value: T } | { readonly kind: "unknown" };
const UNKNOWN: StateReading<never> = { kind: "unknown" };

/** What is read again at each change, whatever it is read from. */
export interface Followed {
  readonly end: () => void;
  /** Resolves once a reading that began after this call has been told, or at the end. */
  readonly refresh: () => Promise<void>;
}

export interface FollowedState<T = unknown> extends Followed {
  /** Start another reading at once, even while the watch is reading. */
  readonly readNow: () => Promise<StateReading<T>>;
}

interface Watched {
  readonly watcher: FSWatcher;
  /** The name looked for in this folder. */
  readonly name: string;
}

/** The file's text; undefined where it is no file of at most `maxBytes`, or cannot be read. */
async function readBounded(file: string, maxBytes: number): Promise<string | undefined> {
  const { constants } = process.getBuiltinModule("node:fs");
  const { open } = process.getBuiltinModule("node:fs/promises");
  try {
    const handle = await open(file, constants.O_RDONLY | constants.O_NONBLOCK);
    try {
      if (!(await handle.stat()).isFile()) return undefined;
      const buffer = Buffer.alloc(maxBytes + 1);
      let length = 0;
      while (length < buffer.length) {
        const { bytesRead } = await handle.read(buffer, length, buffer.length - length, length);
        if (bytesRead === 0) break;
        length += bytesRead;
      }
      return length > maxBytes ? undefined : buffer.toString("utf8", 0, length);
    } finally {
      await handle.close();
    }
  } catch {
    return undefined;
  }
}

/** The file's value now, read once and for this caller alone: `unknown` as above. */
export async function readStateOnce<T>({ file, maxBytes, read }: StateFile<T>): Promise<StateReading<T>> {
  const text = await readBounded(file, maxBytes);
  try {
    return text === undefined ? UNKNOWN : { kind: "value", value: read(text) };
  } catch {
    return UNKNOWN;
  }
}

/** Calls `onValue` with the file's value once it is read, and with each new one. `read` gives the value
 *  of the file's text, and throws at a text that has none. The value is new when its JSON is. */
export function followStateFile<T>(
  { file, maxBytes, read: valueOf, whenAbsent }: FollowedFile<T>,
  onValue: (value: T) => void, onNoService: () => void, onUnknown: () => void,
): FollowedState<T> {
  const { watch } = process.getBuiltinModule("node:fs");
  const { stat } = process.getBuiltinModule("node:fs/promises");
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
  /** Those of the reading that is under way: the watch's end settles them too. */
  let asked: (() => void)[] = [];
  let cancelCheck: (() => void) | undefined;
  let checksTold = 0;

  const drop = (folder: string) => {
    const entry = watched.get(folder);
    watched.delete(folder);
    entry?.watcher.close();
  };

  const onChange = () => {
    if (isOver) return;
    cancelCheck?.();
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
      const lost = () => {
        if (watched.get(folder)?.watcher !== watcher) return;
        drop(folder);
        onChange();
      };
      watcher.on("error", lost);
      watcher.on("close", lost);
      watched.set(folder, { watcher, name });
      hasNewWatch = true;
    } catch {
      // Not there, or no right to watch it: what is there now is still read.
    }
  };

  /** The file's text, or why there is none: `noFolder` where the service's folder is not there. */
  const look = async (shouldWatch: boolean): Promise<{ readonly text: string } | "noFolder" | "noFile" | "absent"> => {
    let folder = root;
    for (const name of names.slice(0, -1)) {
      if (shouldWatch) observe(folder, name);
      folder = join(folder, name);
      try {
        if (!(await stat(folder)).isDirectory()) return "noFolder";
      } catch (error) {
        return (error as NodeJS.ErrnoException).code === "EACCES" ? "noFile" : "noFolder";
      }
    }
    if (shouldWatch) observe(dirname(file), names.at(-1)!);
    const text = await readBounded(file, maxBytes);
    if (text !== undefined) return { text };
    if (whenAbsent === undefined) return "noFile";
    try {
      await stat(file);
    } catch (error) {
      if ((error as NodeJS.ErrnoException).code === "ENOENT") return "absent";
    }
    return "noFile";
  };

  const tell = (found: Awaited<ReturnType<typeof look>>) => {
    let value: T | undefined = found === "absent" ? whenAbsent : undefined;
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
    return value;
  };

  const read = async () => {
    clearTimeout(timer);
    timer = undefined;
    isReading = true;
    isDirty = false;
    hasNewWatch = false;
    asked = waiting;
    waiting = [];
    cancelCheck?.();
    const before = checksTold;
    const found = await look(true);
    // The two opens can happen in either order. Keep the first observation,
    // retire the other reading and look again once the overlap is past.
    if (before !== checksTold) isDirty = true;
    else if (!isOver) {
      if (cancelCheck) {
        cancelCheck();
        isDirty = true;
      }
      tell(found);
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
      cancelCheck?.();
      clearTimeout(timer);
      for (const folder of [...watched.keys()]) drop(folder);
      for (const resolve of [...asked, ...waiting]) resolve();
      waiting = [];
    },
    refresh: () => new Promise<void>((resolve) => {
      if (isOver) return resolve();
      waiting.push(resolve);
      if (!isReading) void read();
    }),
    readNow: () => new Promise<StateReading<T>>((resolve) => {
      if (isOver) return resolve(UNKNOWN);
      cancelCheck?.();
      const finish = (result: StateReading<T>) => {
        clearTimeout(timeout);
        cancelCheck = undefined;
        resolve(result);
      };
      const cancel = () => finish(UNKNOWN);
      cancelCheck = cancel;
      const deadline = performance.now() + REREAD_MS;
      const timeout = setTimeout(cancel, REREAD_MS);
      void look(false).then((found) => {
        if (cancelCheck !== cancel) return;
        if (performance.now() >= deadline) return cancel();
        if (typeof found === "object" && watched.size !== names.length) return cancel();
        // Even an unchanged result retires a slower watch reading.
        checksTold++;
        const value = tell(found);
        // Telling the windows can itself end the watch or start a new check.
        if (cancelCheck !== cancel) return;
        if (value === undefined || performance.now() >= deadline) return cancel();
        finish({ kind: "value", value });
      });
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
export async function reread(followed: Iterable<Followed>): Promise<boolean> {
  let timer: ReturnType<typeof setTimeout> | undefined;
  const isRead = await Promise.race([
    Promise.all([...followed].map((one) => one.refresh())).then(() => true),
    new Promise<boolean>((resolve) => { timer = setTimeout(resolve, REREAD_MS, false); }),
  ]);
  clearTimeout(timer);
  return isRead;
}
