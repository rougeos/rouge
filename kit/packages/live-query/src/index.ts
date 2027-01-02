// Live queries on SQLite in the app's own JavaScript thread (specs/10-reactive-data.md), after
// the earlier React proof's src/db/live.ts.
// - A query is keyed by SQL, parameters and the tables it reads (in any order, each once); equal
//   queries share one entry, one run and one result.
// - Every write goes through `run` or `transaction`, which record the tables touched and re-run
//   the queries that read them, once, after commit, all in one read transaction, before any
//   reader is told: so every reader of one commit draws it in the same pass. A transaction
//   inside another is a savepoint: one that throws leaves nothing of its own (T435).
// - Rows with an `id` keep their identity while unchanged, so `memo` rows skip re-rendering and
//   only the changed row's component runs.
// - Writes by another connection, of another process or of this one (`watchExternal`): while a
//   query has a reader, a watch on the database's log wakes a few checks of
//   `PRAGMA data_version`; when it moved, every live query re-runs, identity still kept (T806).
// - A render makes an entry before it subscribes. An entry nobody subscribed to is dropped in a
//   microtask; a subscription that comes after that takes the entry now under its key, or puts
//   its own back, re-run if a write to its tables came after its run (T396).
// - A query that fails when it re-runs after a write keeps its last result and gives its error
//   to its own readers (`current`, and so `useLiveQuery`); the write and the other readers are
//   not affected (T394). The same for a reader that throws when it is told: it is reported on
//   standard error (T514).
// - With `steps`, `open` changes the database itself (`Step`), for a version before to live with
//   (kit/docs/proposals/databases-going-back.md): in one transaction, each step noted in `kit_steps`
//   and looking at what is there, `user_version` raised by the locking ones alone, and the kept copy
//   replaced only after the commit.
// - `openState` is the database of an app's small state, which has to take a write on a full disk:
//   in the folder that is not copied on write (`appFolders().reserved`), with its log kept when it
//   closes and with room in the file and in the log that was written once, so that it stays taken.
// - A database that two processes write (`isSmallShared`) keeps SQLite's rollback journal, which maps
//   no file. Its commits are seen in the database's own file. A reading and a commit shut each other
//   out for a moment: what cannot be read now is read later, and never fails a write already saved.
// - A database in the app's `data` has 1 MiB kept for it outside history (`spare`): where a write is
//   told the disk is full, the file is removed and the write made once more (T2781).
// - A query run inside a write transaction reads what the transaction wrote so far. When that is
//   undone (the transaction, or the savepoint it was run in, fails), it is run again at once, so
//   its next read is what SQLite holds, and its readers are told when the transaction ends (T509).
import { useCallback, useSyncExternalStore } from "react";
import { copyBeforeChange, emptyIfDamaged, keepBeforeChange, keptPath, openSqlite, peekSqlite, readUserVersion, SHARED_WAIT_MS, watchFile, writeBegins, type KeptCopy, type OpenOptions, type Param, type SyncDb } from "@rouge-kit/react/platform";
import { appFolders } from "@rouge-kit/system/app-folders";

/** The answer for a database whose `user_version` is above the newest the app knows: it was left as
 *  it is. */
export interface NewerDatabase {
  readonly db?: undefined;
  readonly reason: "newer";
  readonly found: number;
  readonly newest: number;
  /** The database as it was before the last change of its shape, where `open` found one of a version
   *  the app knows. What was written since the change is not in it, and the two are not merged.
   *  `savedAt` is when it was made (ISO 8601), as noted in it. */
  readonly kept?: { readonly path: string; readonly version: number; readonly savedAt?: string };
}

/** The answer where the database's shape was to change and there is no room to keep it first: it was
 *  not opened, so nothing of it is changed. The next start tries again. */
export interface NoRoomToKeep {
  readonly db?: undefined;
  readonly reason: "noRoom";
  readonly found: number;
  readonly newest: number;
}

/** What `open` is told of the app's versions of the database (`PRAGMA user_version`). */
export interface Versions {
  /** The highest the app knows. */
  readonly newestVersion: number;
  /** The highest whose migration changed the shape; `newestVersion` without it. A database below it is
   *  kept before the app gets it (D282). An app whose last migrations changed only data names it. */
  readonly shapeVersion?: number;
}

/** A small database that two processes of an app write, such as its settings (docs/app-structure.md,
 *  "A small database that two processes share"). Its steps only add. */
export interface SmallShared {
  readonly isSmallShared: true;
  readonly steps: readonly Step[];
}

/** The answer where the disk is full and the database's tables could not be made: the app goes on
 *  with its defaults, and the next start tries again. */
export interface NoRoomToMake {
  readonly db?: undefined;
  readonly reason: "noRoom";
}

/** What a step may do to the database. */
export interface Schema {
  readonly exec: (sql: string) => void;
  /** Whether the database has the table, or that column of it. */
  readonly has: (table: string, column?: string) => boolean;
  /** Adds the column, unless the table has it. */
  readonly addColumn: (table: string, column: string, definition: string) => void;
}

/** One change of a database, numbered by its place among the steps given to `open`, the first 1. A step
 *  is never removed, moved or reused. It looks at what is there and adds only what is missing: a file may
 *  have it already, though nothing noted it. */
export interface Step {
  /** A version that does not know this step cannot use the database after it. */
  readonly isLocking?: boolean;
  /** Without it this version only understands the step's shape: it reads and writes a database that
   *  has had it, and makes no database into it. A later version adds it. */
  readonly change?: (schema: Schema) => void;
}

/** The highest locking step that `steps` carries out. */
function lockingOf(steps: readonly Step[]): number {
  return steps.reduce((last, step, i) => (step.isLocking && step.change ? i + 1 : last), 0);
}

function schemaOf(raw: SyncDb): Schema {
  const has = (table: string, column?: string) =>
    raw.get(
      column === undefined
        ? "SELECT 1 FROM sqlite_schema WHERE type = 'table' AND lower(name) = lower(?)"
        : "SELECT 1 FROM pragma_table_info(?) WHERE lower(name) = lower(?)",
      column === undefined ? [table] : [table, column],
    ) !== undefined;
  return {
    exec: (sql) => raw.exec(sql),
    has,
    addColumn: (table, column, definition) => {
      if (!has(table, column)) raw.exec(`ALTER TABLE ${table} ADD COLUMN ${column} ${definition}`);
    },
  };
}

