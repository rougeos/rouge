// The folder the app shows: read once, synchronously, before the first frame (D70: no loading
// state), then watched with the runtime's own file events (Node's fs.watch) and a periodic re-scan
// as a safety net. Events come in bursts (a rename into place is several), so changes are gathered
// for a moment and applied in one transaction. A file that does not parse is read again shortly
// after before it is shown as broken: an editor may write a file in more than one step, and a
// half-written file must never show as broken for a frame. No JSX: runs under plain Node.
import { readdirSync, readFileSync, statSync, watch, type FSWatcher } from "node:fs";
import { execFile, execFileSync } from "node:child_process";
import { basename, dirname, join, resolve } from "node:path";
import type { LiveDb } from "@rouge-kit/live-query";
import { AREAS_FILE, isTaskFileName, parseTask } from "./parse.ts";
import { reportPlace } from "./report.ts";
import { applyChanges, applyReports, createSchema, filesOf, reportFilesOf, type FileChange } from "./store.ts";

/** The files the app reads: the tasks, and the list of areas. */
const isRead = (name: string) => isTaskFileName(name) || name === AREAS_FILE;

/** A task the owner asks for from the window (New Task). */
export interface NewTask {
  title: string;
  /** An area's id from areas.md. */
  area: string;
  /** May be empty. */
  goal: string;
}

/** Creates a task; resolves with its id, rejects with a one-line reason. */
export type Creator = (task: NewTask) => Promise<string>;

export interface WatchOptions {
  /** How long changes are gathered before they are applied, in ms. */
  gatherMs?: number;
  /** How long after a file fails to parse it is read again, in ms. */
  retryMs?: number;
  /** How often the folder is listed again while its events come, in ms (the safety net). */
  rescanMs?: number;
  /** Called after each batch is applied (tests and the log). */
  onApplied?: (changes: readonly FileChange[]) => void;
}

/** The safety net looks at every file, some 800 on our board: once a minute, so that an app nobody
 *  uses has nothing to do between two (T1086). */
const RESCAN_MS = 60_000;
/** While the folder cannot be watched, the re-scan is all there is. A watch that has just begun gets one
 *  this soon too: macOS can miss a change made in its first moments. */
const SOON_MS = 2000;

/** The folder to show: `TASKS_DIR`, else the `tasks/` folder of the main checkout of the
 *  repository the app runs from (the first entry of `git worktree list`, as tools/task finds it). */
export function defaultFolder(cwd = process.cwd()): string {
  if (process.env.TASKS_DIR) return resolve(process.env.TASKS_DIR);
  try {
    const out = execFileSync("git", ["worktree", "list", "--porcelain"], { cwd, encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] });
    const first = out.split("\n").find((l) => l.startsWith("worktree "));
    if (first) return join(first.slice("worktree ".length), "tasks");
  } catch {}
  return resolve(cwd, "tasks");
}

/** The coordinators' reports (reports/README.md): `REPORTS_DIR`, else the `reports/` folder beside
 *  the task folder (both are at the top of the repository). */
export function reportsFolder(tasks: string): string {
  return process.env.REPORTS_DIR ? resolve(process.env.REPORTS_DIR) : join(dirname(tasks), "reports");
}

/** tools/task: `TASK_TOOL`, else the one in the main checkout of the repository the app runs from. */
export function taskTool(cwd = process.cwd()): string {
  if (process.env.TASK_TOOL) return resolve(process.env.TASK_TOOL);
  try {
    const out = execFileSync("git", ["worktree", "list", "--porcelain"], { cwd, encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] });
    const first = out.split("\n").find((l) => l.startsWith("worktree "));
    if (first) return join(first.slice("worktree ".length), "tools", "task");
  } catch {}
  return resolve(cwd, "tools", "task");
}

let found: string | undefined;

/** `taskTool()`, looked up at the first write and kept: it may run git, and no program is started
 *  before the window's first frame for a write that may never come (T1887). */
const ownTool = (): string => (found ??= taskTool());

/** Writes the owner's answer through tools/task answer, in the background (the window does not
 *  wait); the change shows when the folder is read again (thenRead). Rejects with the tool's
 *  one-line error. */
