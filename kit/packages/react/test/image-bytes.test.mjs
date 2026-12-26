// A picture's bytes stay in the native module as long as one element shows them (src/reconciler.ts,
// `holdBytes` and `releaseBytes`; T102). The fault this guards: React says twice that an element has
// gone when it had rendered more than once, and each time gave the bytes up, so another element with
// the same bytes lost them: it drew nothing from the next time it had to decode.
// The reconciler is compiled with esbuild and runs against a fake native host
// (`globalThis.__kitHost`): no window, no native module.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h } from "react";

mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
await build({
  entryPoints: [fileURLToPath(new URL("../src/reconciler.ts", import.meta.url))],
  outfile: join(dir, "reconciler.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  logLevel: "error",
});
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));

/** The bytes the native module holds, by number. */
const held = new Map();
/** The number of the bytes each element names, as the batches say. */
const named = new Map();
globalThis.__kitHost = {
  connect() {},
  apply(json) {
    for (const [op, id, a, b] of JSON.parse(json).ops) {
      const props = op === "c" ? b : op === "u" ? a : undefined;
      if (props?.image) {
        named.set(id, props.image.source.bytes);
        assert.ok(held.has(props.image.source.bytes), "named once they are there");
      }
      if (op === "d") named.delete(a);
    }
  },
  request() { return "null"; },
  putBytes: (id, bytes) => held.set(id, bytes),
  dropBytes(id) {
    assert.ok(![...named.values()].includes(id), "dropped once nothing names them");
    held.delete(id);
  },
};
const { instantly, render, stats } = await import(pathToFileURL(join(dir, "reconciler.mjs")).href);

// React visits what a commit removed in the passive effects it flushes some turns after it. No batch
// need follow: none does once an app's last window has closed (T811).
let how = (commit) => commit();
const show = async (...images) => {
  const { commits } = stats;
  how(() => render(h("view", null, h("text", null, `commit ${commits}`),
    images.map(([key, bytes, label]) => h("image", { key, label, image: { source: { bytes } } })))));
  const end = performance.now() + 30_000;
  while (stats.commits === commits && performance.now() < end) await new Promise((r) => setImmediate(r));
  for (let i = 0; i < 100; i++) await new Promise((r) => setImmediate(r));
  assert.equal(stats.commits, commits + 1, "one batch, and none after it");
};

test("bytes shown by two elements stay until the second has gone, however often the first has rendered", async () => {
  for (const renders of [1, 2, 3]) {
    const bytes = new Uint8Array([renders]);
    for (let i = 0; i < renders; i++) {
      await show(["row", bytes, "row"], ["panel", bytes, `render ${i}`]);
    }
    assert.equal(held.size, 1, "sent once for both");
    await show(["row", bytes, "row"]);
    assert.deepEqual([...held.values()], [bytes], `the row still has them, after a panel of ${renders} renders`);
    await show();
    assert.equal(held.size, 0, "dropped with the last");
  }
});

test("an element that takes the place of another, with the same bytes, keeps them", async () => {
  const bytes = new Uint8Array([9]);
  await show(["first", bytes, "a"]);
  await show(["first", bytes, "b"]);
  await show(["second", bytes, "a"]);
  assert.deepEqual([...held.values()], [bytes]);
  await show(["second", bytes, "b"]);
  await show();
  assert.equal(held.size, 0);
});

test("other bytes for the same element let the old ones go", async () => {
  const [old, next] = [new Uint8Array([1]), new Uint8Array([2])];
  await show(["one", old, "a"]);
  await show(["one", next, "a"]);
  assert.deepEqual([...held.values()], [next]);
  await show();
  assert.equal(held.size, 0);
});

// React then visits what the commit removed before the commit's own batch has gone.
test("so they are when a commit is made at once", async (t) => {
  how = instantly;
  t.after(() => { how = (commit) => commit(); });
  const [old, next] = [new Uint8Array([1]), new Uint8Array([2])];
  await show(["one", old, "a"], ["two", next, "a"]);
  await show(["two", next, "a"]);
  assert.deepEqual([...held.values()], [next]);
  await show();
  assert.equal(held.size, 0);
});