/** Carries out the steps that the database has not had, all of them or none. The version it found, where
 *  another start of the app has meanwhile made it newer than `steps` knows. */
function takeSteps(raw: SyncDb, steps: readonly Step[]): number | undefined {
  const version = () => Number(raw.get<{ user_version: number }>("PRAGMA user_version")!.user_version);
  const schema = schemaOf(raw);
  const pending = () => {
    const found = version();
    // Without the notes, a database has had the steps up to its number.
    const done = new Set(
      schema.has("kit_steps")
        ? raw.all<{ step: number }>("SELECT step FROM kit_steps").map(({ step }) => Number(step))
        : Array.from({ length: found }, (_, i) => i + 1),
    );
    return { found, done, todo: steps.flatMap((step, i) => (step.change && !done.has(i + 1) ? [{ ...step, number: i + 1 }] : [])) };
  };
  const first = pending();
  if (first.found > steps.length) return first.found;
  if (first.todo.length === 0) return undefined;
  // A table that is made anew would otherwise take the rows that refer to it away with it.
  raw.exec("PRAGMA foreign_keys = OFF");
  try {
    raw.exec("BEGIN IMMEDIATE");
    try {
      // Asked again under the lock: another start of the app may have been at it.
      const { found, done, todo } = pending();
      if (found > steps.length) {
        raw.exec("ROLLBACK");
        return found;
      }
      let locked = found;
      for (const { change, isLocking, number } of todo) {
        change!(schema);
        done.add(number);
        if (isLocking) locked = Math.max(locked, number);
      }
      if (raw.all("PRAGMA foreign_key_check").length > 0) {
        throw new Error("A step left rows that refer to none");
      }
      raw.exec("CREATE TABLE IF NOT EXISTS kit_steps (step INTEGER PRIMARY KEY)");
      for (const number of done) raw.run("INSERT OR IGNORE INTO kit_steps (step) VALUES (?)", [number]);
      raw.exec(`PRAGMA user_version = ${locked}; COMMIT`);
    } catch (error) {
      try {
        raw.exec("ROLLBACK");
      } catch {
        // SQLite has ended the transaction itself.
      }
      throw error;
    }
  } finally {
    raw.exec("PRAGMA foreign_keys = ON");
  }
  return undefined;
}

async function newerThan(path: string, newest: number, options?: OpenOptions): Promise<NewerDatabase | undefined> {
  const found = await readUserVersion(path, options);
  return found !== undefined && found > newest ? { reason: "newer", found, newest } : undefined;
}

/** The kept copy of `path`, if an app that knows up to `newest` can read it. */
async function keptFor(path: string, newest: number, options?: OpenOptions): Promise<NewerDatabase["kept"]> {
  const kept = keptPath(path);
  try {
    const version = await readUserVersion(kept, options);
    if (version === undefined || version > newest) return undefined;
    // A copy made before the time was noted in it has no such table.
    const savedAt = peekSqlite(
      kept,
      (all) => (all("SELECT 1 FROM sqlite_schema WHERE name = 'kit_kept'").length ? (all("SELECT saved FROM kit_kept")[0] as { saved?: string })?.saved : undefined),
      options,
    );
    return { path: kept, version, ...(savedAt && { savedAt }) };
  } catch (error) {
    console.error(`[live-query] the kept copy ${kept} cannot be read:`, error);
    return undefined;
  }
}

/** What `openState` answers: the database, or why there is none. */
export type StateDb =
  | {
      readonly db: LiveDb;
      /** The database file, for `watchExternal`. */
      readonly path: string;
      /** It holds no table: the first start, or one that was damaged has been emptied, or was gone. */
      readonly isNew: boolean;
      readonly reason?: undefined;
    }
  /** `noFolder`: the system gives the app none. `noRoom`: the disk was full when the room was to be
   *  set aside; the next start tries again. `inUse`: another process has the database open, the app's
   *  last start included while it is still ending. */
  | { readonly db?: undefined; readonly reason: "noFolder" | "noRoom" | "inUse" };

/** The room set aside in the database's file for rows to come, and as much again in its log. */
const ROOM = 512 * 1024;
/** Pages the log takes before it is written into the file and starts over (SQLite's own is 1000): about
 *  half of `ROOM`, which leaves the other half for the transaction that crosses the line. */
const LOG_PAGES = 64;
/** How long a write waits for the log to be started over before it is made anyway (`beginWithinRoom`):
 *  the app's thread stands still while it does. */
const RESTART_WAIT_MS = 100;
/** How long a write of one connection waits for another's to end. Other databases tell a writer at once;
 *  here a write not made is a window forgotten, and each takes milliseconds, on a full disk too. */
const WRITERS_WAIT_MS = 1000;
/** How long one try to open waits while another has the file; after two such, `openState` gives up. An
 *  app opens its state as it starts, before it answers anyone: it is told at once, not after the five
 *  seconds other databases wait. */
const OPEN_WAIT_MS = 25;

/** Whether `error` says that the disk is full, of any database of the framework's, of node:sqlite
 *  and of Bun's. */
export function isDiskFull(error: unknown): boolean {
  return sqliteCode(error) === 13;
}

/** SQLite's primary result code of `error`; undefined for any other error. */
function sqliteCode(error: unknown): number | undefined {
  const { code, errcode, errno } = (error ?? {}) as { code?: unknown; errcode?: unknown; errno?: unknown };
  if (code === "ERR_SQLITE_ERROR") {
    return (errcode as number) & 0xff;
  }
  // Bun names the code, and has its number beside it.
  return typeof code === "string" && code.startsWith("SQLITE_") ? (errno as number) & 0xff : undefined;
}

interface Entry {
  readonly key: string;
  readonly sql: string;
  readonly params: Param[];
  readonly tables: string[];
  result: any[];
  /** What the last run threw, until a run succeeds; `undefined` when it succeeded. */
  error: unknown;
  /** The newest write to `tables` that `result` includes (`LiveDb.revisionOf`). */
  revision: number;
  readonly listeners: Set<() => void>;
  isDropScheduled: boolean;
}

