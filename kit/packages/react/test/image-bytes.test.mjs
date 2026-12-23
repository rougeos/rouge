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
import { settled, useSettled } from "./commits.mjs";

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
globalThis.__kitHost = {
  connect() {},
  apply() {},
  request() { return "null"; },
  putBytes: (id, bytes) => held.set(id, bytes),
  dropBytes: (id) => held.delete(id),
};
const { render } = await import(pathToFileURL(join(dir, "reconciler.mjs")).href);

// React visits what a commit removed in the passive effects it flushes after it, and what nothing
// uses is dropped with the batch after that: a line of text that changes sends one.
const Pictures = ({ line, images }) => {
  useSettled();
  return h("view", null, h("text", null, line), images);
};
let batches = 0;
const show = async (...images) => {
  const pictures = images.map(([key, bytes, label]) => h("image", { key, label, image: { source: { bytes } } }));
  await settled(() => render(h(Pictures, { line: "before", images: pictures })));
  await settled(() => render(h(Pictures, { line: `batch ${++batches}`, images: pictures })));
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
