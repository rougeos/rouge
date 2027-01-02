// The dock's own service, for the person's programs: which folders are kept in the dock, and a folder
// kept there or let go (T780, T2417), and the dock's size and whether it hides, read and set (T3183); and what Files says of the Trash (T2884). A Unix socket in the person's runtime folder, spoken to as our
// other services are (packages/system, serviceCall.ts): one JSON object and a zero byte each way.
//
// It is in the desktop's one program because that one alone writes the dock's table. All parts of the
// desktop share one thread for their code, called the dock's own here, so nothing of a caller is read there:
//
// - A thread of its own has the socket, reads the calls and looks at the paths. A caller that floods it,
//   or a disk that does not answer, holds that thread and nothing else. The dock's own thread gets a
//   change once it is known to be sound, one at a time, `APART_MS` from the one before. A setting, which
//   a slider sends at each step, is `SET_APART_MS` from the one before; those that wait are one, the last
//   of each value.
// - A few connections at once, one call on each, `MAX_CALL` bytes long at most, held to while it is
//   read. A call that is not whole after `WHOLE_MS` is dropped with its connection. A change whose caller
//   closes its end is dropped where it still waits; one that the dock has been given is done all the same.
// - Who can call: the person's own programs outside a sandbox. The runtime folder is the person's, the
//   socket has mode 0600, and an app in a sandbox does not see it. Such a program can write the dock's
//   file as it is. What it gains here is an icon added to the dock, or taken away.
// - A path is bytes, from Files, with no link on the way and on Files's own file system. It is never
//   opened: what is asked of the disk is what kind each name on the way is.
//
// - The Trash (`ReportTrash`) is taken from Files alone, of the image's, in its own unit, as the system says
//   it of the connection (the framework's `isSocketPeer`). Anyone else is closed with no answer and nothing
//   more of it read. Files's connection is kept for what follows: it is outside the few places, one at a
//   time, a newer one in the older's place, and it is let in when those are all taken. Each message is a
//   JSON object and a zero byte, `MAX_REPORT` bytes at most, `REPORTS_A_SECOND` at most; the dock hears the
//   last of them at most every `REPORT_APART_MS`. It says how the Trash is and no more: no name, no path.
//
// No path goes to the log: it is the person's.
import type { Socket } from "node:net";
import type { MessagePort, Worker } from "node:worker_threads";
import type { FolderPath } from "@rouge-kit/system";
import { DOCK_LARGEST, DOCK_SMALLEST } from "@rouge-kit/system/dock-settings";
import type { KeepOutcome } from "./tables.ts";

//
// Types.
//

/** A folder in the list that is told: a standard folder's word, or a path from Files. */
export type ToldFolder = { readonly word: string } | { readonly path: FolderPath };

/** What is told of the dock. `isFull`: its icons are drawn smaller than `size`, as it is full. */
export interface ToldSettings {
  readonly size: number;
  readonly isHiding: boolean;
  readonly isFull: boolean;
}

/** What Files says of the Trash. `count`: how many items, 1000 for that many or more. */
export type TrashReport =
  | { readonly state: "unknown" | "unavailable" | "empty" }
  | { readonly state: "full"; readonly count: number };

export interface DockChange {
  readonly size?: number;
  readonly isHiding?: boolean;
}

export interface FoldersServiceOptions {
  /** Where the socket is. */
  readonly socket: string;
  /** Where the person's files are. */
  readonly home: string;
  /** Those in the dock at the moment it is called. */
  readonly folders: () => readonly ToldFolder[];
  /** A folder is to be kept, which was there a moment ago, or let go. As it ends, `folders` has it so.
   *  Undefined where that cannot be done now. */
  readonly onKeep: (path: Uint8Array, isKept: boolean) => KeepOutcome | undefined | Promise<KeepOutcome | undefined>;
  /** The settings at the moment it is called. */
  readonly settings: () => ToldSettings;
  /** As it ends, `settings` has the change. */
  readonly onSet: (change: DockChange) => Promise<void>;
  /** The native module that says who holds a connection's other end (`isSocketPeer`), by its path. */
  readonly peerModule: string;
  /** What Files says now; undefined once it says nothing more, as its connection is gone. */
  readonly onTrash: (report: TrashReport | undefined) => void;
  /** It is over by itself: why, for the log. */
  readonly onEnded: (why: string) => void;
}

