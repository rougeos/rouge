// The example of docs/app-structure.md, "Windows that are forgotten" (T1771), as it stands there, on a real
// database and with a fake native host for the desktop's answer: which rows go when the answer is late, and
// the app has meanwhile made a row, given a closed window's `id` to a new one, or begun to load one.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const page = readFileSync(new URL("../../../docs/app-structure.md", import.meta.url), "utf8");
const example = page.match(/```ts\n(\/\/ forgetWindows\.ts\n[\s\S]*?)```/)?.[1];
assert.ok(example, "the page has the example");

mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));
await build({
  stdin: {
    contents: `${example}\nexport { LiveDb } from "./src/index.ts"; export { openSqliteSync } from "@rouge-kit/react/platform"; export { render } from "@rouge-kit/react";`,
    resolveDir: fileURLToPath(new URL("..", import.meta.url)),
    loader: "ts",
  },
  // The example imports the package that it is tested in.
  alias: { "@rouge-kit/live-query": fileURLToPath(new URL("../src/index.ts", import.meta.url)) },
  outfile: join(dir, "forget.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:sqlite", "bun:jsc", "node:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  logLevel: "error",
});

let send;
const asked = [];
globalThis.__kitHost = {
  connect(cb) { send = cb; },
  apply() {},
  request(json) {
    const r = JSON.parse(json);
    if (r.op === "heldWindows") asked.push(r.req);
    return "true";
  },
  dropBytes() {},
};
const { forgetWindows, LiveDb, openSqliteSync, render } = await import(pathToFileURL(join(dir, "forget.mjs")).href);
render(null);
const answer = windows => send(JSON.stringify({ t: "heldwindows", req: asked.shift(), ...(windows && { windows }) }));

/** Rows as `key: id`. */
function database(rows) {
  const db = new LiveDb(openSqliteSync(":memory:"));
  db.raw.exec("CREATE TABLE open_windows (key TEXT PRIMARY KEY, id TEXT NOT NULL)");
  const add = (key, id = key) => db.run("INSERT INTO open_windows (key, id) VALUES (?, ?)", [key, id], ["open_windows"]);
  Object.entries(rows).forEach(([key, id]) => add(key, id));
  return { db, add, remove: key => db.run("DELETE FROM open_windows WHERE key = ?", [key], ["open_windows"]), keys: () => db.raw.all("SELECT key FROM open_windows ORDER BY key").map(r => r.key) };
}

test("the rows go that the desktop has forgotten, by the id that their windows had", async () => {
  const { db, keys } = database({ held: "held", old: "old", reused: "place of a closed one", other: "gone" });
  const done = forgetWindows(db, () => false);
  answer(["held", "place of a closed one"]);
  await done;
  assert.deepEqual(keys(), ["held", "reused"]);
});

test("nobody knows: every row stays", async () => {
  const { db, keys } = database({ a: "a", b: "b" });
  const done = forgetWindows(db, () => false);
  answer(undefined);
  await done;
  assert.deepEqual(keys(), ["a", "b"]);
});

test("what the app did before a late answer stays: a new row, one with a closed window's id, one that moved, one that loads", async () => {
  const { db, add, remove, keys } = database({ closed: "x", moved: "y", loads: "loads", old: "old" });
  const loading = new Set();
  const done = forgetWindows(db, key => loading.has(key));
  add("new");
  remove("closed");
  add("next", "x");
  remove("moved");
  add("moved", "z");
  loading.add("loads");
  answer([]);
  await done;
  assert.deepEqual(keys(), ["loads", "moved", "new", "next"]);
});
