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
  /** Which folders have the path's names now, from `top` on, as far as there are any on this computer's disks. */
  readonly way: readonly string[];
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
/** After the thread broke, before it is asked again. */
const BROKEN_MS = 2000;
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
function ask(folders: readonly Buffer[]): Promise<Answer | undefined> {
  clearTimeout(idle);
  if (!thread) {
    const { Worker } = process.getBuiltinModule("node:worker_threads");
    // Started from the function's text: an app is bundled in one file, with none beside it to name.
    // With none of this process's options, which may load a development server's code.
    const started = new Worker(`(${serve})(require("node:worker_threads").parentPort, ${MOST_ITEMS})`, { eval: true, execArgv: [] });
    started.unref();
    started.on("message", (answer: Answer) => settle(answer.turn, answer));
    const over = () => {
      if (thread === started) {
        thread = undefined;
        [...asked.keys()].forEach(turn => settle(turn, undefined));
      }
    };
    started.on("error", over);
    started.on("exit", over);
    thread = started;
  }
  const turn = ++lastTurn;
  thread.postMessage({ turn, folders });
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
  const { lstatSync, readdirSync, readFileSync, readlinkSync, realpathSync, statSync } = process.getBuiltinModule("node:fs");
  const { resolve } = process.getBuiltinModule("node:path").posix;
  const HIDDEN = 0x2e, SLASH = Buffer.from("/");
  /** The kinds of file system that this computer keeps itself. A look at another may never come back: its
   *  server can be gone. */
  const OWN = ["bcachefs", "btrfs", "erofs", "exfat", "ext2", "ext3", "ext4", "f2fs", "iso9660", "ntfs3", "overlay", "squashfs", "tmpfs", "udf", "vfat", "xfs", "zfs"];

  /** Whether a path is on another's file system that is mounted below `top` or beside it, as the system lists
   *  them: the disk is not asked. The list has each place with no link in it, and `top` can have one. */
  const awayFrom = (top: Buffer): (path: Buffer) => boolean => {
    const named = top.toString("latin1"), real = realpathSync(top, "latin1");
    // A Mac has no such list.
    const lines = process.platform === "linux" ? readFileSync("/proc/self/mountinfo", "latin1").split("\n") : [];
    const under = (path: string, folder: string) => folder === "/" || `${path}/`.startsWith(`${folder}/`);
    const away = lines.flatMap(line => {
      const fields = line.split(" "), at = fields[4]?.replace(/\\([0-7]{3})/g, (_, digits: string) => String.fromCharCode(parseInt(digits, 8)));
      return at === undefined || OWN.includes(fields[fields.indexOf("-") + 1] ?? "") || under(real, at) ? [] : [at];
    });
    return path => {
      const text = path.toString("latin1"), place = under(text, named) ? real + text.slice(named.length) : text;
      return away.some(at => under(place, at));
    };
  };

  const look = (folders: readonly Uint8Array[]): Omit<Answer, "turn"> => {
    const at = Buffer.from(folders.at(-1)!);
    const way: string[] = [];
    let isAway: (path: Buffer) => boolean;
    let names: Buffer[];
    try {
      isAway = awayFrom(Buffer.from(folders[0]!));
      for (const [i, folder] of folders.entries()) {
        if (isAway(Buffer.from(folder))) {
          return { reading: { kind: "missing" }, way };
        }
        // Below the first, a link is no folder: it may lead anywhere.
        const facts = i === 0 ? statSync(Buffer.from(folder)) : lstatSync(Buffer.from(folder));
        if (!facts.isDirectory()) {
          return { reading: { kind: "missing" }, way };
        }
        way.push(`${facts.dev}:${facts.ino}`);
      }
      names = readdirSync(at, { encoding: "buffer" });
    } catch (error) {
      const { code } = error as NodeJS.ErrnoException;
      return { reading: { kind: code === "ENOENT" || code === "ENOTDIR" ? "missing" : "unreadable" }, way };
    }
    /** One that leads to another's file system counts as a folder. Where it does so by way of a second link,
     *  the look can hold up this thread, and no other. */
    const leadsToFolder = (from: Buffer, link: Buffer): boolean => {
      try {
        return isAway(Buffer.from(resolve(from.toString("latin1"), readlinkSync(link, "latin1")), "latin1")) || statSync(link).isDirectory();
      } catch {
        return false; // a link to nothing
      }
    };
    const found: { name: Buffer; path: Buffer; ino: number; isFolder: boolean; isLink: boolean; bornMs: number; changedMs: number }[] = [];
    for (const name of names) {
      if (name[0] === HIDDEN) {
        continue;
      }
      const whole = Buffer.concat([at, SLASH, name]);
      if (isAway(whole)) {
        found.push({ name, path: whole, ino: 0, isFolder: true, isLink: false, bornMs: 0, changedMs: 0 });
        continue;
      }
      try {
        const facts = lstatSync(whole);
        const bornMs = facts.birthtimeMs > 0 ? facts.birthtimeMs : facts.mtimeMs;
        found.push({ name, path: whole, ino: facts.ino, isFolder: facts.isDirectory(), isLink: facts.isSymbolicLink(), bornMs, changedMs: facts.ctimeMs });
      } catch (error) {
        if ((error as NodeJS.ErrnoException).code === "EACCES") {
          return { reading: { kind: "unreadable" }, way }; // Its names alone may be read.
        }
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
        isFolder: isFolder || (isLink && leadsToFolder(at, whole)),
        bornMs,
        changedMs,
      };
    });
    return { reading: { kind: "read", count: found.length, items }, way };
  };

  port.on("message", ({ turn, folders }: { turn: number; folders: readonly Uint8Array[] }) => port.postMessage({ turn, ...look(folders) }));
}

