// The database of an app's small state (`LiveDb.openState`, T2063) and `isDiskFull`, on a disk with
// room. What it does on a full one is shown by trial/full-volume.mjs, which mounts a volume. The cases
// that open one need the native module (KIT_ADDON, or a built target/addon) and are skipped without.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { execFileSync, spawn } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { DatabaseSync, StatementSync } from "node:sqlite";
import { setTimeout as sleep } from "node:timers/promises";
import { MessageChannel, receiveMessageOnPort, Worker } from "node:worker_threads";

const addon = process.env.KIT_ADDON ?? fileURLToPath(new URL("../../../target/addon/kit_node_host.node", import.meta.url));
const hasAddon = existsSync(addon);
process.env.KIT_ADDON = addon;
const needsAddon = { skip: !hasAddon && "no native module here" };

mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
const homes = mkdtempSync(join(tmpdir(), "kit-state-test-"));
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
const { LiveDb, isDiskFull } = await import(pathToFileURL(bundle).href);

const ID = "com.example.Notes";
let made = 0;
/** This process is the app from now on, with a new folder `reserved` of its own. */
function be() {
  const home = join(homes, `${++made}`, ID);
  const reserved = join(home, "reserved");
  mkdirSync(reserved, { recursive: true, mode: 0o700 });
  Object.assign(process.env, { KIT_APP_ID: ID, ROUGE_RESERVED_DIR: reserved });
  delete process.env.XDG_DATA_HOME;
  return reserved;
}

const rows = (db) => db.get("SELECT count(*) AS n FROM win").n;
/** Opens the state, with one row in a table. */
async function withRow() {
  const opened = await LiveDb.openState("windows.sqlite");
  opened.db.run("CREATE TABLE IF NOT EXISTS win (id INTEGER PRIMARY KEY)", [], ["win"]);
  opened.db.run("INSERT OR IGNORE INTO win VALUES (1)", [], ["win"]);
  return opened;
}

test("isDiskFull is true of a database that is full, and of nothing else", () => {
  const db = new DatabaseSync(":memory:");
  db.exec("CREATE TABLE t (b BLOB); PRAGMA max_page_count = 3");
  const thrown = (run) => {
    try {
      run();
    } catch (error) {
      return error;
    }
    assert.fail("nothing was thrown");
  };
  assert.equal(isDiskFull(thrown(() => db.exec("INSERT INTO t VALUES (zeroblob(100000))"))), true);
  assert.equal(isDiskFull(thrown(() => db.exec("INSERT INTO nowhere VALUES (1)"))), false);
  assert.equal(isDiskFull(Object.assign(new Error("database or disk is full"), { code: "SQLITE_FULL", errno: 13 })), true, "Bun's");
  assert.equal(isDiskFull(Object.assign(new Error("database is locked"), { code: "SQLITE_BUSY", errno: 5 })), false, "Bun's");
  for (const other of [undefined, null, "disk is full", new Error("database or disk is full"), Object.assign(new Error(), { code: "ENOSPC", errno: -28 })]) {
    assert.equal(isDiskFull(other), false, String(other));
  }
});

test("an app with no folder is told so, and nothing is made", async () => {
  const reserved = be();
  delete process.env.ROUGE_RESERVED_DIR;
  assert.deepEqual(await LiveDb.openState("windows.sqlite"), { reason: "noFolder" });
  assert.deepEqual(readdirSync(reserved), []);
});

test("it opens new, with its room in the file and in the log, and both stay when it closes", needsAddon, async () => {
  const reserved = be();
  const first = await withRow();
  assert.equal(first.isNew, true);
  assert.equal(first.path, join(reserved, "windows.sqlite"));
  first.db.raw.close();
  for (const file of ["windows.sqlite", "windows.sqlite-wal"]) assert.ok(statSync(join(reserved, file)).size >= 512 * 1024, file);
  const again = await LiveDb.openState("windows.sqlite");
  assert.equal(again.isNew, false);
  assert.equal(rows(again.db), 1);
  assert.equal(again.db.get("SELECT count(*) AS n FROM sqlite_schema").n, 1, "nothing of the room's own is left");
  again.db.raw.close();
});

