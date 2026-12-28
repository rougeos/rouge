// Node's own SQLite in the shape the store takes, and a database for the tests.
import { DatabaseSync } from "node:sqlite";
import { createDatabase } from "../src/store.ts";

export function sqlite(path) {
  const raw = new DatabaseSync(path);
  // As the framework opens a file.
  if (path !== ":memory:") {
    raw.exec("PRAGMA journal_mode = WAL");
  }
  const db = {
    all: (sql, params = []) => raw.prepare(sql).all(...params),
    run: (sql, params = []) => raw.prepare(sql).run(...params),
    exec: sql => raw.exec(sql),
    close: () => raw.close(),
  };
  return db;
}

/** A table of the tests, behind the file `file`. */
export const table = (name, file = "notices") => ({ name, columns: "id TEXT PRIMARY KEY, value TEXT NOT NULL", file });

/** The store over the file at `path`, with `tables` given to it: what it logged, what it put off
 *  (`later`), `file`, its connection, whose writes a test may make fail, `files` by name, and `counts`:
 *  how often a file was written and the screen told. `others` are the paths of further files. */
export async function store(path, { tables = [table("told")], others = {}, open = sqlite } = {}) {
  const counts = { written: 0, told: 0 };
  const memory = sqlite(":memory:");
  let isTogether = false;
  let hasChanged = false;
  const shown = {
    ...memory,
    run: (sql, params) => {
      const done = memory.run(sql, params);
      hasChanged = true;
      counts.told += isTogether ? 0 : 1;
      return done;
    },
    // As the live queries' transaction: undone where it throws, else told once.
    together: change => {
      memory.exec("BEGIN IMMEDIATE");
      isTogether = true;
      hasChanged = false;
      try {
        change();
        memory.exec("COMMIT");
      } catch (error) {
        memory.exec("ROLLBACK");
        throw error;
      } finally {
        isTogether = false;
      }
      counts.told += hasChanged ? 1 : 0;
    },
  };
  const logged = [];
  const waits = [];
  const made = { shown, logged, waits, counts, file: undefined, files: {} };
  const paths = { notices: path, ...others };
  made.database = createDatabase({
    shown,
    files: Object.fromEntries(Object.entries(paths).map(([name, at]) => [name, { path: at, version: 1 }])),
    open: async (p, newest) => {
      const file = open(p, newest);
      if ("reason" in file) {
        return file;
      }
      const { exec } = file;
      file.exec = sql => {
        counts.written += sql === "COMMIT" ? 1 : 0;
        return exec(sql);
      };
      made.file = made.files[Object.keys(paths).find(name => paths[name] === p)] = file;
      return file;
    },
    later: (run, ms) => {
      const wait = { run, ms, isOff: false };
      waits.push(wait);
      return () => {
        wait.isOff = true;
      };
    },
    log: line => logged.push(line),
  });
  made.store = await made.database.give(tables);
  return made;
}
