// Live queries over one synchronous in-process SQLite connection.
// - Every write goes through `Db`'s wrapper, which records the tables it touched and publishes
//   them once after commit (nothing on rollback, nothing when no row changed).
// - A query is identified by SQL + params + tables; equal queries share one result.
// - On publish, every mounted query that depends on a changed table re-runs, all inside one
//   read transaction. Rows are kept in a shared map keyed by table:pk; a re-read row that is
//   deeply equal keeps its identity, and a list whose rows all kept identity keeps its own.
import { useCallback, useSyncExternalStore } from "react";
import type { Param, SyncDb } from "./sqlite.ts";
import { type AnyTable, type Columns, type Query, type RowOf, type Table, toDb } from "./schema.ts";

interface Entry {
  query: Query<any>;
  result: any[];
  listeners: Set<() => void>;
}

export class Db {
  private entries = new Map<string, Entry>();
  private rows = new Map<string, object>();
  private txDepth = 0;
  private pending = new Set<string>();
  /** Counters for the demo and measurements. */
  stats = { publishes: 0, queryRuns: 0, rowsKept: 0, rowsReplaced: 0 };

  constructor(
    readonly raw: SyncDb,
    private tables: AnyTable[],
  ) {}

  migrate() {
    for (const t of this.tables) this.raw.exec(t.createSql);
  }

  // ------------------------------------------------------------------ reads

  private run<R>(q: Query<R>, prev: R[] | undefined): R[] {
    this.stats.queryRuns++;
    const raws = this.raw.all(q.sql, q.params);
    let same = prev !== undefined && prev.length === raws.length;
    const out: R[] = new Array(raws.length);
    for (let i = 0; i < raws.length; i++) {
      const fresh = q.map(raws[i]) as any;
      let row = fresh;
      if (q.table) {
        const key = `${q.table.name}:${fresh[q.table.primaryKey]}`;
        const old = this.rows.get(key);
        if (old && deepEqual(old, fresh)) {
          row = old;
          this.stats.rowsKept++;
        } else {
          this.rows.set(key, fresh);
          this.stats.rowsReplaced++;
        }
      } else if (prev && i < prev.length && deepEqual(prev[i], fresh)) {
        row = prev[i];
      }
      out[i] = row;
      if (same && prev![i] !== row) same = false;
    }
    return same ? prev! : out;
  }

  subscribe(q: Query<any>, cb: () => void): () => void {
    const entry = this.entry(q);
    entry.listeners.add(cb);
    return () => {
      entry.listeners.delete(cb);
      if (entry.listeners.size === 0) {
        // Drop on the next tick so a re-subscribe in the same commit keeps the result.
        queueMicrotask(() => {
          if (entry.listeners.size === 0) this.entries.delete(q.key);
        });
      }
    };
  }

  snapshot<R>(q: Query<R>): R[] {
    return this.entry(q).result;
  }

  private entry(q: Query<any>): Entry {
    let e = this.entries.get(q.key);
    if (!e) {
      e = { query: q, result: this.run(q, undefined), listeners: new Set() };
      this.entries.set(q.key, e);
    }
    return e;
  }

  /** Non-live read, for writes that need current data. */
  read<R>(q: Query<R>): R[] {
    return this.raw.all(q.sql, q.params).map((r) => q.map(r));
  }

  // ------------------------------------------------------------------ writes

  private touched(table: AnyTable, changes: number, isDelete = false) {
    if (changes === 0) return;
    this.pending.add(table.name);
    if (isDelete) for (const t of table.cascadesTo) this.pending.add(t);
    if (this.txDepth === 0) this.publish();
  }

  insert<C extends Columns>(t: Table<string, C>, row: Partial<RowOf<C>>): number {
    const v = toDb(t, row);
    const cols = Object.keys(v);
    const r = this.raw.run(
      `INSERT INTO "${t.name}" (${cols.map((c) => `"${c}"`).join(",")}) VALUES (${cols.map(() => "?").join(",")})`,
      Object.values(v),
    );
    this.touched(t, r.changes);
    const id = this.raw.all<{ id: number }>("SELECT last_insert_rowid() AS id")[0].id;
    return Number(id);
  }