test("a second connection of the same app opens and writes", needsAddon, async () => {
  be();
  const first = await withRow();
  const second = await LiveDb.openState("windows.sqlite");
  second.db.run("INSERT INTO win VALUES (2)", [], ["win"]);
  assert.equal(rows(first.db), 2);
  second.db.raw.close();
  first.db.raw.close();
});

test("an app cannot load an extension into it", needsAddon, async () => {
  be();
  const { db } = await withRow();
  assert.throws(() => db.raw.get("SELECT load_extension(?)", [addon]), /not authorized/);
  db.raw.close();
});

test("a damaged one, or one that is gone, is made anew and said to be new", needsAddon, async (t) => {
  t.mock.method(console, "error", () => {});
  const reserved = be();
  const path = join(reserved, "windows.sqlite");
  (await withRow()).db.raw.close();
  // Not a database at all, then one whose pages are broken behind a sound first one.
  for (const damage of [() => writeFileSync(path, "x".repeat(8192)), () => writeFileSync(path, Buffer.concat([readFileSync(path).subarray(0, 4096), Buffer.alloc(8192, 0x5a)]))]) {
    // The log holds the pages too: without it the file is what is read.
    rmSync(`${path}-wal`, { force: true });
    damage();
    const opened = await LiveDb.openState("windows.sqlite");
    assert.equal(opened.isNew, true);
    opened.db.raw.close();
    (await withRow()).db.raw.close();
  }
  rmSync(path);
  const gone = await LiveDb.openState("windows.sqlite");
  assert.equal(gone.isNew, true);
  gone.db.raw.close();
});

// The other process holds a write, or only has the file open, the ordinary way or as ours does.
for (const [what, statements] of [
  ["holds a write", 'db.exec("BEGIN IMMEDIATE; INSERT INTO win VALUES (7)")'],
  ["only has it open", 'db.exec("SELECT count(*) FROM win")'],
]) {
  for (const way of ["?vfs=unix-excl", ""]) {
    test(`one that another process ${what}${way ? "" : ", opened the ordinary way,"} is in use, told at once and left as it is`, needsAddon, async () => {
      const reserved = be();
      (await withRow()).db.raw.close();
      const path = join(reserved, "windows.sqlite");
      const holder = spawn(process.execPath, ["-e", `const { DatabaseSync } = require("node:sqlite");
        const db = new DatabaseSync(${JSON.stringify(`${pathToFileURL(path).href}${way}`)});
        ${statements}; console.log("held"); setInterval(() => {}, 1000);`], { stdio: ["ignore", "pipe", "inherit"] });
      await new Promise((resolve) => holder.stdout.once("data", resolve));
      try {
        const began = performance.now();
        assert.deepEqual(await LiveDb.openState("windows.sqlite"), { reason: "inUse" });
        const took = performance.now() - began;
        assert.ok(took < 100, `told after ${Math.round(took)} ms`);
      } finally {
        await new Promise((resolve) => holder.once("exit", resolve).kill("SIGKILL"));
      }
      const after = await LiveDb.openState("windows.sqlite");
      assert.equal(rows(after.db), 1, "nothing of the other's unfinished write, and nothing lost");
      after.db.raw.close();
    });
  }
}

