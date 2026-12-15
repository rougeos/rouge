// The reactive-data pattern of specs/10-reactive-data.md on NSH signals:
// - one SQLite connection in process (the `kit-sqlite` nshm), synchronous reads and writes;
// - every write goes through `write` / `transaction`, which publish the tables they touched once,
//   after commit, and only when rows changed;
// - live queries declare their tables; equal queries share one result and one subscription;
// - rows are kept by identity in a map keyed by table and primary key: a re-read row that is equal
//   keeps its object, and a result whose rows all kept theirs keeps its array, so a signal set to
//   it notifies nobody;
// - writes from other processes: `Sql.waitChange()` resolves on a change of the files, and
//   `PRAGMA data_version` tells another connection's commit from ours.
import { cleanup, signal, type Signal } from "nsh";
import { Sql } from "kit-sqlite";

type Row = Record<string, unknown>;

interface Live {
  key: string;
  sql: string;
  params: unknown[];
  tables: string[];
  table: string;
  rows: Signal<Row[]>;
  refs: number;
}

const live = new Map<string, Live>();
const byTable = new Map<string, Set<Live>>();
const rowsById = new Map<string, Row>();
let pending: Set<string> | null = null;
let version = 0;

export const stats = { reruns: 0, publishes: 0, external: 0, rowsMade: 0 };

export function open(path = "") {
  const file = Sql.open(path);
  version = Sql.dataVersion();
  watchOthers();
  return file;
}

function sameRow(a: Row, b: Row) {
  for (const k in b) if (a[k] !== b[k]) return false;
  for (const k in a) if (!(k in b)) return false;
  return true;
}

function run(q: Live): Row[] {
  const fresh = JSON.parse(Sql.query(q.sql, q.params.length ? JSON.stringify(q.params) : "")) as Row[];
  const prev = q.rows ? q.rows() : [];
  let same = prev.length === fresh.length;
  const out = fresh.map((r, i) => {
    const k = `${q.table}:${r.id}`;
    const old = rowsById.get(k);
    if (old && sameRow(old, r)) {
      if (same && prev[i] !== old) same = false;
      return old;
    }
    rowsById.set(k, r);
    same = false;
    return r;
  });
  return same ? prev : out;
}

/** A live query: re-runs when one of `tables` changes; rows keep their identity. Call inside a
 * component: the subscription ends with it. */
export function liveQuery(sql: string, params: unknown[] = [], tables: string[] = []): () => Row[] {
  const table = tables[0] ?? "";
  const key = JSON.stringify([sql, params, tables]);
  let q = live.get(key);
  if (!q) {
    q = { key, sql, params, tables, table, rows: undefined as unknown as Signal<Row[]>, refs: 0 };
    q.rows = signal(run(q));
    live.set(key, q);
    for (const t of tables) {
      if (!byTable.has(t)) byTable.set(t, new Set());
      byTable.get(t)!.add(q);
    }
  }
  q.refs++;
  const held = q;
  cleanup(() => {
    if (--held.refs === 0) {
      live.delete(held.key);
      for (const t of held.tables) byTable.get(t)?.delete(held);
    }
  });
  return held.rows;
}

function publish(tables: Iterable<string>) {
  stats.publishes++;
  const queries = new Set<Live>();
  for (const t of tables) for (const q of byTable.get(t) ?? []) queries.add(q);
  if (!queries.size) return;
  Sql.batch("BEGIN");
  try {
    for (const q of queries) {
      stats.reruns++;
      q.rows.set(run(q));
    }
  } finally {
    Sql.batch("COMMIT");
  }
}

/** One write. `tables`: what it touches (cascades included). Publishes only when rows changed. */
export function write(sql: string, params: unknown[], tables: string[]): number {
  const n = Sql.exec(sql, params.length ? JSON.stringify(params) : "");
  if (n > 0) {
    if (pending) for (const t of tables) pending.add(t);
    else publish(tables);
  }
  return n;
}

/** Writes in one transaction; their tables are published once, after commit. A throw rolls back
 * and publishes nothing. */
export function transaction<T>(fn: () => T): T {
  if (pending) return fn();
  pending = new Set();
  Sql.batch("BEGIN IMMEDIATE");
  try {
    const r = fn();
    Sql.batch("COMMIT");
    const t = pending;
    pending = null;
    if (t.size) publish(t);
    return r;
  } catch (e) {
    Sql.batch("ROLLBACK");
    pending = null;
    throw e;
  }
}

/** Another process committed: re-run every live query (which tables it touched is unknown). */
async function watchOthers() {
  for (;;) {
    await Sql.waitChange();
    const v = Sql.dataVersion();
    if (v !== version) {
      version = v;
      stats.external++;
      publish(byTable.keys());
    }
  }
}
