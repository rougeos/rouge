// Menus the system shows (src/menuList.tsx; docs/protocol.md, "A menu shown by the system";
// T624): what Menu, ContextMenu and Select ask of a host that shows them, and what its answer
// does. Compiled with esbuild and the style compiler, as an app is built, and run against a fake
// native host (`globalThis.__kitHost`) that says it shows menus and keeps each request and batch.
// That the system's menu then opens, and how it behaves, is test/overlay_surfaces_mac.py.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h, Fragment } from "react";
import { styleCompilerEsbuild } from "../../style/src/plugins.mjs";

const pkg = fileURLToPath(new URL("..", import.meta.url));
mkdirSync(join(pkg, "node_modules"), { recursive: true });
const dir = mkdtempSync(join(pkg, "node_modules", ".test-"));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));
await build({
  stdin: { contents: `export { render, Window } from "@rouge-kit/react"; export { Button, ContextMenu, Menu, Select } from "./src/index.ts";`, resolveDir: pkg, loader: "ts" },
  outfile: join(dir, "menus.mjs"), bundle: true, platform: "node", format: "esm", jsx: "automatic", jsxImportSource: "@rouge-kit/react",
  define: { "process.env.NODE_ENV": '"development"' },
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:sqlite", "bun:jsc", "node:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  plugins: [styleCompilerEsbuild()], logLevel: "error",
});

// The fake host: the tree's nodes by test id, its windows by their `id`, whether an overlay was drawn, and the menus asked for.
let send;
const nodes = new Map();
const windows = new Map();
const overlays = [];
const menus = [];
globalThis.__kitHost = {
  connect(onEvent) { send = (e) => onEvent(JSON.stringify(e)); },
  apply(json) {
    for (const [op, id, , props] of JSON.parse(json).ops) {
      if (op !== "c" || !props) continue;
      if (props.window?.id) windows.set(props.window.id, id);
      if (props.id) nodes.set(props.id, id);
      if (props.overlay) overlays.push(props.overlay);
    }
    return 0;
  },
  request(json) {
    const r = JSON.parse(json);
    if (r.op === "system-menus") return "true";
    if (r.op === "system-menu") { menus.push(r); return "true"; }
    return "null";
  },
  dropBytes() {},
};
const { render, Window, Button, ContextMenu, Menu, Select } = await import(pathToFileURL(join(dir, "menus.mjs")).href);

const settle = () => new Promise((r) => setTimeout(r, 30));
const picked = [];
const drawing = { v: 24, o: "M4 12h16" };
const entries = [
  { value: "transform", label: "Transformations", icon: drawing, submenu: [{ value: "upper", label: "Upper", isDestructive: true }] },
  { separator: true },
  { group: "Clipboard" },
  { value: "copy", label: "Copy", icon: drawing, shortcut: "Mod+C" },
  { value: "wrap", label: "Wrap", isChecked: true, isDisabled: true },
];
const sizes = [{ value: "s", label: "Small" }, { value: "m", label: "Medium" }];

/** The one menu asked for by `act`. */
async function asked(act) {
  menus.length = 0;
  act();
  await settle();
  assert.equal(menus.length, 1, `one menu asked for, not ${menus.length}`);
  return menus[0];
}

async function closed(menu, value) {
  picked.length = 0;
  send({ t: "system-menu-closed", id: menu.id, value });
  await settle();
  return [...picked];
}

const press = (testID) => send({ t: "press", id: nodes.get(testID) });

test("the menus are rendered", async () => {
  render(h("view", null,
    h(Menu, { label: "Edit", entries, testID: "edit", trigger: h(Button, null, "Edit"), onAction: (v) => picked.push(v) }),
    h(Select, { label: "Size", options: sizes, defaultValue: "m", testID: "size", onChange: (v) => picked.push(v) }),
    h(ContextMenu, { label: "More", entries, testID: "area", onAction: (v) => picked.push(v), children: h("view", null) })));
  await settle();
  for (const id of ["edit", "size", "area"]) assert.ok(nodes.has(id), `no ${id} in ${[...nodes.keys()]}`);
});

