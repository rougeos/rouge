// The desktop's database as its program has it (src/index.ts), with the framework's own SQLite and live
// queries, each case in processes of its own, as there is one database a process. The source is compiled
// with esbuild first. The case where another process holds the file needs the native module, which reads
// the version of a file that has a log, and is skipped without it.
import { after, test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { DatabaseSync } from "node:sqlite";

const addon = process.env.KIT_ADDON ?? fileURLToPath(new URL("../../../../kit/target/addon/kit_node_host.node", import.meta.url));
const needsAddon = { skip: !existsSync(addon) && "no native module here" };

mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
const homes = mkdtempSync(join(tmpdir(), "t1864-database-"));
after(() => {
  rmSync(dir, { recursive: true, force: true });
  rmSync(homes, { recursive: true, force: true });
});
const bundle = join(dir, "database.mjs");
await build({
  stdin: {
    contents: 'export * from "./src/index.ts"; export { getDb, setDb, LiveDb } from "@rouge-kit/live-query"; export { openSqliteSync } from "@rouge-kit/react/platform";',
    resolveDir: fileURLToPath(new URL("..", import.meta.url)),
    loader: "ts",
  },
  outfile: bundle,
  bundle: true,
  platform: "node",
  format: "esm",
  external: ["react", "react/*", "bun:sqlite", "bun:jsc", "node:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  logLevel: "error",
});

const PRELUDE = `const m = await import(${JSON.stringify(pathToFileURL(bundle).href)});
  const table = name => ({ name, columns: "id TEXT PRIMARY KEY, value TEXT", file: "notices" });
  const say = value => process.stdout.write(JSON.stringify(value) + "\\n");`;

/** A process of its own over the person's folder `home`: what it says, and what it logs. */
function run(home, code) {
  const child = spawn(process.execPath, ["--input-type=module", "-e", `${PRELUDE}\n${code}`], {
    env: { ...process.env, HOME: home, KIT_ADDON: addon },
  });
  let out = "";
  let err = "";
  child.stdout.on("data", piece => (out += piece));
  child.stderr.on("data", piece => (err += piece));
  const ended = new Promise(resolve => child.on("close", status => resolve(status)));
  const lines = () => out.split("\n").filter(Boolean).map(line => JSON.parse(line));
  return {
    child,
    /** Its first line. */
    first: () =>
      new Promise((resolve, reject) => {
        child.stdout.on("data", () => out.includes("\n") && resolve(lines()[0]));
        void ended.then(() => reject(new Error(`it said nothing: ${err}`)));
      }),
    end: async () => {
      child.stdin.end();
      assert.equal(await ended, 0, err);
      return { said: lines(), logged: err.split("\n").filter(line => line.startsWith("[")) };
    },
  };
}

let made = 0;
function folder() {
  const home = join(homes, `${++made}`);
  const path = join(home, "config/cache/desktop/notices.db");
  mkdirSync(dirname(path), { recursive: true });
  return { home, path };
}
/** Every file of the database's folder, by name and contents. */
const snapshot = path => readdirSync(dirname(path)).sort().map(name => [name, createHash("sha256").update(readFileSync(join(dirname(path), name))).digest("hex")]);

test("a file of a newer version is left byte for byte, and what it would hold is in memory", async () => {
  const { home, path } = folder();
  const file = new DatabaseSync(path);
  file.exec("PRAGMA journal_mode = WAL; CREATE TABLE told (id TEXT PRIMARY KEY, value TEXT, more TEXT); PRAGMA user_version = 2");
  file.close();
  const before = snapshot(path);

  const { said, logged } = await run(home, `
    const store = await m.giveTables([table("told")]);
    store.put("told", { id: "a", value: "1" });
    say(store.all("told").length);`).end();
  assert.deepEqual(said, [1]);
  assert.deepEqual(snapshot(path), before);
  assert.deepEqual(logged, ["[notices] the file is of a newer version and is left as it is, so the notices are in memory only"]);
});

test("another process has the file: it is not moved, whatever is in it", needsAddon, async t => {
  const { home, path } = folder();
  const holder = run(home, `
    const store = await m.giveTables([table("told")]);
    store.put("told", { id: "a", value: "1" });
    say("held");
    for await (const chunk of process.stdin) {}`);
  // Also where the check fails: it would keep the test waiting for good.
  t.after(() => holder.child.kill("SIGKILL"));
  assert.equal(await holder.first(), "held");
  writeFileSync(path, "this is no database, and long enough to be read as one".repeat(100));
  const before = snapshot(path);

  const { said, logged } = await run(home, `
    const store = await m.giveTables([table("told")]);
    store.put("told", { id: "b", value: "2" });
    say(store.all("told").map(row => row.id));`).end();
  assert.deepEqual(said, [["b"]]);
  assert.deepEqual(snapshot(path), before);
  assert.equal(logged.length, 1);
  assert.match(logged[0], /^\[notices\] the file cannot be used, so the notices are in memory only: Error/);
  await holder.end();
});

test("the rows at the start are the file's, before the store has it and not after", async () => {
  const { home, path } = folder();
  const { said } = await run(home, `
    say(m.rowsAtStart(table("told")));
    const { readdirSync } = await import("node:fs");
    say(readdirSync(${JSON.stringify(dirname(path))}));
    const store = await m.giveTables([table("told")]);
    store.put("told", { id: "a", value: "1" });`).end();
  assert.deepEqual(said, [[], []], "no file: no rows, and none is made");

  const second = await run(home, `
    say(m.rowsAtStart(table("told")));
    const giving = m.giveTables([table("told")]);
    say(m.rowsAtStart(table("told")) ?? "ask the store");
    say((await giving).all("told"));`).end();
  assert.deepEqual(second.said, [[{ id: "a", value: "1" }], "ask the store", [{ id: "a", value: "1" }]]);
  assert.deepEqual(second.logged, []);
});

test("the rows at the start are read by name: a column not known is left out, and one that is missing has its default", async () => {
  const { home, path } = folder();
  const file = new DatabaseSync(path);
  file.exec("CREATE TABLE told (id TEXT PRIMARY KEY, newer TEXT); INSERT INTO told VALUES ('a', 'x'); PRAGMA user_version = 1");
  file.close();
  const before = snapshot(path);
  const { said, logged } = await run(home, `say(m.rowsAtStart({ ...table("told"), columns: "id TEXT PRIMARY KEY, value TEXT DEFAULT 'none'" }));`).end();
  assert.deepEqual([said, logged], [[[{ id: "a", value: "none" }]], []]);
  assert.deepEqual(snapshot(path), before);
});

test("a file that is not as this program knows it gives no rows at the start, and is left byte for byte", async () => {
  for (const make of [
    file => file.exec("CREATE TABLE told (id TEXT PRIMARY KEY, value TEXT); INSERT INTO told VALUES ('a', '1'); PRAGMA user_version = 2"),
    file => file.exec("CREATE TABLE other (id TEXT PRIMARY KEY); PRAGMA user_version = 1"),
    undefined,
  ]) {
    const { home, path } = folder();
    if (make) {
      const file = new DatabaseSync(path);
      make(file);
      file.close();
    } else {
      writeFileSync(path, "this is no database, and long enough to be read as one".repeat(100));
    }
    const before = snapshot(path);
    const { said, logged } = await run(home, 'say(m.rowsAtStart(table("told")) ?? "ask the store");').end();
    assert.deepEqual(said, ["ask the store"]);
    assert.deepEqual(logged, []);
    assert.deepEqual(snapshot(path), before);
  }
});

test("the rows at the start are read from the log of a program that was killed, and another's file is not waited for", needsAddon, async t => {
  const { home, path } = folder();
  const hold = `
    const store = await m.giveTables([table("told")]);
    store.put("told", { id: "a", value: "1" });
    say("held");
    for await (const chunk of process.stdin) {}`;
  const holder = run(home, hold);
  t.after(() => holder.child.kill("SIGKILL"));
  assert.equal(await holder.first(), "held");

  const ask = `
    const began = performance.now();
    say(m.rowsAtStart(table("told")) ?? "ask the store");
    say(performance.now() - began < 2000);`;
  assert.deepEqual((await run(home, ask).end()).said, ["ask the store", true]);

  const gone = new Promise(resolve => holder.child.on("close", resolve));
  holder.child.kill("SIGKILL");
  await gone;
  const before = snapshot(path);
  assert.ok(before.some(([name]) => name.endsWith("-wal")));
  assert.deepEqual((await run(home, ask).end()).said, [[{ id: "a", value: "1" }], true]);
  assert.deepEqual(snapshot(path), before);

  // The store after it keeps others out all the same.
  const next = run(home, `m.rowsAtStart(table("told")); ${hold}`);
  t.after(() => next.child.kill("SIGKILL"));
  assert.equal(await next.first(), "held");
  assert.deepEqual((await run(home, ask).end()).said, ["ask the store", true]);
  await next.end();
});

test("a part that gives its tables later makes no query of another run again", async () => {
  const { home } = folder();
  await run(home, `
    const store = await m.giveTables([table("first"), table("later")]);
    store.put("first", { id: "a", value: "1" });
    store.put("later", { id: "b", value: "2" });`).end();

  const { said } = await run(home, `
    await m.giveTables([table("first")]);
    const db = m.getDb();
    const entry = db.entry("SELECT * FROM first", [], ["first"]);
    let told = 0;
    db.subscribe(entry, () => (told += 1));
    const rows = db.current(entry);
    const runs = db.stats.queryRuns;
    const store = await m.giveTables([table("later")]);
    say({ read: store.all("later").length, runs: db.stats.queryRuns - runs, told, isSame: db.current(entry) === rows });`).end();
  assert.deepEqual(said, [{ read: 1, runs: 0, told: 0, isSame: true }]);
});

test("the database of the live queries is set once, and by nothing else", async () => {
  const other = 'new m.LiveDb(m.openSqliteSync(":memory:"))';
  const refused = code => `try { ${code}; say("taken"); } catch (error) { say(error.message.startsWith("setDb()") ? "refused" : error.message); }`;
  const after = run(folder().home, `
    await m.giveTables([table("told")]);
    ${refused(`m.setDb(${other})`)}`);
  const before = run(folder().home, `
    say("imported");
    m.setDb(${other});
    ${refused('m.giveTables([table("told")])')}`);
  assert.deepEqual((await after.end()).said, ["refused"]);
  assert.deepEqual((await before.end()).said, ["imported", "refused"]);
});