// A bigint and the bytes of a blob are written as tagged objects, which no other parameter can
// be: so 1n, 1 and "1" are three keys, and equal bytes are one.
function keyOf(sql: string, params: Param[], tables: string[]) {
  const encoded = JSON.stringify(params, (_k, v) => {
    if (typeof v === "bigint") {
      return { bigint: String(v) };
    }
    if (v instanceof Uint8Array) {
      return { bytes: Array.from(v, (b) => b.toString(16).padStart(2, "0")).join("") };
    }
    return v;
  });
  return `${sql}\u0000${encoded}\u0000${JSON.stringify([...new Set(tables)].sort())}`;
}

export class LiveDb {
  private entries = new Map<string, Entry>();
  private rows = new Map<string, object>();
  private pending = new Set<string>();
  private depth = 0;
  // The entries run inside the open write transaction, each with the depth of its last run: undoing
  // that depth runs them again. And those whose result an undone savepoint changed, to be told
  // when the transaction ends.
  private tentative = new Map<Entry, number>();
  private undone = new Set<Entry>();
  private dataVersion = 0;
  // Each publish is a revision; `written` holds the last one that wrote each table, and
  // `everything` the last write by another process, which may have written any table.
  private revision = 0;
  private written = new Map<string, number>();
  private everything = 0;
  /** Begins a write transaction of the app's small state (`openState`), and no other database's. */
  private beginWithinRoom: (() => void) | undefined;
  /** The room kept for a write of this database on a full disk (`spareRoom`). */
  private spare: Spare | undefined;
  /** Another process writes the database too, under a rollback journal (`SmallShared`). */
  private isSmallShared = false;
  /** Starts following the commits of other connections (`watchExternal`), and what stops it. */
  private follow: (() => () => void) | undefined;
  private stopFollowing: (() => void) | undefined;
  stats = { publishes: 0, queryRuns: 0, rowsKept: 0, rowsReplaced: 0, external: 0 };

  constructor(readonly raw: SyncDb) {
    this.dataVersion = this.version();
  }

  /** Opens the database file `path` for this process alone, on any number of connections; with
   *  `isShared`, also for others. Nothing else in the process may open the file, not even to copy it:
   *  as it closes it, the system takes the lock away that keeps other processes out. With
   *  `newestVersion`, the highest `user_version` the app knows, a newer database is answered with
   *  `NewerDatabase` and not opened, and one below `shapeVersion` is first kept beside it, for the app
   *  to migrate after (`NoRoomToKeep` where it cannot be). Such an open comes before any other that
   *  this process makes of the file.
   *
   *  With `steps` in place of the two versions, the app migrates nothing itself: `open` carries out the
   *  steps the database has not had, keeps the database as it was only once a locking one has gone
   *  through, and rejects, with the database and the kept copy as they were, where one fails. */
  static open(path: string, options: SmallShared): Promise<LiveDb | NoRoomToMake>;
  static open(path: string, options: OpenOptions & { readonly steps: readonly Step[] }): Promise<LiveDb | NewerDatabase | NoRoomToKeep>;
  static open(path: string, options: OpenOptions & Versions): Promise<LiveDb | NewerDatabase | NoRoomToKeep>;
  static open(path: string, options?: OpenOptions): Promise<LiveDb>;
  static async open(path: string, options?: OpenOptions & Partial<Versions> & { readonly steps?: readonly Step[]; readonly isSmallShared?: boolean }): Promise<LiveDb | NewerDatabase | NoRoomToKeep | NoRoomToMake> {
    if (options?.isSmallShared) {
      return LiveDb.openSmallShared(path, options.steps!);
    }
    if (options?.steps) {
      return LiveDb.openWithSteps(path, options.steps, options);
    }
    const newest = options?.newestVersion;
    if (newest !== undefined) {
      const found = await readUserVersion(path, options);
      if (found !== undefined && found > newest) {
        const kept = await keptFor(path, newest, options);
        return { reason: "newer", found, newest, ...(kept && { kept }) };
      }
      const shape = options?.shapeVersion ?? newest;
      if (found !== undefined && found < shape && !(await keepBeforeChange(path, shape, options))) {
        return { reason: "noRoom", found, newest };
      }
    }
    const db = new LiveDb(await openSqlite(path, options));
    db.spare = spareRoom(path);
    // The log is written into the file early, and starts over, so that it stays short: what a
    // snapshot holds of it is written again in new room, and 1 MiB goes a few times round a short one.
    if (db.spare) db.raw.exec(`PRAGMA wal_autocheckpoint = ${LOG_PAGES}`);
    return db;
  }

  private static async openWithSteps(path: string, steps: readonly Step[], { steps: _, ...options }: OpenOptions & { readonly steps?: readonly Step[] }): Promise<LiveDb | NewerDatabase | NoRoomToKeep> {
    const newest = steps.length;
    const found = await readUserVersion(path, options);
    const newer = async (version: number): Promise<NewerDatabase> => {
      const kept = await keptFor(path, newest, options);
      return { reason: "newer", found: version, newest, ...(kept && { kept }) };
    };
    if (found !== undefined && found > newest) return newer(found);
    const locking = lockingOf(steps);
    let copy: KeptCopy | undefined;
    if (found !== undefined && found < locking) {
      const made = await copyBeforeChange(path, locking, options);
      if (made === "noRoom") return { reason: "noRoom", found, newest };
      copy = made;
    }
    try {
      const db = await LiveDb.open(path, options);
      let meanwhile: number | undefined;
      try {
        meanwhile = takeSteps(db.raw, steps);
      } catch (error) {
        db.raw.close();
        throw error;
      }
      if (meanwhile !== undefined) {
        db.raw.close();
        return newer(meanwhile);
      }
      try {
        copy?.keep();
      } catch (error) {
        // The change is made: the app goes on, with the copy of the change before.
        console.error(`[live-query] ${path} was changed, and the copy from before could not be kept:`, error);
      }
      return db;
    } finally {
      copy?.drop();
    }
  }

