// A database that a newer version of the app made (`newestVersion`, T2102): refused, and left byte for
// byte with its folder. The cases with a log left behind need the native module and are skipped without.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { execFileSync, spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { DatabaseSync } from "node:sqlite";

const addon = process.env.KIT_ADDON ?? fileURLToPath(new URL("../../../target/addon/kit_node_host.node", import.meta.url));
process.env.KIT_ADDON = addon;
const needsAddon = { skip: !existsSync(addon) && "no native module here" };

mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
const homes = mkdtempSync(join(tmpdir(), "kit-newer-test-"));
process.on("exit", () => {
  rmSync(dir, { recursive: true, force: true });
  rmSync(homes, { recursive: true, force: true });
});
const bundle = join(dir, "live.mjs");
await build({
  stdin: { contents: 'export * from "./src/index.ts"; export { emptyIfDamaged } from "@rouge-kit/react/platform";', resolveDir: fileURLToPath(new URL("..", import.meta.url)), loader: "ts" },
  outfile: bundle,
  bundle: true,
  platform: "node",
  format: "esm",
  external: ["react", "react/*", "bun:sqlite", "bun:jsc", "node:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  logLevel: "error",
});
const { LiveDb, emptyIfDamaged } = await import(pathToFileURL(bundle).href);

let made = 0;
/** A database at version 8 in a folder of its own, as a newer version left it: closed, or its process
 *  killed with the log left, the 8 then in the log alone and 7 still in the file. */
function newer({ mode, isKilled = false }) {
  const folder = join(homes, `${++made}`);
  mkdirSync(folder);
  const path = join(folder, "windows.sqlite");
  const code = `const { DatabaseSync } = require("node:sqlite");
    const db = new DatabaseSync(${JSON.stringify(`${pathToFileURL(path).href}?vfs=unix-excl`)});
    db.exec("PRAGMA journal_mode = ${mode}; CREATE TABLE t (a); PRAGMA user_version = 7; PRAGMA wal_checkpoint; INSERT INTO t VALUES (1); PRAGMA user_version = 8");
    ${isKilled ? 'process.kill(process.pid, "SIGKILL")' : "db.close()"}`;
  try {
    execFileSync(process.execPath, ["-e", code], { stdio: "ignore" });
  } catch (error) {
    assert.equal(error.signal, "SIGKILL");
  }
  return path;
}
/** Every file of the database's folder, by name and contents. */
const snapshot = (path) => readdirSync(join(path, "..")).sort().map((name) => [name, createHash("sha256").update(readFileSync(join(path, "..", name))).digest("hex")]);
const NEWER = { reason: "newer", found: 8, newest: 7 };

async function refusesAndLeaves(path) {
  const before = snapshot(path);
  assert.deepEqual(await LiveDb.open(path, { newestVersion: 7 }), NEWER);
  assert.deepEqual(snapshot(path), before);
}

test("a newer one in DELETE mode is refused and left, with its mode", async () => {
  const path = newer({ mode: "DELETE" });
  await refusesAndLeaves(path);
});

test("a newer one in WAL mode, closed, is refused and left", async () => {
  await refusesAndLeaves(newer({ mode: "WAL" }));
});

test("a newer one whose log is left, the version in the log alone, is refused and left with its log", needsAddon, async () => {
  const path = newer({ mode: "WAL", isKilled: true });
  assert.equal(readFileSync(path).readUInt32BE(60), 7, "the file alone says 7");
  assert.ok(readFileSync(`${path}-wal`).length > 0);
  await refusesAndLeaves(path);
});

test("a version the app knows opens and writes, with a log left too", needsAddon, async () => {
  const path = newer({ mode: "WAL", isKilled: true });
  const db = await LiveDb.open(path, { newestVersion: 8 });
  db.run("INSERT INTO t VALUES (2)", [], ["t"]);
  assert.equal(db.get("SELECT count(*) AS n FROM t").n, 2);
  db.raw.close();
});

test("without a newest version a newer one opens as ever, and a missing one is made", async () => {
  const db = await LiveDb.open(newer({ mode: "WAL" }));
  assert.equal(db.get("PRAGMA user_version").user_version, 8);
  db.raw.close();
  const path = join(homes, "missing.sqlite");
  const fresh = await LiveDb.open(path, { newestVersion: 7 });
  assert.equal(fresh.get("PRAGMA user_version").user_version, 0);
  fresh.raw.close();
});

test("a damaged one and a locked one are told as ever, not as newer", async () => {
  const damaged = join(homes, "damaged.sqlite");
  writeFileSync(damaged, "x".repeat(8192));
  await assert.rejects(LiveDb.open(damaged, { newestVersion: 7 }), { errcode: 26 });
  const path = newer({ mode: "DELETE" });
  const holder = spawn(process.execPath, ["-e", `const { DatabaseSync } = require("node:sqlite");
    new DatabaseSync(${JSON.stringify(path)}).exec("BEGIN EXCLUSIVE"); console.log("held"); setInterval(() => {}, 1000);`], { stdio: ["ignore", "pipe", "inherit"] });
  await new Promise((resolve) => holder.stdout.once("data", resolve));
  try {
    await assert.rejects(LiveDb.open(path, { newestVersion: 7, openWaitMs: 25 }), { errcode: 5 });
  } finally {
    await new Promise((resolve) => holder.once("exit", resolve).kill("SIGKILL"));
  }
});

test("openState refuses a newer one and leaves it", needsAddon, async () => {
  const id = "com.example.Notes";
  const reserved = join(homes, `${++made}`, id, "reserved");
  mkdirSync(reserved, { recursive: true });
  Object.assign(process.env, { KIT_APP_ID: id, ROUGE_RESERVED_DIR: reserved });
  const first = await LiveDb.openState("windows.sqlite");
  first.db.raw.exec("PRAGMA user_version = 8");
  first.db.raw.close();
  const before = snapshot(first.path);
  assert.deepEqual(await LiveDb.openState("windows.sqlite", { newestVersion: 7 }), NEWER);
  assert.deepEqual(snapshot(first.path), before);
  const known = await LiveDb.openState("windows.sqlite", { newestVersion: 8 });
  assert.equal(known.isNew, true);
  known.db.raw.close();
});

test("a newer one that this SQLite calls damaged is refused and left, not emptied", needsAddon, async (t) => {
  t.mock.method(console, "error", () => {});
  const id = "com.example.Notes";
  const reserved = join(homes, `${++made}`, id, "reserved");
  mkdirSync(reserved, { recursive: true });
  Object.assign(process.env, { KIT_APP_ID: id, ROUGE_RESERVED_DIR: reserved });
  const path = join(reserved, "windows.sqlite");
  // As a newer SQLite's words in the list of tables would be to this one.
  const db = new DatabaseSync(`${pathToFileURL(path).href}?vfs=unix-excl`);
  db.enableDefensive?.(false);
  db.exec("PRAGMA journal_mode = WAL; CREATE TABLE t (a); PRAGMA user_version = 8; PRAGMA writable_schema = ON");
  db.exec("UPDATE sqlite_schema SET sql = 'CREATE TABLE t (a) SOMETHING NEW' WHERE name = 't'");
  db.close();
  const other = new DatabaseSync(`${pathToFileURL(path).href}?vfs=unix-excl`);
  assert.throws(() => other.prepare("PRAGMA quick_check(1)").all(), { errcode: 11 });
  other.close();
  const before = readFileSync(path);
  assert.deepEqual(await LiveDb.openState("windows.sqlite", { newestVersion: 7 }), NEWER);
  assert.deepEqual(readFileSync(path), before);
  // Also where it is only seen to be newer once it is about to be emptied.
  await emptyIfDamaged(path, 25, 7);
  assert.deepEqual(readFileSync(path), before);
  // An app that knows the version has a damaged one, and gets it emptied.
  const known = await LiveDb.openState("windows.sqlite", { newestVersion: 8 });
  assert.equal(known.isNew, true, known.reason);
  known.db.raw.close();
});