//
// Following.
//

/** Tells what is in the folder at `path`, now and after each change, until `end`. The path is whole. One that
 *  is moved away, or not there yet, is told as it comes, where that happens at `top` or below it: `top` is
 *  a folder over it, and the folder itself where nothing is said. */
export function followFolder(path: string | Uint8Array, onReading: (reading: FolderReading) => void, top = path): FollowedFolder {
  const { watch } = process.getBuiltinModule("node:fs");
  const folders = foldersTo(Buffer.from(path), Buffer.from(top));
  let watchers: FSWatcher[] = [];
  /** The folders that are watched, as they were last seen: others can take their place. */
  let watched: string | undefined;
  /** One of them may be another by now, or its watch is over. What is being read may be of the one before, and
   *  a disk can give a new folder the number of the one that went. */
  let isOld = false;
  const anew = () => {
    watched = undefined;
    isOld = true;
    changed();
  };
  let isOver = false, isReading = false, hasChanged = false, nextAt = -Infinity;
  let timer: ReturnType<typeof setTimeout> | undefined;

  const changed = (pause = PAUSE_MS) => {
    hasChanged = true;
    if (!isReading && timer === undefined && !isOver) {
      timer = setTimeout(() => void read(), Math.max(pause, nextAt - performance.now()));
    }
  };

  /** The first `count` folders on the way, each for the one name taken from it, and the last for all that is
   *  in it. The reader has looked at them just now: this is the dock's own thread, and a link or a share is not
   *  for it to find out. */
  const startWatches = (count: number) => {
    watchers.forEach(watcher => watcher.close());
    watchers = [];
    for (const [i, folder] of folders.slice(0, count).entries()) {
      try {
        const next = folders[i + 1], name = next?.subarray(folder.length + 1);
        const watcher = watch(folder, { persistent: false, encoding: "buffer" }, (_, changedName) => {
          if (!name) {
            changed();
          } else if (!changedName || name.equals(changedName)) {
            anew();
          }
        });
        watcher.on("error", anew);
        watchers.push(watcher);
      } catch {
        // Gone, not to be read, or no watch left to give: it is read as it is at this moment.
      }
    }
  };

  const read = async () => {
    timer = undefined;
    isReading = true;
    hasChanged = false;
    isOld = false;
    const startedAt = performance.now();
    const answer = await ask(folders);
    nextAt = startedAt + Math.max(APART_MS, APART_TIMES * (performance.now() - startedAt));
    isReading = false;
    if (isOver) {
      return;
    }
    const way = answer?.way.join(" ");
    if (answer && !isOld && way !== watched) {
      watched = way;
      startWatches(answer.way.length);
      // Read again: something may have changed before it was watched.
      hasChanged = true;
    }
    onReading(answer?.reading ?? { kind: "unreadable" });
    if (!answer) {
      changed(BROKEN_MS);
    } else if (hasChanged) {
      changed();
    }
  };

  void read();
  return {
    end: () => {
      isOver = true;
      clearTimeout(timer);
      watchers.forEach(watcher => watcher.close());
    },
  };
}

/** The folders from `top` to `path`, both included. */
function foldersTo(path: Buffer, top: Buffer): readonly Buffer[] {
  const found = [path];
  while (found[0]!.length > top.length) {
    found.unshift(found[0]!.subarray(0, found[0]!.lastIndexOf("/")));
  }
  return found;
}
