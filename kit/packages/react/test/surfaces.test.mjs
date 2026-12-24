// A program of several surfaces (`<ShellSurface>`, T808; src/surfaces.ts): the scale, the keys and
// the text field with the focus (T1094) of one reach the components in it, and no others. The package is compiled with esbuild and runs
// against a fake native host.
import { beforeEach, test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h, createRef, useContext, useEffect } from "react";

mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));

let emit;
/** The number of each surface's element, by the surface's name: the last one made. */
const elements = {};
/** The numbers of the text fields, in the order they were made, and the edits asked of them. */
const inputs = [], edits = [];
globalThis.__kitHost = {
  connect(onEvent) { emit = (m) => onEvent(JSON.stringify(m)); },
  apply(json) {
    for (const [op, id, kind, props] of JSON.parse(json).ops) {
      if (op === "c" && kind === "shell_surface") elements[props.shell.name] = id;
      if (op === "c" && kind === "input") inputs.push(id);
      if (op === "ed") edits.push([id, kind]);
    }
  },
  request: () => "null",
  dropBytes() {},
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
const { addFieldListener, addKeyListener, passKey, render, ShellSurface, SurfaceContext, useDisplayScale } = await import(pathToFileURL(join(dir, "kit.mjs")).href);

const settled = async () => { for (let i = 0; i < 20; i++) await new Promise((r) => setImmediate(r)); };

/** What each reader rendered with, the keys each heard, and the fields it was told of, by name. */
let scales, keys, fields;
/** An element in each reader's. */
const boxes = { bar: createRef(), dock: createRef(), launcher: createRef(), program: createRef() };
beforeEach(() => { scales = {}; keys = {}; fields = {}; });
function Reader({ name }) {
  (scales[name] ??= []).push(useDisplayScale());
  const surface = useContext(SurfaceContext);
  useEffect(() => addKeyListener((e) => (keys[name] ??= []).push(e.key), surface), [name, surface]);
  useEffect(() => addFieldListener((field) => (fields[name] ??= []).push(field), surface), [name, surface]);
  return h("view", {}, h("view", { ref: boxes[name] }), h("input", {}));
}
const surface = (name, key) => h(ShellSurface, { name, level: "aboveWindows", key: key ?? name }, h(Reader, { name }));
const press = (key, root) => emit({ t: "key", key, shift: false, cmd: false, alt: false, ctrl: false, repeat: false, ...(root && { root }) });

test("each surface is told its own scale, and its readers alone render again", async () => {
  render([surface("bar"), surface("dock")]);
  await settled();
  emit({ t: "displayscale", scale: 1.5, root: elements.bar });
  await settled();
  emit({ t: "displayscale", scale: 1, root: elements.dock });
  await settled();
  emit({ t: "displayscale", scale: 2, root: elements.dock });
  await settled();
  assert.deepEqual(scales, { bar: [1, 1.5], dock: [1, 2] });
});

test("one mounted later starts at the last scale told, until its own is", async () => {
  render([surface("bar"), surface("dock"), surface("launcher")]);
  await settled();
  assert.deepEqual(scales.launcher, [2]);
  emit({ t: "displayscale", scale: 1, root: elements.launcher });
  await settled();
  assert.deepEqual(scales, { bar: [1.5], dock: [2], launcher: [2, 1] });
});

test("one that goes and comes back under its name is told by its new element", async () => {
  render([surface("bar", "again")]);
  await settled();
  emit({ t: "displayscale", scale: 1.25, root: elements.bar });
  await settled();
  assert.deepEqual(scales, { bar: [1, 1.25] });
});

test("a key goes to the surface that has the keyboard, and to those that listen for all", async () => {
  render([surface("bar"), surface("dock"), h(Reader, { key: "program", name: "program" })]);
  await settled();
  press("a", elements.bar);
  press("b", elements.dock);
  press("c");
  await settled();
  assert.deepEqual(keys, { bar: ["a", "c"], dock: ["b", "c"], program: ["a", "b", "c"] });

  // One that an element hands on is its own surface's.
  keys = {};
  passKey({ key: "d" }, boxes.dock.current);
  passKey({ key: "e" }, boxes.program.current);
  assert.deepEqual(keys, { bar: ["e"], dock: ["d", "e"], program: ["d", "e"] });
});

test("the text field with the focus is told to its surface, does what is asked, and is told to a later listener", async () => {
  inputs.length = 0;
  render([surface("bar", "fields-bar"), surface("dock", "fields-dock")]);
  await settled();
  const [inBar] = inputs;
  emit({ t: "edits", id: inBar, can: ["paste", "selectAll"], root: elements.bar });
  await settled();
  assert.deepEqual(fields.bar.map((f) => f?.can), [undefined, ["paste", "selectAll"]]);
  assert.deepEqual(fields.dock, [undefined]);
  fields.bar[1].edit("paste");
  await settled();
  assert.deepEqual(edits, [[inBar, "paste"]]);

  // One that listens later, for all of the program.
  render([surface("bar", "fields-bar"), surface("dock", "fields-dock"), h(Reader, { key: "program", name: "program" })]);
  await settled();
  assert.deepEqual(fields.program.map((f) => f?.can), [["paste", "selectAll"]]);
  emit({ t: "edits", root: elements.bar });
  await settled();
  assert.deepEqual([fields.bar.at(-1), fields.program.at(-1), fields.dock.length], [undefined, undefined, 1]);
});
