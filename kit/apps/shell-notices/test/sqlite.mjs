// Node's own SQLite in the shape the store takes, and a store for the tests.
import { DatabaseSync } from "node:sqlite";
import { openStore } from "../src/store.ts";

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

/** A store over the file at `path`: what it logged, what it put off (`later`), and `file`, its
 *  connection, whose writes a test may make fail. */
export async function store(path, options = {}) {
  const shown = { ...sqlite(":memory:"), together: change => change() };
  const logged = [];
  const waits = [];
  const made = { shown, logged, waits, file: undefined };
  made.store = await openStore({
    shown,
    path,
    open: async p => (made.file = (options.open ?? sqlite)(p)),
    later: (run, ms) => {
      const wait = { run, ms, isOff: false };
      waits.push(wait);
      return () => {
        wait.isOff = true;
      };
    },
    log: line => logged.push(line),
  });
  return made;
}
