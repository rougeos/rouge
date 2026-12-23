// `native.focusFirst` (src/reconciler.ts; T779): the call travels in the batch of the state change
// made in the same turn, whichever came first, and its promise resolves to the core's answer. An
// element that never appears is answered false with nothing sent. The reconciler is compiled with
// esbuild and runs against a fake native host that keeps each batch it is given.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h, createRef, useState } from "react";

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
const { render, native } = await import(pathToFileURL(join(dir, "reconciler.mjs")).href);
const settle = () => new Promise((r) => setTimeout(r, 20));

const added = createRef();
let handle;
function App() {
  const [count, setCount] = useState(0);
  handle = (isCallFirst) => {
    const change = () => setCount((n) => n + 1);
    if (isCallFirst) { const found = native.focusFirst(added); change(); return found; }
    change();
    return native.focusFirst(added);
  };
  return h("view", { testID: "button", onPress: () => { answer = handle(isFirst); } }, count ? h("view", { key: count, ref: added, testID: `new-${count}` }) : null);
}
let answer;
let isFirst = false;
render(h(App));
await settle();
const button = batches.flatMap((b) => b.ops).find((o) => o[0] === "c" && o[3].id === "button")[1];

for (const [name, first] of [["after the change of state", false], ["before it", true]]) {
  test(`the call made ${name} goes with what the change adds`, async () => {
    isFirst = first;
    const from = batches.length;
    toApp(JSON.stringify({ t: "press", id: button }));
    await settle();
    const sent = batches.slice(from).filter((b) => b.ops.some((o) => o[0] === "ff"));
    assert.equal(sent.length, 1);
    const ops = sent[0].ops;
    const made = ops.find((o) => o[0] === "c")?.[1];
    const ask = ops.find((o) => o[0] === "ff");
    assert.ok(made !== undefined, "the new element is in the same batch");
    assert.equal(ask[1], made);
    toApp(JSON.stringify({ t: "focusedfirst", ask: ask[2], found: first }));
    assert.equal(await answer, first);
  });
}

test("an element that is not there is answered false, with nothing sent", async () => {
  const from = batches.length;
  assert.equal(await native.focusFirst({ current: null }), false);
  assert.equal(batches.slice(from).flatMap((b) => b.ops).length, 0);
});
