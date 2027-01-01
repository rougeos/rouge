// A small database that two processes write (`LiveDb.open` with `isSmallShared`; T3106), each a real
// process with a live query over it: each follows the other's commits, neither loses a write or ends,
// and nothing runs while nothing is written. What a full disk does to it is trial/shared-full.mjs,
// which mounts a volume.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { setTimeout as sleep } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";

const addon = process.env.KIT_ADDON ?? fileURLToPath(new URL("../../../target/addon/kit_node_host.node", import.meta.url));
process.env.KIT_ADDON = addon;
// Emptying a damaged database is the native module's.
const needsAddon = { skip: !existsSync(addon) && "no native module here" };

mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));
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

const STEPS = [{ change: (schema) => schema.exec("CREATE TABLE IF NOT EXISTS setting (name TEXT PRIMARY KEY, value)") }];
const options = { isSmallShared: true, steps: STEPS };

// ---- The other process: the app, or the process of its page ----

const OTHER = `
  const { LiveDb } = await import(process.argv[1]);
  const db = await LiveDb.open(process.argv[2], {
    isSmallShared: true,
    steps: [{ change: (schema) => schema.exec("CREATE TABLE IF NOT EXISTS setting (name TEXT PRIMARY KEY, value)") }],
  });
  db.watchExternal(process.argv[2]);
  const entry = db.entry("SELECT name, value FROM setting ORDER BY name", [], ["setting"]);
  const now = () => performance.timeOrigin + performance.now();
  const values = () => Object.fromEntries(db.current(entry).map((row) => [row.name, row.value]));
  db.subscribe(entry, () => process.send({ told: now(), values: values() }));
  const set = (name, value) => db.run("INSERT INTO setting VALUES (?, ?) ON CONFLICT (name) DO UPDATE SET value = excluded.value", [name, value], ["setting"]);
  const does = {
    set({ name, value }) {
      const began = now();
      try {
        set(name, value);
        return { began, ms: Math.round(now() - began) };
      } catch (error) {
        return { began, ms: Math.round(now() - began), error: error.message };
      }
    },
    many({ prefix, count }) {
      const errors = [];
      for (let i = 0; i < count; i++) {
        try {
          set(prefix + i, i);
        } catch (error) {
          errors.push(error.message);
        }
      }
      return { errors };
    },
    values: () => ({ values: values(), stats: db.stats }),
    // A reading held open, as a long query of its own would be.
    hold({ ms }) {
      db.raw.exec("BEGIN");
      db.raw.get("SELECT count(*) FROM setting");
      process.send({ holding: true });
      Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms);
      db.raw.exec("COMMIT");
      return {};
    },
    // What was asked of SQLite since the last time.
    checks() {
      const n = checks;
      checks = 0;
      return { checks: n };
    },
  };
  let checks = 0;
  const get = db.raw.get;
  db.raw.get = (sql, params) => {
    checks += sql === "PRAGMA data_version" ? 1 : 0;
    return get(sql, params);
  };
  process.on("message", ({ id, op, ...args }) => process.send({ id, ...does[op](args) }));
  process.on("disconnect", () => process.exit());
  process.send({ ready: true });`;

async function other(t, file) {
  const child = spawn(process.execPath, ["--no-warnings", "--input-type=module", "-e", OTHER, pathToFileURL(bundle).href, file], {
    stdio: ["ignore", "inherit", "inherit", "ipc"],
  });
  t.after(() => child.kill());
  const ended = once(child, "exit");
  const told = [];
  const waiting = new Set();
  child.on("message", (message) => {
    if (message.told) told.push(message);
    for (const wait of waiting) wait(message);
  });
  /** The first message, from now on or already told, that `is` takes. */
  const next = (is, what, ms = 20_000) =>
    new Promise((resolve, reject) => {
      const timer = setTimeout(() => reject(new Error(`given up waiting for ${what}`)), ms);
      const wait = (message) => {
        if (!is(message)) return;
        clearTimeout(timer);
        waiting.delete(wait);
        resolve(message);
      };
      waiting.add(wait);
      ended.then(([code, signal]) => reject(new Error(`the process ended (${signal ?? code}) before ${what}`)));
    });
  await next((m) => m.ready, "its start");
  let id = 0;
  return {
    child,
    ask(op, args = {}) {
      const mine = ++id;
      const answer = next((m) => m.id === mine, op, 120_000);
      child.send({ id: mine, op, ...args });
      return answer;
    },
    next,
    /** When it was told of `name` holding `value`. */
    async sees(name, value) {
      const is = (m) => m.told && m.values[name] === value;
      return (told.find(is) ?? (await next(is, `${name} = ${value}`))).told;
    },
  };
}