  /** No version is asked and none is kept: with steps that only add, an older and a newer version of
   *  the app use one file. A damaged one is emptied, in the file it is in. */
  private static async openSmallShared(path: string, steps: readonly Step[]): Promise<LiveDb | NoRoomToMake> {
    if (steps.some((step) => step.isLocking)) {
      throw new Error("A small shared database only ever gains: no step of it is locking");
    }
    const spare = spareRoom(path);
    let isEmptied = false;
    for (;;) {
      let raw: SyncDb | undefined;
      try {
        raw = await openSqlite(path, { isSmallShared: true });
        const check = raw.get<{ quick_check: string }>("PRAGMA quick_check(1)")!.quick_check;
        if (check !== "ok") {
          throw Object.assign(new Error(`${path} is damaged: ${check}`), { code: "ERR_SQLITE_ERROR", errcode: 11 });
        }
        takeSteps(raw, steps);
        const db = new LiveDb(raw);
        db.spare = spare;
        db.isSmallShared = true;
        return db;
      } catch (error) {
        raw?.close();
        const code = sqliteCode(error);
        if ((code === 11 || code === 26) && !isEmptied) {
          isEmptied = true;
          console.error(`[live-query] ${path} is damaged and is emptied:`, error);
          await emptyIfDamaged(path, SHARED_WAIT_MS);
          continue;
        }
        // SQLite says of a file it cannot make only that it "cannot open" it, on a full disk too.
        if (code === 13 || (code === 14 && isFullOfFiles(path.slice(0, path.lastIndexOf("/") + 1) || "."))) {
          if (spare?.release()) continue;
          return { reason: "noRoom" };
        }
        throw error;
      }
    }
  }

  /** Opens `name`, a database of the app's small state (its windows, open folders, panel sizes), whose
   *  room is set aside, so that a small write works when the disk is full. Only what may be lost with
   *  the machine goes there: it is in no history and no backup. It holds that room and no more: a write
   *  past it fails as on a full disk (`isDiskFull`), free disk or not. A damaged one is emptied.
   *  No file of it is ever removed. Rejects with any other fault. */
  static openState(name: string, options: { readonly newestVersion: number }): Promise<StateDb | NewerDatabase>;
  static openState(name: string): Promise<StateDb>;
  static async openState(name: string, options?: { readonly newestVersion: number }): Promise<StateDb | NewerDatabase> {
    const folders = appFolders();
    // A Mac gives no app such a folder: its ordinary one, with no promise about room.
    const folder = folders.reserved ?? (process.platform === "darwin" ? folders.data : undefined);
    if (folder === undefined) {
      return { reason: "noFolder" };
    }
    const path = `${folder}/${name}`;
    const began = performance.now();
    let isDamaged = false;
    let isEmptied = false;
    for (;;) {
      let raw: SyncDb | undefined;
      try {
        if (isDamaged && !isEmptied) {
          await emptyIfDamaged(path, OPEN_WAIT_MS, options?.newestVersion);
          isEmptied = true;
        }
        // Newer comes before damaged: what a newer version wrote can look like damage here, so the
        // version is read before anything checks the database, and again before it is emptied.
        const newer = options && (await newerThan(path, options.newestVersion, { openWaitMs: OPEN_WAIT_MS }));
        if (newer) {
          return newer;
        }
        raw = await openSqlite(path, { keepsLog: true, openWaitMs: OPEN_WAIT_MS });
        raw.exec(`PRAGMA busy_timeout = ${WRITERS_WAIT_MS}`);
        const check = raw.get<{ quick_check: string }>("PRAGMA quick_check(1)");
        if (check?.quick_check !== "ok") {
          throw Object.assign(new Error(`${path} is damaged: ${check?.quick_check}`), { code: "ERR_SQLITE_ERROR", errcode: 11 });
        }
        // `kit_room` is setAside's own, there while another connection is at it.
        const isNew = raw.get("SELECT 1 FROM sqlite_schema WHERE name <> 'kit_room'") === undefined;
        setAside(raw, path);
        keepWithin(raw, path);
        // A second connection, which only asks how long the log is: the one that writes cannot ask while
        // it holds the writer's lock. It closes first, so that the log is kept by the last one.
        const asker = await openSqlite(path, { keepsLog: true, openWaitMs: OPEN_WAIT_MS });
        const close = raw.close;
        raw.close = () => {
          asker.close();
          close();
        };
        const db = new LiveDb(raw);
        db.beginWithinRoom = beginWithinRoom(raw, asker);
        return { db, path, isNew };
      } catch (error) {
        raw?.close();
        const code = sqliteCode(error);
        if (code === 5) {
          // SQLite says "busy" without waiting where waiting would end nothing, as when two of the
          // app's connections make a new file at once: that one is tried again.
          if (performance.now() - began < 2 * OPEN_WAIT_MS) {
            await new Promise((resolve) => setTimeout(resolve, 1));
            continue;
          }
          return { reason: "inUse" };
        }
        // SQLITE_CORRUPT and SQLITE_NOTADB alone: any other fault leaves what is there.
        if ((code === 11 || code === 26) && !isDamaged) {
          isDamaged = true;
          console.error(`[live-query] ${path} is damaged and is emptied:`, error);
          continue;
        }
        // SQLite says of a file it cannot make only that it "cannot open" it, on a full disk too.
        if (code === 13 || (code === 14 && isFullOfFiles(folder))) {
          // What was begun stays, at most the room itself, and the next start goes on with it. To remove
          // it could remove what another program or connection has made of it since.
          return { reason: "noRoom" };
        }
        throw error;
      }
    }
  }

  private version() {
    return Number((this.raw.get<{ data_version: number }>("PRAGMA data_version") as any)?.data_version ?? 0);
  }

  private revisionOf(tables: string[]) {
    let newest = this.everything;
    for (const t of tables) {
      newest = Math.max(newest, this.written.get(t) ?? 0);
    }
    return newest;
  }

  private exec(e: Entry, prev: any[] | undefined): any[] {
    this.stats.queryRuns++;
    if (this.depth > 0) {
      this.tentative.set(e, this.depth);
    }
    const raws = this.raw.all(e.sql, e.params);
    // Rows are shared by table, id and columns: two queries of one table that select different
    // columns keep their own rows instead of replacing each other's on every run.
    const scope = raws.length > 0 ? `${e.tables[0]}:${Object.keys(raws[0] as object).join()}:` : "";
    let same = prev !== undefined && prev.length === raws.length;
    const out = new Array(raws.length);
    for (let i = 0; i < raws.length; i++) {
      let row: any = raws[i];
      if (row && row.id != null) {
        const k = scope + row.id;
        const old = this.rows.get(k);
        if (old && shallowEqual(old, row)) {
          row = old;
          this.stats.rowsKept++;
        } else {
          this.rows.set(k, row);
          this.stats.rowsReplaced++;
        }
      } else if (prev && i < prev.length && shallowEqual(prev[i], row)) {
        row = prev[i];
      }
      out[i] = row;
      if (same && prev![i] !== row) {
        same = false;
      }
    }
    return same ? prev! : out;
  }

