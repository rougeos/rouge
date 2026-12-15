// Live queries for Solid on live-query's LiveDb (same SQL, same write path, same re-run rules).
// The result is a store reconciled by `id`: an unchanged row keeps its proxy, a changed row has
// only its changed fields set, so a <For> keeps its row components and only the bindings that
// read a changed field run. This is the idiomatic Solid way to take in external data.
import { createComputed, onCleanup } from "solid-js";
import { createStore, reconcile } from "solid-js/store";
import { getDb } from "live-query";
import type { Param } from "rune-react/platform";

export function liveQuery<R extends object>(sql: string | (() => string), params: Param[], tables: string[]): R[] {
  const db = getDb();
  const [rows, setRows] = createStore<R[]>([]);
  createComputed(() => {
    const e = db.entry(typeof sql === "function" ? sql() : sql, params, tables);
    const pull = () => setRows(reconcile(e.result as R[], { key: "id", merge: true }));
    pull();
    onCleanup(db.subscribe(e, pull));
  });
  return rows;
}
