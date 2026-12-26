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
// - A query run inside a write transaction reads what the transaction wrote so far. When that is
//   undone (the transaction, or the savepoint it was run in, fails), it is run again at once, so
//   its next read is what SQLite holds, and its readers are told when the transaction ends (T509).
import { useCallback, useSyncExternalStore } from "react";
import { openSqlite, watchFile, type OpenOptions, type Param, type SyncDb } from "@rouge-kit/react/platform";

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
  /** Starts following the commits of other connections (`watchExternal`), and what stops it. */
  private follow: (() => () => void) | undefined;
  private stopFollowing: (() => void) | undefined;
  stats = { publishes: 0, queryRuns: 0, rowsKept: 0, rowsReplaced: 0, external: 0 };

  constructor(readonly raw: SyncDb) {
    this.dataVersion = this.version();
  }

  /** Opens the database file `path` for this process alone, on any number of connections; with
   *  `isShared`, also for others. Nothing else in the process may open the file, not even to copy it:
   *  as it closes it, the system takes the lock away that keeps other processes out. */
  static async open(path: string, options?: OpenOptions) {
    return new LiveDb(await openSqlite(path, options));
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
        this.tell(notify);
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

  private tell(entries: Iterable<Entry>) {
    for (const e of entries) {
      tellReaders(e.listeners);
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
    for (const t of changed) {
      this.written.set(t, this.revision);
    }
    const notify = new Set<Entry>();
    // One read transaction: a commit by another process cannot land between two queries. It is not
    // guarded, so if it could not begin or end, a saved write would throw: with a rollback journal
    // another connection's lock does that, but every database the framework opens is in WAL.
    this.raw.exec("BEGIN");
    try {
      // Read first: a commit by another process after it moves it again, and is published then. One
      // that came before this write and was not checked for yet is published with it: only commits by
      // other connections move the version (T1699).
      const version = this.version();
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
    const follow = () => followCommits(`${path}-wal`, () => this.checkExternal());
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

  /** One `PRAGMA data_version`, which moves only when another connection has committed. */
  private checkExternal() {
    const v = this.version();
    if (process.env.KIT_DEBUG_DB) {
      console.error("[live-query] check", v, this.dataVersion);
    }
    if (v !== this.dataVersion) {
      this.stats.external++;
      this.publish(true);
    }
  }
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

/** Calls `check` after each write to the log of a database, the file `wal`: the commits of any
 *  connection, seen while it stays open. Nothing runs while nothing is written. The log is there while
 *  a connection to the database is open, ours: the last one to close deletes it. */
function followCommits(wal: string, check: () => void): () => void {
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
      check();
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
    console.error(`[live-query] ${wal} cannot be watched: checked every ${CHECK_EVERY / 1000} s instead:`, error);
    clearTimeout(timer);
    stopWatch?.();
    const every = setInterval(check, CHECK_EVERY);
    stopWatch = () => clearInterval(every);
  };
  try {
    stopWatch = watchFile(wal, onWrite, poll);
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