export interface FoldersService {
  /** `folders` or `settings` may have others now. */
  readonly tell: () => void;
  readonly end: () => void;
}

interface Bounds {
  readonly connections: number;
  readonly maxCall: number;
  readonly maxPath: number;
  readonly maxDepth: number;
  readonly wholeMs: number;
  readonly apartMs: number;
  readonly setApartMs: number;
  readonly smallest: number;
  readonly largest: number;
  readonly maxWaiting: number;
  readonly overForFiles: number;
  readonly maxReport: number;
  readonly reportsASecond: number;
  readonly reportApartMs: number;
}

/** From the dock's own thread. */
type Order =
  | { readonly kind: "list"; readonly folders: readonly unknown[]; readonly settings: ToldSettings }
  /** With the folders as they are after it, so that whoever has the answer finds it so. */
  | { readonly kind: "outcome"; readonly turn: number; readonly outcome: KeepOutcome | undefined; readonly folders: readonly unknown[]; readonly settings: ToldSettings }
  | { readonly kind: "set"; readonly isDone: boolean; readonly folders: readonly unknown[]; readonly settings: ToldSettings }
  | { readonly kind: "end" };

/** To it. */
type Said =
  | { readonly kind: "keep"; readonly turn: number; readonly path: Uint8Array; readonly isKept: boolean }
  | { readonly kind: "set"; readonly change: DockChange }
  | { readonly kind: "trash"; readonly report: TrashReport | undefined }
  | { readonly kind: "ended"; readonly why: string };

//
// Constants.
//

export const DOCK_INTERFACE = "com.rougeos.Dock";

/** Who may say how the Trash is. */
export const TRASH_REPORTER = "com.rougeos.Files";

export const BOUNDS: Bounds = {
  connections: 16,
  // As every service of ours, without the zero byte (os/docs/service.md).
  maxCall: 4096,
  // What fits in such a call.
  maxPath: 2900,
  // Each folder on the way is watched (folderItems.ts).
  maxDepth: 64,
  wholeMs: 2000,
  apartMs: 250,
  setApartMs: 30,
  smallest: DOCK_SMALLEST,
  largest: DOCK_LARGEST,
  // The bytes that a follower may leave unread.
  maxWaiting: 512 * 1024,
  // Connections of Files's taken when every place is.
  overForFiles: 4,
  maxReport: 256,
  reportsASecond: 20,
  reportApartMs: 250,
};

/** More than it ever needs. Past it the thread ends, and the desktop does not. */
const MAX_HEAP_MB = 32;

//
// Functions.
//

