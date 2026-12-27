// What the person may do with the window (T858; src/reconciler.ts, wireWindow): `isClosable` and
// `isMinimizable` go with the window's element, in the commit that says them, once a change. And the
// close that is held while the app has work under way (windowClosedByPerson), and that work itself
// (src/unfinishedWork.ts). The reconciler is compiled with esbuild and runs against a fake native host
// (`globalThis.__kitHost`): no window, no native module, as in early-close.test.mjs.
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
const requests = [];
let send;
let throwsOnce = false;
let isQuitting = false;
globalThis.__kitHost = {
  connect(cb) { send = (e) => cb(JSON.stringify(e)); },
  apply(json) { batches.push(JSON.parse(json)); },
  request(json) {
    const r = JSON.parse(json);
    if (throwsOnce) {
      throwsOnce = false;
      throw new Error("on purpose");
    }
    if (["window", "unfinished", "quit"].includes(r.op)) requests.push(r);
    return r.op === "unfinished" ? String(!(isQuitting && r.summary !== null)) : "null";
  },
  dropBytes() {},
};
const { quit, render, setUnfinishedWork, Window } = await import(pathToFileURL(join(dir, "react.mjs")).href);

const turns = async (n = 20) => {
  for (let i = 0; i < n; i++) await new Promise((r) => setImmediate(r));
};

/** What a batch says the person may do with the window, as its element has it, where it says any. */
const saidOf = (batch) => batch.ops.flatMap(([op, , a, b]) => {
  const said = op === "c" && a === "window" ? b.window : op === "u" ? a.window : undefined;
  return said ? [said] : [];
});
// Renders, and gives the batches it made, each as [how many operations, what it says].
const shown = async (element) => {
  batches.length = 0;
  render(element);
  await turns();
  return batches.map((b) => [b.ops.length, ...saidOf(b)]);
};
const window = (props, id = "a") => h(StrictMode, null, h(Window, { onClose() {}, ...props }, h("view", { id })));

test("a window is an element at the top, that says what it is called", async () => {
  const named = (title, child = "a") => h(Window, { onClose() {}, id: "browser", title }, h("view", { id: child }));
  batches.length = 0;
  render(named("Documents"));
  await turns();
  const ops = batches.flatMap((b) => b.ops);
  const [, id, , props] = ops.find(([op, , kind]) => op === "c" && kind === "window");
  assert.deepEqual(props.window, { id: "browser", title: "Documents" });
  const [, content] = ops.find(([op, , kind]) => op === "c" && kind === "view");
  assert.ok(ops.some(([op, parent, child]) => op === "a" && parent === id && child === content));
  assert.ok(ops.some(([op, parent, child]) => op === "a" && parent === 0 && child === id));
  // Another title is a change of that element alone; a message is sent as its text.
  batches.length = 0;
  render(named({ [Symbol.for("rouge-kit.message")]: true, message: "Pictures", toString: () => "Bilder" }));
  await turns();
  assert.deepEqual(batches.flatMap((b) => b.ops), [["u", id, { window: { id: "browser", title: "Bilder" } }]]);
  render(null);
  await turns();
});

test("the window's first commit says it, with its content", async () => {
  // The window and its content made, and each put in its place.
  assert.deepEqual(await shown(window({ isClosable: false })), [[4, { closable: false }]]);
});

test("the same again says nothing", async () => {
  assert.deepEqual(await shown(window({ isClosable: false }, "b")), [[1]]);
});

test("a change goes alone when nothing else changed", async () => {
  assert.deepEqual(await shown(window({ isClosable: false, isMinimizable: false }, "b")), [[1, { closable: false, minimizable: false }]]);
});

test("a window that goes takes its word with it, and one with no word is both", async () => {
  await shown(null);
  assert.deepEqual((await shown(window({}))).map((b) => b[1]), [{}]);
});

// An app with one window, whose close is answered by `answer`: the props of the next `<Window>`,
// null for none, undefined for no answer.
const heldClose = async (answer) => {
  render(null);
  await turns();
  const told = [];
  const app = (key) => h(Window, { key, onClose() {
    told.push(key);
    if (answer === null) render(null);
    else if (answer) render(h(Window, { key: "work", onClose() { told.push("work"); }, ...answer }, h("view", { id: "work" })));
  } }, h("view", { id: key }));
  render(app("browser"));
  await turns();
  requests.length = batches.length = 0;
  send({ t: "windowclosed", hold: "asked" });
  await turns();
  return told;
};