let made = 0;
const fresh = () => join(dir, `${++made}.sqlite`);

test("each of two processes follows the other's change, and no file is mapped", async (t) => {
  const file = fresh();
  const app = await other(t, file);
  const page = await other(t, file);
  const took = [];
  for (let i = 1; i <= 20; i++) {
    const [from, to] = i % 2 ? [page, app] : [app, page];
    const { began, error } = await from.ask("set", { name: "size", value: i });
    assert.equal(error, undefined);
    took.push((await to.sees("size", i)) - began);
    // Past the quick checks of this write, so that the next one is seen by its own word, as a change
    // of a setting is. One that follows another sooner waits for the next check, a quarter second at most.
    await sleep(300);
  }
  took.sort((a, b) => a - b);
  t.diagnostic(`a change was seen by the other process after ${took[10].toFixed(1)} ms at the median of 20, ${took[19].toFixed(1)} ms at most`);
  // A few milliseconds as a rule. A file that cannot be watched is looked at once a second instead.
  assert.ok(took[10] < 200, `${took[10]} ms`);
  assert.ok(!existsSync(`${file}-shm`) && !existsSync(`${file}-wal`), "no log and no index of one");
});

test("two processes write a thousand times each at once: every write is there, and both live", async (t) => {
  const file = fresh();
  const app = await other(t, file);
  const page = await other(t, file);
  const began = performance.now();
  const said = await Promise.all([app.ask("many", { prefix: "a", count: 1000 }), page.ask("many", { prefix: "p", count: 1000 })]);
  t.diagnostic(`2000 writes by two processes in ${Math.round(performance.now() - began)} ms`);
  assert.deepEqual(said.map((s) => s.errors), [[], []]);
  for (const process of [app, page]) {
    // Told of the other's last, whenever that came.
    await process.sees("a999", 999);
    await process.sees("p999", 999);
    let values;
    for (let i = 0; i < 100; i++) {
      ({ values } = await process.ask("values"));
      if (Object.keys(values).length === 2000) break;
      await sleep(50);
    }
    assert.equal(Object.keys(values).length, 2000);
    assert.equal(process.child.exitCode, null);
  }
});

test("a writer waits while the other reads; past a second the write is refused and the old value stays", async (t) => {
  const file = fresh();
  const app = await other(t, file);
  const page = await other(t, file);
  await page.ask("set", { name: "size", value: 1 });
  await app.sees("size", 1);
  for (const [ms, isRefused] of [[300, false], [3000, true]]) {
    const held = app.ask("hold", { ms });
    await app.next((m) => m.holding, "the reading");
    const said = await page.ask("set", { name: "size", value: ms });
    t.diagnostic(`a write beside a reading of ${ms} ms took ${said.ms} ms${said.error ? `: ${said.error}` : ""}`);
    await held;
    if (isRefused) {
      assert.match(said.error, /locked/);
      assert.equal((await page.ask("values")).values.size, 300);
    } else {
      assert.equal(said.error, undefined);
      await app.sees("size", ms);
    }
  }
  await page.ask("set", { name: "size", value: 2 });
  await app.sees("size", 2);
});

/** This process's own database, and another connection that shuts its readers out, as another
 *  process's commit does. */
async function shutOut(t) {
  const file = fresh();
  const db = await LiveDb.open(file, options);
  const committing = new DatabaseSync(file);
  const stop = db.watchExternal(file);
  t.after(() => {
    stop();
    committing.close();
    db.raw.close();
  });
  const entry = db.entry("SELECT name, value FROM setting ORDER BY name", [], ["setting"]);
  let told = 0;
  db.subscribe(entry, () => told++);
  return { db, committing, values: () => db.current(entry).map((row) => `${row.name}=${row.value}`).join(), told: () => told };
}