test("the app's own second thread in the middle of a write does not keep it from opening", needsAddon, async () => {
  be();
  (await withRow()).db.raw.close();
  const gate = new Int32Array(new SharedArrayBuffer(4));
  const worker = new Worker(
    `const { workerData: { bundle, gate }, parentPort } = require("node:worker_threads");
     import(bundle).then(async ({ LiveDb }) => {
       const { db } = await LiveDb.openState("windows.sqlite");
       db.transaction(() => {
         db.run("INSERT INTO win VALUES (2)", [], ["win"]);
         parentPort.postMessage("writing");
         Atomics.wait(gate, 0, 0, 10000);
       });
       db.raw.close();
     });`,
    { eval: true, workerData: { bundle: pathToFileURL(bundle).href, gate }, env: process.env },
  );
  const ended = new Promise((resolve, reject) => worker.once("exit", resolve).once("error", reject));
  await new Promise((resolve) => worker.once("message", resolve));
  const opened = await LiveDb.openState("windows.sqlite");
  const seen = opened.db && rows(opened.db);
  Atomics.store(gate, 0, 1);
  Atomics.notify(gate, 0);
  await ended;
  assert.equal(seen, 1, opened.reason);
  assert.equal(rows(opened.db), 2);
  opened.db.raw.close();
});

// What each of two threads does in one round, at the same moment: open a new database, make the tables
// if they are not there, write a row of its own.
const FIRST_START = `const { workerData: { bundle, gate }, parentPort } = require("node:worker_threads");
  const { setTimeout: sleep } = require("node:timers/promises");
  import(bundle).then(async ({ LiveDb }) => {
    let db;
    parentPort.on("message", async ({ reserved, round, asksAgain }) => {
      if (reserved === undefined) return db?.raw.close(), (db = undefined), parentPort.postMessage({});
      process.env.ROUGE_RESERVED_DIR = reserved;
      parentPort.postMessage("ready");
      Atomics.wait(gate, 0, round - 1);
      try {
        let opened = await LiveDb.openState("windows.sqlite");
        // As the page tells an app to (app-structure.md, "The app's small state").
        for (let i = 0; asksAgain && opened.reason === "inUse" && i < 20; i++) opened = await sleep(250).then(() => LiveDb.openState("windows.sqlite"));
        db = opened.db;
        db?.run("CREATE TABLE IF NOT EXISTS win (id INTEGER PRIMARY KEY)", [], ["win"]);
        db?.run("INSERT INTO win VALUES (2)", [], ["win"]);
        parentPort.postMessage({ isNew: opened.isNew, reason: opened.reason });
      } catch (error) {
        parentPort.postMessage({ error: error.message });
      }
    });
  });`;

test("two threads that open a new one at once both get it, one at least as new, and both write: fifty rounds", needsAddon, async () => {
  const gate = new Int32Array(new SharedArrayBuffer(4));
  // The thread is given the environment as it is now: the app's id with it.
  be();
  const worker = new Worker(FIRST_START, { eval: true, workerData: { bundle: pathToFileURL(bundle).href, gate }, env: process.env });
  const answer = () => new Promise((resolve) => worker.once("message", resolve));
  worker.on("error", (error) => assert.fail(error));
  const wrong = [];
  try {
    for (let round = 1; round <= 50; round++) {
      const reserved = be();
      const ready = answer();
      worker.postMessage({ reserved, round, asksAgain: true });
      await ready;
      const theirs = answer();
      Atomics.store(gate, 0, round);
      Atomics.notify(gate, 0);
      // This side starts a little later each round, so that the two meet at different steps.
      for (const until = performance.now() + (round % 25) * 0.2; performance.now() < until; );
      let mine;
      let opened;
      try {
        opened = await LiveDb.openState("windows.sqlite");
        // One is told "inUse" where the other takes long to make the file, on a slow disk: it asks again.
        for (let i = 0; opened.reason === "inUse" && i < 20; i++) opened = await sleep(250).then(() => LiveDb.openState("windows.sqlite"));
        opened.db?.run("CREATE TABLE IF NOT EXISTS win (id INTEGER PRIMARY KEY)", [], ["win"]);
        opened.db?.run("INSERT INTO win VALUES (1)", [], ["win"]);
        mine = { isNew: opened.isNew, reason: opened.reason };
      } catch (error) {
        mine = { error: error.message };
      }
      const other = await theirs;
      const written = opened?.db ? rows(opened.db) : undefined;
      if (mine.reason || other.reason || mine.error || other.error || !(mine.isNew || other.isNew) || written !== 2) {
        wrong.push({ round, mine, other, written });
      }
      opened?.db?.raw.close();
      const closed = answer();
      worker.postMessage({});
      await closed;
    }
  } finally {
    await worker.terminate();
  }
  assert.deepEqual(wrong.slice(0, 8), [], `${wrong.length} rounds of 50`);
});

