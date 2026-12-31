// The database an app keeps before its shape changes (D282, T2554): whole with a log beside it, never
// replaced by a broken one, and named to an older version. A log that a killed process left needs the
// native module, as does keeping itself: everything here is skipped without it.
import { describe, test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { execFileSync } from "node:child_process";
import fs, { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { syncBuiltinESMExports } from "node:module";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import sqlite from "node:sqlite";

const addon = process.env.KIT_ADDON ?? fileURLToPath(new URL("../../../target/addon/kit_node_host.node", import.meta.url));
process.env.KIT_ADDON = addon;

mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
const homes = mkdtempSync(join(tmpdir(), "kit-kept-test-"));
process.on("exit", () => {
  rmSync(dir, { recursive: true, force: true });
  rmSync(homes, { recursive: true, force: true });
});
const bundle = join(dir, "live.mjs");
await build({
  stdin: { contents: 'export * from "./src/index.ts";', resolveDir: fileURLToPath(new URL("..", import.meta.url)), loader: "ts" },
  outfile: bundle,
  bundle: true,
  platform: "node",
  format: "esm",
  external: ["react", "react/*", "bun:sqlite", "bun:jsc", "node:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  logLevel: "error",
});
const { LiveDb } = await import(pathToFileURL(bundle).href);

/** Runs `code` in a process of its own, which is to end by SIGKILL. */
function killed(code) {
  try {
    execFileSync(process.execPath, ["--input-type=module", "-e", code], { stdio: ["ignore", "ignore", "pipe"] });
  } catch (error) {
    assert.equal(error.signal, "SIGKILL", String(error.stderr));
    return;
  }
  assert.fail("the process was not killed");
}

let made = 0;
/** A database at `version` holding the rows 1 and 2, in a folder of its own, its process killed with
 *  the log left: the second row and the version are in the log alone. */
function database(version = 1) {
  const folder = join(homes, `${++made}`);
  mkdirSync(folder);
  const path = join(folder, "notes.sqlite");
  killed(`import { DatabaseSync } from "node:sqlite";
    const db = new DatabaseSync(${JSON.stringify(`${pathToFileURL(path).href}?vfs=unix-excl`)});
    db.exec("PRAGMA journal_mode = WAL; CREATE TABLE t (a); INSERT INTO t VALUES (1); PRAGMA wal_checkpoint");
    db.exec("INSERT INTO t VALUES (2); PRAGMA user_version = ${version}");
    process.kill(process.pid, "SIGKILL")`);
  assert.ok(readFileSync(`${path}-wal`).length > 0);
  return path;
}

const keptOf = (path) => `${path}.before-change`;
const parts = (path) => readdirSync(join(path, "..")).filter((name) => name.includes(".part-"));

/** The version and rows of the file at `path` by itself, after SQLite's check of it. */
function read(path) {
  const db = new sqlite.DatabaseSync(path);
  try {
    assert.equal(db.prepare("PRAGMA integrity_check").get().integrity_check, "ok", path);
    return { version: db.prepare("PRAGMA user_version").get().user_version, rows: db.prepare("SELECT a FROM t ORDER BY a").all().map((row) => row.a) };
  } finally {
    db.close();
  }
}

/** Opens as an app that knows `newestVersion` and, where it gets the database, changes its shape. */
async function upgrade(path, newestVersion, options) {
  const db = await LiveDb.open(path, { newestVersion, ...options });
  if (db.reason) return db;
  const found = db.get("PRAGMA user_version").user_version;
  if (found < newestVersion) {
    db.raw.exec(`BEGIN; ${found < (options?.shapeVersion ?? newestVersion) ? `ALTER TABLE t ADD COLUMN v${newestVersion};` : ""} INSERT INTO t (a) VALUES (${newestVersion * 10}); PRAGMA user_version = ${newestVersion}; COMMIT`);
  }
  db.raw.close();
  return db;
}

/** A database whose kept copy is of version 1 and which is itself at 2, with a row of its log alone. */
async function changedOnce() {
  const path = database(1);
  await upgrade(path, 2);
  killed(`import { DatabaseSync } from "node:sqlite";
    const db = new DatabaseSync(${JSON.stringify(`${pathToFileURL(path).href}?vfs=unix-excl`)});
    db.exec("INSERT INTO t (a) VALUES (21)");
    process.kill(process.pid, "SIGKILL")`);
  return path;
}
const FIRST = { version: 1, rows: [1, 2] };
const SECOND = { version: 2, rows: [1, 2, 20, 21] };

describe("the kept database", { skip: !existsSync(addon) && "no native module here" }, () => {
  test("is whole with a log beside the file, and the next change replaces it", async () => {
    const path = database(1);
    await upgrade(path, 2);
    assert.deepEqual(read(keptOf(path)), FIRST);
    assert.deepEqual(read(path), { version: 2, rows: [1, 2, 20] });
    await upgrade(path, 3);
    assert.deepEqual(read(keptOf(path)), { version: 2, rows: [1, 2, 20] });
    assert.deepEqual(parts(path), []);
  });

  test("is made of a shared database that another connection has open", async () => {
    const path = database(1);
    const other = new sqlite.DatabaseSync(path);
    other.exec("INSERT INTO t VALUES (3)");
    await upgrade(path, 2, { isShared: true });
    other.close();
    assert.deepEqual(read(keptOf(path)), { version: 1, rows: [1, 2, 3] });
  });

  test("is not made by a change of data alone, a start with nothing to change, or a new database", async () => {
    const path = await changedOnce();
    await upgrade(path, 3, { shapeVersion: 2 });
    assert.equal(read(path).version, 3);
    await upgrade(path, 3, { shapeVersion: 2 });
    assert.deepEqual(read(keptOf(path)), FIRST);
    const fresh = join(homes, `fresh-${++made}.sqlite`);
    (await LiveDb.open(fresh, { newestVersion: 4 })).raw.close();
    (await LiveDb.open(fresh, { newestVersion: 4 })).raw.close();
    assert.equal(existsSync(keptOf(fresh)), false);
  });

  test("is named to an older version that meets a newer database, if it can read it", async () => {
    const path = await changedOnce();
    await upgrade(path, 3);
    const { kept, ...newer } = await LiveDb.open(path, { newestVersion: 2 });
    assert.deepEqual(newer, { reason: "newer", found: 3, newest: 2 });
    const { savedAt, ...copy } = kept;
    assert.deepEqual(copy, { path: keptOf(path), version: 2 });
    assert.ok(Math.abs(Date.now() - Date.parse(savedAt)) < 60_000, savedAt);
    assert.deepEqual(await LiveDb.open(path, { newestVersion: 1 }), { reason: "newer", found: 3, newest: 1 });
    writeFileSync(keptOf(path), "x".repeat(8192));
    assert.deepEqual(await LiveDb.open(path, { newestVersion: 2 }), { reason: "newer", found: 3, newest: 2 });
  });

  test("is flushed before it has its name, and its folder after", async (t) => {
    const path = database(1);
    const steps = [];
    const names = new Map();
    const { openSync, fsyncSync, renameSync, copyFileSync } = fs;
    t.mock.method(fs, "openSync", (file, ...rest) => {
      const fd = openSync(file, ...rest);
      names.set(fd, String(file).includes(".part-") ? "copy" : String(file) === join(path, "..") ? "folder" : "other");
      return fd;
    });
    t.mock.method(fs, "copyFileSync", (...args) => (steps.push("copy"), copyFileSync(...args)));
    t.mock.method(fs, "fsyncSync", (fd) => (steps.push(`flush ${names.get(fd)}`), fsyncSync(fd)));
    t.mock.method(fs, "renameSync", (...args) => (steps.push("name"), renameSync(...args)));
    syncBuiltinESMExports();
    try {
      (await LiveDb.open(path, { newestVersion: 2 })).raw.close();
    } finally {
      t.mock.restoreAll();
      syncBuiltinESMExports();
    }
    assert.deepEqual(steps, ["copy", "flush copy", "name", "flush folder"]);
  });

  // Each step, with what the kept copy is after a stop there.
  const STEPS = {
    "after the log is written into the file": [`const exec = sqlite.DatabaseSync.prototype.exec;
      sqlite.DatabaseSync.prototype.exec = function (sql) { if (sql === "BEGIN IMMEDIATE") die(); return exec.call(this, sql); };`, FIRST],
    "in the middle of the copy": [`fs.copyFileSync = (from, to) => { const whole = fs.readFileSync(from); fs.writeFileSync(to, whole.subarray(0, whole.length >> 1)); die(); };`, FIRST],
    "before the copy is flushed": [`fs.fsyncSync = die;`, FIRST],
    "before the copy has its name": [`fs.renameSync = die;`, FIRST],
    "before the folder is flushed": [`const rename = fs.renameSync; fs.renameSync = (a, b) => { rename(a, b); fs.fsyncSync = die; };`, SECOND],
  };
  for (const [step, [fault, expected]] of Object.entries(STEPS)) {
    test(`a kill ${step} leaves a database that opens and a whole copy`, async () => {
      const path = await changedOnce();
      // Reading `path` itself would write its log into it: a copy of the folder is read.
      killed(`import fs from "node:fs";
        import sqlite from "node:sqlite";
        const die = () => process.kill(process.pid, "SIGKILL");
        ${fault}
        const { LiveDb } = await import(${JSON.stringify(pathToFileURL(bundle).href)});
        await LiveDb.open(${JSON.stringify(path)}, { newestVersion: 3 });`);
      assert.deepEqual(read(keptOf(path)), expected);
      await upgrade(path, 3);
      assert.deepEqual(read(path), { version: 3, rows: [1, 2, 20, 21, 30] });
      assert.deepEqual(read(keptOf(path)), SECOND);
      assert.deepEqual(parts(path), []);
    });
  }

  const full = () => Object.assign(new Error("no space left on device"), { code: "ENOSPC" });
  // A full disk at each step, as the call there reports it.
  const FULL = {
    "writing the log into the file": (t) => {
      const prepare = sqlite.DatabaseSync.prototype.prepare;
      t.mock.method(sqlite.DatabaseSync.prototype, "prepare", function (sql) {
        if (sql.includes("wal_checkpoint")) throw Object.assign(new Error("database or disk is full"), { code: "ERR_SQLITE_ERROR", errcode: 13 });
        return prepare.call(this, sql);
      });
    },
    copying: (t) => t.mock.method(fs, "copyFileSync", (from, to) => {
      writeFileSync(to, readFileSync(from).subarray(0, 512));
      throw full();
    }),
    "flushing the copy": (t) => t.mock.method(fs, "fsyncSync", () => { throw full(); }),
    "naming the copy": (t) => t.mock.method(fs, "renameSync", () => { throw full(); }),
  };
  for (const [step, inject] of Object.entries(FULL)) {
    test(`a full disk ${step} is answered, and changes neither database nor copy`, async (t) => {
      const path = await changedOnce();
      const before = readFileSync(keptOf(path));
      t.mock.method(console, "error", () => {});
      inject(t);
      syncBuiltinESMExports();
      let answer;
      try {
        answer = await upgrade(path, 3);
      } finally {
        t.mock.restoreAll();
        syncBuiltinESMExports();
      }
      assert.deepEqual(answer, { reason: "noRoom", found: 2, newest: 3 });
      assert.deepEqual(readFileSync(keptOf(path)), before);
      assert.deepEqual(parts(path), []);
      const db = await LiveDb.open(path);
      assert.equal(db.get("PRAGMA user_version").user_version, 2);
      assert.equal(db.get("SELECT count(*) AS n FROM t").n, 4);
      db.raw.close();
    });
  }

  const addV = (name) => ({ isLocking: true, change: (schema) => schema.addColumn("t", name, "TEXT") });
  /** An app's steps as far as `version` 2 of `database`, and then `more`. */
  const steps = (...more) => [{ isLocking: true }, addV("v2"), ...more];
  const columns = (path) => {
    const db = new sqlite.DatabaseSync(path);
    try {
      return db.prepare("SELECT name FROM pragma_table_info('t')").all().map(({ name }) => name);
    } finally {
      db.close();
    }
  };
  const taken = (path) => {
    const db = new sqlite.DatabaseSync(path);
    try {
      return db.prepare("SELECT step FROM kit_steps ORDER BY step").all().map(({ step }) => step);
    } finally {
      db.close();
    }
  };
  const openSteps = async (path, list) => {
    const answer = await LiveDb.open(path, { steps: list });
    answer.raw?.close();
    return answer;
  };

  test("steps: the number rises for a locking step alone, and only that one keeps a copy", async () => {
    const path = database(1);
    await openSteps(path, steps());
    assert.deepEqual([read(path).version, columns(path), taken(path), read(keptOf(path))], [2, ["a", "v2"], [1, 2], FIRST]);
    const before = readFileSync(keptOf(path));
    await openSteps(path, steps({ change: (schema) => schema.addColumn("t", "more", "TEXT") }));
    assert.deepEqual([read(path).version, columns(path), taken(path)], [2, ["a", "v2", "more"], [1, 2, 3]]);
    assert.deepEqual(readFileSync(keptOf(path)), before);
    // The version before the addition opens it, and takes nothing.
    assert.equal((await openSteps(path, steps())).reason, undefined);
    assert.deepEqual(columns(path), ["a", "v2", "more"]);
  });

  test("steps: a step that fails half way leaves the database and the kept copy as they were", async () => {
    const path = database(1);
    await openSteps(path, steps());
    const before = readFileSync(keptOf(path));
    const halfway = { isLocking: true, change: (schema) => {
      schema.exec("ALTER TABLE t ADD COLUMN half TEXT; DELETE FROM t");
      throw new Error("half way");
    } };
    for (let start = 0; start < 2; start += 1) {
      await assert.rejects(LiveDb.open(path, { steps: steps(addV("v3"), halfway) }), /half way/);
      assert.deepEqual([read(path), columns(path), taken(path)], [{ version: 2, rows: [1, 2] }, ["a", "v2"], [1, 2]]);
      assert.deepEqual([readFileSync(keptOf(path)), parts(path)], [before, []]);
    }
    await openSteps(path, steps(addV("v3")));
    assert.deepEqual([read(path).version, read(keptOf(path)).version], [3, 2]);
  });

  test("steps: a column or a table that is there already is found, and the step noted", async () => {
    // As a file whose number was written back, or one given a table before the notes.
    const path = database(1);
    const db = new sqlite.DatabaseSync(path);
    db.exec("ALTER TABLE t ADD COLUMN v2 TEXT; CREATE TABLE places (id INTEGER PRIMARY KEY)");
    db.close();
    await openSteps(path, steps({ change: (schema) => schema.has("places") || schema.exec("CREATE TABLE places (id INTEGER PRIMARY KEY)") }));
    assert.deepEqual([read(path).version, columns(path), taken(path)], [2, ["a", "v2"], [1, 2, 3]]);
  });

  test("steps: a shape that is only understood is not made, and is opened where it is", async () => {
    const path = database(1);
    await openSteps(path, steps());
    const before = readFileSync(keptOf(path));
    const understands = steps({ isLocking: true });
    await openSteps(path, understands);
    assert.deepEqual([read(path).version, taken(path), readFileSync(keptOf(path))], [2, [1, 2], before]);
    await openSteps(path, steps(addV("v3")));
    assert.equal((await openSteps(path, understands)).reason, undefined);
    assert.equal(read(path).version, 3);
    const { reason, kept } = await openSteps(path, steps());
    assert.deepEqual([reason, kept.version], ["newer", 2]);
  });

  test("steps: a new database has them all, and no copy", async () => {
    const path = join(homes, `fresh-${++made}.sqlite`);
    await openSteps(path, [{ isLocking: true, change: (schema) => schema.exec("CREATE TABLE t (a)") }, { change: (schema) => schema.addColumn("t", "b", "TEXT") }]);
    assert.deepEqual([read(path).version, columns(path), taken(path), existsSync(keptOf(path))], [1, ["a", "b"], [1, 2], false]);
  });

  test("steps: a table made anew keeps the rows that refer to it, and a step that leaves one referring to none fails", async () => {
    const path = join(homes, `fresh-${++made}.sqlite`);
    const make = { isLocking: true, change: (schema) => schema.exec("CREATE TABLE t (a INTEGER PRIMARY KEY); CREATE TABLE u (a REFERENCES t ON DELETE CASCADE); INSERT INTO t VALUES (1); INSERT INTO u VALUES (1)") };
    const anew = (rows) => ({ isLocking: true, change: (schema) => schema.exec(`CREATE TABLE n (a INTEGER PRIMARY KEY, b TEXT); INSERT INTO n (a) SELECT a FROM t ${rows}; DROP TABLE t; ALTER TABLE n RENAME TO t`) });
    await openSteps(path, [make]);
    await assert.rejects(LiveDb.open(path, { steps: [make, anew("WHERE 0")] }), /refer to none/);
    await openSteps(path, [make, anew("")]);
    const db = new sqlite.DatabaseSync(path);
    assert.equal(db.prepare("SELECT count(*) AS n FROM u").get().n, 1);
    db.close();
  });

  test("a damaged database does not replace the copy", async (t) => {
    const path = await changedOnce();
    const db = new sqlite.DatabaseSync(path);
    db.enableDefensive?.(false);
    // An index that says it is over the table's pages: the quick check finds it, the file opens.
    db.exec("CREATE TABLE u (b); INSERT INTO u VALUES (1); PRAGMA writable_schema = ON; UPDATE sqlite_schema SET rootpage = (SELECT rootpage FROM sqlite_schema WHERE name = 't') WHERE name = 'u'");
    db.close();
    const before = readFileSync(keptOf(path));
    t.mock.method(console, "error", () => {});
    (await LiveDb.open(path, { newestVersion: 3 })).raw.close();
    assert.deepEqual(readFileSync(keptOf(path)), before);
  });
});
