// What a `draggable` element sends (docs/drags.md): its declaration, its handle as the other
// element's `handle_of`, and an answer to every numbered input, whatever its handler did.
// The reconciler is compiled with esbuild and runs against a fake native host
// (`globalThis.__kitHost`): no window, no native module.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h, createRef, useState } from "react";
import { settled, until, useSettled } from "./commits.mjs";

// Inside the package (gitignored by node_modules), so `react` resolves from kit's node_modules.
mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
await build({
  entryPoints: { reconciler: fileURLToPath(new URL("../src/reconciler.ts", import.meta.url)), drag: fileURLToPath(new URL("../src/drag.ts", import.meta.url)) },
  outdir: dir,
  outExtension: { ".js": ".mjs" },
  bundle: true,
  platform: "node",
  format: "esm",
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  logLevel: "error",
});
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));

// A host that keeps the nodes it has, as the core does: an op on a node it has not is a fault.
const wire = new Map(), children = new Map(), batches = [], faults = [];
let emit;
const drop = (id) => {
  for (const c of children.get(id) ?? []) drop(c);
  children.delete(id);
  wire.delete(id);
};
globalThis.__kitHost = {
  connect(cb) { emit = (m) => cb(JSON.stringify(m)); },
  apply(json) {
    const batch = JSON.parse(json);
    batches.push(batch);
    for (const [op, id, a, b] of batch.ops) {
      if (op === "c") wire.set(id, { ...b });
      if (op === "a") children.set(id, [...(children.get(id) ?? []).filter((c) => c !== a), a]);
      if (op === "d") drop(a);
      if (op === "u") {
        if (!wire.has(id)) { faults.push([op, id, a]); continue; }
        for (const [k, v] of Object.entries(a)) v === null ? delete wire.get(id)[k] : (wire.get(id)[k] = v);
      }
    }
  },
  request() { return "null"; },
  dropBytes() {},
};
const { render } = await import(pathToFileURL(join(dir, "reconciler.mjs")).href);
const { axis, step, stops, within } = await import(pathToFileURL(join(dir, "drag.mjs")).href);

const idOf = (name) => [...wire].find(([, w]) => w.id === name)?.[0];
const at = (name) => wire.get(idOf(name));

const track = createRef(), bar = createRef();
const seen = [];
let setState;
const App = () => {
  const [s, set] = useState({ knob: "track", hasKnob: true, isSwapped: false, isDisabled: false, x: 0 });
  setState = (change) => set((old) => ({ ...old, ...change }));
  useSettled();
  const drag = (handle) => (s.isDisabled ? undefined : { handle, grab: "center", constraints: [axis("x"), within("parent")] });
  return h("view", null,
    s.hasKnob && h("view", null,
      h("view", {
        id: "knob", style: { abs: [s.x, 0] }, draggable: drag(s.isSwapped ? bar : track),
        onDrag: (e) => { seen.push(e); if (e.placed[0] >= 0) set((old) => ({ ...old, x: e.placed[0] })); },
      })),
    h("view", { id: "window", draggable: drag(s.isSwapped ? track : bar) }),
    h("view", { id: "own", draggable: {} }),
    // After what they drag, so their refs are filled last.
    h("view", { id: "track", ref: track }),
    h("view", { id: "bar", ref: bar }));
};
await settled(() => render(h(App)));

test("the constraints are plain data", () => {
  const plain = (c) => JSON.parse(JSON.stringify(c));
  assert.deepEqual(plain(step("10%", { from: 4 })), { kind: "step", size: "10%", from: 4 });
  assert.deepEqual(plain(stops([0, "50%"], { distance: 8, measure: "pointer" })), { kind: "stops", places: [0, "50%"], distance: 8, measure: "pointer" });
  assert.deepEqual(plain(within({ y: [28, undefined] }, { padding: 2 })), { kind: "within", area: { y: [28, null] }, padding: { start: 2, end: 2, top: 2, bottom: 2 } });
});

test("a handle is told what it drags, in the batch that shows both", () => {
  assert.equal(batches.length, 1);
  assert.deepEqual(at("knob").draggable, { grab: "center", constraints: [{ kind: "axis", axis: "x" }, { kind: "within", area: "parent" }] });
  assert.equal(at("track").handle_of, idOf("knob"));
  assert.equal(at("bar").handle_of, idOf("window"));
  assert.equal(at("own").handle_of, idOf("own"), "without a handle, the element is its own");
});

test("two elements exchange their handles", async () => {
  await settled(() => setState({ isSwapped: true }));
  assert.equal(at("track").handle_of, idOf("window"));
  assert.equal(at("bar").handle_of, idOf("knob"));
  await settled(() => setState({ isSwapped: false }));
});

test("every input is answered by its number, with or without a commit", async () => {
  const move = (x, input, phase = "move") => emit({ t: "drag", id: idOf("knob"), phase, placed: [x, 0], room: [200, 0], canceled: false, input });
  batches.length = seen.length = 0;
  move(0, 1, "down");
  move(10, 2);
  move(20, 3);
  await until(() => batches.at(-1)?.input?.n === 3, "the answer to the last move");
  assert.deepEqual(seen.map((e) => e.placed[0]), [0, 20], "moves the app is behind on are merged");
  assert.deepEqual(batches.at(-1).input.n, 3);
  assert.deepEqual(at("knob").style.abs, [20, 0]);
  // The app refuses the place: nothing changes, and the input is answered all the same.
  batches.length = 0;
  move(-5, 4);
  await until(() => batches.length > 0, "the answer to the refused move");
  assert.deepEqual(batches.map((b) => [b.ops.length, b.input.n]), [[0, 4]]);
});

test("a handle whose element is no longer dragged, or gone, drags nothing", async () => {
  await settled(() => setState({ isDisabled: true }));
  assert.equal(at("knob").draggable, undefined);
  assert.equal(at("track").handle_of, undefined);
  await settled(() => setState({ isDisabled: false }));
  assert.equal(at("track").handle_of, idOf("knob"));
  // Its parent removed: React forgets the knob itself only after the commit.
  await settled(() => setState({ hasKnob: false }));
  assert.equal(idOf("knob"), undefined);
  assert.equal(at("track").handle_of, undefined);
  assert.deepEqual(faults, [], "no op names a node the host has let go of");
});
