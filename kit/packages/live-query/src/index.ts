// Live queries on SQLite in the app's own JavaScript thread (specs/10-reactive-data.md), after
// the earlier React proof's src/db/live.ts.
// - A query is keyed by SQL, parameters and the tables it reads; equal queries share one result.
// - Every write goes through `run` or `transaction`, which record the tables touched and re-run
//   the queries that read them, once, after commit.
// - Rows with an `id` keep their identity while unchanged, so `memo` rows skip re-rendering and
//   only the changed row's component runs.
// - Writes from other processes: a watch on the database's folder wakes a check of
//   `PRAGMA data_version`; when it moved, every live query re-runs (identity still kept).
import { useCallback, useSyncExternalStore } from "react";
import { openSqlite, watchPath, type Param, type SyncDb } from "@rouge-kit/react/platform";
import { dirname, basename } from "node:path";

interface Entry {
  sql: string;
  params: Param[];
  tables: string[];
  result: any[];
  listeners: Set<() => void>;
}

export class LiveDb {
  private entries = new Map<string, Entry>();
  private rows = new Map<string, object>();
  private pending = new Set<string>();
  private depth = 0;
  private dataVersion = 0;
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

  private exec(e: Entry, prev: any[] | undefined): any[] {
    this.stats.queryRuns++;
    const raws = this.raw.all(e.sql, e.params);
    const t = e.tables[0];
    let same = prev !== undefined && prev.length === raws.length;
    const out = new Array(raws.length);
    for (let i = 0; i < raws.length; i++) {
      let row: any = raws[i];
      if (row && row.id != null) {
        const k = `${t}:${row.id}`;
        const old = this.rows.get(k);
        if (old && shallowEqual(old, row)) { row = old; this.stats.rowsKept++; }
        else { this.rows.set(k, row); this.stats.rowsReplaced++; }
      } else if (prev && i < prev.length && shallowEqual(prev[i], row)) row = prev[i];
      out[i] = row;
      if (same && prev![i] !== row) same = false;
    }
    return same ? prev! : out;
  }

  entry(sql: string, params: Param[], tables: string[]): Entry {
    const key = sql + "\u0000" + JSON.stringify(params);
    let e = this.entries.get(key);
    if (!e) {
      e = { sql, params, tables, result: [], listeners: new Set() };
      e.result = this.exec(e, undefined);
      this.entries.set(key, e);
    }
    return e;
  }

  subscribe(e: Entry, cb: () => void) {
    e.listeners.add(cb);
    return () => {
      e.listeners.delete(cb);
      if (e.listeners.size === 0) queueMicrotask(() => { if (e.listeners.size === 0) this.entries.delete(e.sql + "\u0000" + JSON.stringify(e.params)); });
    };
  }

  /** The one write path. `tables` are those the statement changes. */
  run(sql: string, params: Param[], tables: string[]) {
    const r = this.raw.run(sql, params);
    if (r.changes > 0) for (const t of tables) this.pending.add(t);
    if (this.depth === 0) this.publish();
    return r;
  }

  get<T>(sql: string, params: Param[] = []) {
    return this.raw.get<T>(sql, params);
  }

  transaction<T>(fn: () => T): T {
    if (this.depth++ > 0) { try { return fn(); } finally { this.depth--; } }
    this.raw.exec("BEGIN IMMEDIATE");
    try {
      const v = fn();
      this.raw.exec("COMMIT");
      this.depth = 0;
      this.publish();
      return v;
    } catch (e) {
      this.raw.exec("ROLLBACK");
      this.depth = 0;
      this.pending.clear();
      throw e;
    }
  }

  private publish(all = false) {
    if (!all && this.pending.size === 0) return;
    const changed = this.pending;
    this.pending = new Set();
    this.stats.publishes++;
    const notify: Entry[] = [];
    for (const e of this.entries.values()) {
      if (!all && !e.tables.some((t) => changed.has(t))) continue;
      const next = this.exec(e, e.result);
      if (next !== e.result) { e.result = next; notify.push(e); }
    }
    this.dataVersion = this.version();
    for (const e of notify) for (const l of e.listeners) l();
  }

  /** Watches for writes by other processes. `path` is the database file. */
  watchExternal(path: string) {
    const name = basename(path);
    let scheduled = false;
    const debug = !!process.env.KIT_DEBUG_DB;
    const check = () => {
      const v = this.version();
      if (debug) console.error("[live-query] check", v, this.dataVersion);
      if (v !== this.dataVersion) { this.stats.external++; this.publish(true); }
    };
    // A writer's first file event comes when it opens the database, before it commits, and the
    // commit's own event can be coalesced with it; so check a few times after an event. Each
    // check is one `PRAGMA data_version`, which moves only when another connection committed.
    return watchPath(dirname(path), (f) => {
      if (!f.startsWith(name) || scheduled) return;
      scheduled = true;
      setTimeout(check, 5);
      setTimeout(check, 50);
      setTimeout(() => { scheduled = false; check(); }, 250);
    });
  }
}

function shallowEqual(a: any, b: any) {
  if (a === b) return true;
  const ka = Object.keys(a);
  if (ka.length !== Object.keys(b).length) return false;
  for (const k of ka) if (a[k] !== b[k]) return false;
  return true;
}

let current: LiveDb | undefined;
export function setDb(db: LiveDb) { current = db; }
export function getDb(): LiveDb {
  if (!current) throw new Error("setDb() was not called");
  return current;
}

/** Rows of a live query. Re-renders only when its result changed; unchanged rows keep identity. */
export function useLiveQuery<R = any>(sql: string, params: Param[], tables: string[]): R[] {
  const db = getDb();
  const key = sql + JSON.stringify(params);
  const entry = db.entry(sql, params, tables);
  const subscribe = useCallback((cb: () => void) => db.subscribe(entry, cb), [db, key]);
  const snap = useCallback(() => entry.result as R[], [entry]);
  return useSyncExternalStore(subscribe, snap);
}
