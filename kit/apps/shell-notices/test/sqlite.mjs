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

/** A store over the file at `path`: what it logged, what it put off (`later`), `file`, its connection,
 *  whose writes a test may make fail, and `counts`: how often the file was written and the screen told. */
export async function store(path, options = {}) {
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
  const made = { shown, logged, waits, counts, file: undefined };
  made.store = await openStore({
    shown,
    path,
    open: async p => {
      made.file = (options.open ?? sqlite)(p);
      const { exec } = made.file;
      made.file.exec = sql => {
        counts.written += sql === "COMMIT" ? 1 : 0;
        return exec(sql);
      };
      return made.file;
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
  return made;
}
