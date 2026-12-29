// A ping says that every event sent before it has been handled (docs/threads.md, "Busy state"), and
// inspect's `idle` reads it so: one that comes while a size or a scroll is still held is answered after
// what the handlers set is committed (T2448). The reconciler is compiled with esbuild and runs against
// a fake native host: no window, no native module.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h, useEffect, useState } from "react";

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
  apply() { told.push("batch"); },
  request() { return "null"; },
  dropBytes() {},
  pong(seq) { told.push(`pong ${seq}`); },
};
const { render } = await import(pathToFileURL(join(dir, "reconciler.mjs")).href);

const after = (ms) => new Promise((r) => setTimeout(r, ms));
let node;
await new Promise((shown) => {
  const View = () => {
    const [y, setY] = useState(0);
    useEffect(shown, []);
    return h("view", { ref: (n) => { if (n) node = n; }, onScroll: (at) => setY(at.y) }, h("text", null, String(y)));
  };
  render(h(View));
});
await after(100);

test("a ping right after an event that is held is answered after its commit", async () => {
  told.length = 0;
  event({ t: "scroll", id: node.id, x: 0, y: 1 });
  event({ t: "ping", seq: 7 });
  await after(200);
  assert.deepEqual(told, ["batch", "pong 7"]);
});

test("a ping with nothing held is answered at once", () => {
  told.length = 0;
  event({ t: "ping", seq: 8 });
  assert.deepEqual(told, ["pong 8"]);
});
