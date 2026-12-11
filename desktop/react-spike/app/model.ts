// Domain writes: plain functions over the write wrapper. Event handlers call these.
import { from } from "../src/db/schema.ts";
import { getDb, useLiveQuery } from "../src/db/live.ts";
import { tasks, uiState } from "./schema.ts";

export function addTask(title: string) {
  const db = getDb();
  db.transaction(() => {
    const last = db.read(from(tasks).orderBy("position", "desc").limit(1).build())[0];
    db.insert(tasks, { title, done: false, position: (last?.position ?? 0) + 1, created_at: new Date() });
  });
}
export function toggleTask(id: number, done: boolean) {
  getDb().update(tasks, id, { done });
}
export function renameTask(id: number, title: string) {
  getDb().update(tasks, id, { title });
}
export function deleteTask(id: number) {
  getDb().delete(tasks, id);
}

export function setUi(key: string, value: unknown) {
  getDb().upsert(uiState, { key, value });
}
/** Read one UI-state value live; `fallback` until it has been written. */
export function useUi<T>(key: string, fallback: T): T {
  const rows = useLiveQuery(from(uiState).where("key", "=", key).build());
  return rows.length ? (rows[0].value as T) : fallback;
}