  upsert<C extends Columns>(t: Table<string, C>, row: Partial<RowOf<C>>) {
    const v = toDb(t, row);
    const cols = Object.keys(v);
    const updates = cols.filter((c) => c !== t.primaryKey).map((c) => `"${c}"=excluded."${c}"`);
    const r = this.raw.run(
      `INSERT INTO "${t.name}" (${cols.map((c) => `"${c}"`).join(",")}) VALUES (${cols.map(() => "?").join(",")})` +
        ` ON CONFLICT("${t.primaryKey}") DO UPDATE SET ${updates.join(",")}` +
        // Skip no-op upserts so they publish nothing.
        ` WHERE ${cols
          .filter((c) => c !== t.primaryKey)
          .map((c) => `"${t.name}"."${c}" IS NOT excluded."${c}"`)
          .join(" OR ") || "0"}`,
      Object.values(v),
    );
    this.touched(t, r.changes);
  }

  update<C extends Columns>(t: Table<string, C>, pk: Param, patch: Partial<RowOf<C>>) {
    const v = toDb(t, patch);
    const cols = Object.keys(v);
    if (!cols.length) return;
    const r = this.raw.run(
      `UPDATE "${t.name}" SET ${cols.map((c) => `"${c}"=?`).join(",")} WHERE "${t.primaryKey}"=? AND (${cols
        .map((c) => `"${c}" IS NOT ?`)
        .join(" OR ")})`,
      [...Object.values(v), pk, ...Object.values(v)],
    );
    this.touched(t, r.changes);
  }

  delete(t: AnyTable, pk: Param) {
    const r = this.raw.run(`DELETE FROM "${t.name}" WHERE "${t.primaryKey}"=?`, [pk]);
    this.touched(t, r.changes, true);
  }

  transaction<T>(fn: () => T): T {
    if (this.txDepth > 0) {
      this.txDepth++;
      try {
        return fn();
      } finally {
        this.txDepth--;
      }
    }
    this.raw.exec("BEGIN IMMEDIATE");
    this.txDepth = 1;
    try {
      const out = fn();
      this.raw.exec("COMMIT");
      this.txDepth = 0;
      this.publish();
      return out;
    } catch (e) {
      this.raw.exec("ROLLBACK");
      this.txDepth = 0;
      this.pending.clear();
      throw e;
    }
  }

  // ------------------------------------------------------------------ publish

  private publish() {
    if (this.pending.size === 0) return;
    const changed = this.pending;
    this.pending = new Set();
    this.stats.publishes++;
    const notify: Entry[] = [];
    this.raw.exec("BEGIN"); // one read transaction for all re-runs
    try {
      for (const e of this.entries.values()) {
        if (!e.query.tables.some((t) => changed.has(t))) continue;
        const next = this.run(e.query, e.result);
        if (next !== e.result) {
          e.result = next;
          notify.push(e);
        }
      }
    } finally {
      this.raw.exec("COMMIT");
    }
    for (const e of notify) for (const l of e.listeners) l();
  }
}

function deepEqual(a: any, b: any): boolean {
  if (a === b) return true;
  if (a instanceof Date && b instanceof Date) return a.getTime() === b.getTime();
  if (typeof a !== "object" || typeof b !== "object" || a === null || b === null) return false;
  if (Array.isArray(a) !== Array.isArray(b)) return false;
  const ka = Object.keys(a);
  if (ka.length !== Object.keys(b).length) return false;
  for (const k of ka) if (!deepEqual(a[k], b[k])) return false;
  return true;
}

// ---------------------------------------------------------------------- React binding

let current: Db | undefined;
export function setDb(db: Db) {
  current = db;
}
export function getDb(): Db {
  if (!current) throw new Error("setDb() not called");
  return current;
}

const EMPTY: never[] = [];

/** Subscribe to a live query. Passing null creates no subscription. */
export function useLiveQuery<R>(q: Query<R> | null | undefined): R[] {
  const db = getDb();
  const key = q?.key;
  // The query object may be rebuilt every render; its key is what identifies it.
  const subscribe = useCallback((cb: () => void) => (q ? db.subscribe(q, cb) : () => {}), [db, key]);
  const getSnapshot = useCallback(() => (q ? db.snapshot(q) : (EMPTY as R[])), [db, key]);
  return useSyncExternalStore(subscribe, getSnapshot);
}
