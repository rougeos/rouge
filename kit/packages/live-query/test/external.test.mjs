// Commits by other connections (src/index.ts, `watchExternal`; T806): a live query follows them while
// it has a reader, however long the other connection stays open and wherever among the checks a commit
// lands, and nothing runs while nothing is written or nobody reads.
// The clock is stopped and moved by the tests, so nothing they judge rests on the machine's speed. The
// first ones use real files, processes and events, and move it no faster than real time; the others
// stand in for the watch.
import { mock, test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { spawn, spawnSync } from "node:child_process";
import { EventEmitter, once } from "node:events";
import fs, { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { syncBuiltinESMExports } from "node:module";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { fileURLToPath, pathToFileURL } from "node:url";

// Inside the package (gitignored by node_modules), so `react` resolves from kit's node_modules.
mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));
await build({
  stdin: {
    contents: 'export * from "./src/index.ts"; export { openSqliteSync } from "@rouge-kit/react/platform";',
    resolveDir: fileURLToPath(new URL("..", import.meta.url)),
    loader: "ts",
  },
  outfile: join(dir, "live.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  external: ["react", "react/*", "bun:sqlite", "bun:jsc", "node:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  logLevel: "error",
});
const { LiveDb, openSqliteSync } = await import(pathToFileURL(join(dir, "live.mjs")).href);

const LIST = "SELECT id, name FROM items ORDER BY id";
let made = 0;

/** A database followed from the start, and another connection to it that stays open. */
function followed(t, options) {
  const file = join(dir, `${++made}.db`);
  const db = new LiveDb(openSqliteSync(file, options));
  db.raw.exec("CREATE TABLE items (id INTEGER PRIMARY KEY, name TEXT); CREATE TABLE notes (name TEXT)");
  const other = new DatabaseSync(file);
  const stop = db.watchExternal(file);
  t.after(() => {
    stop();
    db.raw.close();
    if (other.isOpen) {
      other.close();
    }
  });
  const read = () => {
    const entry = db.entry(LIST, [], ["items"]);
    const leave = db.subscribe(entry, () => {});
    return { names: () => db.current(entry).map((r) => r.name).join(), leave };
  };
  const insert = (name, by = other) => by.exec(`INSERT INTO items (name) VALUES ('${name}')`);
  return { db, file, other, stop, read, insert };
}

/** Moves the clock a millisecond at a time: a timer that another sets counts from there. */
const pass = (ms) => {
  for (let i = 0; i < ms; i++) {
    mock.timers.tick(1);
  }
};
/** Lets the checks after a write, or after the start of the watch, pass. */
const settle = () => pass(10_000);

/** Commits to the database `file` with `commit` once no check is left from before, so that only the
 *  system's word of the write can bring one; and waits for `isSeen`. The clock keeps to real time
 *  meanwhile: a commit of another process can be read only once the disk has it, and a faster clock
 *  would be through all the checks before a slow one. The limit is only for giving up. */
const GIVE_UP_MS = 30_000;
async function seen(file, commit, isSeen, what) {
  // On macOS a watch begins at the event loop's next turn.
  await new Promise((r) => setImmediate(() => setImmediate(r)));
  settle();
  commit();
  const start = performance.now();
  let passed = 0;
  while (!isSeen()) {
    const now = Math.floor(performance.now() - start);
    if (now > GIVE_UP_MS) {
      assert.fail(`given up after ${GIVE_UP_MS / 1000} s waiting for ${what}; the file holds "${stored(file)}"`);
    }
    pass(now - passed);
    passed = now;
    await new Promise((r) => setImmediate(r));
  }
}

/** The names in the database, read by a connection of its own. */
function stored(file) {
  const db = new DatabaseSync(file, { readOnly: true });
  const names = db.prepare("SELECT name FROM items ORDER BY id").all().map((r) => r.name).join();
  db.close();
  return names;
}

function stopClock(t) {
  mock.timers.enable({ apis: ["setTimeout", "setInterval"] });
  t.after(() => mock.timers.reset());
}

test("commits by another process are seen while it keeps the database open", async (t) => {
  stopClock(t);
  const { file, read } = followed(t, { isShared: true });
  const list = read();
  const script = `
    const db = new (require("node:sqlite").DatabaseSync)(process.argv[1]);
    process.on("message", (name) => db.exec("INSERT INTO items (name) VALUES ('" + name + "')"));
    process.on("disconnect", () => process.exit());
    process.send("ready");`;
  const writer = spawn(process.execPath, ["--no-warnings", "-e", script, file], { stdio: ["ignore", "inherit", "inherit", "ipc"] });
  t.after(() => writer.kill());
  await once(writer, "message");
  for (const [name, all] of [["a", "a"], ["b", "a,b"], ["c", "a,b,c"]]) {
    await seen(file, () => writer.send(name), () => list.names() === all, `${name}, the other process still open`);
  }
  assert.equal(writer.exitCode, null);
});

test("commits by another connection of this process are seen while it stays open", async (t) => {
  stopClock(t);
  const { file, read, insert } = followed(t);
  const list = read();
  await seen(file, () => insert("a"), () => list.names() === "a", "a");
  await seen(file, () => insert("b"), () => list.names() === "a,b", "b");
});

// The last connection to close deletes the log that is watched; the app's own is never the last.
test("the log stays the same one when the other connections close and come again", async (t) => {
  stopClock(t);
  const { file, other, read, insert } = followed(t);
  const list = read();
  const { ino } = fs.statSync(`${file}-wal`);
  await seen(file, () => { insert("a"); other.close(); }, () => list.names() === "a", "a");
  const next = new DatabaseSync(file);
  t.after(() => next.close());
  next.exec("PRAGMA wal_checkpoint(TRUNCATE)");
  await seen(file, () => insert("b", next), () => list.names() === "a,b", "a commit of a later connection");
  assert.equal(fs.statSync(`${file}-wal`).ino, ino);
});

/** Stands in for the watch: `write` is a write to the log as the system tells of
 *  it, apart from the commit, which can be read only later. `checks` counts what was asked of SQLite. */
function staged(t, watch) {
  stopClock(t);
  const watches = [];
  mock.method(fs, "watch", watch ?? ((path, onWrite) => {
    const w = Object.assign(new EventEmitter(), { path, isOpen: true, write: onWrite, close: () => { w.isOpen = false; } });
    watches.push(w);
    return w;
  }));
  syncBuiltinESMExports();
  t.after(() => {
    mock.reset();
    syncBuiltinESMExports();
  });
  const f = followed(t);
  let checks = 0;
  const get = f.db.raw.get;
  f.db.raw.get = (sql, params) => {
    checks += sql === "PRAGMA data_version" ? 1 : 0;
    return get(sql, params);
  };
  const open = () => watches.filter((w) => w.isOpen);
  return {
    ...f,
    open,
    write: () => open().forEach((w) => w.write("change")),
    checks: () => {
      const n = checks;
      checks = 0;
      return n;
    },
  };
}
test("a commit between two checks is seen: a write starts them again", (t) => {
  const { read, insert, write } = staged(t);
  const list = read();
  settle();
  write();
  pass(240);
  write(); // the commit's own, before it can be read
  pass(10);
  insert("late");
  assert.equal(list.names(), "");
  pass(5);
  assert.equal(list.names(), "late");
});

test("a commit that can be read only seconds after its write is seen", (t) => {
  const { read, insert, write } = staged(t);
  const list = read();
  settle();
  write();
  pass(3000);
  insert("after the sync");
  pass(1000);
  assert.equal(list.names(), "after the sync");
});

test("a writer that does not stop is followed, at a few checks a second", (t) => {
  const { read, insert, write, checks } = staged(t);
  const list = read();
  settle();
  checks();
  for (let i = 0; i < 100; i++) {
    insert(`n${i}`);
    write();
    pass(10);
    if (i % 25 === 24) {
      assert.ok(list.names().split(",").length >= i - 20, `a quarter of a second behind at most, at ${i}`);
    }
  }
  // Each refresh reads the version once more.
  assert.ok(checks() <= 2 * 3 * 5, "three checks in a quarter of a second");
});

test("nothing runs while nothing is written", (t) => {
  const { read, write, checks } = staged(t);
  read();
  settle();
  write();
  checks();
  settle();
  assert.equal(checks(), 5);
  pass(100_000);
  assert.equal(checks(), 0);
});

test("a reader that throws when told of such a commit: the others are told, and nothing reaches the timer (T514)", (t) => {
  t.mock.method(console, "error", () => {});
  const { db, insert, write } = staged(t);
  const list = db.entry(LIST, [], ["items"]);
  let told = 0;
  db.subscribe(list, () => { throw new Error("reader broke"); });
  db.subscribe(list, () => told++);
  settle();
  insert("a");
  write();
  settle();
  assert.equal(told, 1);
  assert.equal(db.current(list).length, 1);
  assert.deepEqual(console.error.mock.calls.map((c) => c.arguments[1].message), ["reader broke"]);
});

test("without a reader nothing is watched; the next one reads what was committed meanwhile", async (t) => {
  const { read, insert, write, open, checks } = staged(t);
  assert.equal(open().length, 0, "before the first reader");
  const first = read();
  assert.equal(open().length, 1);
  write();
  first.leave();
  await Promise.resolve();
  assert.equal(open().length, 0, "after the last one");
  checks();
  settle();
  assert.equal(checks(), 0);
  insert("meanwhile");
  assert.equal(read().names(), "meanwhile");
  assert.equal(open().length, 1);
});

test("a commit between a render and the first reader's subscription is seen at once", (t) => {
  const { db, insert } = staged(t);
  const rendered = db.entry(LIST, [], ["items"]);
  insert("between");
  db.subscribe(rendered, () => {});
  assert.equal(db.current(rendered).length, 1);
});

test("a first reader inside a write transaction gets such a commit right after it", (t) => {
  const { db, insert } = staged(t);
  const rendered = db.entry(LIST, [], ["items"]);
  insert("between");
  db.transaction(() => db.subscribe(rendered, () => {}));
  pass(5);
  assert.equal(db.current(rendered).length, 1);
});

test("a reader that takes another's place keeps the watch", async (t) => {
  const { read, open } = staged(t);
  const first = read();
  const [watch] = open();
  first.leave();
  read();
  await Promise.resolve();
  assert.deepEqual(open(), [watch]);
});

test("once stopped, no check comes to a database that is closed", (t) => {
  const { db, read, stop, write, open } = staged(t);
  read();
  write();
  stop();
  assert.equal(open().length, 0);
  t.mock.method(db.raw, "get", () => assert.fail("a check after the stop"));
  settle();
});

test("where the log cannot be watched, it is checked every second while there is a reader", async (t) => {
  t.mock.method(console, "error", () => {});
  const { read, insert, checks } = staged(t, () => { throw new Error("too many watches"); });
  const list = read();
  insert("a");
  pass(1000);
  assert.equal(list.names(), "a");
  assert.equal(console.error.mock.callCount(), 1, "said once");
  list.leave();
  await Promise.resolve();
  checks();
  pass(10_000);
  assert.equal(checks(), 0);
});

test("a watch that ends by itself is replaced by the same", (t) => {
  t.mock.method(console, "error", () => {});
  const { read, insert, open } = staged(t);
  const list = read();
  open()[0].emit("error", new Error("the watch ended"));
  assert.equal(open().length, 0);
  insert("a");
  pass(1000);
  assert.equal(list.names(), "a");
});

test("a commit that a write of our own overtakes is told with it (T1699)", (t) => {
  const { db, read, insert, write } = staged(t);
  const list = read();
  settle();
  insert("theirs");
  db.run("INSERT INTO notes VALUES ('ours')", [], ["notes"]);
  assert.equal(list.names(), "theirs");
  // The system's word of the two comes now, and finds nothing more.
  const { queryRuns } = db.stats;
  write();
  settle();
  assert.equal(db.stats.queryRuns, queryRuns);
});

test("the same for a query that nobody reads at that moment (T1699)", async (t) => {
  const { db, insert } = staged(t);
  const kept = db.entry(LIST, [], ["items"]);
  await Promise.resolve();
  insert("theirs");
  db.run("INSERT INTO notes VALUES ('ours')", [], ["notes"]);
  db.subscribe(kept, () => {});
  assert.equal(db.current(kept).length, 1);
});

test("a write of our own alone runs only the queries of its tables", (t) => {
  const { db, read } = staged(t);
  read();
  settle();
  const { queryRuns } = db.stats;
  db.run("INSERT INTO notes VALUES ('ours')", [], ["notes"]);
  assert.equal(db.stats.queryRuns, queryRuns);
});

/** What another process gets that opens the file in the ordinary way and writes to it. */
function fromAnotherProcess(file) {
  const script = `
    const db = new (require("node:sqlite").DatabaseSync)(process.argv[1]);
    db.exec("INSERT INTO items (name) VALUES ('another process')");`;
  return spawnSync(process.execPath, ["--no-warnings", "-e", script, file], { encoding: "utf8" });
}

// The index of the log is what a full disk would end the app by (T1694): no file of it, nothing mapped.
test("a database of one process has its log's index in memory, and keeps other processes out", (t) => {
  // A name with every letter that means something in an address.
  const file = join(dir, "one process?#%41 ü.db");
  const db = new LiveDb(openSqliteSync(file));
  t.after(() => db.raw.close());
  db.raw.exec("CREATE TABLE items (id INTEGER PRIMARY KEY, name TEXT)");
  const second = new LiveDb(openSqliteSync(file));
  second.run("INSERT INTO items (name) VALUES ('second connection')", [], ["items"]);
  second.raw.close();
  assert.ok(fs.existsSync(`${file}-wal`), "the log is beside it");
  assert.ok(!fs.existsSync(`${file}-shm`), "and no index of it");
  assert.match(fromAnotherProcess(file).stderr, /database is locked/);
  assert.deepEqual(db.raw.all(LIST).map((r) => r.name), ["second connection"]);
});

test("the opening waits for the last start of the app, which is still ending", async (t) => {
  const file = join(dir, "last-start.db");
  const last = openSqliteSync(file);
  last.exec("CREATE TABLE items (id INTEGER PRIMARY KEY, name TEXT)");
  const script = `
    const { LiveDb, openSqliteSync } = await import(process.argv[1]);
    process.stdout.write("opening ");
    const db = new LiveDb(openSqliteSync(process.argv[2]));
    db.run("INSERT INTO items (name) VALUES ('next start')", [], ["items"]);
    process.stdout.write("wrote");`;
  const next = spawn(process.execPath, ["--no-warnings", "--input-type=module", "-e", script, pathToFileURL(join(dir, "live.mjs")).href, file], { stdio: ["ignore", "pipe", "inherit"] });
  t.after(() => next.kill());
  const ended = once(next, "close");
  let said = "";
  next.stdout.on("data", (d) => { said += d; });
  await once(next.stdout, "data");
  await new Promise((r) => setTimeout(r, 200));
  assert.equal(said, "opening ", "it waits while the last start has the file");
  last.close();
  await ended;
  assert.equal(said, "opening wrote");
});

test("a shared one lets another process write", (t) => {
  const { db, file } = followed(t, { isShared: true });
  assert.ok(fs.existsSync(`${file}-shm`));
  assert.equal(fromAnotherProcess(file).status, 0);
  assert.deepEqual(db.raw.all(LIST).map((r) => r.name), ["another process"]);
});