export function answerWith(dir: string, tool?: string) {
  return (tid: string, answer: { option?: number; text?: string }): Promise<void> => {
    const args = [tool ?? ownTool(), "--dir", dir, "answer", tid];
    if (answer.option != null) args.push("--option", String(answer.option));
    if (answer.text != null) args.push("--text", answer.text);
    return new Promise((done, fail) => {
      execFile("python3", args, { timeout: 20_000 }, (err, _out, errText) => {
        if (!err) return done();
        const line = String(errText).trim().split("\n").pop()?.replace(/^task: /, "");
        fail(new Error(line || err.message));
      });
    });
  };
}

/** Writes the owner's message in a task's thread through tools/task thread owner, in the
 *  background; the message shows when the folder is read again (thenRead). Rejects with the tool's
 *  one-line error. */
export function replyWith(dir: string, tool?: string) {
  return (tid: string, text: string): Promise<void> => new Promise((done, fail) => {
    execFile("python3", [tool ?? ownTool(), "--dir", dir, "thread", "owner", tid, "--", text], { timeout: 20_000 }, (err, _out, errText) => {
      if (!err) return done();
      const line = String(errText).trim().split("\n").pop()?.replace(/^task: /, "");
      fail(new Error(line || err.message));
    });
  });
}

/** Creates a task for the owner through tools/task new, nobody's yet (`--owner unassigned`, D78),
 *  in the background; resolves with its id once the file is written (the window shows it when
 *  the folder is read again, thenRead). With no goal written it sends none: the coordinator writes
 *  it. Rejects with the tool's one-line error. */
export function createWith(dir: string, tool?: string): Creator {
  return (task: NewTask): Promise<string> => {
    const goal = task.goal.trim();
    const args = [tool ?? ownTool(), "--dir", dir, "new", task.title, "--owner", "unassigned", "--area", task.area, ...(goal ? ["--goal", goal] : [])];
    return new Promise((done, fail) => {
      const child = execFile("python3", args, { timeout: 20_000 }, (err, out, errText) => {
        const tid = /^(T\d+)\b/.exec(String(out).trim())?.[1];
        if (!err && tid) return done(tid);
        const line = String(errText).trim().split("\n").pop()?.replace(/^task: /, "");
        fail(new Error(line || err?.message || String(out).trim()));
      });
      // With no --goal the tool looks at standard input: an ended one is read as no goal at once.
      child.stdin?.end();
    });
  };
}

/** `write`, and then the folder read at once: what the owner sent shows as soon as its file is
 *  written, however late the system tells of the change (macOS was seen to take four seconds,
 *  T2298). Also after a write that failed: a tool ended at its limit may have written. */
export function thenRead<A extends unknown[], R>(folder: FolderWatch, write: (...args: A) => Promise<R>) {
  return async (...args: A): Promise<R> => {
    try {
      return await write(...args);
    } finally {
      folder.rescan();
    }
  };
}

function read(dir: string, file: string): string | null {
  try {
    return readFileSync(join(dir, file), "utf8");
  } catch {
    return null;
  }
}

function list(dir: string): string[] {
  try {
    return readdirSync(dir).filter(isRead);
  } catch {
    return [];
  }
}

function signature(dir: string, file: string): string | null {
  try {
    const s = statSync(join(dir, file));
    return `${s.ino}:${s.size}:${s.mtimeMs}`;
  } catch {
    return null;
  }
}

export class FolderWatch {
  private known = new Map<string, string | null>();
  private pending = new Set<string>();
  private retried = new Set<string>();
  private timer: ReturnType<typeof setTimeout> | null = null;
  private rescanTimer: ReturnType<typeof setTimeout> | null = null;
  private watcher: FSWatcher | null = null;
  private hasNewWatch = false;
  private stopped = false;
  readonly opts: Required<Omit<WatchOptions, "onApplied">> & Pick<WatchOptions, "onApplied">;

  readonly db: LiveDb;
  readonly dir: string;

  constructor(db: LiveDb, dir: string, opts: WatchOptions = {}) {
    this.db = db;
    this.dir = dir;
    this.opts = { gatherMs: 25, retryMs: 150, rescanMs: RESCAN_MS, ...opts };
  }

  /** Reads every file now, in the caller's pass (before the first frame). */
  loadSync() {
    createSchema(this.db);
    const files = list(this.dir);
    const changes: FileChange[] = files.map((file) => ({ file, text: read(this.dir, file) }));
    for (const f of files) this.known.set(f, signature(this.dir, f));
    for (const gone of filesOf(this.db, this.dir)) if (!this.known.has(gone)) changes.push({ file: gone, text: null });
    applyChanges(this.db, this.dir, changes);
    return this;
  }