test("a held close answered with another <Window>: the window goes on with its content, in one batch", async () => {
  assert.deepEqual(await heldClose({ isClosable: false }), ["browser"]);
  assert.equal(batches.length, 1);
  assert.deepEqual(saidOf(batches[0]), [{ closable: false }]);
  assert.ok(batches[0].ops.some(([op, parent]) => op === "d" && parent === 0), "the other's element goes in the same batch");
  assert.deepEqual(requests, [], "the batch is the answer");
});

test("answered as it was over: the new <Window> is not told of a close that was not its own", async () => {
  const told = await heldClose({});
  send({ t: "windowclosed", hold: "over" });
  await turns();
  assert.deepEqual(told, ["browser"]);
});

test("a held close answered with none: the window goes", async () => {
  assert.deepEqual(await heldClose(null), ["browser"]);
  assert.deepEqual(requests, [{ op: "window", open: false }]);
});

test("a held close not answered: the content stays until it is over, and the app is told once", async () => {
  const told = await heldClose(undefined);
  assert.deepEqual([batches.length, requests.length], [0, 0]);
  send({ t: "windowclosed", hold: "over" });
  await turns();
  assert.equal(batches.length, 1);
  assert.deepEqual([told, requests], [["browser"], []]);
});

test("work under way asks each time whether it may start, and a quit asked of it reaches the last value", async () => {
  requests.length = 0;
  const asked = [];
  assert.equal(setUnfinishedWork(undefined), true);
  assert.equal(setUnfinishedWork({ summary: "Copying 2 items", onQuitRequest: () => asked.push("first") }), true);
  assert.equal(setUnfinishedWork({ summary: "Copying 2 items", onQuitRequest: () => asked.push("second") }), true);
  assert.deepEqual(requests, Array(2).fill({ op: "unfinished", summary: "Copying 2 items" }));
  send({ t: "quitrequest" });
  await turns();
  assert.deepEqual(asked, ["second"]);
  assert.equal(setUnfinishedWork(undefined), true);
  assert.deepEqual(requests.slice(2), [{ op: "unfinished", summary: null }]);
});

test("work announced to an app that is quitting may not start, and leaves what was set as it was", async () => {
  const asked = [];
  const work = (name) => ({ summary: "Copying 2 items", onQuitRequest: () => asked.push(name) });
  assert.equal(setUnfinishedWork(work("first")), true);
  isQuitting = true;
  assert.equal(setUnfinishedWork(work("second")), false);
  send({ t: "quitrequest" });
  await turns();
  assert.deepEqual(asked, ["first"]);
  // Cleared, and the same summary again: an answer of its own.
  assert.equal(setUnfinishedWork(undefined), true);
  assert.equal(setUnfinishedWork(work("third")), false);
  isQuitting = false;
  assert.equal(setUnfinishedWork(work("fourth")), true);
  setUnfinishedWork(undefined);
});

test("work whose telling failed is told again by the next call, and so is its end", () => {
  requests.length = 0;
  const work = { summary: "Copying 2 items", onQuitRequest() {} };
  for (const said of [work, undefined]) {
    throwsOnce = true;
    assert.throws(() => setUnfinishedWork(said), /on purpose/);
    setUnfinishedWork(said);
  }
  assert.deepEqual(requests, [{ op: "unfinished", summary: "Copying 2 items" }, { op: "unfinished", summary: null }]);
});

test("a quit asked just as the work ended goes on, and quit() asks nothing", async () => {
  requests.length = 0;
  send({ t: "quitrequest" });
  await turns();
  quit();
  assert.deepEqual(requests, [{ op: "quit" }, { op: "quit" }]);
});

test("a window says the window it belongs to, and whether it holds that one", async () => {
  const dialog = (props) => h(Window, { onClose() {}, id: "dialog", ...props }, h("view", { id: "a" }));
  batches.length = 0;
  render(dialog({ parent: { handle: "wayland:one" }, isModal: true }));
  await turns();
  const [, id, , props] = batches.flatMap((b) => b.ops).find(([op, , kind]) => op === "c" && kind === "window");
  assert.deepEqual(props.window, { id: "dialog", parent: "wayland:one", modal: true });
  // The same handle in another object says nothing new; without a parent nothing is held.
  batches.length = 0;
  render(dialog({ parent: { handle: "wayland:one" }, isModal: true }));
  await turns();
  assert.deepEqual(batches.flatMap((b) => b.ops), []);
  render(dialog({ parent: { handle: "wayland:one" } }));
  await turns();
  render(dialog({ isModal: true }));
  await turns();
  assert.deepEqual(batches.flatMap((b) => b.ops), [
    ["u", id, { window: { id: "dialog", parent: "wayland:one" } }],
    ["u", id, { window: { id: "dialog" } }],
  ]);
  render(null);
  await turns();
});
