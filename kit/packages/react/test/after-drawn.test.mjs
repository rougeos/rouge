// `native.afterDrawn`: what waits for a frame runs once, also where no frame comes, and the input it
// came from is answered only after it (T1592). The reconciler is compiled with esbuild and runs
// against a fake native host that never says where an element is: no window, no native module.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h, useEffect } from "react";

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

let event;
const told = [];
globalThis.__kitHost = {
  connect(listener) { event = (e) => listener(JSON.stringify(e)); },
  apply() {},
  request() { return "null"; },
  dropBytes() {},
  pong(seq) { told.push(`pong ${seq}`); },
};
const { render, native } = await import(pathToFileURL(join(dir, "reconciler.mjs")).href);

const after = (ms) => new Promise((r) => setTimeout(r, ms));
let node;
await new Promise((shown) => {
  const View = () => {
    useEffect(shown, []);
    return h("view", { ref: (n) => { if (n) node = n; } });
  };
  render(h(View));
});

test("with no frame it runs once, after 50 ms at most", async () => {
  told.length = 0;
  native.afterDrawn(node, () => told.push("ran"));
  assert.deepEqual(told, []);
  await after(200);
  assert.deepEqual(told, ["ran"]);
});

test("a ping that comes while it waits is answered once, after it", async () => {
  told.length = 0;
  native.afterDrawn(node, () => told.push("ran"));
  event({ t: "ping", seq: 7 });
  assert.deepEqual(told, []);
  await after(200);
  assert.deepEqual(told, ["ran", "pong 7"]);
});

test("the answer goes out also where what runs throws", async () => {
  told.length = 0;
  native.afterDrawn(node, () => { told.push("ran"); throw new Error("refused"); });
  event({ t: "ping", seq: 8 });
  await after(200);
  assert.deepEqual(told, ["ran", "pong 8"]);
});

test("a press that comes while it waits is handled after it", async () => {
  told.length = 0;
  native.afterDrawn(node, () => told.push("ran"));
  event({ t: "press", id: node.id });
  assert.deepEqual(told, ["ran"]);
  await after(200);
  assert.deepEqual(told, ["ran"]);
});
