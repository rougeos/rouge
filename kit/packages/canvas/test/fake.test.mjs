// The fake data helpers: fixture databases (with live queries), time and requests.
// The sources are compiled with esbuild first: live-query uses TypeScript that Node's type
// stripping refuses (parameter properties).
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

// Inside the package (gitignored by node_modules), so `react` resolves from kit's node_modules.
mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
await build({
  stdin: { contents: 'export * from "./src/fake.ts"; export { entry, isEntry, sizeOf } from "./src/entry.ts";', resolveDir: fileURLToPath(new URL("..", import.meta.url)), loader: "ts" },
  outfile: join(dir, "fake.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  packages: "bundle",
  external: ["react", "bun:sqlite", "bun:jsc", "node:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  logLevel: "error",
});
const { fixtureDb, fixtureDbSync, fixtureKey, fakeRequest, toDate, later, DEFAULT_NOW, entry, isEntry, sizeOf } = await import(pathToFileURL(join(dir, "fake.mjs")).href);
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));

test("a fixture database from SQL, written to and read back", async () => {
  const db = await fixtureDb("CREATE TABLE t (id INTEGER PRIMARY KEY, v TEXT); INSERT INTO t (v) VALUES ('a'), ('b');");
  assert.equal(db.raw.all("SELECT v FROM t ORDER BY id").map((r) => r.v).join(), "a,b");
  // A live query re-runs after a write through `run`, and keeps unchanged rows' identity.
  const e = db.entry("SELECT id, v FROM t ORDER BY id", [], ["t"]);
  const before = e.result;
  let calls = 0;
  db.subscribe(e, () => calls++);
  db.run("UPDATE t SET v = 'c' WHERE id = 2", [], ["t"]);
  assert.equal(calls, 1);
  assert.equal(e.result[0], before[0], "the unchanged row is the same object");
  assert.equal(e.result[1].v, "c");
  db.raw.close();
});

test("a fixture database made in the caller's pass (no await), as the canvas makes it", () => {
  const db = fixtureDbSync("CREATE TABLE t (id INTEGER PRIMARY KEY, v TEXT); INSERT INTO t (v) VALUES ('a');");
  assert.equal(typeof db.then, "undefined", "not a promise");
  assert.equal(db.raw.get("SELECT v FROM t").v, "a");
  db.raw.close();
});

test("a fixture database from a function; each one is new", async () => {
  const fill = (db) => db.raw.exec("CREATE TABLE n (x INTEGER); INSERT INTO n VALUES (1);");
  const a = await fixtureDb(fill);
  const b = await fixtureDb(fill);
  a.run("INSERT INTO n VALUES (2)", [], ["n"]);
  assert.equal(a.raw.get("SELECT count(*) AS c FROM n").c, 2);
  assert.equal(b.raw.get("SELECT count(*) AS c FROM n").c, 1, "databases are not shared");
  assert.equal(fixtureKey(fill), fixtureKey(fill));
  assert.notEqual(fixtureKey("A"), fixtureKey("B"));
  assert.equal(fixtureKey(undefined), "");
  a.raw.close();
  b.raw.close();
});

test("fake time", () => {
  assert.equal(toDate(undefined).toISOString(), new Date(DEFAULT_NOW).toISOString());
  assert.equal(toDate("2026-03-02T08:15:00Z").getTime(), Date.UTC(2026, 2, 2, 8, 15));
  const now = toDate(0);
  assert.equal(later(now, { days: 1, hours: -1, minutes: 30, seconds: 5 }).getTime(), ((24 - 1) * 60 + 30) * 60000 + 5000);
  assert.throws(() => toDate("not a date"), /not a time/);
});

test("fake requests resolve, fail, never settle, and settle at once in snapshots", async () => {
  const t0 = Date.now();
  assert.equal(await fakeRequest(42, { delay: 30 }), 42);
  assert.ok(Date.now() - t0 >= 25);
  assert.deepEqual(await fakeRequest(() => ["a"], { delay: 0 }), ["a"]);
  await assert.rejects(fakeRequest(1, { delay: 0, fail: "no network" }), /no network/);
  await assert.rejects(fakeRequest(1, { delay: 0, fail: true }), /failed/);
  const never = fakeRequest(1, { delay: Infinity });
  const r = await Promise.race([never.then(() => "settled"), new Promise((res) => setTimeout(() => res("pending"), 50))]);
  assert.equal(r, "pending");
  const ac = new AbortController();
  const p = fakeRequest(1, { delay: 1000, signal: ac.signal });
  ac.abort();
  await assert.rejects(p, /aborted/);
  globalThis.__kitCanvasSettle = true;
  try {
    const t1 = Date.now();
    assert.equal(await fakeRequest("x", { delay: 5000 }), "x");
    assert.ok(Date.now() - t1 < 1000);
  } finally {
    delete globalThis.__kitCanvasSettle;
  }
});

test("entries and stage sizes", () => {
  const a = entry("A", () => null, { size: "popup", group: "G" });
  const b = entry("B", () => null);
  assert.ok(isEntry(a) && !isEntry({ title: "x" }));
  assert.ok(b.seq > a.seq, "declaration order is kept");
  assert.deepEqual(sizeOf("popup"), [320, 240]);
  assert.deepEqual(sizeOf([10, 20]), [10, 20]);
  assert.equal(sizeOf("free"), null);
  assert.equal(sizeOf(undefined), null);
});
