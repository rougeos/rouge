// The spare room of an app's ordinary database (T2781): kept in `reserved`, given up for a write that
// is told the disk is full. The "full" here is made up; trial/small-writes.mjs fills a volume.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { cpSync, existsSync, mkdirSync, mkdtempSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
const homes = mkdtempSync(join(tmpdir(), "kit-spare-test-"));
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
/** This process is the app from now on, with new folders of its own. */
function be({ hasReserved = true } = {}) {
  const home = join(homes, `${++made}`, ID);
  const data = join(home, "data");
  const reserved = join(home, "reserved");
  mkdirSync(data, { recursive: true, mode: 0o700 });
  mkdirSync(reserved, { mode: 0o700 });
  Object.assign(process.env, { KIT_APP_ID: ID, XDG_DATA_HOME: data });
  if (hasReserved) process.env.ROUGE_RESERVED_DIR = reserved;
  else delete process.env.ROUGE_RESERVED_DIR;
  return { data, spare: join(reserved, "spare") };
}

const full = () => Object.assign(new Error("database or disk is full"), { code: "ERR_SQLITE_ERROR", errcode: 13 });
async function opened(path) {
  const db = await LiveDb.open(path);
  db.run("CREATE TABLE t (n INTEGER)", [], ["t"]);
  return db;
}
const count = (db) => db.get("SELECT count(*) AS n FROM t").n;
/** The next `times` statements that write a row are told that the disk is full. */
function fillFor(db, times) {
  const run = db.raw.run;
  db.raw.run = (...args) => {
    if (times-- > 0) throw full();
    return run(...args);
  };
}

test("a database in data has 1 MiB kept beside it in reserved, and no other has", async () => {
  const { data, spare } = be();
  const db = await opened(join(data, "a.sqlite"));
  assert.equal(statSync(spare).size, 1024 * 1024);
  assert.equal(db.get("PRAGMA wal_autocheckpoint").wal_autocheckpoint, 64);
  const other = be();
  await opened(join(homes, "elsewhere.sqlite"));
  await opened(":memory:");
  assert.equal(existsSync(other.spare), false);
  const none = be({ hasReserved: false });
  await opened(join(none.data, "a.sqlite"));
  assert.equal(existsSync(none.spare), false);
});

test("a write told the disk is full gives the room up and is made once", async () => {
  const { data, spare } = be();
  const db = await opened(join(data, "a.sqlite"));
  fillFor(db, 1);
  db.run("INSERT INTO t VALUES (1)", [], ["t"]);
  assert.equal(count(db), 1);
  assert.equal(existsSync(spare), false);
  // With no room left, the next one is told.
  fillFor(db, 1);
  assert.throws(() => db.run("INSERT INTO t VALUES (2)", [], ["t"]), isDiskFull);
  assert.equal(count(db), 1);
});

test("a transaction is undone whole and run once more", async () => {
  const { data } = be();
  const db = await opened(join(data, "a.sqlite"));
  let runs = 0;
  db.transaction(() => {
    db.run("INSERT INTO t VALUES (1)", [], ["t"]);
    if (++runs === 1) throw full();
  });
  assert.equal(runs, 2);
  assert.equal(count(db), 1);
});

test("a second refusal reaches the caller, and another fault is not tried again", async () => {
  const { data, spare } = be();
  const db = await opened(join(data, "a.sqlite"));
  assert.throws(() => db.transaction(() => {
    throw new Error("other");
  }), /other/);
  assert.equal(existsSync(spare), true);
  fillFor(db, 2);
  assert.throws(() => db.run("INSERT INTO t VALUES (1)", [], ["t"]), isDiskFull);
  assert.equal(count(db), 0);
});

test("the room given up is made again, a minute later at the soonest", async t => {
  const { data, spare } = be();
  const db = await opened(join(data, "a.sqlite"));
  let now = performance.now();
  t.mock.method(performance, "now", () => now);
  fillFor(db, 1);
  db.run("INSERT INTO t VALUES (1)", [], ["t"]);
  db.run("INSERT INTO t VALUES (2)", [], ["t"]);
  assert.equal(existsSync(spare), false);
  now += 60_000;
  db.run("INSERT INTO t VALUES (3)", [], ["t"]);
  assert.equal(statSync(spare).size, 1024 * 1024);
});

test("a database that believes the room is there still tries once more when another gave it up", async () => {
  const { data, spare } = be();
  const first = await opened(join(data, "a.sqlite"));
  const second = await opened(join(data, "b.sqlite"));
  fillFor(first, 1);
  first.run("INSERT INTO t VALUES (1)", [], ["t"]);
  assert.equal(existsSync(spare), false);
  fillFor(second, 1);
  second.run("INSERT INTO t VALUES (1)", [], ["t"]);
  assert.equal(count(second), 1);
  // Once: it knows now that there is none.
  fillFor(second, 1);
  assert.throws(() => second.run("INSERT INTO t VALUES (2)", [], ["t"]), isDiskFull);
});

// A snapshot or a backup holds `data` and not `reserved`, which the system then makes anew, or, where
// it cannot, does not name.
test("data restored without reserved opens with what it held", async () => {
  const before = be();
  const db = await opened(join(before.data, "a.sqlite"));
  db.run("INSERT INTO t VALUES (1)", [], ["t"]);
  // Copied while open, the log beside it, as a snapshot takes it.
  for (const hasReserved of [true, false]) {
    const restored = be({ hasReserved });
    cpSync(before.data, restored.data, { recursive: true });
    const again = await LiveDb.open(join(restored.data, "a.sqlite"));
    assert.equal(count(again), 1);
    again.run("INSERT INTO t VALUES (2)", [], ["t"]);
    assert.equal(count(again), 2);
    assert.equal(existsSync(restored.spare), hasReserved);
  }
});

test("a spare of the wrong size is made again at the open", async () => {
  for (const size of [0, 4096, 2 * 1024 * 1024]) {
    const { data, spare } = be();
    writeFileSync(spare, new Uint8Array(size));
    const db = await opened(join(data, "a.sqlite"));
    assert.equal(statSync(spare).size, 1024 * 1024, `from ${size}`);
    assert.equal(count(db), 0);
  }
});