// ---- Two at once, each step of one held while the other runs (T2130) ----

// What the other does: open the state, write a row of its own if it gets it.
const OTHER = `async (bundle) => {
  const { LiveDb } = await import(bundle);
  const opened = await LiveDb.openState("windows.sqlite");
  opened.db?.run("CREATE TABLE IF NOT EXISTS win (id INTEGER PRIMARY KEY)", [], ["win"]);
  opened.db?.run("INSERT OR IGNORE INTO win VALUES (9)", [], ["win"]);
  opened.db?.raw.close();
  return opened.reason ?? "written";
}`;

/** Runs the other to its end while this thread stands still, as a program or as a thread of this one. */
const others = {
  program: () => execFileSync(process.execPath, ["-e", `(${OTHER})(${JSON.stringify(pathToFileURL(bundle).href)}).then((said) => process.stdout.write(said))`], { encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] }),
  thread() {
    const gate = new Int32Array(new SharedArrayBuffer(4));
    const { port1, port2 } = new MessageChannel();
    const worker = new Worker(
      `const { workerData: { bundle, gate, port } } = require("node:worker_threads");
       console.error = () => {};
       (${OTHER})(bundle).catch((error) => error.message).then((said) => { port.postMessage(said); Atomics.store(gate, 0, 1); Atomics.notify(gate, 0); });`,
      { eval: true, workerData: { bundle: pathToFileURL(bundle).href, gate, port: port2 }, transferList: [port2], env: process.env },
    );
    Atomics.wait(gate, 0, 0, 10_000);
    const said = receiveMessageOnPort(port1)?.message;
    worker.unref();
    return said;
  },
};

/** Puts `step` around `method` of every connection of this thread until the test ends. */
function around(t, method, step) {
  const real = DatabaseSync.prototype[method];
  t.mock.method(DatabaseSync.prototype, method, function (...args) {
    return step.call(this, () => real.apply(this, args), ...args);
  });
}
/** Runs `run` once, after the next connection closes. */
function afterClose(t, run) {
  const seen = { isDone: false };
  around(t, "close", (close) => {
    close();
    if (!seen.isDone) {
      seen.isDone = true;
      seen.said = run();
    }
  });
  return seen;
}
/** The next room is not to be had: SQLite's own "full". */
function full(t) {
  let isDone = false;
  around(t, "exec", function (exec, sql) {
    if (sql === "BEGIN IMMEDIATE" && !isDone) {
      isDone = true;
      this.exec("PRAGMA max_page_count = 1");
    }
    return exec();
  });
}

const DAMAGE = {
  "that is no database": (path) => writeFileSync(path, "x".repeat(8192)),
  // The first page, which names the tables, stays.
  "with broken pages": (path) => writeFileSync(path, Buffer.concat([readFileSync(path).subarray(0, 4096), Buffer.alloc(statSync(path).size - 4096, 0x5a)])),
};
async function damaged(damage) {
  const path = join(be(), "windows.sqlite");
  (await withRow()).db.raw.close();
  rmSync(`${path}-wal`);
  DAMAGE[damage](path);
  return path;
}
/** The ids in the database, as the next start finds them. */
async function found() {
  const opened = await LiveDb.openState("windows.sqlite");
  const ids = opened.db.raw.all("SELECT id FROM win ORDER BY id").map((row) => row.id);
  opened.db.raw.close();
  return ids;
}

