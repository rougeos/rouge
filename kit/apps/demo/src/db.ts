// Schema, seed data and the app's writes. Every write goes through LiveDb.run, so live queries
// that read the touched table re-run once after the write.
import { getDb, type LiveDb } from "@rouge-kit/live-query";

export function migrate(db: LiveDb) {
  db.raw.exec(`
    CREATE TABLE IF NOT EXISTS tasks (id INTEGER PRIMARY KEY, title TEXT NOT NULL, notes TEXT NOT NULL DEFAULT '', done INTEGER NOT NULL DEFAULT 0);
    CREATE TABLE IF NOT EXISTS items (id INTEGER PRIMARY KEY, label TEXT NOT NULL, value INTEGER NOT NULL);
    CREATE TABLE IF NOT EXISTS bench (id INTEGER PRIMARY KEY, label TEXT NOT NULL, value INTEGER NOT NULL);
  `);
  const n = (t: string) => (db.get<{ n: number }>(`SELECT count(*) AS n FROM ${t}`) as any).n as number;
  db.transaction(() => {
    if (n("tasks") === 0) {
      ["Write the view in TSX", "Compile the classes", "Run it on Rune", "Measure it", "Write it up"].forEach((t, i) =>
        db.run("INSERT INTO tasks (title, done) VALUES (?, ?)", [t, i < 2 ? 1 : 0], ["tasks"]));
    }
    if (n("items") === 0) for (let i = 1; i <= 10000; i++) db.run("INSERT INTO items (id, label, value) VALUES (?, ?, ?)", [i, `Item ${i}`, (i * 7919) % 1000], ["items"]);
    if (n("bench") === 0) for (let i = 1; i <= 1000; i++) db.run("INSERT INTO bench (id, label, value) VALUES (?, ?, ?)", [i, `Row ${i}`, 0], ["bench"]);
  });
}

export type Task = { id: number; title: string; notes: string; done: number };

export const addTask = (title: string) => getDb().run("INSERT INTO tasks (title) VALUES (?)", [title], ["tasks"]);
export const toggleTask = (t: Task) => getDb().run("UPDATE tasks SET done = ? WHERE id = ?", [t.done ? 0 : 1, t.id], ["tasks"]);
export const saveTask = (id: number, title: string, notes: string) => getDb().run("UPDATE tasks SET title = ?, notes = ? WHERE id = ?", [title, notes, id], ["tasks"]);
export const deleteTask = (id: number) => getDb().run("DELETE FROM tasks WHERE id = ?", [id], ["tasks"]);
export const bumpItem = (id: number) => getDb().run("UPDATE items SET value = value + 1 WHERE id = ?", [id], ["items"]);
export const bumpBench = (id: number) => getDb().run("UPDATE bench SET value = value + 1 WHERE id = ?", [id], ["bench"]);
