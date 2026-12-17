// The tasks in an in-memory SQLite database (spec 10): one row per file of a folder, read by the
// interface through live queries, so grouping, sorting, counting and search are queries, and an
// update to files is one transaction and one pass of the interface. Rows keep their id while their
// file exists, so live queries keep the identity of rows that did not change. No JSX and no file
// access: the folder is read in folder.ts; the canvas fills the same tables from its fixture.
import type { LiveDb } from "@rouge-kit/live-query";
import { parseTask, type Status } from "./parse.ts";

export const SCHEMA = `
CREATE TABLE IF NOT EXISTS tasks (
  id INTEGER PRIMARY KEY,
  folder TEXT NOT NULL,
  file TEXT NOT NULL,
  -- null for a task that was read; what is wrong for a file that could not be
  error TEXT,
  raw TEXT,
  tid TEXT, num INTEGER, title TEXT, status TEXT, owner TEXT, area TEXT, created TEXT,
  updated TEXT, updated_at INTEGER, done_at INTEGER, blocked TEXT, parent TEXT, body TEXT,
  -- the list's group (GROUPS) and the time it sorts by, newest first
  grp INTEGER NOT NULL,
  sort_at INTEGER NOT NULL,
  UNIQUE (folder, file)
);`;

/** The list's groups, in order. `waiting`: blocked and owned by the owner (spec 14). */
export const GROUPS = ["broken", "waiting", "in-progress", "queued", "done"] as const;
export type Group = (typeof GROUPS)[number];

/** Whose waiting holds a task in Waiting on You. */
export const OWNER = "the owner";

export interface FileChange {
  file: string;
  /** The file's text, or null when it is gone. */
  text: string | null;
}

export function createSchema(db: LiveDb) {
  db.raw.exec(SCHEMA);
}

const UPSERT = `
INSERT INTO tasks (folder, file, error, raw, tid, num, title, status, owner, area, created, updated, updated_at, done_at, blocked, parent, body, grp, sort_at)
VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
ON CONFLICT (folder, file) DO UPDATE SET error = excluded.error, raw = excluded.raw, tid = excluded.tid, num = excluded.num,
  title = excluded.title, status = excluded.status, owner = excluded.owner, area = excluded.area, created = excluded.created,
  updated = excluded.updated, updated_at = excluded.updated_at, done_at = excluded.done_at, blocked = excluded.blocked,
  parent = excluded.parent, body = excluded.body, grp = excluded.grp, sort_at = excluded.sort_at`;

/** Whether a task waits on the owner, by tools/task's rule: `waiting: the owner`, or (the form
 *  used before that field) blocked with `owner: the owner`; never once done. */
export function isWaiting(status: Status, blocked: string | null, owner: string, waiting: string | null): boolean {
  if (status === "done") return false;
  if (waiting?.trim().toLowerCase() === OWNER) return true;
  return !!blocked && owner.trim().toLowerCase() === OWNER;
}

export function groupOf(status: Status, blocked: string | null, owner: string, waiting: string | null = null): Group {
  return isWaiting(status, blocked, owner, waiting) ? "waiting" : status;
}

/** Applies changes to a folder's files in one transaction: one pass of the interface. */
export function applyChanges(db: LiveDb, folder: string, changes: readonly FileChange[]) {
  if (!changes.length) return;
  db.transaction(() => {
    for (const c of changes) {
      if (c.text == null) {
        db.run("DELETE FROM tasks WHERE folder = ? AND file = ?", [folder, c.file], ["tasks"]);
        continue;
      }
      const p = parseTask(c.file, c.text);
      if (!p.ok) {
        db.run(UPSERT, [folder, c.file, p.error, c.text, null, null, null, null, null, null, null, null, null, null, null, null, null,
          GROUPS.indexOf("broken"), 0], ["tasks"]);
        continue;
      }
      const t = p.task;
      const grp = groupOf(t.status, t.blocked, t.owner, t.waiting);
      db.run(UPSERT, [folder, c.file, null, null, t.id, t.num, t.title, t.status, t.owner, t.area, t.created, t.updated, t.updatedAt,
        t.doneAt, t.blocked, t.parent, t.body, GROUPS.indexOf(grp), grp === "done" ? t.doneAt! : t.updatedAt], ["tasks"]);
    }
  });
}

/** The files a folder has in the database. */
export function filesOf(db: LiveDb, folder: string): string[] {
  return db.raw.all<{ file: string }>("SELECT file FROM tasks WHERE folder = ?", [folder]).map((r) => r.file);
}

export type Filter = "all" | Status;

/** The list's rows for a folder, a status filter and a search, in display order. Broken files are
 *  shown whatever the filter, and are matched by their name. */
export const LIST_SQL = `
  SELECT id, file, error, tid, title, status, owner, area, updated_at, blocked, grp, sort_at
  FROM tasks
  WHERE folder = ?
    AND (error IS NOT NULL OR ? = 'all' OR status = ?)
    AND (? = '' OR title LIKE ? ESCAPE '\\' OR owner LIKE ? ESCAPE '\\' OR tid LIKE ? ESCAPE '\\'
         OR body LIKE ? ESCAPE '\\' OR file LIKE ? ESCAPE '\\')
  ORDER BY grp, sort_at DESC, num DESC, file`;

export function listParams(folder: string, filter: Filter, search: string, pattern: string) {
  return [folder, filter, filter, search, pattern, pattern, pattern, pattern, pattern];
}

export interface ListRow {
  id: number;
  file: string;
  error: string | null;
  tid: string | null;
  title: string | null;
  status: Status | null;
  owner: string | null;
  area: string | null;
  updated_at: number | null;
  blocked: string | null;
  grp: number;
  sort_at: number;
}

export interface DetailRow extends ListRow {
  raw: string | null;
  created: string | null;
  updated: string | null;
  parent: string | null;
  body: string | null;
}

export const DETAIL_SQL = `
  SELECT id, file, error, raw, tid, title, status, owner, area, created, updated, updated_at, blocked, parent, body, grp, sort_at
  FROM tasks WHERE folder = ? AND file = ?`;

/** The file of a task by its id (a parent link), if the folder has it and can read it. */
export const BY_ID_SQL = "SELECT id, file, title FROM tasks WHERE folder = ? AND tid = ? AND error IS NULL ORDER BY file LIMIT 1";

/** The canvas's fixture: a folder's files from their texts. */
export function loadFiles(db: LiveDb, folder: string, files: Readonly<Record<string, string>>) {
  createSchema(db);
  applyChanges(db, folder, Object.entries(files).map(([file, text]) => ({ file, text })));
}
