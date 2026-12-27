// Where the desktop keeps its notices (kit/docs/proposals/notifications-and-controls.md, sections 2
// and 6): `~/config/cache/desktop/notices.db`, opened by the desktop's one program alone.
//
// What is shown is read from a database in memory, which every change is made to first, so that
// a change never depends on the disk; the file then gets the rows that changed, in one transaction.
// - A write to the file that fails (a full disk) ends nothing: the rows stay marked, and are
//   written with the next change, and once a few minutes later. No timer runs while nothing waits.
// - A broken file is put aside as `notices.db.broken-N`, never deleted, and a new one made.
// - A file that cannot be opened for another reason (a full disk, rights) is left as it is, and
//   this run's notices are in memory only.
import { existsSync, renameSync } from "node:fs";

//
// Types.
//

/** The part of a SQLite connection that is used here (`SyncDb` of @rouge-kit/react/platform). */
export interface Sqlite {
  all(sql: string, params?: any[]): unknown[];
  run(sql: string, params?: any[]): unknown;
  exec(sql: string): void;
  close(): void;
}

/** The database in memory that the screen reads: a write names its table, for the live queries. */
export interface Shown {
  all(sql: string, params?: any[]): unknown[];
  run(sql: string, params: any[], tables: string[]): unknown;
  exec(sql: string): void;
  /** Tells the live queries once, of all that `change` writes. */
  together(change: () => void): void;
}

export type Table = "notices" | "told" | "settings";

/** A row of a table: its `id` and its other columns. */
export type Row = Readonly<Record<string, unknown>> & { readonly id: number | string };

export interface Store {
  readonly all: <R extends Row>(table: Table) => R[];
  readonly get: <R extends Row>(table: Table, id: number | string) => R | undefined;
  /** Adds the row, or replaces the one of its id. */
  readonly put: (table: Table, row: Row) => void;
  /** Adds the row in memory alone: it is never written to the file. For an id that no other row had. */
  readonly putInMemory: (table: Table, row: Row) => void;
  readonly remove: (table: Table, id: number | string) => void;
  /** Writes to the file what is not in it yet. A change does so by itself. */
  readonly save: () => void;
  /** Several changes as one: the screen is told once, and the file written once. Where one of them throws,
   *  none is left. Inside another it is a part of that one. */
  readonly together: (change: () => void) => void;
}

export interface StoreOptions {
  readonly shown: Shown;
  readonly path: string;
  readonly open: (path: string) => Promise<Sqlite>;
  /** `setTimeout`, and what calls it off. */
  readonly later: (run: () => void, ms: number) => () => void;
  readonly log: (line: string) => void;
}

//
// Constants.
//

/** A row of an app's notice has the app, the app's id for it, its title and its body; buttons and a
 *  picture come later (T1599, step 4). The desktop's own keep their kind and their values, never their
 *  words: the text is made as it is drawn, in the language of that moment. */
const SCHEMA = `
  CREATE TABLE IF NOT EXISTS notices (
    id INTEGER PRIMARY KEY, kind TEXT, app TEXT NOT NULL, appKey TEXT NOT NULL, title TEXT, body TEXT,
    actions TEXT, picture BLOB, data TEXT NOT NULL, posted INTEGER NOT NULL, isSeen INTEGER NOT NULL
  );
  CREATE TABLE IF NOT EXISTS told (id TEXT PRIMARY KEY, value TEXT NOT NULL);
  CREATE TABLE IF NOT EXISTS settings (id TEXT PRIMARY KEY, value TEXT NOT NULL);
`;
const TABLES: readonly Table[] = ["notices", "told", "settings"];
const VERSION = 1;
/** How long after a write that failed it is tried once more, with no change meanwhile. */
export const RETRY_MS = 5 * 60_000;

//
// The file.
//

class Broken extends Error {
  override readonly name = "Broken";
}

/** What went wrong, for a log line: the error's name and SQLite's number. What an error says may hold a
 *  notice's words. */
export function faultOf(error: unknown): string {
  const { name = "unknown", errcode = "" } = Object(error) as { name?: string; errcode?: number };
  return `${name} ${errcode}`.trimEnd();
}

/** Whether what was thrown says that the file itself is not a sound database. */
function isBroken(error: unknown): boolean {
  // SQLite's CORRUPT and NOTADB.
  const code = (error as { errcode?: number }).errcode;
  return error instanceof Broken || (code !== undefined && [11, 26].includes(code & 0xff));
}

