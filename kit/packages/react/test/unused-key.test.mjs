// Who is asked of a key that nothing took (`onUnusedKey`; src/reconciler.ts, T3071): the element that
// has the focus, before the window's listeners, and, for a key from a popup's surface, only one that
// lies inside that popup. The reconciler is compiled with esbuild and runs against a fake native host
// that keeps each batch it is given.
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

const batches = [];
let toApp;
globalThis.__kitHost = {
  connect(dispatch) { toApp = dispatch; },
  apply(json) { batches.push(JSON.parse(json)); },
  request() { return "null"; },
  dropBytes() {},
};
const { render, addKeyListener } = await import(pathToFileURL(join(dir, "reconciler.mjs")).href);
const settle = () => new Promise((r) => setTimeout(r, 20));

const asked = [];
const heard = [];
const list = (testID) => h("view", { testID, onFocus: () => {}, onBlur: () => {}, onUnusedKey: () => { asked.push(testID); return true; } });
render(h("view", { testID: "window" },
  list("behind"),
  h("view", { testID: "popover" }, list("inside")),
  h("view", { testID: "menu" })));
addKeyListener((e) => { heard.push(e.key); });
await settle();
const node = (testID) => batches.flatMap((b) => b.ops).find((o) => o[0] === "c" && o[3].id === testID)[1];
const send = (event) => toApp(JSON.stringify(event));
const enter = async (popup) => {
  asked.length = heard.length = 0;
  send({ t: "key", key: "Enter", ...(popup && { popup: node(popup) }) });
  await settle();
  return { asked: [...asked], heard: [...heard] };
};

test("the focused element is asked before the window's listeners", async () => {
  assert.deepEqual(await enter(), { asked: [], heard: ["Enter"] });
  send({ t: "focus", id: node("behind"), on: true });
  assert.deepEqual(await enter(), { asked: ["behind"], heard: [] });
});

test("a key from a popup asks nothing behind it, and reaches no listener", async () => {
  send({ t: "focus", id: node("behind"), on: true });
  assert.deepEqual(await enter("menu"), { asked: [], heard: [] });
  assert.deepEqual(await enter("popover"), { asked: [], heard: [] });
  send({ t: "focus", id: node("inside"), on: true });
  assert.deepEqual(await enter("popover"), { asked: ["inside"], heard: [] });
});

test("an element that has lost the focus is not asked", async () => {
  send({ t: "focus", id: node("behind"), on: false });
  send({ t: "focus", id: node("inside"), on: false });
  assert.deepEqual(await enter(), { asked: [], heard: ["Enter"] });
});