  /** Runs `e` again; true when its readers must be told (a new result, or an error). */
  private rerun(e: Entry) {
    e.revision = this.revisionOf(e.tables);
    try {
      const next = this.exec(e, e.result);
      const isChanged = next !== e.result || e.error !== undefined;
      e.result = next;
      e.error = undefined;
      return isChanged;
    } catch (error) {
      e.error = error;
      return true;
    }
  }

  /** The entry of a query, made and run if there is none; a failure of that first run throws. */
  entry(sql: string, params: Param[], tables: string[]): Entry {
    const key = keyOf(sql, params, tables);
    const found = this.entries.get(key);
    if (found) {
      return found;
    }
    const e: Entry = { key, sql, params, tables, result: [], error: undefined, revision: this.revisionOf(tables), listeners: new Set(), isDropScheduled: false };
    e.result = this.exec(e, undefined);
    this.entries.set(key, e);
    this.dropLater(e);
    return e;
  }

  /** The newest result of the query `e` names; throws what its last run threw. */
  current(e: Entry): any[] {
    const live = this.entries.get(e.key) ?? e;
    if (live.error !== undefined) {
      throw live.error;
    }
    return live.result;
  }

  subscribe(e: Entry, cb: () => void) {
    this.startFollowing();
    const live = this.attach(e);
    live.listeners.add(cb);
    return () => {
      live.listeners.delete(cb);
      this.dropLater(live);
    };
  }

  /** The entry under `e`'s key; `e` itself, put back and brought up to date, if there is none. */
  private attach(e: Entry) {
    const found = this.entries.get(e.key);
    if (found) {
      return found;
    }
    if (this.revisionOf(e.tables) !== e.revision) {
      this.rerun(e);
    }
    this.entries.set(e.key, e);
    return e;
  }

  private dropLater(e: Entry) {
    if (e.isDropScheduled) {
      return;
    }
    e.isDropScheduled = true;
    queueMicrotask(() => {
      e.isDropScheduled = false;
      if (e.listeners.size === 0 && this.entries.get(e.key) === e) {
        this.entries.delete(e.key);
      }
      if (this.entries.size === 0) {
        this.stopFollowing?.();
        this.stopFollowing = undefined;
      }
    });
  }

  /** The one write path. `tables` are those the statement changes. What it throws outside a
   *  transaction, and the one error that comes after the write was saved: see `transaction`. */
  run(sql: string, params: Param[], tables: string[]): { changes: number } {
    // A write of the app's small state begins as its transactions do, so that the log stays in its room.
    if (this.depth === 0 && this.beginWithinRoom) {
      return this.transaction(() => this.run(sql, params, tables));
    }
    // Inside a transaction it is that one's write (`transaction`).
    const over = this.depth === 0 ? writeBegins() : undefined;
    let r: { changes: number };
    try {
      r = this.raw.run(sql, params);
    } catch (error) {
      if (this.depth > 0 || !this.takeSpare(error)) throw error;
      r = this.raw.run(sql, params);
    } finally {
      over?.();
    }
    if (this.depth === 0) this.spare?.keep();
    if (r.changes > 0) {
      for (const t of tables) {
        this.pending.add(t);
      }
    }
    if (this.depth === 0) {
      this.publish();
    }
    return r;
  }

  get<T>(sql: string, params: Param[] = []) {
    return this.raw.get<T>(sql, params);
  }

  /** Runs `fn` in one write transaction, published once after its commit. A failure before or
   *  at the commit rolls back, publishes nothing and throws; after the commit, `fn`'s value is
   *  returned whatever the queries do when they re-run and the readers when they are told. A
   *  transaction inside another is a savepoint of it: if it throws, its own writes are undone
   *  and the error goes on to the outer one, which may catch it and commit the rest.
   *
   *  One error comes after the write was saved: the one that ends writes that go round without
   *  end, as an effect that writes each time its component is drawn (React's "Maximum update
   *  depth exceeded", or the stack's overflow). Correct the effect; do not write again. */
  transaction<T>(fn: () => T): T {
    if (this.depth > 0) {
      return this.savepoint(fn);
    }
    let value: T;
    try {
      value = this.outermost(fn);
    } catch (error) {
      // Undone whole, so it can be made again from its start.
      if (!this.takeSpare(error)) throw error;
      return this.outermost(fn);
    }
    this.spare?.keep();
    return value;
  }

  /** Gives up the spare room where `error` says the disk is full, and there is room to give. */
  private takeSpare(error: unknown) {
    return isDiskFull(error) && this.spare?.release() === true;
  }

  private outermost<T>(fn: () => T): T {
    // A process that is told to end waits from the lock's wait to the commit, or to the undoing.
    const over = writeBegins();
    try {
      if (this.beginWithinRoom) {
        this.beginWithinRoom();
      } else {
        this.raw.exec("BEGIN IMMEDIATE");
      }
    } catch (error) {
      over();
      throw error;
    }
    this.depth = 1;
    let value: T;
    try {
      value = fn();
      this.raw.exec("COMMIT");
    } catch (error) {
      this.pending.clear();
      try {
        this.raw.exec("ROLLBACK");
      } catch {
        // SQLite already rolled back (some failures end the transaction themselves): the
        // error to report is the first one.
      }
      this.depth = 0;
      // The caller gets this transaction's error, whatever the re-reads and the readers do.
      try {
        const notify = this.undone;
        this.undone = new Set();
        for (const e of this.reread(1)) {
          notify.add(e);
        }
        this.tell(notify);
      } catch (late) {
        report(late);
      } finally {
        this.tentative.clear();
      }
      throw error;
    } finally {
      this.depth = 0;
      over();
    }
    // What was run inside is what was committed; the publish re-runs what the commit wrote.
    const undone = this.undone;
    this.tentative.clear();
    this.undone = new Set();
    this.publish(false, undone);
    return value;
  }

