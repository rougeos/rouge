// `native.focusStart`: the first element inside a part of the window that asks for the focus at
// the start, and nothing outside it. The reconciler runs against a fake native host, as in
// draggable.test.mjs.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h, createRef } from "react";

mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
await build({
  entryPoints: { reconciler: fileURLToPath(new URL("../src/reconciler.ts", import.meta.url)) },
  outdir: dir,
  outExtension: { ".js": ".mjs" },
  bundle: true,
  platform: "node",
  format: "esm",
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  logLevel: "error",
});
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));

const focused = [];
globalThis.__kitHost = {
  connect() {},
  apply(json) { for (const [op, id] of JSON.parse(json).ops) if (op === "f") focused.push(id); },
  request() { return "null"; },
  dropBytes() {},
};
const { native, render } = await import(pathToFileURL(join(dir, "reconciler.mjs")).href);
const settle = () => new Promise((r) => setTimeout(r, 30));

test("the first that asks, inside only; none when nothing asks", async () => {
  const side = createRef(), main = createRef(), empty = createRef(), first = createRef();
  render(h("view", {},
    h("view", { ref: side }, h("view", { autoFocus: true })),
    h("view", { ref: main }, h("view", {}, h("view", { focusable: true }), h("view", { ref: first, autoFocus: true })), h("view", { autoFocus: true })),
    h("view", { ref: empty }, h("view", { focusable: true }))));
  await settle();
  assert.equal(native.focusStart(main.current), true);
  assert.equal(native.focusStart(empty.current), false);
  await settle();
  assert.deepEqual(focused, [first.current.id]);
});