test("a write that is saved does not fail because another commits just then; the queries run after", async (t) => {
  const { db, committing, values } = await shutOut(t);
  const exec = db.raw.exec;
  let isHeld = false;
  // Between the write's commit and the reading that publishes it.
  db.raw.exec = (sql) => {
    exec(sql);
    if (sql === "BEGIN" && !isHeld) {
      isHeld = true;
      committing.exec("BEGIN EXCLUSIVE");
    }
  };
  db.run("INSERT INTO setting VALUES ('size', 1)", [], ["setting"]);
  assert.ok(isHeld);
  assert.equal(values(), "");
  await sleep(200);
  committing.exec("COMMIT");
  await sleep(1500);
  assert.equal(values(), "size=1");
});

test("a look at another's change while it commits neither waits nor ends anything, and is made again", async (t) => {
  const { db, committing, values } = await shutOut(t);
  // Past the checks of the watch's start.
  await sleep(100);
  committing.exec("INSERT INTO setting VALUES ('size', 1); BEGIN EXCLUSIVE");
  let longest = 0;
  let last = performance.now();
  const beat = setInterval(() => {
    longest = Math.max(longest, performance.now() - last);
    last = performance.now();
  }, 5);
  // Longer than all the checks of the write, the last 4 s after it.
  await sleep(4500);
  clearInterval(beat);
  committing.exec("COMMIT");
  t.diagnostic(`the longest the thread stood still while it was shut out: ${Math.round(longest)} ms`);
  assert.ok(longest < 500, `stood still ${longest} ms`);
  // The last of the checks comes again, 3 s after.
  for (let i = 0; i < 100 && values() !== "size=1"; i++) await sleep(50);
  assert.equal(values(), "size=1");
  assert.equal(db.get("PRAGMA busy_timeout").timeout, 1000);
});

test("nothing runs while nothing is written", async (t) => {
  const file = fresh();
  const app = await other(t, file);
  const page = await other(t, file);
  await page.ask("set", { name: "size", value: 1 });
  await app.sees("size", 1);
  // The last check of a write comes 4 s after it.
  await sleep(6000);
  await app.ask("checks");
  await page.ask("checks");
  await sleep(5000);
  assert.deepEqual([(await app.ask("checks")).checks, (await page.ask("checks")).checks], [0, 0]);
});

test("a database that keeps a write-ahead log is refused and left as it was", async () => {
  const file = fresh();
  const main = new DatabaseSync(file);
  main.exec("PRAGMA journal_mode = WAL; CREATE TABLE items (name); INSERT INTO items VALUES ('kept')");
  main.close();
  const before = statSync(file).mtimeMs;
  await assert.rejects(LiveDb.open(file, options), /write-ahead log/);
  assert.equal(statSync(file).mtimeMs, before);
});

test("steps that lock are refused", async () => {
  await assert.rejects(LiveDb.open(fresh(), { isSmallShared: true, steps: [{ ...STEPS[0], isLocking: true }] }), /only ever gains/);
});

test("an older version opens what a newer one made, and leaves what it does not know", async (t) => {
  const file = fresh();
  const newer = await LiveDb.open(file, { isSmallShared: true, steps: [...STEPS, { change: (schema) => schema.addColumn("setting", "unit", "TEXT") }] });
  newer.run("INSERT INTO setting VALUES ('size', 1, 'pt')", [], ["setting"]);
  newer.raw.close();
  const older = await LiveDb.open(file, options);
  t.after(() => older.raw.close());
  older.run("UPDATE setting SET value = 2 WHERE name = 'size'", [], ["setting"]);
  assert.deepEqual({ ...older.get("SELECT * FROM setting") }, { name: "size", value: 2, unit: "pt" });
});

for (const [what, damage] of [
  ["that is no database", (file) => writeFileSync(file, "x".repeat(8192))],
  [
    "with broken pages",
    (file) => {
      const db = new DatabaseSync(file);
      db.exec("CREATE TABLE setting (name TEXT PRIMARY KEY, value); INSERT INTO setting VALUES ('a', zeroblob(20000))");
      db.close();
      // All but the first page, which holds the header and the list of tables.
      writeFileSync(file, readFileSync(file).fill(0x5a, 4096));
    },
  ],
]) {
  test(`a file ${what} is emptied: the defaults, and the app starts`, needsAddon, async (t) => {
    t.mock.method(console, "error", () => {});
    const file = fresh();
    damage(file);
    const db = await LiveDb.open(file, options);
    t.after(() => db.raw.close());
    assert.deepEqual(db.raw.all("SELECT * FROM setting"), []);
    db.run("INSERT INTO setting VALUES ('size', 1)", [], ["setting"]);
    assert.equal(db.raw.all("SELECT * FROM setting").length, 1);
  });
}