  private savepoint<T>(fn: () => T): T {
    const name = `live_query_${this.depth}`;
    // The tables written before it: those it alone writes are not published if it is undone.
    const before = new Set(this.pending);
    this.raw.exec(`SAVEPOINT ${name}`);
    const depth = ++this.depth;
    try {
      const value = fn();
      this.raw.exec(`RELEASE ${name}`);
      // What was run inside it is the outer transaction's own now.
      for (const [e, d] of this.tentative) {
        if (d >= depth) {
          this.tentative.set(e, depth - 1);
        }
      }
      return value;
    } catch (error) {
      this.pending = before;
      try {
        this.raw.exec(`ROLLBACK TO ${name}`);
        this.raw.exec(`RELEASE ${name}`);
      } catch {
        // SQLite already ended the whole transaction: the outer commit fails and says so.
      }
      // Run again in the outer transaction, they are its own reads now; told when it ends. The
      // caller gets this error whatever the re-reads do.
      this.depth = depth - 1;
      try {
        for (const e of this.reread(depth)) {
          this.undone.add(e);
        }
      } catch (late) {
        report(late);
      }
      throw error;
    } finally {
      this.depth = depth - 1;
    }
  }

  /** Runs again the entries last run at `depth` or deeper, now that `depth` was undone; returns
   *  those whose readers must be told. Once the whole transaction is undone, in one read
   *  transaction, as a publish runs its queries. */
  private reread(depth: number): Set<Entry> {
    const stale = [...this.tentative].filter(([, d]) => d >= depth).map(([e]) => e);
    const notify = new Set<Entry>();
    if (stale.length === 0) {
      return notify;
    }
    let isRead = false;
    if (this.depth === 0) {
      try {
        this.raw.exec("BEGIN");
        isRead = true;
      } catch {
        // A transaction SQLite would not end is still open: the reads are its own.
      }
    }
    try {
      for (const e of stale) {
        this.tentative.delete(e);
        if (this.rerun(e)) {
          notify.add(e);
        }
        if (e.error !== undefined) {
          // Its rows were read inside the undone writes, so none of them is known to be saved: an
          // entry runs inside a transaction only when it is made there, or when a subscription
          // there takes back one dropped before, whose tables were written since its run; either
          // way the rows it held before are replaced. None is kept; `current` throws the error.
          e.result = [];
        }
      }
    } finally {
      if (isRead) {
        try {
          this.raw.exec("COMMIT");
        } catch {
          // A read transaction that does not end leaves nothing to undo; the reads are done.
        }
      }
    }
    return notify;
  }

  private tell(entries: Iterable<Entry>) {
    for (const e of entries) {
      tellReaders(e.listeners);
    }
  }

  /** Re-runs the queries that read what was written, then tells their readers, and those of
   *  `also`. */
  private publish(isEverything = false, also: Set<Entry> = new Set()): void {
    if (!isEverything && this.pending.size === 0) {
      this.tell(also);
      return;
    }
    const changed = this.pending;
    this.pending = new Set();
    this.stats.publishes++;
    this.revision++;
    for (const t of changed) {
      this.written.set(t, this.revision);
    }
    const notify = new Set<Entry>();
    // One read transaction: a commit by another process cannot land between two queries.
    this.raw.exec("BEGIN");
    try {
      // Read first: a commit by another process after it moves it again, and is published then. One
      // that came before this write and was not checked for yet is published with it: only commits by
      // other connections move the version (T1699).
      let version: number;
      try {
        version = this.version();
      } catch (error) {
        // Under a rollback journal another process's commit shuts readers out. The write is saved, so
        // nothing is thrown: the queries run when the other has let go. Once this first read has gone
        // through, no commit can come until the end.
        if (!this.isSmallShared || sqliteCode(error) !== 5) throw error;
        for (const t of changed) this.pending.add(t);
        setTimeout(() => {
          try {
            this.publish(isEverything, also);
          } catch (late) {
            console.error("[live-query] after another process's commit:", late);
          }
        }, PUBLISH_AGAIN_MS);
        return;
      }
      const isAll = isEverything || version !== this.dataVersion;
      this.dataVersion = version;
      if (isAll) {
        this.everything = this.revision;
      }
      for (const e of this.entries.values()) {
        if ((isAll || e.tables.some((t) => changed.has(t))) && this.rerun(e)) {
          notify.add(e);
        }
      }
    } finally {
      this.raw.exec("COMMIT");
    }
    for (const e of also) {
      notify.add(e);
    }
    this.tell(notify);
  }

  /** Follows the commits of other connections to the database file `path`, another process's or this
   *  one's, while a query has a reader: every live query runs again after one. Returns the function
   *  that stops it, to be called before the database is closed. */
  watchExternal(path: string) {
    this.stopFollowing?.();
    this.stopFollowing = undefined;
    // The file a commit writes to: the log, or under a rollback journal the database itself.
    const follow = () => followCommits(this.isSmallShared ? path : `${path}-wal`, () => this.checkExternal());
    this.follow = follow;
    if ([...this.entries.values()].some((e) => e.listeners.size > 0)) {
      this.startFollowing();
    }
    return () => {
      if (this.follow === follow) {
        this.follow = undefined;
        this.stopFollowing?.();
        this.stopFollowing = undefined;
      }
    };
  }

  /** From the first reader on. What was committed while there was none is taken in at once, but
   *  inside a write transaction, where the first of the checks after it does. */
  private startFollowing() {
    if (!this.follow || this.stopFollowing) {
      return;
    }
    this.stopFollowing = this.follow();
    if (this.depth === 0) {
      this.checkExternal();
    }
  }

  /** One `PRAGMA data_version`, which moves only when another connection has committed. False where
   *  it cannot be known now. It does not wait for another process's commit: nothing of the app's stands
   *  still for a look. */
  private checkExternal(): boolean {
    if (this.isSmallShared) this.raw.exec("PRAGMA busy_timeout = 0");
    try {
      const v = this.version();
      if (process.env.KIT_DEBUG_DB) {
        console.error("[live-query] check", v, this.dataVersion);
      }
      if (v !== this.dataVersion) {
        this.stats.external++;
        this.publish(true);
      }
      return true;
    } catch (error) {
      if (!this.isSmallShared || sqliteCode(error) !== 5) throw error;
      return false;
    } finally {
      if (this.isSmallShared) this.raw.exec(`PRAGMA busy_timeout = ${SHARED_WAIT_MS}`);
    }
  }
}

/** The spare room of an app's ordinary databases. */
const SPARE = 1024 * 1024;
/** The disk's free space below which the room is not made again: it would be taken from what another
 *  program has just freed, to be given straight back. */
