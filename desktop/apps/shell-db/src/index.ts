// The desktop's one database (D258, T1864): in memory, read by every part of the desktop's one
// program with live queries, and written to the files behind it (store.ts). A part gives it its tables
// before its first query; importing this starts nothing.
//
// This is the one place in the desktop's process that says which database the live queries read
// (`setDb`): another call is refused.
import { existsSync, mkdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { LiveDb, setDb } from "@rouge-kit/live-query";
import { log, openSqliteSync, peekSqlite } from "@rouge-kit/react/platform";
import { createDatabase, type Database, type FileSpec, type Row, type Store, type Table } from "./store.ts";

export type { Row, Store, Table } from "./store.ts";

//
// Constants.
//

/** The files, by name, in the person's folder. A part that changes a table of one raises its version
 *  here (the page, "A table's new version"). */
const FILES: Readonly<Record<string, FileSpec>> = {
  // What the notices say: in no backup and no history.
  notices: { path: "config/cache/desktop/notices.db", version: 1 },
  // What the person arranged: backed up, with its history.
  desktop: { path: "config/desktop/desktop.db", version: 1 },
};

//
// The database, one for the process.
//

let database: Database | undefined;

/** The files that a part has given a table of: open, or about to be. */
const given = new Set<string>();

const pathOf = (file: string) => join(process.env.HOME ?? "/nonexistent", FILES[file]!.path);

/** As `setTimeout`; gives what calls it off. */
function later(run: () => void, ms: number): () => void {
  const timer = setTimeout(run, ms);
  return () => clearTimeout(timer);
}

function make(): Database {
  const shown = new LiveDb(openSqliteSync(":memory:"));
  setDb(shown, { isForGood: true });
  return createDatabase({
    shown: {
      all: (sql, params) => shown.raw.all(sql, params),
      run: (sql, params, tables) => shown.run(sql, params, tables),
      exec: sql => shown.raw.exec(sql),
      together: change => shown.transaction(change),
    },
    files: Object.fromEntries(Object.entries(FILES).map(([name, spec]) => [name, { ...spec, path: pathOf(name) }])),
    open: async (path, newest) => {
      try {
        mkdirSync(dirname(path), { recursive: true, mode: 0o700 });
      } catch (error) {
        log(`[database] no folder for a file: ${(error as Error).message}`);
      }
      const file = await LiveDb.open(path, { newestVersion: newest });
      return "reason" in file ? file : file.raw;
    },
    later,
    log,
  });
}

/** Gives a part's tables to the desktop's database. They can be queried at once; the store that
 *  writes them is given when what their files hold is in. */
export function giveTables(tables: readonly Table[]): Promise<Store> {
  database ??= make();
  tables.forEach(({ file }) => given.add(file));
  return database.give(tables);
}

/** The rows of the table `name` as its file holds them, in the caller's pass: for the space a part keeps
 *  from the windows, which has to be in the program's first commit. The thread that draws takes the next
 *  one only after its first frame, 2 s later where there is no graphics processor (T2434). No file: no
 *  rows.
 *
 *  Undefined where the store has to say: another process has the file, it is not as this program knows
 *  it, or a part has given a table of it. So it is asked before `giveTables`. */
export function rowsAtStart<R extends Row>(file: string, name: string): readonly R[] | undefined {
  const path = pathOf(file);
  if (given.has(file)) {
    return undefined;
  }
  if (!existsSync(path)) {
    return [];
  }
  try {
    return peekSqlite(
      path,
      all => {
        const [{ user_version: version }] = all("PRAGMA user_version") as [{ user_version: number }];
        return version === FILES[file]!.version ? (all(`SELECT * FROM ${name}`) as R[]) : undefined;
      },
      { openWaitMs: 0 },
    );
  } catch {
    // The store opens the same file next, and logs what is wrong with it.
    return undefined;
  }
}

/** A table with no file, for a copy of a live value (`Database.keep`). */
export function memoryTable(table: Omit<Table, "file">): Store {
  database ??= make();
  return database.keep(table);
}