for (const kind of ["program", "thread"]) {
  for (const damage of Object.keys(DAMAGE)) {
    test(`a ${kind} that makes a database ${damage} anew while this one is about to keeps what it wrote`, needsAddon, async (t) => {
      t.mock.method(console, "error", () => {});
      await damaged(damage);
      const other = afterClose(t, others[kind]);
      const opened = await LiveDb.openState("windows.sqlite");
      opened.db?.raw.close();
      t.mock.restoreAll();
      assert.equal(other.said, "written");
      assert.equal(opened.reason, undefined);
      assert.deepEqual(await found(), [9]);
    });

    test(`a ${kind} that comes while this one empties a database ${damage} waits or is told "inUse"`, needsAddon, async (t) => {
      t.mock.method(console, "error", () => {});
      await damaged(damage);
      let said;
      around(t, "exec", (exec, sql) => {
        if (sql === "VACUUM") said = others[kind]();
        return exec();
      });
      const opened = await LiveDb.openState("windows.sqlite");
      opened.db?.raw.close();
      t.mock.restoreAll();
      assert.equal(opened.reason, undefined);
      assert.equal(said, "inUse");
    });
  }

  test(`on a full disk, what a ${kind} has made since this one gave up stays`, needsAddon, async (t) => {
    be();
    full(t);
    const other = afterClose(t, others[kind]);
    assert.deepEqual(await LiveDb.openState("windows.sqlite"), { reason: "noRoom" });
    t.mock.restoreAll();
    assert.equal(other.said, "written");
    assert.deepEqual(await found(), [9]);
  });
}

test("on a full disk, a database that another connection has just made and has open stays", needsAddon, async (t) => {
  const path = join(be(), "windows.sqlite");
  const first = new DatabaseSync(`${pathToFileURL(path).href}?vfs=unix-excl`);
  first.exec("PRAGMA journal_mode = WAL");
  full(t);
  assert.deepEqual(await LiveDb.openState("windows.sqlite"), { reason: "noRoom" });
  t.mock.restoreAll();
  first.exec("CREATE TABLE win (id INTEGER PRIMARY KEY); INSERT INTO win VALUES (1)");
  first.close();
  assert.deepEqual(await found(), [1]);
});

test("a damaged one that another connection has open is in use, and left as it is", needsAddon, async (t) => {
  t.mock.method(console, "error", () => {});
  const path = await damaged("with broken pages");
  const holder = new DatabaseSync(`${pathToFileURL(path).href}?vfs=unix-excl`);
  holder.prepare("SELECT name FROM sqlite_schema").all();
  const before = readFileSync(path);
  assert.deepEqual(await LiveDb.openState("windows.sqlite"), { reason: "inUse" });
  assert.deepEqual(readFileSync(path), before);
  holder.close();
  const emptied = await LiveDb.openState("windows.sqlite");
  assert.equal(emptied.isNew, true, "emptied once nobody has it");
  emptied.db.raw.close();
});

test("two threads that open a damaged one at once lose nothing that either wrote: twenty rounds", needsAddon, async (t) => {
  t.mock.method(console, "error", () => {});
  const gate = new Int32Array(new SharedArrayBuffer(4));
  be();
  const worker = new Worker(`console.error = () => {};\n${FIRST_START}`, { eval: true, workerData: { bundle: pathToFileURL(bundle).href, gate }, env: process.env });
  const answer = () => new Promise((resolve) => worker.once("message", resolve));
  const wrong = [];
  try {
    for (let round = 1; round <= 20; round++) {
      const path = await damaged(Object.keys(DAMAGE)[round % 2]);
      const ready = answer();
      worker.postMessage({ reserved: join(path, ".."), round });
      await ready;
      const theirs = answer();
      Atomics.store(gate, 0, round);
      Atomics.notify(gate, 0);
      // Every fourth round both begin together.
      for (const until = performance.now() + (round % 4) * 0.3; performance.now() < until; );
      const opened = await LiveDb.openState("windows.sqlite");
      opened.db?.run("CREATE TABLE IF NOT EXISTS win (id INTEGER PRIMARY KEY)", [], ["win"]);
      opened.db?.run("INSERT INTO win VALUES (1)", [], ["win"]);
      const other = await theirs;
      const ids = opened.db?.raw.all("SELECT id FROM win ORDER BY id").map((row) => row.id);
      const expected = other.reason ? [1] : [1, 2];
      if (other.error || (opened.reason && other.reason) || (ids && ids.join() !== expected.join())) wrong.push({ round, mine: opened.reason, other, ids });
      opened.db?.raw.close();
      const closed = answer();
      worker.postMessage({});
      await closed;
    }
  } finally {
    await worker.terminate();
  }
  assert.deepEqual(wrong.slice(0, 8), [], `${wrong.length} rounds of 20`);
});

