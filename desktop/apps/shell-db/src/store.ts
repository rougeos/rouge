// The mechanism of the desktop's database (kit/docs/proposals/desktop-database.md). A part gives its
// tables, each with the file behind it.
//
// What is shown is read from a database in memory, which every change is made to first, so that
// a change never depends on the disk; the file then gets the rows that changed, in one transaction.
// - A write to a file that fails (a full disk) ends nothing: the rows stay marked, and are
//   written with the next change, and once a few minutes later. No timer runs while nothing waits.
// - A broken file is put aside as `<file>.broken-N`, never deleted, and a new one made.
// - A file may hold columns this program does not know, from a newer version that was left
//   (kit/docs/proposals/databases-going-back.md). Columns are read and written by name, so an unknown
//   one keeps its value. One that a row cannot be added without (NOT NULL with no default, or a part
//   of the key) leaves the file as below. A column that a file of the same version lacks is added.
// - A file of a newer version than this program knows is left as it is, and so is one that cannot
//   be used for another reason: a full disk, rights, another process has it, or a sound file whose
//   rows do not fit the tables given. What it would hold is then in memory only, for this run, and
//   every part is given its store all the same.
// Each file is opened, written and put aside by itself.
import { existsSync, renameSync } from "node:fs";

//
// Types.
//

/** A column of a table, as SQLite tells of it (`pragma_table_info`). */
interface Column {
  readonly name: string;
  readonly type: string;
  readonly isRequired: number;
  readonly fallback: string | null;
  readonly key: number;
}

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

/** A table as a part gives it. Its name is one of a kind, among all parts and all files. */
export interface Table {
  readonly name: string;
  /** What stands between the parentheses of CREATE TABLE. It has a column `id`. */
  readonly columns: string;
  /** The name of the file behind it (`StoreOptions.files`). */
  readonly file: string;
}

/** A file, and the version of its tables that this program knows (`PRAGMA user_version`). */
export interface FileSpec {
  readonly path: string;
  readonly version: number;
}

/** A row of a table: its `id` and its other columns. */
export type Row = Readonly<Record<string, unknown>> & { readonly id: number | string };

export interface Store {
  readonly all: <R extends Row>(table: string) => R[];
  readonly get: <R extends Row>(table: string, id: number | string) => R | undefined;
  /** Adds the row, or replaces the one of its id. */
  readonly put: (table: string, row: Row) => void;
  /** Adds the row in memory alone: it is never written to the file. For an id that no other row had. */
  readonly putInMemory: (table: string, row: Row) => void;
  readonly remove: (table: string, id: number | string) => void;
  /** Writes to the files what is not in them yet. A change does so by itself. */
  readonly save: () => void;
  /** Several changes as one: the screen is told once, and each file written once. Where one of them
   *  throws, none is left. Inside another it is a part of that one. */
  readonly together: (change: () => void) => void;
}

export interface StoreOptions {
  readonly shown: Shown;
  /** The files that a table may be behind, by name. The name starts the file's lines in the log. */
  readonly files: Readonly<Record<string, FileSpec>>;
  /** Opens a file, but for one above `newest`, which is left as it is (`LiveDb.open`'s `newestVersion`). */
  readonly open: (path: string, newest: number) => Promise<Sqlite | { readonly reason: "newer" | "noRoom" }>;
  /** `setTimeout`, and what calls it off. */
  readonly later: (run: () => void, ms: number) => () => void;
  readonly log: (line: string) => void;
}

export interface Database {
  /** Adds a part's tables and reads what their files hold of them. The tables are there, empty, as it
   *  returns, so that a part may query them at once; the store is given when their rows are in. */
  readonly give: (tables: readonly Table[]) => Promise<Store>;
  /** Adds a table with no file behind it, for a copy of a live value: there at once, and so is the
   *  store that writes it. */
  readonly keep: (table: Omit<Table, "file">) => Store;
}

/** Puts the rows that a file holds into the database in memory: all of them, or none where one cannot be. */
type Show = (rows: readonly (readonly [string, Row[]])[]) => void;

/** A file as this run has it. */
interface Opened {
  /** Undefined until it is open, and where it cannot be used. */
  file: Sqlite | undefined;
  /** The rows that the file does not have as they are now. Without a file, none is noted. */
  waiting: Map<string, readonly [string, number | string]>;
  callOff: (() => void) | undefined;
  hasSaid: boolean;
  /** Ends when what was asked of the file so far is done: it is read for one part at a time. */
  read: Promise<void>;
}

//
// Constants.
//

/** How long after a write that failed it is tried once more, with no change meanwhile. */
export const RETRY_MS = 5 * 60_000;

//
// The files.
//

class Broken extends Error {
  override readonly name = "Broken";
}

