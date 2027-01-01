// When a press opens an item (`onOpen`: src/table.tsx, src/iconGrid.tsx, src/list.tsx): the second press
// of a run of quick presses, and no other. The host says of each press which of its run it is (`count`:
// 1 for the first press on a row, and again after another row, a move or a pause; 0 for a key and for
// assistive technology). The components and the reconciler are bundled together, against a fake native
// host.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h, Fragment, useEffect } from "react";
import { styleCompilerEsbuild } from "../../style/src/plugins.mjs";

const pkg = fileURLToPath(new URL("..", import.meta.url));
mkdirSync(join(pkg, "node_modules"), { recursive: true });
const dir = mkdtempSync(join(pkg, "node_modules", ".test-"));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));
await build({
  stdin: {
    contents: `
      export { IconGrid } from "./src/iconGrid.tsx";
      export { List } from "./src/list.tsx";
      export { Table } from "./src/table.tsx";
      export { render } from "@rouge-kit/react";
      export { file } from "@rouge-kit/icons";`,
    resolveDir: pkg,
    loader: "ts",
  },
  outfile: join(dir, "open.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  jsx: "automatic",
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  plugins: [styleCompilerEsbuild()],
  logLevel: "error",
});

const batches = [];
let event;
globalThis.__kitHost = {
  connect(listener) { event = (e) => listener(JSON.stringify(e)); },
  apply(batch) { batches.push(JSON.parse(batch)); },
  request() { return "null"; },
  dropBytes() {},
};
const { IconGrid, List, Table, render, file } = await import(pathToFileURL(join(dir, "open.mjs")).href);

/** Beside what is under test: tells that the render it is part of is on screen. */
const Rendered = ({ tell }) => { useEffect(tell); return null; };

let renders = 0;
/** Renders `element` and gives the node of its template list and the number of a row's press in it. */
async function shown(element) {
  batches.splice(0);
  await new Promise((tell) => render(h(Fragment, { key: ++renders }, element, h(Rendered, { tell: () => tell() }))));
  await new Promise((r) => setImmediate(r));
  const ops = batches.splice(0).flatMap((b) => b.ops);
  const list = ops.findLast((o) => o[0] === "rd")[1];
  const made = JSON.stringify(ops);
  const press = Number(made.match(/"press":(\d+)/)?.[1]);
  assert.ok(Number.isInteger(press), "a row's press is in the template");
  const pressed = async (key, count, more = {}) => {
    event({ t: "row", id: list, key, action: press, count, ...more });
    await new Promise((r) => setImmediate(r));
  };
  pressed.made = made;
  // The row's action named Open: its number follows the press's.
  pressed.open = async (key) => {
    event({ t: "row", id: list, key, action: press + 1 });
    await new Promise((r) => setImmediate(r));
  };
  return pressed;
}

const ROWS = [{ id: "a", name: "A" }, { id: "b", name: "B" }];
const keyOf = (row) => row.id;
const nameOf = (row) => row.name;

const items = ROWS.map((row) => ({ id: row.id, title: row.name }));
const listOf = (props) => h(List, { label: "Files", items, ...props });

const FORMS = {
  List: (onOpen) => listOf({ onOpen }),
  Table: (onOpen) => h(Table, { label: "Files", rows: ROWS, rowKey: keyOf, columns: [{ id: "name", title: "Name", value: nameOf }], onOpen }),
  IconGrid: (onOpen) => h(IconGrid, { label: "Files", items: ROWS, itemKey: keyOf, title: nameOf, icon: () => file, onOpen }),
};

for (const [name, form] of Object.entries(FORMS)) {
  test(`${name}: four quick presses open once`, async () => {
    const opened = [];
    const press = await shown(form((keys) => opened.push(keys)));
    for (const count of [1, 2, 3, 4]) {
      await press("a", count);
    }
    assert.deepEqual(opened, [["a"]]);
  });

  test(`${name}: each run opens once, and a press of another row or by no pointer opens nothing`, async () => {
    const opened = [];
    const press = await shown(form((keys) => opened.push(keys)));
    await press("a", 1);
    await press("b", 1);
    await press("b", 0);
    assert.deepEqual(opened, []);
    await press("b", 2);
    await press("b", 1);
    await press("b", 2);
    assert.deepEqual(opened, [["b"], ["b"]]);
  });
}

test("List: a row that is not openable is selected and no more, and its Open is off", async () => {
  const opened = [];
  const selected = [];
  const press = await shown(listOf({ selectionMode: "multiple", isOpenable: (item) => item.id === "a", onSelectionChange: (ids) => selected.push(ids), onOpen: (ids) => opened.push(ids) }));
  await press("b", 1);
  await press("b", 2);
  await press.open("b");
  assert.deepEqual(opened, []);
  assert.deepEqual(selected.at(-1), ["b"]);
  await press.open("a");
  assert.deepEqual([opened, selected.at(-1)], [[["a"]], ["a"]]);
});

test("List: with several rows selected a double press opens the one pressed, as a Table's does", async () => {
  const opened = [];
  const press = await shown(listOf({ selectionMode: "multiple", defaultSelected: ["a", "b"], onOpen: (ids) => opened.push(ids) }));
  await press("b", 1);
  await press("b", 2);
  assert.deepEqual(opened, [["b"]]);
});

test("List: a Shift or Command press opens nothing, and one with no onOpen offers no Open", async () => {
  const opened = [];
  const press = await shown(listOf({ selectionMode: "multiple", onOpen: (ids) => opened.push(ids) }));
  await press("a", 2, { shift: true });
  await press("a", 2, { cmd: true });
  assert.deepEqual(opened, []);
  assert.match(press.made, /"Open"/);
  assert.doesNotMatch((await shown(listOf({}))).made, /"Open"/);
});

test("List: while a title is edited nothing opens", async () => {
  const opened = [];
  const edit = { item: "a", label: "Name", text: "A", onChange: () => {}, onCommit: () => {}, onCancel: () => {} };
  const press = await shown(listOf({ edit, onOpen: (ids) => opened.push(ids) }));
  await press("b", 2);
  await press.open("b");
  assert.deepEqual(opened, []);
});
