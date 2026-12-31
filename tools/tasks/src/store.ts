// The tasks in an in-memory SQLite database (spec 10): one row per file of a folder, and one per
// area of its `areas.md`, read by the interface through live queries, so grouping, sorting,
// counting and search are queries, and an update to files is one transaction and one pass of the
// interface. Rows keep their id while their file exists, so live queries keep the identity of rows
// that did not change. No JSX and no file access: the folder is read in folder.ts; the canvas
// fills the same tables from its fixture.
import type { LiveDb } from "@rouge-kit/live-query";
import { AREAS_FILE, parseAreas, parseTask, type Area, type Status } from "./parse.ts";
import { parseReport, reportPlace } from "./report.ts";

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
  -- the design round: what the button opens, and the iteration waiting for the owner's eyes
  preview TEXT, look INTEGER,
  -- 1 for a task on the critical path, not yet done: first in the inbox and in its group
  priority INTEGER NOT NULL DEFAULT 0,
  -- 1 while the task waits on the owner (the inbox), and since when
  waiting INTEGER NOT NULL DEFAULT 0,
  asked_at INTEGER,
  -- the list's group (GROUPS) and the time it sorts by, newest first
  grp INTEGER NOT NULL,
  sort_at INTEGER NOT NULL,
  UNIQUE (folder, file)
);
CREATE TABLE IF NOT EXISTS areas (
  id INTEGER PRIMARY KEY,
  folder TEXT NOT NULL,
  aid TEXT NOT NULL,
  name TEXT NOT NULL,
  coordinator TEXT NOT NULL,
  ord INTEGER NOT NULL,
  UNIQUE (folder, aid)
);
-- the coordinators' reports (reports/README.md), by the task folder they sit beside: one row per
-- file of the reports folder, its day and area from its place, the problem of its fields or null
CREATE TABLE IF NOT EXISTS reports (
  id INTEGER PRIMARY KEY,
  folder TEXT NOT NULL,
  file TEXT NOT NULL,
  day TEXT NOT NULL,
  area TEXT NOT NULL,
  coordinator TEXT,
  body TEXT NOT NULL,
  problem TEXT,
  UNIQUE (folder, file)
);`;

/** The list's groups, in order. A task waiting on the owner is in its status group (with its
 *  waiting mark) and in the inbox too (D78). */
export const GROUPS = ["broken", "in-progress", "queued", "done"] as const;
export type Group = (typeof GROUPS)[number];

/** Whose answer a waiting task waits for. */
export const OWNER = "the owner";
/** The owner of a task nobody has been given yet. */
export const UNASSIGNED = "unassigned";

export interface FileChange {
  file: string;
  /** The file's text, or null when it is gone. */
  text: string | null;
}

export function createSchema(db: LiveDb) {
  db.raw.exec(SCHEMA);
}

const UPSERT = `
INSERT INTO tasks (folder, file, error, raw, tid, num, title, status, owner, area, created, updated, updated_at, done_at, blocked, parent, body, waiting, asked_at, grp, sort_at, preview, look, priority)
VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
ON CONFLICT (folder, file) DO UPDATE SET error = excluded.error, raw = excluded.raw, tid = excluded.tid, num = excluded.num,
  title = excluded.title, status = excluded.status, owner = excluded.owner, area = excluded.area, created = excluded.created,
  updated = excluded.updated, updated_at = excluded.updated_at, done_at = excluded.done_at, blocked = excluded.blocked,
  parent = excluded.parent, body = excluded.body, waiting = excluded.waiting, asked_at = excluded.asked_at,
  grp = excluded.grp, sort_at = excluded.sort_at, preview = excluded.preview, look = excluded.look, priority = excluded.priority`;

/** Whether a task waits on the owner, by tools/task's rule: `waiting: the owner`, or (the form
 *  used before that field) blocked with `owner: the owner`; never once done. */
export function isWaiting(status: Status, blocked: string | null, owner: string, waiting: string | null): boolean {
  if (status === "done") return false;
  if (waiting?.trim().toLowerCase() === OWNER) return true;
  return !!blocked && owner.trim().toLowerCase() === OWNER;
}

/** Applies changes to a folder's files in one transaction: one pass of the interface. The list of
 *  areas (`areas.md`) is one of the files: its change replaces the folder's areas. */
export function applyChanges(db: LiveDb, folder: string, changes: readonly FileChange[]) {
  if (!changes.length) return;
  db.transaction(() => {
    for (const c of changes) {
      if (c.file === AREAS_FILE) {
        setAreas(db, folder, c.text == null ? [] : parseAreas(c.text));
        continue;
      }
      if (c.text == null) {
        db.run("DELETE FROM tasks WHERE folder = ? AND file = ?", [folder, c.file], ["tasks"]);
        continue;
      }
      const p = parseTask(c.file, c.text);
      if (!p.ok) {
        db.run(UPSERT, [folder, c.file, p.error, c.text, null, null, null, null, null, null, null, null, null, null, null, null, null,
          0, null, GROUPS.indexOf("broken"), 0, null, null, 0], ["tasks"]);
        continue;
      }
      const t = p.task;
      const waiting = isWaiting(t.status, t.blocked, t.owner, t.waiting);
      db.run(UPSERT, [folder, c.file, null, null, t.id, t.num, t.title, t.status, t.owner, t.area, t.created, t.updated, t.updatedAt,
        t.doneAt, t.blocked, t.parent, t.body, waiting ? 1 : 0, t.askedAt, GROUPS.indexOf(t.status),
        t.status === "done" ? t.doneAt! : t.updatedAt, t.preview, t.status === "done" ? null : t.look, t.isPriority ? 1 : 0], ["tasks"]);
    }
  });
}

/** Replaces a folder's areas: rows of areas that stay keep their id. */
function setAreas(db: LiveDb, folder: string, areas: readonly Area[]) {
  const ids = areas.map((a) => a.id);
  db.run(`DELETE FROM areas WHERE folder = ? AND aid NOT IN (${ids.map(() => "?").join(",") || "''"})`, [folder, ...ids], ["areas"]);
  areas.forEach((a, i) => db.run(
    `INSERT INTO areas (folder, aid, name, coordinator, ord) VALUES (?, ?, ?, ?, ?)
     ON CONFLICT (folder, aid) DO UPDATE SET name = excluded.name, coordinator = excluded.coordinator, ord = excluded.ord`,
    [folder, a.id, a.name, a.coordinator, i], ["areas"]));
}

/** Applies changes to the files of the reports folder beside a task folder (paths inside it,
 *  `2026-12-21/kit.md`) in one transaction. A path that is not a day's report is left out. */
export function applyReports(db: LiveDb, folder: string, changes: readonly FileChange[]) {
  const reports = changes.flatMap((c) => {
    const place = reportPlace(c.file);
    return place ? [{ ...c, ...place }] : [];
  });
  if (!reports.length) return;
  db.transaction(() => {
    for (const c of reports) {
      if (c.text == null) {
        db.run("DELETE FROM reports WHERE folder = ? AND file = ?", [folder, c.file], ["reports"]);
        continue;
      }
      const r = parseReport(c.day, c.area, c.text);
      db.run(`INSERT INTO reports (folder, file, day, area, coordinator, body, problem) VALUES (?, ?, ?, ?, ?, ?, ?)
              ON CONFLICT (folder, file) DO UPDATE SET coordinator = excluded.coordinator, body = excluded.body, problem = excluded.problem`,
        [folder, c.file, r.day, r.area, r.coordinator, r.body, r.problem], ["reports"]);
    }
  });
}

/** The days that have a report, newest first, with the areas that wrote one (their ids, by a
 *  space). */
export const REPORT_DAYS_SQL = `
  SELECT min(id) AS id, day, group_concat(area, ' ') AS areas
  FROM reports WHERE folder = ? GROUP BY day ORDER BY day DESC`;

export interface ReportRow {
  id: number;
  file: string;
  day: string;
  area: string;
  coordinator: string | null;
  body: string;
  problem: string | null;
}

/** A day's reports. */
export const REPORTS_SQL = "SELECT id, file, day, area, coordinator, body, problem FROM reports WHERE folder = ? AND day = ? ORDER BY area";

/** The reports a task folder has in the database (paths inside the reports folder). */
export function reportFilesOf(db: LiveDb, folder: string): string[] {
  return db.raw.all<{ file: string }>("SELECT file FROM reports WHERE folder = ?", [folder]).map((r) => r.file);
}

/** The files a folder has in the database. */
export function filesOf(db: LiveDb, folder: string): string[] {
  return db.raw.all<{ file: string }>("SELECT file FROM tasks WHERE folder = ?", [folder]).map((r) => r.file);
}

export type Filter = "all" | Status;

/** What the list shows: the owner's inbox, every task, one area's (`area:kit`), or the days of
 *  the coordinators' reports. */
export type View = "inbox" | "all" | "reports" | `area:${string}`;

const SEARCH = `(? = '' OR title LIKE ? ESCAPE '\\' OR owner LIKE ? ESCAPE '\\' OR tid LIKE ? ESCAPE '\\'
         OR body LIKE ? ESCAPE '\\' OR file LIKE ? ESCAPE '\\')`;
// The area by its name from the folder's list, else its id.
const COLUMNS = `id, file, error, tid, title, status, owner, area, updated_at, blocked, waiting, look, priority, grp, sort_at,
  COALESCE((SELECT name FROM areas a WHERE a.folder = tasks.folder AND a.aid = tasks.area), area) AS area_name`;

/** The list's rows for a view of a folder, a status filter and a search, in display order.
 *  - inbox: the waiting tasks across areas, oldest question first, in no groups;
 *  Priority tasks stand first, in the inbox and in each group, in the same order among themselves.
 *  - all: every file in groups, the files that cannot be read first, whatever the filter;
 *  - an area: its tasks in groups;
 *  - reports: none (the window lists the days of reports). */
export function listQuery(folder: string, view: View, filter: Filter, search: string, pattern: string): { sql: string; params: string[] } {
  const s = [search, pattern, pattern, pattern, pattern, pattern];
  if (view === "inbox") {
    return {
      sql: `SELECT ${COLUMNS} FROM tasks WHERE folder = ? AND waiting = 1 AND (? = 'all' OR status = ?) AND ${SEARCH}
            ORDER BY priority DESC, asked_at, num, file`,
      params: [folder, filter, filter, ...s],
    };
  }
  if (view === "reports") {
    // The window shows the days of reports instead of tasks: no task is listed.
    return { sql: `SELECT ${COLUMNS} FROM tasks WHERE folder = ? AND 0`, params: [folder] };
  }
  if (view === "all") {
    return {
      sql: `SELECT ${COLUMNS} FROM tasks WHERE folder = ? AND (error IS NOT NULL OR ? = 'all' OR status = ?) AND ${SEARCH}
            ORDER BY grp, priority DESC, sort_at DESC, num DESC, file`,
      params: [folder, filter, filter, ...s],
    };
  }
  return {
    sql: `SELECT ${COLUMNS} FROM tasks WHERE folder = ? AND error IS NULL AND area = ? AND (? = 'all' OR status = ?) AND ${SEARCH}
          ORDER BY grp, priority DESC, sort_at DESC, num DESC, file`,
    params: [folder, view.slice("area:".length), filter, filter, ...s],
  };
}

/** The sidebar's counts: the tasks waiting on the owner, every file, and each area's open tasks. */
export const COUNTS_SQL = `
  SELECT (SELECT count(*) FROM tasks WHERE folder = ? AND waiting = 1) AS waiting,
         (SELECT count(*) FROM tasks WHERE folder = ?) AS total`;

export interface AreaRow {
  id: number;
  aid: string;
  name: string;
  coordinator: string;
  open: number;
}

export const AREAS_SQL = `
  SELECT a.id, a.aid, a.name, a.coordinator,
         (SELECT count(*) FROM tasks t WHERE t.folder = a.folder AND t.area = a.aid AND t.error IS NULL AND t.status != 'done') AS open
  FROM areas a WHERE a.folder = ? ORDER BY a.ord`;

export interface ListRow {
  id: number;
  file: string;
  error: string | null;
  tid: string | null;
  title: string | null;
  status: Status | null;
  owner: string | null;
  area: string | null;
  /** The area's name from areas.md, else its id. */
  area_name: string | null;
  updated_at: number | null;
  blocked: string | null;
  waiting: number;
  /** The iteration of a design round waiting for the owner's eyes, or null. */
  look: number | null;
  /** 1 for a task on the critical path that is not done. */
  priority: number;
  grp: number;
  sort_at: number;
}

export interface DetailRow extends ListRow {
  raw: string | null;
  created: string | null;
  updated: string | null;
  parent: string | null;
  preview: string | null;
  body: string | null;
}

export const DETAIL_SQL = `
  SELECT id, file, error, raw, tid, title, status, owner, area, created, updated, updated_at, blocked, waiting, look, priority, parent, preview, body, grp, sort_at
  FROM tasks WHERE folder = ? AND file = ?`;

/** The file of a task by its id (a parent link), if the folder has it and can read it. */
export const BY_ID_SQL = "SELECT id, file, title FROM tasks WHERE folder = ? AND tid = ? AND error IS NULL ORDER BY file LIMIT 1";

/** An area by its id, for the details (its name and its coordinator). */
export const AREA_SQL = "SELECT id, aid, name, coordinator, 0 AS open FROM areas WHERE folder = ? AND aid = ?";

/** The canvas's fixture: a folder's files from their texts (its `areas.md` included). */
export function loadFiles(db: LiveDb, folder: string, files: Readonly<Record<string, string>>) {
  createSchema(db);
  applyChanges(db, folder, Object.entries(files).map(([file, text]) => ({ file, text })));
}