test("a program that dies while it empties a damaged one leaves the next to do it", needsAddon, async (t) => {
  t.mock.method(console, "error", () => {});
  await damaged("that is no database");
  const code = `const { DatabaseSync } = require("node:sqlite");
    const exec = DatabaseSync.prototype.exec;
    DatabaseSync.prototype.exec = function (sql) { if (sql === "VACUUM") process.kill(process.pid, "SIGKILL"); return exec.call(this, sql); };
    import(${JSON.stringify(pathToFileURL(bundle).href)}).then(({ LiveDb }) => LiveDb.openState("windows.sqlite"));`;
  assert.throws(() => execFileSync(process.execPath, ["-e", code], { stdio: "ignore" }), { signal: "SIGKILL" });
  const opened = await LiveDb.openState("windows.sqlite");
  assert.equal(opened.isNew, true, opened.reason);
  opened.db.raw.close();
});

for (const [where, isAtInsert] of [["at the insert", true], ["once the room is written", false]]) {
  test(`a disk that is full ${where}: the next start with room gets its room, and the file is not made twice as large`, needsAddon, async (t) => {
    const path = join(be(), "windows.sqlite");
    if (isAtInsert) full(t);
    else {
      // The second time it is asked for: after the commit, with the room's own table left there.
      let asked = 0;
      around(t, "exec", (exec, sql) => {
        if (sql === "DROP TABLE IF EXISTS kit_room" && ++asked === 2) throw Object.assign(new Error("database or disk is full"), { code: "ERR_SQLITE_ERROR", errcode: 13 });
        return exec();
      });
    }
    assert.deepEqual(await LiveDb.openState("windows.sqlite"), { reason: "noRoom" });
    t.mock.restoreAll();
    const opened = await LiveDb.openState("windows.sqlite");
    assert.equal(opened.isNew, true, opened.reason);
    assert.equal(opened.db.get("SELECT count(*) AS n FROM sqlite_schema").n, 0);
    opened.db.raw.close();
    const size = statSync(path).size;
    assert.ok(size >= 512 * 1024 && size < 768 * 1024, `${size}`);
    assert.ok(statSync(`${path}-wal`).size >= 512 * 1024);
  });
}

// ---- The log stays in its room, however many write (T2063) ----

const WRITES_BODY = `(db, count) => {
  for (let i = 1; i <= count; i++) {
    const write = (n) => db.run("INSERT OR REPLACE INTO win VALUES (?, ?)", [n % 20, "x".repeat(60 + ((n * 37) % 300))], ["win"]);
    // Every tenth is a transaction of several.
    if (i % 10) write(i);
    else db.transaction(() => [0, 1, 2, 3].forEach((more) => write(i + more)));
  }
}`;
const writes = new Function(`return ${WRITES_BODY}`)();
const WRITER = `const { workerData: { bundle, gate }, parentPort } = require("node:worker_threads");
  import(bundle).then(async ({ LiveDb }) => {
    const { db } = await LiveDb.openState("windows.sqlite");
    parentPort.on("message", ({ round, count }) => {
      if (!count) return db.raw.close(), parentPort.close();
      Atomics.wait(gate, 0, round - 1);
      try {
        (${WRITES_BODY})(db, count);
        parentPort.postMessage({});
      } catch (error) {
        parentPort.postMessage({ error: error.message });
      }
    });
    parentPort.postMessage({});
  });`;

