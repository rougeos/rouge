// What is in a folder of the dock, the newest first, followed while it changes (T774, T2417).
//
// One thread watches and reads them all, with calls that wait. The desktop's parts share one thread for
// their code, called the dock's own here, and Node's four file threads: a disk that does not answer, or a
// folder into which files pour, holds this one thread and neither of those. It is there as long as a
// folder is followed.
//
// - It is told the whole list of folders each time, and nothing more until it has taken that. However
//   long it stands still, there is one list for it to come to.
// - Each folder on the way to one is watched once, for all that are followed through it. A watch ends with
//   the first change that it tells, and begins again as the folder is looked at next: however much
//   changes, that is one event.
// - Something mounted over a folder tells nobody: it is found with the next change on the way there.
//
// Newest is by when a file came to be on this disk, not by its last change: an old photo downloaded
// today is new here. (Its birth time; where the disk has none, its last change.)
import type { FSWatcher } from "node:fs";
import type { MessagePort, Worker } from "node:worker_threads";

//
// Types.
//

export interface FolderItem {
  /** The same through a rename, but for one of two names of one file. */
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

/** One that is followed, as the thread is told of it. */
interface Wanted {
  readonly id: number;
  /** Whole. */
  readonly path: Uint8Array;
  /** How long the part of the path is that names its top (`followFolder`). */
  readonly top: number;
}

/** From the thread. */
type Said =
  /** The list is: the next one may come. */
  | { readonly kind: "taken" }
  | { readonly kind: "told"; readonly id: number; readonly reading: FolderReading };

interface Bounds {
  readonly mostItems: number;
  readonly pauseMs: number;
  readonly apartMs: number;
  readonly apartTimes: number;
  readonly unwatchedMs: number;
}

//
// Constants.
//

/** A card holds this many; Open Folder has the rest. */
export const MOST_ITEMS = 60;

const BOUNDS: Bounds = {
  mostItems: MOST_ITEMS,
  // After a change, before the folder is read: the rest of a burst is read with it.
  pauseMs: 50,
  // Between two readings of a folder, however much changes: this long, and as many times what the last one
  // took. One of 100,000 files, into which a long download goes, then costs a fifth of a processor at most.
  apartMs: 500,
  apartTimes: 5,
  // One that cannot be watched, since the system has no watch left or the folder is not to be read, is looked
  // at again after this.
  unwatchedMs: 30_000,
};

/** After the thread broke, before there is another. */
const BROKEN_MS = 2000;

/** More than it ever needs. Past it the thread ends, and the desktop does not. */
const MAX_HEAP_MB = 32;

//
// Following.
//

const followed = new Map<number, Wanted & { readonly onReading: (reading: FolderReading) => void }>();
let lastId = 0;
let thread: Worker | undefined;
/** It was told a list that it has not taken yet; that list is an old one by now; and it has no folder, which ends
 *  the thread. */
let isTold = false, isOld = false, isLast = false;
let again: ReturnType<typeof setTimeout> | undefined;

/** Tells what is in the folder at `path`, now and after each change, until `end`. The path is whole. One that
 *  is moved away, or not there yet, is told as it comes, where that happens at `top` or below it: `top` is
 *  a folder over it, and the folder itself where nothing is said. */
export function followFolder(path: string | Uint8Array, onReading: (reading: FolderReading) => void, top = path): FollowedFolder {
  const id = ++lastId;
  followed.set(id, { id, path: Uint8Array.from(Buffer.from(path)), top: Buffer.from(top).length, onReading });
  tell();
  return {
    end: () => {
      if (followed.delete(id)) {
        tell();
      }
    },
  };
}

function tell(): void {
  if (isTold) {
    isOld = true;
  } else if (again === undefined && (thread || followed.size > 0)) {
    thread ??= startThread();
    isTold = true;
    isOld = false;
    isLast = followed.size === 0;
    thread.postMessage([...followed.values()].map(({ id, path, top }): Wanted => ({ id, path, top })));
  }
}

function startThread(): Worker {
  const { Worker } = process.getBuiltinModule("node:worker_threads");
  // Started from the function's text: an app is bundled in one file, with none beside it to name.
  // With none of this process's options, which may load a development server's code.
  const started = new Worker(`(${serve})(require("node:worker_threads").parentPort, ${JSON.stringify(BOUNDS)})`, {
    eval: true, execArgv: [], resourceLimits: { maxOldGenerationSizeMb: MAX_HEAP_MB },
  });
  started.unref();
  started.on("message", (said: Said) => {
    if (said.kind === "told") {
      followed.get(said.id)?.onReading(said.reading);
      return;
    }
    isTold = false;
    if (isOld) {
      tell();
    }
  });
  started.on("error", () => {}); // It is over then, which is told next.
  started.on("exit", () => {
    thread = undefined;
    isTold = false;
    if (isLast) {
      tell(); // There may be a folder since.
      return;
    }
    again = setTimeout(() => {
      again = undefined;
      tell();
    }, BROKEN_MS);
    // One may be let go by what another is told.
    [...followed.keys()].forEach(id => followed.get(id)?.onReading({ kind: "unreadable" }));
  });
  return started;
}

//
// The thread.
//

/** It runs from its own text, so it names nothing of this file. A path in it is text with a character a byte. */
function serve(port: MessagePort, { mostItems, pauseMs, apartMs, apartTimes, unwatchedMs }: Bounds): void {
  const { isUtf8 } = process.getBuiltinModule("node:buffer");
  const { lstatSync, opendirSync, readFileSync, readlinkSync, realpathSync, statSync, watch } = process.getBuiltinModule("node:fs");
  const HIDDEN = 0x2e;
  /** As many links as the system goes by on one way; and the names on it, those of the links' own ways with them. */
  const MOST_LINKS = 40, MOST_NAMES = 1000;
  /** The kinds of file system that this computer keeps itself. A look at another may never come back: its
   *  server can be gone. */
  const OWN = ["bcachefs", "btrfs", "erofs", "exfat", "ext2", "ext3", "ext4", "f2fs", "iso9660", "ntfs3", "overlay", "squashfs", "tmpfs", "udf", "vfat", "xfs", "zfs"];

  /** A folder on the way to one that is followed, or that one itself. */
  interface Place {
    readonly path: string;
    readonly followers: Set<Follower>;
    watcher: FSWatcher | undefined;
    /** Which folder was there as its watch began. */
    is: string;
    /** Another each time that a watch begins, or is refused: what is in it may be new. */
    turn: number;
  }

  interface Follower {
    readonly id: number;
    /** From the top to the folder itself. */
    readonly way: readonly Place[];
    /** The folder's turn as it was last read; 0 where that is to be done whatever the turn. */
    readAt: number;
    told: FolderReading["kind"] | undefined;
    nextAt: number;
    timer: ReturnType<typeof setTimeout> | undefined;
    timerAt: number;
  }

  interface Found {
    readonly name: Buffer;
    readonly ino: number;
    readonly isFolder: boolean;
    readonly isLink: boolean;
    readonly bornMs: number;
    readonly changedMs: number;
  }

  const followers = new Map<number, Follower>();
  const places = new Map<string, Place>();
  const bytes = (path: string) => Buffer.from(path, "latin1");
  const codeOf = (error: unknown) => (error as NodeJS.ErrnoException).code;

  //
  // Other file systems.
  //

  const isUnder = (path: string, folder: string) => folder === "/" || `${path}/`.startsWith(`${folder}/`);

  /** Where another's file system is mounted below `top` or beside it, as the system lists them: the disk is not
   *  asked. No place in the list has a link in it, so what is looked for there must have none. */
  const awayFrom = (top: string): readonly string[] => {
    // A Mac has no such list.
    const lines = process.platform === "linux" ? readFileSync("/proc/self/mountinfo", "latin1").split("\n") : [];
    return lines.flatMap(line => {
      const fields = line.split(" "), at = fields[4]?.replace(/\\([0-7]{3})/g, (_, digits: string) => String.fromCharCode(parseInt(digits, 8)));
      return at === undefined || OWN.includes(fields[fields.indexOf("-") + 1] ?? "") || isUnder(top, at) ? [] : [at];
    });
  };

  /** Whether a link leads to a folder: by its look alone where it leads to another's file system. It is gone
   *  after name by name, since a link on the way can lead there too. */
  const leadsToFolder = (folder: string, link: string, away: readonly string[]): boolean => {
    let at = folder, links = 0, names = 1;
    /** The last is the next. */
    const left = [link];
    try {
      while (left.length > 0) {
        const name = left.pop()!;
        if (name === "..") {
          at = at.slice(0, at.lastIndexOf("/"));
          continue;
        }
        const next = `${at}/${name}`;
        if (away.includes(next)) {
          return true;
        }
        const facts = lstatSync(bytes(next));
        if (facts.isDirectory()) {
          at = next;
          continue;
        }
        if (!facts.isSymbolicLink()) {
          return false;
        }
        const to = readlinkSync(bytes(next), "latin1");
        const more = to.split("/").filter(part => part !== "" && part !== ".").reverse();
        links += 1;
        names += more.length;
        if (links > MOST_LINKS || names > MOST_NAMES) {
          return false;
        }
        at = to.startsWith("/") ? "" : at;
        left.push(...more);
      }
      return true;
    } catch {
      return false; // A link to nothing.
    }
  };

  //
  // Reading.
  //

  const order = (a: Found, b: Found) => b.bornMs - a.bornMs || Buffer.compare(a.name, b.name);

  /** What is in the folder at `path`, which is at `real` with no link in it. Of all its names, only the newest are held. */
  const read = (path: string, real: string, away: readonly string[]): FolderReading => {
    const over = bytes(`${path}/`);
    const mounted = new Set(away.filter(at => at.slice(0, at.lastIndexOf("/")) === real).map(at => at.slice(real.length + 1)));
    const newest: Found[] = [];
    let count = 0;
    const take = (found: Found) => {
      count += 1;
      if (newest.length < mostItems || order(found, newest.at(-1)!) < 0) {
        const before = newest.findIndex(other => order(found, other) < 0);
        newest.splice(before < 0 ? newest.length : before, 0, found);
        newest.splice(mostItems);
      }
    };
    const folder = opendirSync(bytes(path), { encoding: "buffer" as BufferEncoding });
    try {
      for (let entry = folder.readSync(); entry; entry = folder.readSync()) {
        const name = entry.name as unknown as Buffer;
        if (name[0] === HIDDEN) {
          continue;
        }
        if (mounted.size > 0 && mounted.has(name.toString("latin1"))) {
          take({ name, ino: 0, isFolder: true, isLink: false, bornMs: 0, changedMs: 0 });
          continue;
        }
        try {
          const facts = lstatSync(Buffer.concat([over, name]));
          const bornMs = facts.birthtimeMs > 0 ? facts.birthtimeMs : facts.mtimeMs;
          take({ name, ino: facts.ino, isFolder: facts.isDirectory(), isLink: facts.isSymbolicLink(), bornMs, changedMs: facts.ctimeMs });
        } catch (error) {
          if (codeOf(error) === "EACCES") {
            return { kind: "unreadable" }; // Its names alone may be read.
          }
          // Gone since its name was read.
        }
      }
    } finally {
      folder.closeSync();
    }
    const seen = new Map<number, number>();
    const items = newest.map(({ name, ino, isFolder, isLink, bornMs, changedMs }) => {
      // Two names of one file are two items.
      const copy = seen.get(ino) ?? 0;
      seen.set(ino, copy + 1);
      return {
        id: copy === 0 ? `${ino}` : `${ino}-${copy}`,
        name: isUtf8(name) ? name.toString() : new Uint8Array(name),
        isFolder: isFolder || (isLink && leadsToFolder(real, name.toString("latin1"), away)),
        bornMs,
        changedMs,
      };
    });
    return { kind: "read", count, items };
  };

  //
  // Watching.
  //

  const unwatch = (place: Place) => {
    place.watcher?.close();
    place.watcher = undefined;
  };

  /** Its watch is over, and all that are followed through it are looked at. */
  const letGo = (place: Place) => {
    unwatch(place);
    place.followers.forEach(follower => lookSoon(follower));
  };

  /** Whether the folder `is`, which is there now, is watched. */
  const isWatching = (place: Place, is: string): boolean => {
    if (place.watcher && place.is === is) {
      return true;
    }
    unwatch(place);
    place.is = is;
    place.turn += 1;
    // Something in it, or it is not this folder any more. A disk can give a new one the number of the one
    // that went, so it is watched anew whatever the number.
    const onChange = () => letGo(place);
    try {
      place.watcher = watch(bytes(place.path), { persistent: false }, onChange).on("error", onChange);
      return true;
    } catch {
      return false;
    }
  };

  const lookSoon = (follower: Follower, inMs = pauseMs) => {
    const now = performance.now(), at = Math.max(now + inMs, follower.nextAt);
    if (follower.timer === undefined || at < follower.timerAt) {
      clearTimeout(follower.timer);
      follower.timerAt = at;
      follower.timer = setTimeout(look, at - now, follower);
    }
  };

  /** Goes the way to the folder, watches what is not watched on it, and reads the folder where its watch is new.
   *  From the top on, so that another folder in the place of one, from the look at it on, is a change in the last. */
  const look = (follower: Follower) => {
    const { way } = follower, [top] = way, last = way.at(-1)!;
    const startedAt = performance.now();
    let reading: FolderReading | undefined;
    /** Whether each change that matters will be told. */
    let isWatched = true;
    /** How many of the way are there. */
    let there = 0;
    try {
      const real = realpathSync(bytes(top!.path), "latin1"), away = awayFrom(real);
      const realOf = ({ path }: Place) => real + path.slice(top!.path.length);
      for (const place of way) {
        if (away.some(at => isUnder(realOf(place), at))) {
          isWatched = false;
          reading = { kind: "missing" };
          break;
        }
        // Below the top, a link is no folder: it may lead anywhere.
        const facts = place === top ? statSync(bytes(place.path)) : lstatSync(bytes(place.path));
        if (!facts.isDirectory()) {
          isWatched &&= place !== top;
          reading = { kind: "missing" };
          break;
        }
        isWatched = isWatching(place, `${facts.dev}:${facts.ino}`) && isWatched;
        there += 1;
      }
      if (!reading && follower.readAt !== last.turn) {
        follower.readAt = last.turn;
        reading = read(last.path, realOf(last), away);
      }
    } catch (error) {
      const code = codeOf(error), isGone = code === "ENOENT" || code === "ENOTDIR";
      isWatched &&= isGone && there > 0;
      reading = { kind: isGone ? "missing" : "unreadable" };
    }
    if (reading && reading.kind !== "read") {
      follower.readAt = 0;
    }
    if (reading && (reading.kind === "read" || reading.kind !== follower.told)) {
      follower.told = reading.kind;
      port.postMessage({ kind: "told", id: follower.id, reading });
    }

    follower.timer = undefined;
    follower.nextAt = startedAt + Math.max(apartMs, apartTimes * (performance.now() - startedAt));
    // What was there is not on the way any more.
    way.slice(there).filter(({ watcher }) => watcher).forEach(letGo);
    if (!isWatched) {
      lookSoon(follower, unwatchedMs);
    }
  };

  //
  // The list.
  //

  const begin = ({ id, path, top }: Wanted) => {
    const whole = Buffer.from(path).toString("latin1");
    const paths = [whole];
    while (paths[0]!.length > top) {
      paths.unshift(paths[0]!.slice(0, paths[0]!.lastIndexOf("/")));
    }
    const way = paths.map(path => {
      const place = places.get(path) ?? { path, followers: new Set(), watcher: undefined, is: "", turn: 0 };
      places.set(path, place);
      return place;
    });
    const follower: Follower = { id, way, readAt: 0, told: undefined, nextAt: -Infinity, timer: undefined, timerAt: 0 };
    way.forEach(place => place.followers.add(follower));
    followers.set(id, follower);
    lookSoon(follower, 0);
  };

  const end = (follower: Follower) => {
    clearTimeout(follower.timer);
    followers.delete(follower.id);
    for (const place of follower.way) {
      place.followers.delete(follower);
      if (place.followers.size === 0) {
        unwatch(place);
        places.delete(place.path);
      }
    }
  };

  port.on("message", (wanted: readonly Wanted[]) => {
    const ids = new Set(wanted.map(({ id }) => id));
    [...followers.values()].filter(({ id }) => !ids.has(id)).forEach(end);
    wanted.filter(({ id }) => !followers.has(id)).forEach(begin);
    if (wanted.length > 0) {
      port.postMessage({ kind: "taken" });
    } else {
      port.close(); // Nothing is left that holds the thread.
    }
  });
}
