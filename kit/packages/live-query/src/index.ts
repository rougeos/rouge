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
// - Writes from other processes: a watch on the database's folder wakes a check of
//   `PRAGMA data_version`; when it moved, every live query re-runs (identity still kept).
// - A render makes an entry before it subscribes. An entry nobody subscribed to is dropped in a
//   microtask; a subscription that comes after that takes the entry now under its key, or puts
//   its own back, re-run if a write to its tables came after its run (T396).
// - A query that fails when it re-runs after a write keeps its last result and gives its error
//   to its own readers (`current`, and so `useLiveQuery`); the write and the other readers are
//   not affected (T394).
// - A query run inside a write transaction reads what the transaction wrote so far. When that is
//   undone (the transaction, or the savepoint it was run in, fails), it is run again at once, so
//   its next read is what SQLite holds, and its readers are told when the transaction ends (T509).
import { useCallback, useSyncExternalStore } from "react";
import { openSqlite, watchPath, type Param, type SyncDb } from "@rouge-kit/react/platform";
import { dirname, basename } from "node:path";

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
  stats = { publishes: 0, queryRuns: 0, rowsKept: 0, rowsReplaced: 0, external: 0 };

  constructor(readonly raw: SyncDb) {
    this.dataVersion = this.version();
  }

  static async open(path: string) {
    return new LiveDb(await openSqlite(path));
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
    });
  }

  /** The one write path. `tables` are those the statement changes. */
  run(sql: string, params: Param[], tables: string[]) {
    const r = this.raw.run(sql, params);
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
   *  returned whatever the queries do when they re-run. A transaction inside another is a
   *  savepoint of it: if it throws, its own writes are undone and the error goes on to the
   *  outer one, which may catch it and commit the rest. */
  transaction<T>(fn: () => T): T {
    if (this.depth > 0) {
      return this.savepoint(fn);
    }
    this.raw.exec("BEGIN IMMEDIATE");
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
        this.tell(notify, true);
      } catch (late) {
        report(late);
      } finally {
        this.tentative.clear();
      }
      throw error;
    } finally {
      this.depth = 0;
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

  /** Calls the readers of `entries`. A reader that throws stops the rest and throws to the
   *  writer, as after a commit; or, after a rollback (`isUndo`), the rest are still told and
   *  its exception is reported, so that the writer gets its own error. */
  private tell(entries: Iterable<Entry>, isUndo = false) {
    for (const e of entries) {
      for (const l of e.listeners) {
        if (!isUndo) {
          l();
          continue;
        }
        try {
          l();
        } catch (late) {
          report(late);
        }
      }
    }
  }

  /** Re-runs the queries that read what was written, then tells their readers, and those of
   *  `also`. */
  private publish(isEverything = false, also: Set<Entry> = new Set()) {
    if (!isEverything && this.pending.size === 0) {
      this.tell(also);
      return;
    }
    const changed = this.pending;
    this.pending = new Set();
    this.stats.publishes++;
    this.revision++;
    if (isEverything) {
      this.everything = this.revision;
    }
    for (const t of changed) {
      this.written.set(t, this.revision);
    }
    const notify = new Set<Entry>();
    // One read transaction: a commit by another process cannot land between two queries.
    this.raw.exec("BEGIN");
    try {
      // Read first: a commit by another process after it moves it again, and is published then.
      this.dataVersion = this.version();
      for (const e of this.entries.values()) {
        if ((isEverything || e.tables.some((t) => changed.has(t))) && this.rerun(e)) {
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

  /** Watches for writes by other processes. `path` is the database file. */
  watchExternal(path: string) {
    const name = basename(path);
    let isScheduled = false;
    const isDebug = !!process.env.KIT_DEBUG_DB;
    const check = () => {
      const v = this.version();
      if (isDebug) {
        console.error("[live-query] check", v, this.dataVersion);
      }
      if (v !== this.dataVersion) {
        this.stats.external++;
        this.publish(true);
      }
    };
    // A writer's first file event comes when it opens the database, before it commits, and the
    // commit's own event can be coalesced with it; so check a few times after an event. Each
    // check is one `PRAGMA data_version`, which moves only when another connection committed.
    return watchPath(dirname(path), (f) => {
      if (!f.startsWith(name) || isScheduled) {
        return;
      }
      isScheduled = true;
      setTimeout(check, 5);
      setTimeout(check, 50);
      setTimeout(() => {
        isScheduled = false;
        check();
      }, 250);
    });
  }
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
export function setDb(db: LiveDb) {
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