test("a menu asks for the system's, draws nothing, and its choice is onAction's", async () => {
  const m = await asked(() => press("edit"));
  assert.equal(m.anchor, "edit");
  assert.deepEqual(m.entries, [
    { label: "Transformations", icon: drawing, entries: [{ value: "upper", label: "Upper", isChecked: false, isDestructive: true }] },
    { separator: true },
    { group: "Clipboard" },
    { value: "copy", label: "Copy", icon: drawing, shortcut: "Mod+C", isChecked: false },
    { value: "wrap", label: "Wrap", isDisabled: true, isChecked: true },
  ]);
  // As our own menu is: no narrower, as far below its trigger, its icons of the same size.
  assert.deepEqual([m.minWidth, m.gap, m.iconSize, m.iconStroke], [160, 2, 14, 1.75]);
  assert.deepEqual(await closed(m, "upper"), ["upper"]);
  assert.deepEqual(overlays, []);
  // Closed with nothing chosen, it can be opened again.
  assert.deepEqual(await closed(await asked(() => press("edit")), null), []);
  assert.deepEqual(await closed(await asked(() => press("edit")), "copy"), ["copy"]);
});

test("a press held on the trigger, which the system's menu takes, keeps the menu", async () => {
  const track = (phase, extra) => send({ t: "track", id: nodes.get("edit"), phase, x: 5, y: 5, w: 40, h: 24, dx: 0, dy: 0, ...extra });
  const m = await asked(() => track("down"));
  track("up", { canceled: true });
  await settle();
  assert.equal(menus.length, 1);
  assert.deepEqual(await closed(m, "copy"), ["copy"]);
  // Moved and released in the moment before the system took the press: the menu is up all the same.
  const again = await asked(() => track("down"));
  track("move", { dy: 60 });
  track("up", { dy: 60 });
  await settle();
  assert.deepEqual(await closed(again, "copy"), ["copy"]);
  // The trigger takes a press of its own again (useHold's quiet time).
  await new Promise((r) => setTimeout(r, 320));
});

test("a select's opens over its trigger, at the chosen value", async () => {
  const m = await asked(() => press("size"));
  assert.equal(m.anchor, "size");
  assert.equal(m.selected, "m");
  assert.equal(m.minWidth, undefined, "as wide as its trigger");
  assert.deepEqual(m.entries.map((e) => [e.value, e.isChecked]), [["s", false], ["m", true]]);
  assert.deepEqual(await closed(m, "s"), ["s"]);
  assert.equal((await asked(() => press("size"))).selected, "s");
});

test("a context menu opens at the press", async () => {
  const m = await asked(() => send({ t: "context", id: nodes.get("area"), x: 40, y: 60 }));
  assert.deepEqual(m.at, [40, 60]);
  assert.equal(m.anchor, undefined);
  assert.deepEqual(await closed(m, "copy"), ["copy"]);
});

test("in an app of several windows, a menu names the one it was asked for in", async () => {
  assert.equal((await asked(() => press("edit"))).root, undefined, "no window named by an app of one");
  render(h(Fragment, null, ["a", "b"].map((id) =>
    h(Window, { key: id, id }, h("view", null,
      h(Menu, { label: "Edit", entries, testID: `edit-${id}`, trigger: h(Button, null, "Edit"), onAction: (v) => picked.push(v) }),
      h(ContextMenu, { label: "More", entries, testID: `area-${id}`, onAction: (v) => picked.push(v), children: h("view", null) }))))));
  await settle();
  for (const id of ["a", "b"]) {
    const m = await asked(() => press(`edit-${id}`));
    assert.deepEqual([m.root, m.anchor], [windows.get(id), `edit-${id}`]);
    assert.deepEqual(await closed(m, "copy"), ["copy"]);
    const at = await asked(() => send({ t: "context", id: nodes.get(`area-${id}`), x: 40, y: 60 }));
    assert.deepEqual([at.root, at.at], [windows.get(id), [40, 60]]);
    assert.deepEqual(await closed(at, "copy"), ["copy"]);
  }
});

test("the answer of a menu whose component is gone goes nowhere", async () => {
  const m = await asked(() => press("edit-a"));
  render(h("view", null));
  await settle();
  assert.deepEqual(await closed(m, "copy"), []);
});
