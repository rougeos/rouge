// The desktop's one database (D258, T1864): in memory, read by every part of the desktop's one
// program with live queries, and written to the files behind it (store.ts). A part gives it its tables
// before its first query; importing this starts nothing.
//
// This is the one place in the desktop's process that says which database the live queries read
// (`setDb`): another call is refused.
import { mkdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { LiveDb, setDb } from "@rouge-kit/live-query";
import { log, openSqliteSync } from "@rouge-kit/react/platform";
import { createDatabase, type Database, type FileSpec, type Store, type Table } from "./store.ts";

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

/** As `setTimeout`; gives what calls it off. */
function later(run: () => void, ms: number): () => void {
  const timer = setTimeout(run, ms);
  return () => clearTimeout(timer);
}

function make(): Database {
  const shown = new LiveDb(openSqliteSync(":memory:"));
  setDb(shown, { isForGood: true });
  const home = process.env.HOME ?? "/nonexistent";
  return createDatabase({
    shown: {
      all: (sql, params) => shown.raw.all(sql, params),
      run: (sql, params, tables) => shown.run(sql, params, tables),
      exec: sql => shown.raw.exec(sql),
      together: change => shown.transaction(change),
    },
    files: Object.fromEntries(Object.entries(FILES).map(([name, spec]) => [name, { ...spec, path: join(home, spec.path) }])),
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
  return database.give(tables);
}

/** A table with no file, for a copy of a live value (`Database.keep`). */
export function memoryTable(table: Omit<Table, "file">): Store {
  database ??= make();
  return database.keep(table);
}