function putAside(path: string): void {
  let n = 1;
  while (existsSync(`${path}.broken-${n}`)) {
    n += 1;
  }
  for (const suffix of ["", "-wal", "-journal"]) {
    if (existsSync(path + suffix)) {
      renameSync(path + suffix, `${path}.broken-${n}${suffix}`);
    }
  }
}

async function openSound(path: string, open: StoreOptions["open"]): Promise<{ file: Sqlite; rows: [Table, Row[]][] }> {
  const file = await open(path);
  try {
    const [check] = file.all("PRAGMA quick_check") as { quick_check: string }[];
    const [{ user_version: version }] = file.all("PRAGMA user_version") as [{ user_version: number }];
    if (check?.quick_check !== "ok" || (version !== 0 && version !== VERSION)) {
      throw new Broken("notices.db is not sound, or of another version");
    }
    file.exec(`${SCHEMA} PRAGMA user_version = ${VERSION}`);
    return { file, rows: TABLES.map(table => [table, file.all(`SELECT * FROM ${table}`) as Row[]]) };
  } catch (error) {
    file.close();
    throw error;
  }
}

/** The file and what it holds; undefined where it cannot be used, with why in the log. */
async function openFile({ path, open, log }: StoreOptions) {
  try {
    try {
      return await openSound(path, open);
    } catch (error) {
      if (!isBroken(error)) {
        throw error;
      }
      log(`[notices] the file is broken, or of another version, and is put aside: ${faultOf(error)}`);
      putAside(path);
      return await openSound(path, open);
    }
  } catch (error) {
    log(`[notices] the file cannot be used, so the notices are in memory only: ${faultOf(error)}`);
    return undefined;
  }
}

//
// The store.
//

export async function openStore(options: StoreOptions): Promise<Store> {
  const { shown, later, log } = options;
  // Nothing of what a notice says goes into a temporary file, outside the encrypted folder.
  shown.exec("PRAGMA temp_store = MEMORY");
  shown.exec(SCHEMA);
  const opened = await openFile(options);
  const insert = (table: Table, row: Row) =>
    [`INSERT OR REPLACE INTO ${table} (${Object.keys(row).join()}) VALUES (${Object.keys(row).map(() => "?").join()})`, Object.values(row)] as const;
  for (const [table, rows] of opened?.rows ?? []) {
    for (const row of rows) {
      shown.run(...insert(table, row), [table]);
    }
  }
  const get = <R extends Row>(table: Table, id: number | string) => shown.all(`SELECT * FROM ${table} WHERE id = ?`, [id])[0] as R | undefined;

  // The rows that the file does not have as they are now. Without a file, none is noted.
  let waiting = new Map<string, readonly [Table, number | string]>();
  let callOff: (() => void) | undefined;
  let hasSaid = false;
  let isTogether = false;
  const save = () => {
    const file = opened?.file;
    if (!file || waiting.size === 0) {
      return;
    }
    try {
      file.exec("BEGIN IMMEDIATE");
      for (const [table, id] of waiting.values()) {
        const row = get(table, id);
        if (row) {
          file.run(...insert(table, row));
        } else {
          file.run(`DELETE FROM ${table} WHERE id = ?`, [id]);
        }
      }
      file.exec("COMMIT");
      waiting.clear();
      callOff?.();
      callOff = undefined;
      hasSaid = false;
    } catch (error) {
      try {
        file.exec("ROLLBACK");
      } catch {
        // SQLite has ended the transaction itself.
      }
      if (!hasSaid) {
        hasSaid = true;
        log(`[notices] the file could not be written: ${faultOf(error)}`);
      }
      callOff ??= later(() => {
        callOff = undefined;
        save();
      }, RETRY_MS);
    }
  };
  const changed = (table: Table, id: number | string) => {
    if (!opened) {
      return;
    }
    waiting.set(`${table} ${id}`, [table, id]);
    if (!isTogether) {
      save();
    }
  };

  return {
    all: <R extends Row>(table: Table) => shown.all(`SELECT * FROM ${table}`) as R[],
    get,
    put: (table, row) => {
      shown.run(...insert(table, row), [table]);
      changed(table, row.id);
    },
    putInMemory: (table, row) => void shown.run(...insert(table, row), [table]),
    remove: (table, id) => {
      shown.run(`DELETE FROM ${table} WHERE id = ?`, [id], [table]);
      changed(table, id);
    },
    save,
    together: change => {
      if (isTogether) {
        change();
        return;
      }
      const before = new Map(waiting);
      isTogether = true;
      try {
        shown.together(change);
      } catch (error) {
        // A row that is in memory alone again must not be written after all.
        waiting = before;
        throw error;
      } finally {
        isTogether = false;
      }
      save();
    },
  };
}