async function withTable() {
  const path = join(be(), "windows.sqlite");
  const { db } = await LiveDb.openState("windows.sqlite");
  db.run("CREATE TABLE win (id INTEGER PRIMARY KEY, state TEXT)", [], ["win"]);
  return { db, path, length: () => statSync(`${path}-wal`).size };
}

for (const writers of [2, 3]) {
  test(`${writers} connections that write without a pause leave the log as long as it was: ten rounds`, needsAddon, async () => {
    const { db, length } = await withTable();
    const before = length();
    const gate = new Int32Array(new SharedArrayBuffer(4));
    const threads = Array.from({ length: writers - 1 }, () => new Worker(WRITER, { eval: true, workerData: { bundle: pathToFileURL(bundle).href, gate }, env: process.env }));
    const answer = (worker) => new Promise((resolve, reject) => worker.once("message", resolve).once("error", reject));
    try {
      await Promise.all(threads.map(answer));
      for (let round = 1; round <= 10; round++) {
        const theirs = threads.map(answer);
        for (const worker of threads) worker.postMessage({ round, count: 200 });
        Atomics.store(gate, 0, round);
        Atomics.notify(gate, 0);
        writes(db, 200);
        assert.deepEqual(await Promise.all(theirs), threads.map(() => ({})), `round ${round}`);
        assert.equal(length(), before, `round ${round}`);
      }
      await Promise.all(threads.map((worker) => new Promise((resolve) => worker.once("exit", resolve).postMessage({}))));
    } finally {
      // One left running would keep the test's process from ever ending.
      await Promise.all(threads.map((worker) => worker.terminate()));
    }
    db.raw.close();
    assert.equal(length(), before, "kept when the last one closes");
  });
}

test("with a reading held open a write is still made, after no long wait", needsAddon, async () => {
  const { db } = await withTable();
  const reader = await LiveDb.openState("windows.sqlite");
  reader.db.raw.exec("BEGIN");
  reader.db.raw.get("SELECT count(*) FROM win");
  let longest = 0;
  // Well past the point where the log would be started over, and still inside its room.
  for (let i = 1; i <= 100; i++) {
    const began = performance.now();
    assert.equal(db.run("INSERT OR REPLACE INTO win VALUES (?, 'x')", [i % 5], ["win"]).changes, 1);
    longest = Math.max(longest, performance.now() - began);
  }
  assert.ok(longest >= 90 && longest < 400, `the longest write took ${Math.round(longest)} ms`);
  reader.db.raw.close();
  const began = performance.now();
  writes(db, 100);
  assert.ok(performance.now() - began < 5000, "and no wait once the reading has ended");
  db.raw.close();
});

for (const [what, sql] of [["asking how long the log is", "PRAGMA wal_checkpoint(NOOP)"], ["starting the log over", "PRAGMA wal_checkpoint(RESTART)"]]) {
  test(`where ${what} throws, the write is made, and the next one waits for others as before`, needsAddon, async (t) => {
    const { db } = await withTable();
    const real = StatementSync.prototype.get;
    let thrown = 0;
    t.mock.method(StatementSync.prototype, "get", function (...args) {
      // A log said to be long, so that the write goes on to start it over.
      if (sql.includes("RESTART") && this.sourceSQL.includes("NOOP")) return { busy: 0, log: 1000, checkpointed: 0 };
      if (this.sourceSQL === sql && !thrown) {
        thrown++;
        throw Object.assign(new Error("disk I/O error"), { code: "ERR_SQLITE_ERROR", errcode: 10 });
      }
      return real.apply(this, args);
    });
    assert.equal(db.run("INSERT OR REPLACE INTO win VALUES (1, 'x')", [], ["win"]).changes, 1);
    assert.equal(thrown, 1);
    assert.equal(db.raw.get("PRAGMA busy_timeout").timeout, 1000);
    t.mock.restoreAll();
    writes(db, 20);
    db.raw.close();
  });
}
