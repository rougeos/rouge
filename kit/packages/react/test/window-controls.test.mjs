// What the person may do with the window (T858; src/reconciler.ts, controlsNow): `isClosable` and
// `isMinimizable` go in the batch of the commit that says them, once a change, and both are true
// again when the `<Window>` goes. The reconciler is compiled with esbuild and runs against a fake
// native host (`globalThis.__kitHost`): no window, no native module, as in early-close.test.mjs.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { StrictMode, createElement as h } from "react";

mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
await build({
  entryPoints: [fileURLToPath(new URL("../src/index.ts", import.meta.url))],
  outfile: join(dir, "react.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  logLevel: "error",
});
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));

process.env.KIT_RUNS_WITHOUT_WINDOW = "1";
const batches = [];
globalThis.__kitHost = {
  connect() {},
  apply(json) { batches.push(JSON.parse(json)); },
  request() { return "null"; },
  dropBytes() {},
};
const { render, Window } = await import(pathToFileURL(join(dir, "react.mjs")).href);

const turns = async (n = 20) => {
  for (let i = 0; i < n; i++) await new Promise((r) => setImmediate(r));
};

// Renders, and gives the batches it made, each as [has operations, its controls].
const shown = async (element) => {
  batches.length = 0;
  render(element);
  await turns();
  return batches.map((b) => [b.ops.length > 0, b.controls]);
};
const window = (props, id = "a") => h(StrictMode, null, h(Window, { onClose() {}, ...props }, h("view", { id })));

test("the window's first commit says it, with its content", async () => {
  assert.deepEqual(await shown(window({ isClosable: false })), [[true, { closable: false, minimizable: true }]]);
});

test("the same again says nothing", async () => {
  assert.deepEqual(await shown(window({ isClosable: false }, "b")), [[true, undefined]]);
});

test("a change goes alone when nothing else changed", async () => {
  assert.deepEqual(await shown(window({ isClosable: false, isMinimizable: false }, "b")), [[false, { closable: false, minimizable: false }]]);
});

test("a window that goes takes its word with it, and one with no word is both", async () => {
  const gone = await shown(null);
  assert.deepEqual(gone.map((b) => b[1]).filter(Boolean), [{ closable: true, minimizable: true }]);
  assert.deepEqual((await shown(window({}))).map((b) => b[1]).filter(Boolean), []);
});