  start() {
    this.attach();
    this.rescanLater();
    return this;
  }

  stop() {
    this.stopped = true;
    this.detach();
    if (this.timer) clearTimeout(this.timer);
    if (this.rescanTimer) clearTimeout(this.rescanTimer);
  }

  private attach() {
    if (this.watcher || this.stopped) return;
    try {
      this.watcher = watch(this.dir, (_ev, name) => {
        const f = name == null ? "" : String(name);
        if (isRead(f)) this.note(f);
        else if (f === basename(this.dir)) {
          // The folder itself, removed or another in its place: watched anew.
          this.detach();
          this.rescan();
        } else if (!f) this.rescan();
      });
      // The folder removed or unreadable: the re-scan attaches again when it is back.
      this.watcher.on("error", () => { this.detach(); this.rescanLater(); });
      this.hasNewWatch = true;
    } catch {
      this.watcher = null;
    }
  }

  private detach() {
    this.watcher?.close();
    this.watcher = null;
  }

  private note(file: string) {
    if (this.stopped) return;
    this.pending.add(file);
    if (!this.timer) this.timer = setTimeout(() => this.flush(), this.opts.gatherMs);
  }

  /** The next re-scan: soon while nothing tells of a change, or may not have yet. */
  private rescanLater() {
    if (this.stopped) return;
    if (this.rescanTimer) clearTimeout(this.rescanTimer);
    const ms = this.watcher && !this.hasNewWatch ? this.opts.rescanMs : Math.min(this.opts.rescanMs, SOON_MS);
    this.hasNewWatch = false;
    this.rescanTimer = setTimeout(() => this.rescan(), ms);
  }

  /** Lists the folder and notes every file that appeared, went or changed since it was read. */
  rescan() {
    if (this.stopped) return;
    this.attach();
    const now = new Set(list(this.dir));
    for (const f of now) if (this.known.get(f) !== signature(this.dir, f) || !this.known.has(f)) this.note(f);
    for (const f of this.known.keys()) if (!now.has(f)) this.note(f);
    this.rescanLater();
  }

  private flush() {
    this.timer = null;
    if (this.stopped) return;
    const files = [...this.pending];
    this.pending.clear();
    const changes: FileChange[] = [];
    for (const file of files) {
      const sig = signature(this.dir, file);
      const text = sig == null ? null : read(this.dir, file);
      if (text == null) {
        if (this.known.has(file)) changes.push({ file, text: null });
        this.known.delete(file);
        this.retried.delete(file);
        continue;
      }
      if (file !== AREAS_FILE && !parseTask(file, text).ok && !this.retried.has(file)) {
        // Perhaps caught halfway through a write: keep what is shown and read it again shortly.
        this.retried.add(file);
        setTimeout(() => this.note(file), this.opts.retryMs);
        continue;
      }
      this.retried.delete(file);
      this.known.set(file, sig);
      changes.push({ file, text });
    }
    applyChanges(this.db, this.dir, changes);
    if (changes.length) this.opts.onApplied?.(changes);
  }
}

/** The reports' files, as paths inside the folder: `2026-12-21/kit.md`. */
function listReports(dir: string): string[] {
  const out: string[] = [];
  let days: string[];
  try {
    days = readdirSync(dir);
  } catch {
    return out;
  }
  for (const day of days) {
    let files: string[];
    try {
      files = readdirSync(join(dir, day));
    } catch {
      continue;
    }
    for (const f of files) if (reportPlace(`${day}/${f}`)) out.push(`${day}/${f}`);
  }
  return out;
}

/** The coordinators' reports folder (reports/README.md), shown in the window's Reports section:
 *  a folder a day, a file an area in it. Read before the first frame and watched as the task
 *  folder is: the folder and each day's folder with the runtime's file events, gathered for a
 *  moment and applied in one transaction, and a re-scan as the safety net (it also finds a day's
 *  folder made since). A report is shown whatever it holds (report.ts), so nothing is read twice.
 *  Its rows are kept under the task folder's name: the window asks for one folder. */
