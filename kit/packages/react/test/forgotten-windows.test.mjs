// Which windows of the app the desktop has forgotten (T1771; src/forgottenWindows.ts): of those that the
// app asked about, the ones that the desktop does not hold, that this run of the app has given no window
// and that no `restore` has named, whatever comes before the answer does. When nobody knows it is
// `undefined`, and never an empty list. Against a fake native host, as launch-environment.test.mjs.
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
  entryPoints: [fileURLToPath(new URL("../src/index.ts", import.meta.url))],
  outfile: join(dir, "react.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  logLevel: "error",
});
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));

let send;
let isRefusing = false;
let applied = 0;
const asked = [];
globalThis.__kitHost = {
  connect(cb) { send = cb; },
  apply() { applied++; },
  request(json) {
    const r = JSON.parse(json);
    if (r.op !== "heldWindows") return "null";
    if (isRefusing) throw new Error("unknown request heldWindows");
    asked.push(r.req);
    return "true";
  },
  dropBytes() {},
};
const { forgottenWindows, onLaunch, render, Window } = await import(pathToFileURL(join(dir, "react.mjs")).href);
// (An answer that never comes would be waited for without end.)
const within = { timeout: 10_000 };
const turn = () => new Promise((r) => setImmediate(r));
const answer = (windows, req = asked.shift()) => send(JSON.stringify({ t: "heldwindows", req, ...(windows && { windows }) }));
// Waits until the change is drawn: on a busy machine React may take more than one turn, and the next
// `show` would then replace windows that never opened.
const show = async (...ids) => {
  const before = applied;
  render(ids.map((id) => h(Window, { key: id, id, title: id, onClose: () => {} })));
  while (applied === before) await turn();
};
render(null);
await turn();

test("those that the desktop does not hold are forgotten, each once and in the order asked", within, async () => {
  const said = forgottenWindows(["q", "held", "p", "q"]);
  answer(["held", "of another row"]);
  assert.deepEqual(await said, ["q", "p"]);
});

test("nobody knows: undefined, and with nothing held every one is forgotten", within, async () => {
  const [unknown, none] = [forgottenWindows(["p"]), forgottenWindows(["p"])];
  const [first, second] = asked.splice(0);
  answer([], second);
  answer(undefined, first);
  assert.equal(await unknown, undefined);
  assert.deepEqual(await none, ["p"]);
  isRefusing = true;
  assert.equal(await forgottenWindows(["p"]), undefined);
  isRefusing = false;
});

test("a window that opened and went before the answer is not forgotten, nor one that is open", within, async () => {
  await show("open");
  const said = forgottenWindows(["open", "short", "p"]);
  await show("open", "short");
  await show("open");
  answer([]);
  assert.deepEqual(await said, ["p"]);
});

test("nor is one that a restore named, though the desktop holds it no longer while the app loads it", within, async () => {
  const stop = onLaunch(() => new Promise(() => {}));
  const said = forgottenWindows(["slow", "p"]);
  send(JSON.stringify({ t: "launch", kind: "restore", windows: ["slow"], ask: 1 }));
  answer([]);
  assert.deepEqual(await said, ["p"]);
  stop();
});

test("a second answer, or one nobody asked for, is ignored", within, async () => {
  const once = forgottenWindows(["p"]);
  const [req] = asked.splice(0);
  answer(["p"], req);
  answer([], req);
  answer([], 9999);
  assert.deepEqual(await once, []);
});