export function serveFolders({ socket, home, folders, onKeep, settings, onSet, peerModule, onTrash, onEnded }: FoldersServiceOptions, bounds: Bounds = BOUNDS): FoldersService {
  const { Worker } = process.getBuiltinModule("node:worker_threads");
  const listNow = () => folders().map(folder => ("word" in folder ? { word: folder.word } : { path: Buffer.from(folder.path).toString("base64") }));
  // From its text, as the folders' reader is (folderItems.ts): an app is one file, with none beside it to name.
  const thread: Worker = new Worker(`(${serve})(require("node:worker_threads").parentPort, ${JSON.stringify({ socket, home, first: listNow(), firstSettings: settings(), bounds, name: DOCK_INTERFACE, peerModule, reporter: TRASH_REPORTER })})`, {
    eval: true, execArgv: [], resourceLimits: { maxOldGenerationSizeMb: MAX_HEAP_MB },
  });
  thread.unref();
  let isOver = false;
  const ended = (why: string) => {
    if (!isOver) {
      isOver = true;
      void thread.terminate();
      onTrash(undefined);
      onEnded(why);
    }
  };

  type Told = { readonly kind: "list" } | { readonly kind: "outcome"; readonly turn: number; readonly outcome: KeepOutcome | undefined } | { readonly kind: "set"; readonly isDone: boolean };
  const order = (what: Told) => {
    try {
      thread.postMessage({ ...what, folders: listNow(), settings: settings() } satisfies Order);
    } catch (error) {
      // Nobody is to go by an old list, nor to wait for an answer that does not come.
      ended(`it has no list (${(error as Error).name})`);
    }
  };

  const keep = async (turn: number, path: Uint8Array, isKept: boolean) => {
    let outcome: KeepOutcome | undefined;
    try {
      outcome = await onKeep(path, isKept);
    } catch (error) {
      console.error(`[dock] a folder's change failed: ${(error as Error).name}`);
    }
    order({ kind: "outcome", turn, outcome });
  };

  const set = async (change: DockChange) => {
    let isDone = false;
    try {
      await onSet(change);
      isDone = true;
    } catch (error) {
      console.error(`[dock] a setting's change failed: ${(error as Error).name}`);
    }
    order({ kind: "set", isDone });
  };

  thread.on("message", (said: Said) => {
    if (said.kind === "ended") {
      ended(said.why);
    } else if (said.kind === "trash") {
      if (!isOver) {
        onTrash(said.report);
      }
    } else if (!isOver) {
      void (said.kind === "keep" ? keep(said.turn, said.path, said.isKept) : set(said.change));
    }
  });
  thread.on("error", (error: NodeJS.ErrnoException) => ended(error.code ?? error.name));
  thread.on("exit", code => ended(`its thread was over (${code})`));

  return {
    tell: () => order({ kind: "list" }),
    end: () => {
      if (!isOver) {
        isOver = true;
        // The thread is over with it. Its socket stays, and refuses whoever comes: one that is there may be
        // another program's by now, and the next to start puts its own in this one's place.
        thread.postMessage({ kind: "end" } satisfies Order);
      }
    },
  };
}

