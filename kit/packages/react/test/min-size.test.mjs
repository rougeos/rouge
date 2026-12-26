// The smallest size a `<Window>` gives itself (`minSize`, T439; src/reconciler.ts, wireWindow): sent
// with the batch that carries the content, again when it changes, as none when the window goes; and
// what is not a size is said once and counts as none. The reconciler is compiled with esbuild and
// runs against a fake native host, as in content-size.test.mjs.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import fs, { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { syncBuiltinESMExports } from "node:module";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h } from "react";

mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));
const lines = [];
const writeSync = fs.writeSync;
fs.writeSync = (fd, text, ...rest) => (fd === 2 && String(text).includes("minSize") ? lines.push(String(text)) : writeSync(fd, text, ...rest));
syncBuiltinESMExports();

const batches = [];
globalThis.__kitHost = { connect() {}, apply(json) { batches.push(JSON.parse(json)); }, request: () => "null", dropBytes() {} };
process.env.KIT_RUNS_WITHOUT_WINDOW = "1";
await build({
  entryPoints: [fileURLToPath(new URL("../src/index.ts", import.meta.url))],
  outfile: join(dir, "react.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  logLevel: "error",
});
const kit = await import(pathToFileURL(join(dir, "react.mjs")).href);

const window = (minSize, id = "a") => h(kit.Window, { key: id, onClose() {}, minSize }, h("view", {}));
/** What a batch says of the window's minimum, as its element has it: null for none. */
const saidOf = (batch) => batch.ops.flatMap(([op, , a, b]) => {
  const said = op === "c" && a === "window" ? b.window : op === "u" ? a.window : undefined;
  return said ? [said.min_size ?? null] : [];
});
/** The batches of one render that said something of the window. */
const sent = async (element) => {
  batches.length = 0;
  kit.render(element);
  for (let i = 0; i < 20; i++) await new Promise((r) => setImmediate(r));
  return batches.filter((b) => saidOf(b).length);
};
const sizes = async (element) => (await sent(element)).flatMap(saidOf);

test("a window that gives none says nothing", async () => {
  assert.deepEqual(await sizes(window(undefined)), [null]);
});

test("it goes with the batch that carries the content, then only when it changes", async () => {
  await sent(null);
  const first = await sent(window({ width: 360, height: 280 }, "b"));
  assert.equal(first.length, 1);
  assert.deepEqual(saidOf(first[0]), [[360, 280]]);
  assert.ok(first[0].ops.some(([op, , kind]) => op === "c" && kind === "view"), "in the content's own batch");
  assert.deepEqual(await sizes(window({ width: 360, height: 280 }, "b")), [], "the same size in a new object");
  assert.deepEqual(await sizes(window({ width: 700, height: 500 }, "b")), [[700, 500]]);
  assert.deepEqual(await sizes(window(undefined, "b")), [null]);
});

test("a window that goes takes its minimum with it", async () => {
  await sent(window({ width: 360, height: 280 }, "c"));
  assert.deepEqual(await sizes(window(undefined, "d")), [null], "the next gives none");
});

test("what is not a size is said once and counts as none", async () => {
  lines.length = 0;
  for (const bad of [{ width: 0, height: 280 }, { width: 360, height: -1 }, { width: Number.NaN, height: 1 }]) {
    assert.deepEqual(await sizes(window(bad, "d")), [], JSON.stringify(bad));
  }
  assert.equal(lines.length, 1, lines.join(""));
  assert.match(lines[0], /0 by 280 is not a size/);
});
