// The size of an element as a component reads it (`useViewSize`, T865; src/viewSize.ts): what is
// asked of the host and in which batch, which components render again and when, and what a settled
// one waits for. The package is compiled with esbuild and runs against a fake native host.
import { mock, test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { Activity, createElement as h, useRef, useState } from "react";
import { settled, until, useSettled } from "./commits.mjs";

mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));

let emit;
/** The nodes as the host has them, and each `follows_size` it was told, with its batch. */
const wire = new Map(), asked = [];
const pictures = [];
globalThis.__kitHost = {
  connect(onEvent) { emit = (m) => onEvent(JSON.stringify(m)); },
  apply(json) {
    const { seq, ops } = JSON.parse(json);
    for (const [op, id, a, b] of ops) {
      if (op === "c") wire.set(id, { ...b, madeIn: seq });
      if (op === "u" && "follows_size" in a) asked.push({ name: wire.get(id).id, on: a.follows_size, isWithNode: wire.get(id).madeIn === seq });
    }
  },
  request: () => "null",
  dropBytes() {},
  async renderPicture(spec, batch) {
    pictures.push(batch);
    return { width: 1, height: 1, pixels: new Uint8Array(4) };
  },
};
await build({
  entryPoints: [fileURLToPath(new URL("../src/index.ts", import.meta.url))],
  outfile: join(dir, "kit.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  define: { "process.env.NODE_ENV": '"development"' },
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  logLevel: "error",
});
const { fake, Fakes, render, renderPicture, useViewSize } = await import(pathToFileURL(join(dir, "kit.mjs")).href);

const turns = async () => { for (let i = 0; i < 20; i++) await new Promise((r) => setImmediate(r)); };
const tell = (name, w, height) => emit({ t: "size", id: [...wire].findLast(([, p]) => p.id === name)[0], w, h: height });
const pair = (size) => size && [size.width, size.height];

/** What each reader rendered with, by name. */
const seen = {};
const Reader = ({ name, options }) => {
  const box = useRef(null);
  const size = useViewSize(box, options);
  (seen[name] ??= []).push(pair(size));
  return h("view", { id: name, ref: box });
};
let others = 0;
const Other = () => { others++; return h("view", {}); };

const now = h(Reader, { name: "now" });
const still = h(Reader, { name: "still", options: { when: "settled" } });
let set;
const App = () => {
  const [state, setState] = useState({ isShown: true, hasStill: false });
  set = (change) => setState((old) => ({ ...old, ...change }));
  useSettled();
  return h("view", {},
    h(Activity, { mode: state.isShown ? "visible" : "hidden" }, now, state.hasStill && still),
    h(Other));
};

test("undefined, then the size told; asked for in the batch that makes the element", async () => {
  render(h(App));
  await until(() => asked.length > 0, "the first batch");
  assert.deepEqual(asked, [{ name: "now", on: true, isWithNode: true }]);
  assert.deepEqual(seen.now, [undefined]);
  tell("now", 300, 200.5);
  await turns();
  assert.deepEqual(seen.now, [undefined, [300, 200.5]]);
});

test("one render for a change, none for the same again, the newest of several, and no other component", async () => {
  const before = others;
  tell("now", 300, 200.5);
  await turns();
  tell("now", 310, 200);
  tell("now", 320, 200);
  tell("now", 330, 200);
  await turns();
  assert.deepEqual(seen.now, [undefined, [300, 200.5], [330, 200]]);
  assert.equal(others, before);
});

test("hidden: no longer asked for, and the same value without a render; shown again, a new size is a change", async () => {
  const count = seen.now.length;
  asked.length = 0;
  await settled(() => set({ isShown: false }));
  assert.deepEqual(asked.map((a) => a.on), [null]);
  await settled(() => set({ isShown: true }));
  await turns();
  assert.deepEqual(asked.map((a) => a.on), [null, true]);
  assert.equal(seen.now.length, count);
  tell("now", 400, 200);
  await turns();
  assert.deepEqual(seen.now.slice(count), [[400, 200]]);
});

test("settled: the first at once, then the last, 200 ms after it", async () => {
  await settled(() => set({ hasStill: true }));
  await turns();
  mock.timers.enable({ apis: ["setTimeout"] });
  try {
    tell("still", 100, 50);
    await turns();
    assert.deepEqual(seen.still, [undefined, [100, 50]]);
    for (const w of [110, 120, 130]) {
      tell("still", w, 50);
      await turns();
      mock.timers.tick(150);
      await turns();
    }
    assert.equal(seen.still.length, 2, "not while it changes");
    mock.timers.tick(50);
    await turns();
    assert.deepEqual(seen.still.slice(2), [[130, 50]]);
    // Away and back within the wait: nothing changed.
    tell("still", 140, 50);
    await turns();
    tell("still", 130, 50);
    await turns();
    mock.timers.tick(1000);
    await turns();
    assert.equal(seen.still.length, 3);
  } finally {
    mock.timers.reset();
  }
});

test("a change that was still settling as it was hidden is given once it is shown", async () => {
  mock.timers.enable({ apis: ["setTimeout"] });
  try {
    tell("still", 150, 50);
    await turns();
    await settled(() => set({ isShown: false }));
    mock.timers.tick(1000);
    await turns();
    assert.equal(seen.still.length, 3, "none while hidden");
    await settled(() => set({ isShown: true }));
    await turns();
    mock.timers.tick(200);
    await turns();
    assert.deepEqual(seen.still.slice(3), [[150, 50]]);
  } finally {
    mock.timers.reset();
  }
});

test("two that follow one element: asked for once, and the later has its size before a frame", async () => {
  const widths = [];
  let add;
  const Late = ({ box }) => { widths.push(pair(useViewSize(box))); return null; };
  const Both = () => {
    const box = useRef(null);
    const [hasLate, setLate] = useState(false);
    add = setLate;
    useViewSize(box);
    useSettled();
    return h("view", { id: "both", ref: box }, hasLate && h(Late, { box }));
  };
  asked.length = 0;
  await settled(() => render(h(Both, { key: "both" })));
  await turns();
  tell("both", 10, 20);
  await turns();
  await settled(() => add(true));
  await turns();
  assert.deepEqual(widths, [undefined, [10, 20]]);
  assert.deepEqual(asked.filter((a) => a.name === "both").map((a) => a.on), [true]);
});

test("undefined in an off-screen picture, which asks for nothing", async () => {
  seen.picture = [];
  await renderPicture(h(Reader, { name: "picture" }), { width: 10, height: 10 });
  await turns();
  assert.deepEqual(seen.picture, [undefined]);
  assert.doesNotMatch(pictures.at(-1), /follows_size/);
});

test("a fake stands in for it, as for any controller", async () => {
  seen.faked = [];
  render(h(Fakes, { key: "fakes", fakes: [fake(useViewSize, () => ({ width: 7, height: 8 }))] }, h(Reader, { name: "faked" })));
  await turns();
  assert.deepEqual(seen.faked, [[7, 8]]);
});