/** The thread itself. It runs from its own text, so it names nothing of this file. */
function serve(port: MessagePort, { socket: place, home, first, firstSettings, bounds, name, peerModule, reporter }: { readonly socket: string; readonly home: string; readonly first: readonly unknown[]; readonly firstSettings: ToldSettings; readonly bounds: Bounds; readonly name: string; readonly peerModule: string; readonly reporter: string }): void {
  const { createServer } = process.getBuiltinModule("node:net");
  const { isUtf8 } = process.getBuiltinModule("node:buffer");
  const { chmodSync, lstatSync, readFileSync, realpathSync, renameSync, rmSync } = process.getBuiltinModule("node:fs");
  const { threadId } = process.getBuiltinModule("node:worker_threads");

  /** A call that waits for its turn. */
  interface Change {
    readonly from: Socket;
    /** A character a byte. */
    readonly path: string;
    readonly isKept: boolean;
  }

  const open = new Set<Socket>();
  const followers = new Set<Socket>();
  let changes: readonly Change[] = [];
  let list = first;
  let current: { readonly from: Socket; readonly turn: number } | undefined;
  let lastTurn = 0, lastAt = -Infinity;
  let timer: ReturnType<typeof setTimeout> | undefined;
  const settingsFollowers = new Set<Socket>();
  let settings = firstSettings;
  // The settings that wait for their turn, as one, with who asked; and who asked for the one that is with the dock.
  let waiting: DockChange = {}, asked: Socket[] = [], askedNow: Socket[] = [];
  let setAt = -Infinity, isSetting = false;
  let setTimer: ReturnType<typeof setTimeout> | undefined;

  const write = (to: Socket, message: object, isLast: boolean) => {
    if (to.destroyed) {
      return;
    }
    const text = `${JSON.stringify(message)}\0`;
    if (isLast) {
      // Closed from here: whoever keeps its end open, or does not read, holds no place.
      const patience = setTimeout(() => to.destroy(), bounds.wholeMs);
      to.once("close", () => clearTimeout(patience));
      to.end(text, () => to.destroy());
    } else if (to.writableLength + text.length > bounds.maxWaiting) {
      to.destroy(); // It does not read what it asked for.
    } else {
      to.write(text);
    }
  };
  const answer = (to: Socket, parameters: object) => write(to, { parameters }, true);
  const refuse = (to: Socket, error: string, parameters: object = {}) => write(to, { error, parameters }, true);
  const invalid = (to: Socket, parameter: string) => refuse(to, "org.varlink.service.InvalidParameter", { parameter });

  //
  // The Trash.
  //

  /** The connection that says how it is. */
  let trashFrom: Socket | undefined;
  let report: TrashReport | undefined, reported: TrashReport | undefined;
  let reportedAt = -Infinity;
  let reportTimer: ReturnType<typeof setTimeout> | undefined;

  let native: { isSocketPeer?: (fd: number, app: string) => boolean } | undefined;

  /** Whether it is the program that may say it. Where that cannot be asked, it is not. */
  const isReporter = (from: Socket): boolean => {
    const fd = (from as Socket & { readonly _handle?: { readonly fd?: number } })._handle?.fd;
    try {
      native ??= process.getBuiltinModule("node:module").createRequire(peerModule)(peerModule) as { isSocketPeer?: (fd: number, app: string) => boolean };
      return fd !== undefined && fd >= 0 && native.isSocketPeer?.(fd, reporter) === true;
    } catch {
      return false;
    }
  };

  const tellReport = () => {
    if (reportTimer !== undefined) {
      return;
    }
    const wait = reportedAt + bounds.reportApartMs - performance.now();
    if (wait > 0) {
      reportTimer = setTimeout(() => {
        reportTimer = undefined;
        tellReport();
      }, wait);
      return;
    }
    if (JSON.stringify(report) !== JSON.stringify(reported)) {
      reported = report;
      reportedAt = performance.now();
      port.postMessage({ kind: "trash", report });
    }
  };

  /** What a message says; undefined for what is none. A field that is not known is passed over, and a state
   *  that is not known is as `unknown`. */
  const reportOf = (message: Buffer): TrashReport | undefined => {
    let said: { state?: unknown; count?: unknown } | null;
    try {
      said = isUtf8(message) ? JSON.parse(message.toString()) : null;
    } catch {
      return undefined;
    }
    if (typeof said !== "object" || said === null || typeof said.state !== "string") {
      return undefined;
    }
    const { state, count } = said;
    if (state === "full") {
      return typeof count === "number" && Number.isInteger(count) && count >= 1 && count <= 1000 ? { state, count } : undefined;
    }
    return { state: state === "empty" || state === "unavailable" ? state : "unknown" };
  };

  const takeReports = (from: Socket) => {
    open.delete(from);
    trashFrom?.destroy();
    trashFrom = from;
    let kept = Buffer.alloc(0), times: readonly number[] = [];
    from.removeAllListeners("data");
    from.on("data", (data: Buffer) => {
      let rest = Buffer.concat([kept, data]);
      for (let zero = rest.indexOf(0); zero >= 0 && !from.destroyed; zero = rest.indexOf(0)) {
        const now = performance.now();
        times = [...times.filter(at => now - at < 1000), now];
        const said = zero <= bounds.maxReport && times.length <= bounds.reportsASecond ? reportOf(rest.subarray(0, zero)) : undefined;
        rest = rest.subarray(zero + 1);
        if (said === undefined) {
          from.destroy();
        } else if (from === trashFrom) {
          report = said;
          tellReport();
        }
      }
      if (rest.length > bounds.maxReport) {
        from.destroy();
      }
      kept = from.destroyed ? Buffer.alloc(0) : Buffer.from(rest);
    });
    from.on("close", () => {
      if (from === trashFrom) {
        trashFrom = undefined;
        report = undefined;
        tellReport();
      }
    });
    write(from, { parameters: {} }, false);
  };

  const tellList = (to: Socket, isFollowing: boolean) => {
    if (isFollowing) {
      followers.add(to);
      write(to, { parameters: { folders: list }, continues: true }, false);
    } else {
      answer(to, { folders: list });
    }
  };

  //
  // Paths.
  //

  /** The path's bytes, a character a byte; undefined for one that is no folder's place inside Files. */
  const pathOf = (given: unknown): string | undefined => {
    if (typeof given !== "string") {
      return undefined;
    }
    const bytes = Buffer.from(given, "base64");
    const text = bytes.toString("latin1");
    const isPath = bytes.length > 0 && bytes.length <= bounds.maxPath && bytes.toString("base64") === given && !text.includes("\0");
    const parts = text.split("/");
    return isPath && parts.length <= bounds.maxDepth && parts.every(part => part !== "" && part !== "." && part !== "..") ? text : undefined;
  };

  /** Where something is mounted, as the system says it and not by a look: a server that is gone does not
   *  answer one. A space, a tab, a line's end and a backslash are written as a backslash and three digits.
   *  Undefined where the system does not say. */
  const mounts = (): readonly string[] | undefined => {
    try {
      return readFileSync("/proc/self/mountinfo", "latin1").split("\n").flatMap(line => {
        const at = line.split(" ")[4];
        return at === undefined ? [] : [at.replace(/\\([0-7]{3})/g, (_, digits: string) => String.fromCharCode(parseInt(digits, 8)))];
      });
    } catch {
      return process.platform === "linux" ? undefined : [];
    }
  };

  /** Why it cannot be kept; undefined where it can. */
  const fault = (path: string): "notAllowed" | "notThere" | undefined => {
    let at: string;
    try {
      at = realpathSync(home, "latin1");
    } catch {
      return "notThere";
    }
    const whole = `${at}/${path}`, mounted = mounts();
    if (!mounted || mounted.some(mount => mount.startsWith(`${at}/`) && `${whole}/`.startsWith(`${mount}/`))) {
      return "notAllowed";
    }
    try {
      for (const part of path.split("/")) {
        at += `/${part}`;
        // A link is no folder here: the path that was given had none, so something else is there now.
        if (!lstatSync(Buffer.from(at, "latin1")).isDirectory()) {
          return "notThere";
        }
      }
      return undefined;
    } catch (error) {
      const { code } = error as NodeJS.ErrnoException;
      return code === "EACCES" || code === "EPERM" ? "notAllowed" : "notThere";
    }
  };

  //
  // Changes.
  //

  const next = () => {
    while (current === undefined && timer === undefined && changes.length > 0) {
      const wait = lastAt + bounds.apartMs - performance.now();
      if (wait > 0) {
        timer = setTimeout(() => {
          timer = undefined;
          next();
        }, wait);
        return;
      }
      const [{ from, path, isKept }, ...others] = changes;
      changes = others;
      const why = isKept ? fault(path) : undefined;
      if (why !== undefined) {
        answer(from, { outcome: why });
        lastAt = performance.now(); // The look at it has its cost too.
      } else {
        current = { from, turn: ++lastTurn };
        port.postMessage({ kind: "keep", turn: lastTurn, path: Uint8Array.from(Buffer.from(path, "latin1")), isKept });
      }
    }
  };

  const settle = (turn: number, outcome: KeepOutcome | undefined) => {
    if (current?.turn !== turn) {
      return;
    }
    if (outcome === undefined) {
      refuse(current.from, `${name}.Failed`);
    } else {
      answer(current.from, { outcome });
    }
    current = undefined;
    lastAt = performance.now();
    next();
  };

  const tellSettings = (to: Socket, isFollowing: boolean) => {
    if (isFollowing) {
      settingsFollowers.add(to);
      write(to, { parameters: settings, continues: true }, false);
    } else {
      answer(to, settings);
    }
  };

  const nextSet = () => {
    if (isSetting || setTimer !== undefined || asked.length === 0) {
      return;
    }
    const wait = setAt + bounds.setApartMs - performance.now();
    if (wait > 0) {
      setTimer = setTimeout(() => {
        setTimer = undefined;
        nextSet();
      }, wait);
      return;
    }
    isSetting = true;
    askedNow = asked;
    asked = [];
    port.postMessage({ kind: "set", change: waiting });
    waiting = {};
  };

  const settleSet = (isDone: boolean) => {
    for (const to of askedNow) {
      if (isDone) {
        answer(to, {});
      } else {
        refuse(to, `${name}.Failed`);
      }
    }
    askedNow = [];
    isSetting = false;
    setAt = performance.now();
    nextSet();
  };

  //
  // Calls.
  //

  const take = (from: Socket, call: Buffer) => {
    let said: { method?: unknown; parameters?: unknown; more?: unknown } | null;
    try {
      said = isUtf8(call) ? JSON.parse(call.toString()) : null;
    } catch {
      said = null;
    }
    if (typeof said !== "object" || said === null || typeof said.method !== "string") {
      from.destroy();
      return;
    }
    const given = typeof said.parameters === "object" && said.parameters !== null ? said.parameters as Record<string, unknown> : {};
    if (said.method === `${name}.GetFolders`) {
      tellList(from, said.more === true);
    } else if (said.method === `${name}.KeepFolder`) {
      const path = pathOf(given.path);
      if (path === undefined) {
        invalid(from, "path");
      } else if (typeof given.isKept !== "boolean") {
        invalid(from, "isKept");
      } else {
        changes = [...changes, { from, path, isKept: given.isKept }];
        next();
      }
    } else if (said.method === `${name}.ReportTrash`) {
      if (isReporter(from)) {
        takeReports(from);
      } else {
        from.destroy();
      }
    } else if (said.method === `${name}.GetSettings`) {
      tellSettings(from, said.more === true);
    } else if (said.method === `${name}.SetSettings`) {
      const { size, isHiding } = given;
      const isSize = typeof size === "number" && Number.isInteger(size) && size >= bounds.smallest && size <= bounds.largest;
      if (size !== undefined && !isSize) {
        invalid(from, "size");
      } else if (isHiding !== undefined && typeof isHiding !== "boolean") {
        invalid(from, "isHiding");
      } else {
        waiting = { ...waiting, ...(isSize ? { size } : {}), ...(typeof isHiding === "boolean" ? { isHiding } : {}) };
        asked = [...asked, from];
        nextSet();
      }
    } else {
      refuse(from, "org.varlink.service.MethodNotFound", { method: said.method.slice(0, 200) });
    }
  };

  const server = createServer(from => {
    // With every place taken, Files is let in all the same, so that no other program keeps it out.
    if (open.size >= bounds.connections && (open.size >= bounds.connections + bounds.overForFiles || !isReporter(from))) {
      from.destroy();
      return;
    }
    open.add(from);
    const taken = Buffer.alloc(bounds.maxCall);
    let length = 0, isWhole = false;
    const patience = setTimeout(() => from.destroy(), bounds.wholeMs);
    from.on("data", (data: Buffer) => {
      const zero = data.indexOf(0);
      const piece = zero < 0 ? data : data.subarray(0, zero);
      // One call on a connection, and nothing after it.
      if (isWhole || length + piece.length > bounds.maxCall || (zero >= 0 && zero < data.length - 1)) {
        from.destroy();
        return;
      }
      piece.copy(taken, length);
      length += piece.length;
      if (zero >= 0) {
        isWhole = true;
        clearTimeout(patience);
        take(from, taken.subarray(0, length));
      }
    });
    from.on("error", () => {});
    from.on("close", () => {
      clearTimeout(patience);
      open.delete(from);
      followers.delete(from);
      settingsFollowers.delete(from);
      changes = changes.filter(change => change.from !== from);
      asked = asked.filter(other => other !== from);
      if (asked.length === 0) {
        waiting = {};
      }
    });
  });

  //
  // The socket.
  //

  // Made under another name and put in place whole: it never stands there with other rights, and takes
  // the place of one that a program left as it ended.
  const made = `${place}.${process.pid}.${threadId}`;
  const over = (why: string) => port.postMessage({ kind: "ended", why });
  server.on("error", (error: NodeJS.ErrnoException) => over(error.code ?? error.name));
  try {
    rmSync(made, { force: true });
  } catch {
    // Listening fails then, and says why.
  }
  server.listen(made, () => {
    try {
      chmodSync(made, 0o600);
      renameSync(made, place);
    } catch (error) {
      rmSync(made, { force: true });
      over((error as NodeJS.ErrnoException).code ?? "it could not be put in place");
    }
  });

  port.on("message", (order: Order) => {
    if (order.kind === "end") {
      rmSync(made, { force: true });
      process.exit();
    }
    // Something else of the dock may have changed.
    if (JSON.stringify(order.folders) !== JSON.stringify(list)) {
      list = order.folders;
      followers.forEach(to => write(to, { parameters: { folders: list }, continues: true }, false));
    }
    if (JSON.stringify(order.settings) !== JSON.stringify(settings)) {
      settings = order.settings;
      settingsFollowers.forEach(to => write(to, { parameters: settings, continues: true }, false));
    }
    if (order.kind === "outcome") {
      settle(order.turn, order.outcome);
    } else if (order.kind === "set") {
      settleSet(order.isDone);
    }
  });
}