const SPARE_NEEDS_FREE = 16 * SPARE;
/** How long after a try to make the room again the next one is made. */
const SPARE_AGAIN_MS = 60_000;

interface Spare {
  /** Removes the file; true where it was there to remove. */
  release(): boolean;
  /** Makes the file again where it was removed and the disk has room. */
  keep(): void;
}

/** 1 MiB for the databases in an app's `data`, one file for the app, in the folder that no snapshot
 *  takes (`appFolders().reserved`): in `data` a snapshot would hold on to what is removed, and removing
 *  it would free nothing. None for any other database, or where the system gives no such folder. It is
 *  no promise: what is freed goes to whoever writes first. */
function spareRoom(path: string): Spare | undefined {
  const { data, reserved } = appFolders();
  if (reserved === undefined || data === undefined || !path.startsWith(`${data}/`)) return undefined;
  const { rmSync, statfsSync, statSync, writeFileSync } = process.getBuiltinModule("node:fs");
  const file = `${reserved}/spare`;
  let isThere = statSync(file, { throwIfNoEntry: false })?.size === SPARE;
  let triedAt = -SPARE_AGAIN_MS;
  const spare: Spare = {
    release() {
      if (!isThere) return false;
      isThere = false;
      triedAt = performance.now();
      try {
        rmSync(file);
      } catch (error) {
        // Gone already: another of the app's databases or processes gave it up, and the room it
        // freed may still be there. A file that cannot be removed frees nothing.
        return (error as { code?: string }).code === "ENOENT";
      }
      return true;
    },
    keep() {
      if (isThere || performance.now() - triedAt < SPARE_AGAIN_MS) return;
      triedAt = performance.now();
      try {
        const { bavail, bsize } = statfsSync(reserved);
        if (bavail * bsize < SPARE_NEEDS_FREE) return;
        writeFileSync(file, new Uint8Array(SPARE));
        isThere = true;
      } catch (error) {
        console.error(`[live-query] ${file} could not be made:`, error);
      }
    },
  };
  spare.keep();
  return spare;
}

/** Sets the room of the database at `path` aside, once: zeros written through the file and the log,
 *  and given back to the database as free pages. Both files keep their size from then on. Two
 *  connections may be at it at once: the zeros are written by one of them, under the write lock. */
function setAside(db: SyncDb, path: string) {
  const { statSync } = process.getBuiltinModule("node:fs");
  const size = (file: string) => statSync(file, { throwIfNoEntry: false })?.size ?? 0;
  // The pages as committed, in the file or still in the log alone.
  const isWritten = () => db.get<{ n: number }>("SELECT page_count * page_size AS n FROM pragma_page_count(), pragma_page_size()")!.n >= ROOM && size(`${path}-wal`) >= ROOM;
  db.exec(`PRAGMA wal_autocheckpoint = ${LOG_PAGES}`);
  if (!isWritten()) {
    db.exec("BEGIN IMMEDIATE");
    try {
      // Another may have written them while this one waited for the lock.
      if (!isWritten()) {
        // One that was left goes first: its pages take this one, and the file grows no second time.
        db.exec("DROP TABLE IF EXISTS kit_room");
        db.exec("CREATE TABLE kit_room(b BLOB)");
        db.run("INSERT INTO kit_room VALUES (zeroblob(?))", [ROOM]);
      }
      db.exec("COMMIT");
    } catch (error) {
      try {
        db.exec("ROLLBACK");
      } catch {
        // SQLite ended the transaction itself: the error to report is the first one.
      }
      throw error;
    }
  }
  // Into the file itself, where a full disk fails this and not a write of the app's later.
  if (size(path) < ROOM) {
    db.get("PRAGMA wal_checkpoint(FULL)");
  }
  // Also what a start left that ended while it was at this.
  db.exec("DROP TABLE IF EXISTS kit_room");
}

/** Whether no file can be made in `folder` for want of room. */
function isFullOfFiles(folder: string) {
  const { rmSync, writeFileSync } = process.getBuiltinModule("node:fs");
  const probe = `${folder}/.kit-room-${process.pid}-${Math.floor(performance.now())}`;
  try {
    writeFileSync(probe, "", { flag: "wx" });
  } catch (error) {
    const { code, errno } = error as { code?: string; errno?: number };
    // Node has no name for a quota's refusal: only its number.
    return code === "ENOSPC" || errno === -process.getBuiltinModule("node:os").constants.errno.EDQUOT;
  }
  rmSync(probe, { force: true });
  return false;
}

/** Begins a write transaction with no more than `LOG_PAGES` pages in the log, so that the log stays in
 *  the room set aside for it, however many connections write. SQLite starts a log over only between two
 *  writes, and with two connections writing that moment does not come by itself.
 *
 *  The sum: the log's room is `ROOM`, 127 pages and more. The length is asked while this connection holds
 *  the writer's lock, so no other adds a page between the answer and this write: 64 pages at most, and
 *  the transaction's own, up to 63 (250 KB), stay inside. Where the log cannot be started over within
 *  `RESTART_WAIT_MS` (a reading held open, or another that does not stop writing), the write is made
 *  all the same, and takes what room is left. So too where asking or starting over throws: the write says
 *  itself whether it goes. */
function beginWithinRoom(db: SyncDb, asker: SyncDb): () => void {
  const version = () => db.get<{ data_version: number }>("PRAGMA data_version")!.data_version;
  const pause = new Int32Array(new SharedArrayBuffer(4));
  return () => {
    const began = performance.now();
    // What `version` was when the log was last told to start over.
    let restartedAt: number | undefined;
    for (;;) {
      db.exec("BEGIN IMMEDIATE");
      // NOOP is SQLite 3.51's. An older one takes the word for PASSIVE, which answers the same, but -1
      // while another is writing the log into the file: not known, which is not "short".
      let log: number;
      try {
        ({ log } = asker.get<{ log: number }>("PRAGMA wal_checkpoint(NOOP)")!);
      } catch {
        return;
      }
      const left = RESTART_WAIT_MS - (performance.now() - began);
      // A log that was told to start over, with no commit since, starts over at this write.
      if ((log >= 0 && log <= LOG_PAGES) || restartedAt === version() || left <= 0) {
        return;
      }
      db.exec("ROLLBACK");
      const before = version();
      db.exec(`PRAGMA busy_timeout = ${Math.ceil(left)}`);
      let busy = 0;
      try {
        ({ busy } = db.get<{ busy: number }>("PRAGMA wal_checkpoint(RESTART)")!);
      } catch {
        // The write is made as after a restart that went well.
      } finally {
        // Left short, every later write would give up on another's early.
        db.exec(`PRAGMA busy_timeout = ${WRITERS_WAIT_MS}`);
      }
      restartedAt = busy ? undefined : before;
      if (busy) {
        // Another is writing the log into the file, or reading: SQLite does not wait for the former.
        Atomics.wait(pause, 0, 0, 1);
      }
    }
  };
}