/** A sound file whose columns this program cannot live with. Its message names a table and a column
 *  and nothing of a row. */
class Unfit extends Error {
  override readonly name = "Unfit";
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

export const create = ({ name, columns }: Omit<Table, "file">) => `CREATE TABLE IF NOT EXISTS ${name} (${columns});`;

export const insert = (table: string, row: Row) =>
  [`INSERT OR REPLACE INTO ${table} (${Object.keys(row).join()}) VALUES (${Object.keys(row).map(() => "?").join()})`, Object.values(row)] as const;

/** As `insert`, for a file: a row that is there keeps what stands in the columns not named here. */
function upsert(table: string, row: Row) {
  const names = Object.keys(row);
  const set = names.filter(name => name !== "id").map(name => `${name} = excluded.${name}`);
  const then = set.length ? `UPDATE SET ${set.join()}` : "NOTHING";
  return [`INSERT INTO ${table} (${names.join()}) VALUES (${names.map(() => "?").join()}) ON CONFLICT(id) DO ${then}`, Object.values(row)] as const;
}

export const columnsOf = (all: Sqlite["all"], table: string) =>
  all('SELECT name, type, "notnull" AS isRequired, dflt_value AS fallback, pk AS key FROM pragma_table_info(?)', [table]) as Column[];

/** The rows of `table` as a file has them, in the columns `known` to this program, and those of them
 *  that the file lacks. Nothing is written. Throws `Unfit` where the file cannot be lived with. */
export function readTable(all: Sqlite["all"], table: string, known: readonly Column[]): { rows: Row[]; missing: Column[] } {
  const held = columnsOf(all, table);
  if (held.length === 0) {
    return { rows: [], missing: [] };
  }
  const isIn = (columns: readonly Column[], { name }: Column) => columns.some(column => column.name === name);
  const unknown = held.find(column => !isIn(known, column) && (column.key > 0 || (column.isRequired && column.fallback === null)));
  if (unknown) {
    throw new Unfit(`${table}.${unknown.name} is a column not known here, with no default`);
  }
  const missing = known.filter(column => !isIn(held, column));
  const lost = missing.find(column => column.key > 0 || (column.isRequired && column.fallback === null));
  if (lost) {
    throw new Unfit(`${table}.${lost.name} is not in the file and has no default`);
  }
  const names = known.filter(column => isIn(held, column)).map(({ name }) => name);
  return { rows: all(`SELECT ${names.join()} FROM ${table}`) as Row[], missing };
}

/** Reads the rows of `tables` and shows them, then makes what the file does not have of them: in that
 *  order, so that a file whose rows cannot be shown is left byte for byte. */
function load(file: Sqlite, tables: readonly Table[], shown: Shown, show: Show): void {
  const read = tables.map(table => {
    const known = columnsOf(shown.all, table.name);
    return { table, ...readTable(file.all, table.name, known) };
  });
  show(read.map(({ table, rows }) => [table.name, rows]));
  file.exec(tables.map(create).join(""));
  for (const { table, missing } of read) {
    for (const { name, type, isRequired, fallback } of missing) {
      const rest = `${isRequired ? " NOT NULL" : ""}${fallback === null ? "" : ` DEFAULT (${fallback})`}`;
      file.exec(`ALTER TABLE ${table.name} ADD COLUMN ${name} ${type}${rest}`);
    }
  }
}

const inMemory = (name: string) => `so the ${name} are in memory only`;
const cannotBeUsed = (name: string, error: unknown) =>
  `[${name}] the file cannot be used, ${inMemory(name)}: ${error instanceof Unfit ? error.message : faultOf(error)}`;

/** Opens the file and shows what it holds of the tables; undefined where it cannot be used, with why in
 *  the log. */
async function openFile(name: string, { path, version }: FileSpec, tables: readonly Table[], { shown, open, log }: StoreOptions, show: Show) {
  const openSound = async () => {
    const file = await open(path, version);
    if ("reason" in file) {
      const why = file.reason === "newer" ? "is of a newer version" : "cannot be kept first, for lack of room,";
      log(`[${name}] the file ${why} and is left as it is, ${inMemory(name)}`);
      return undefined;
    }
    try {
      const [check] = file.all("PRAGMA quick_check") as { quick_check: string }[];
      const [{ user_version: found }] = file.all("PRAGMA user_version") as [{ user_version: number }];
      if (check?.quick_check !== "ok" || (found !== 0 && found !== version)) {
        throw new Broken("not sound, or of another version");
      }
      // Shown before the version is stamped: a file whose rows cannot be shown is left byte for byte.
      load(file, tables, shown, show);
      if (found !== version) {
        file.exec(`PRAGMA user_version = ${version}`);
      }
      return file;
    } catch (error) {
      file.close();
      throw error;
    }
  };
  try {
    try {
      return await openSound();
    } catch (error) {
      // A file that another process holds is "busy", not broken, and is never moved.
      if (!isBroken(error)) {
        throw error;
      }
      log(`[${name}] the file is broken, or of another version, and is put aside: ${faultOf(error)}`);
      putAside(path);
      return await openSound();
    }
  } catch (error) {
    log(cannotBeUsed(name, error));
    return undefined;
  }
}

//
// The database.
//

export function createDatabase(options: StoreOptions): Database {
  const { shown, files, later, log } = options;
  // Nothing of what a notice says goes into a temporary file, outside the encrypted folder.
  shown.exec("PRAGMA temp_store = MEMORY");
  const opened = new Map<string, Opened>();
  /** The file behind each table that is there; undefined for one with none. */
  const fileOf = new Map<string, string | undefined>();
  let isTogether = false;
  const get = <R extends Row>(table: string, id: number | string) => shown.all(`SELECT * FROM ${table} WHERE id = ?`, [id])[0] as R | undefined;

  const saveFile = (name: string, state: Opened) => {
    const { file, waiting } = state;
    if (!file || waiting.size === 0) {
      return;
    }
    try {
      file.exec("BEGIN IMMEDIATE");
      for (const [table, id] of waiting.values()) {
        const row = get(table, id);
        if (row) {
          file.run(...upsert(table, row));
        } else {
          file.run(`DELETE FROM ${table} WHERE id = ?`, [id]);
        }
      }
      file.exec("COMMIT");
      waiting.clear();
      state.callOff?.();
      state.callOff = undefined;
      state.hasSaid = false;
    } catch (error) {
      try {
        file.exec("ROLLBACK");
      } catch {
        // SQLite has ended the transaction itself.
      }
      if (!state.hasSaid) {
        state.hasSaid = true;
        log(`[${name}] the file could not be written: ${faultOf(error)}`);
      }
      state.callOff ??= later(() => {
        state.callOff = undefined;
        saveFile(name, state);
      }, RETRY_MS);
    }
  };
  const save = () => opened.forEach((state, name) => saveFile(name, state));
  const changed = (table: string, id: number | string) => {
    const name = fileOf.get(table);
    const state = name === undefined ? undefined : opened.get(name);
    if (!state?.file) {
      return;
    }
    state.waiting.set(`${table} ${id}`, [table, id]);
    if (!isTogether) {
      saveFile(name!, state);
    }
  };

  const show: Show = rows =>
    shown.together(() => {
      for (const [table, held] of rows) {
        for (const row of held) {
          shown.run(...insert(table, row), [table]);
        }
      }
    });

  /** Opens the file for the first tables that it is asked for, and reads those of later parts from it.
   *  It never rejects: each later part waits on it, and one that did would leave all of them without. */
  const read = (name: string, tables: readonly Table[]): Promise<void> => {
    const known = opened.get(name);
    if (!known) {
      const state: Opened = { file: undefined, waiting: new Map(), callOff: undefined, hasSaid: false, read: Promise.resolve() };
      opened.set(name, state);
      state.read = openFile(name, files[name]!, tables, options, show).then(file => {
        state.file = file;
      });
      return state.read;
    }
    known.read = known.read.then(() => {
      const { file } = known;
      if (!file) {
        return;
      }
      try {
        load(file, tables, shown, show);
      } catch (error) {
        // As for the first part's: the file is left from here on, for every part that has a table in it.
        known.file = undefined;
        known.waiting.clear();
        known.callOff?.();
        known.callOff = undefined;
        file.close();
        log(cannotBeUsed(name, error));
      }
    });
    return known.read;
  };

  const store: Store = {
    all: <R extends Row>(table: string) => shown.all(`SELECT * FROM ${table}`) as R[],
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
      const before = [...opened.values()].map(state => [state, new Map(state.waiting)] as const);
      isTogether = true;
      try {
        shown.together(change);
      } catch (error) {
        // A row that is in memory alone again must not be written after all.
        for (const [state, waiting] of before) {
          state.waiting = waiting;
        }
        throw error;
      } finally {
        isTogether = false;
      }
      save();
    },
  };

  const add = (table: Omit<Table, "file">, file: string | undefined) => {
    if (fileOf.has(table.name) || (file !== undefined && !files[file])) {
      throw new Error(`the table ${table.name} is given twice, or names no file`);
    }
    fileOf.set(table.name, file);
    shown.exec(create(table));
  };

  return {
    keep: table => {
      add(table, undefined);
      return store;
    },
    give: tables => {
      for (const table of tables) {
        add(table, table.file);
      }
      const reads = [...new Set(tables.map(table => table.file))].map(name => read(name, tables.filter(table => table.file === name)));
      return Promise.all(reads).then(() => store);
    },
  };
}