export class ReportsWatch {
  private known = new Map<string, string | null>();
  private pending = new Set<string>();
  private timer: ReturnType<typeof setTimeout> | null = null;
  private rescanTimer: ReturnType<typeof setTimeout> | null = null;
  private watchers = new Map<string, FSWatcher>();
  private hasNewWatch = false;
  private stopped = false;
  readonly opts: Required<Omit<WatchOptions, "onApplied" | "retryMs">> & Pick<WatchOptions, "onApplied">;

  readonly db: LiveDb;
  /** The task folder the rows are kept under. */
  readonly folder: string;
  readonly dir: string;

  constructor(db: LiveDb, folder: string, dir: string, opts: WatchOptions = {}) {
    this.db = db;
    this.folder = folder;
    this.dir = dir;
    this.opts = { gatherMs: opts.gatherMs ?? 25, rescanMs: opts.rescanMs ?? RESCAN_MS, onApplied: opts.onApplied };
  }

  /** Reads every report now, in the caller's pass (before the first frame). */
  loadSync() {
    createSchema(this.db);
    const files = listReports(this.dir);
    const changes: FileChange[] = files.map((file) => ({ file, text: read(this.dir, file) }));
    for (const f of files) this.known.set(f, signature(this.dir, f));
    for (const gone of reportFilesOf(this.db, this.folder)) if (!this.known.has(gone)) changes.push({ file: gone, text: null });
    applyReports(this.db, this.folder, changes);
    return this;
  }

  start() {
    this.attach();
    this.rescanLater();
    return this;
  }

  stop() {
    this.stopped = true;
    for (const w of this.watchers.values()) w.close();
    this.watchers.clear();
    if (this.timer) clearTimeout(this.timer);
    if (this.rescanTimer) clearTimeout(this.rescanTimer);
  }

  /** Watches the folder (a day's folder made or removed) and each day's folder in it. */
  private attach() {
    if (this.stopped) return;
    const days = new Set([""]);
    try {
      for (const d of readdirSync(this.dir)) if (reportPlace(`${d}/x.md`)) days.add(d);
    } catch {
      days.delete("");
    }
    for (const [d, w] of this.watchers) if (!days.has(d)) { w.close(); this.watchers.delete(d); }
    for (const d of days) {
      if (this.watchers.has(d)) continue;
      try {
        const w = watch(join(this.dir, d), (_ev, name) => {
          const f = name == null ? "" : String(name);
          if (!d || !f) this.rescan();
          else if (reportPlace(`${d}/${f}`)) this.note(`${d}/${f}`);
        });
        // Removed or unreadable: the re-scan attaches again when it is back.
        w.on("error", () => { w.close(); if (this.watchers.get(d) === w) this.watchers.delete(d); this.rescanLater(); });
        this.watchers.set(d, w);
        this.hasNewWatch = true;
      } catch {}
    }
  }

  private note(file: string) {
    if (this.stopped) return;
    this.pending.add(file);
    if (!this.timer) this.timer = setTimeout(() => this.flush(), this.opts.gatherMs);
  }

  /** The next re-scan: soon while nothing tells of a change, or may not have yet. */
  private rescanLater() {
    if (this.stopped) return;
    if (this.rescanTimer) clearTimeout(this.rescanTimer);
    const ms = this.watchers.has("") && !this.hasNewWatch ? this.opts.rescanMs : Math.min(this.opts.rescanMs, SOON_MS);
    this.hasNewWatch = false;
    this.rescanTimer = setTimeout(() => this.rescan(), ms);
  }

  /** Lists the folder and notes every report that appeared, went or changed since it was read. */
  rescan() {
    if (this.stopped) return;
    this.attach();
    const now = new Set(listReports(this.dir));
    for (const f of now) if (!this.known.has(f) || this.known.get(f) !== signature(this.dir, f)) this.note(f);
    for (const f of this.known.keys()) if (!now.has(f)) this.note(f);
    this.rescanLater();
  }

  private flush() {
    this.timer = null;
    if (this.stopped) return;
    const changes: FileChange[] = [];
    for (const file of this.pending) {
      const sig = signature(this.dir, file);
      const text = sig == null ? null : read(this.dir, file);
      if (text == null) {
        if (this.known.has(file)) changes.push({ file, text: null });
        this.known.delete(file);
        continue;
      }
      this.known.set(file, sig);
      changes.push({ file, text });
    }
    this.pending.clear();
    applyReports(this.db, this.folder, changes);
    if (changes.length) this.opts.onApplied?.(changes);
  }
}