/** The database grows no further than its file. A page past it would be taken into the log but not into
 *  the file on a full disk, and the log, which starts over only once all of it is in the file, would then
 *  grow to its end: every write would fail, a window's new place too. */
function keepWithin(db: SyncDb, path: string) {
  const { statSync } = process.getBuiltinModule("node:fs");
  const { page_size } = db.get<{ page_size: number }>("PRAGMA page_size")!;
  db.exec(`PRAGMA max_page_count = ${Math.floor(statSync(path).size / page_size)}`);
}

/** When to check after a write to the log: 5, 50 and 250 ms, 1 and 4 s after it, each as the time from
 *  the check before. A commit can be read only some time after its last write to the log: at once as a
 *  rule, after the disk's sync for a writer that asks for one (`synchronous = FULL`). */
const CHECKS_AFTER = [5, 45, 200, 750, 3000];
/** The checks up to here are never put off, so that a writer that does not stop is still followed,
 *  a few checks in each quarter of a second. */
const LAST_SOON = 2;
/** How often to check where the log cannot be watched (the system's limit of watches, say). */
const CHECK_EVERY = 1000;
/** How long after a read that another process's commit shut out the queries are run again. */
const PUBLISH_AGAIN_MS = 50;

/** Calls `check` after each write to `file`, which a commit writes to: a database's log, or the database
 *  itself under a rollback journal. So the commits of any connection are seen while it stays open.
 *  Nothing runs while nothing is written. A log is there while a connection to the database is open,
 *  ours: the last one to close deletes it. A check that answers false is made again. */
function followCommits(file: string, check: () => boolean): () => void {
  let step = 0;
  let hasNewWrite = false;
  let timer: ReturnType<typeof setTimeout> | undefined;
  let stopWatch: (() => void) | undefined;
  const checkAt = (next: number) => {
    step = next;
    timer = setTimeout(() => {
      timer = undefined;
      if (step === LAST_SOON && hasNewWrite) {
        checkAt(0);
      } else if (step + 1 < CHECKS_AFTER.length) {
        checkAt(step + 1);
      }
      hasNewWrite = false;
      // Not known while another process commits: asked again, after the last of the checks as long after.
      if (!check() && timer === undefined) checkAt(step);
    }, CHECKS_AFTER[next]);
  };
  const onWrite = () => {
    hasNewWrite = true;
    if (timer === undefined || step > LAST_SOON) {
      clearTimeout(timer);
      checkAt(0);
    }
  };
  const poll = (error: unknown) => {
    console.error(`[live-query] ${file} cannot be watched: checked every ${CHECK_EVERY / 1000} s instead:`, error);
    clearTimeout(timer);
    stopWatch?.();
    const every = setInterval(check, CHECK_EVERY);
    stopWatch = () => clearInterval(every);
  };
  try {
    stopWatch = watchFile(file, onWrite, poll);
    // A write before the watch has begun.
    onWrite();
  } catch (error) {
    poll(error);
  }
  return () => {
    clearTimeout(timer);
    stopWatch?.();
  };
}

/** Tells `readers` of a change, as `LiveDb` tells those of a query: each is called, and one that throws is
 *  written to standard error once and does not reach the caller, whose change stands whatever its readers
 *  do. For an app that keeps readers of its own, of a change that no query shows. One error does go to the
 *  caller, and the readers after it are not told: the one that ends a round without end (`transaction`). */
export function tellReaders(readers: Iterable<() => void>) {
  for (const reader of readers) {
    try {
      reader();
    } catch (error) {
      if (isEndless(error)) {
        throw error;
      }
      console.error("[live-query] a reader threw when told of a change:", error);
    }
  }
}

/** Whether an exception ends a round of writes that has no other end: a component that writes each time
 *  it is drawn (React's error, and the same in its production build), or readers that write when they
 *  are told. It is the writer's own mistake and goes to the writer: kept from it, the round would go on
 *  and the app would hang. */
function isEndless(error: unknown) {
  return error instanceof Error && /^Maximum (update depth|call stack size) exceeded|^Minified React error #185;/.test(error.message);
}

/** An exception that came after a rollback, where the transaction's own error is the one thrown. */
function report(error: unknown) {
  console.error("[live-query] after a rollback:", error);
}

function shallowEqual(a: any, b: any) {
  if (a === b) {
    return true;
  }
  const ka = Object.keys(a);
  if (ka.length !== Object.keys(b).length) {
    return false;
  }
  for (const k of ka) {
    if (a[k] !== b[k]) {
      return false;
    }
  }
  return true;
}

let current: LiveDb | undefined;
let isKept = false;
/** Says which database `useLiveQuery` reads. With `isForGood` it is the process's one database: the
 *  call is refused where one was set before, and no other is taken after. */
export function setDb(db: LiveDb, options?: { readonly isForGood?: boolean }) {
  if (isKept || (options?.isForGood && current)) {
    throw new Error("setDb(): this process has its database, and takes no other");
  }
  isKept = options?.isForGood === true;
  current = db;
}
export function getDb(): LiveDb {
  if (!current) {
    throw new Error("setDb() was not called");
  }
  return current;
}

/** Rows of a live query. Re-renders only when its result changed; unchanged rows keep identity.
 *  Throws to its component what the query threw, when it first ran or re-ran after a write. */
export function useLiveQuery<R = any>(sql: string, params: Param[], tables: string[]): R[] {
  const db = getDb();
  const entry = db.entry(sql, params, tables);
  const subscribe = useCallback((cb: () => void) => db.subscribe(entry, cb), [db, entry]);
  const snap = useCallback(() => db.current(entry) as R[], [db, entry]);
  return useSyncExternalStore(subscribe, snap);
}
