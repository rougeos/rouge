import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { build } from "esbuild";
import { createElement } from "react";
import { act, create } from "react-test-renderer";

const app = fileURLToPath(new URL("..", import.meta.url));
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "files-table-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "table.mjs");
await build({
  stdin: {
    contents: `export { FilesTable } from "./src/filesTable.tsx";
      export { FILES_KEYMAP, Open } from "./src/commands.ts";
      export { CommandRegistry, CommandWindow } from "@rouge-kit/commands";
      export { Table } from "@rouge-kit/components";`,
    resolveDir: app,
  },
  outfile: bundle,
  platform: "node",
  format: "esm",
  jsx: "automatic",
  jsxImportSource: "@rouge-kit/react",
  bundle: true,
  external: ["react", "react/*", "bun:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  plugins: [styleCompilerEsbuild()],
});
const { FilesTable, FILES_KEYMAP, Open, CommandRegistry, CommandWindow, Table } = await import(pathToFileURL(bundle).href);
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

test("Browse Home offers Open on directory rows and only for one selected folder", async t => {
  const registry = new CommandRegistry({ keymap: FILES_KEYMAP, platform: "other" });
  const shortcut = key => registry.key({ key, cmd: true, ctrl: true, alt: false, shift: false });
  const opened = [];
  const selected = [];
  const folder = { name: "Work", kind: "directory" };
  const file = { name: "notes", kind: "file" };
  const rows = [folder, file, { name: "Alias", kind: "symlink" }, { name: "pipe", kind: "other" }];
  let tree;
  await act(() => { tree = create(null); });
  t.after(() => act(() => tree.unmount()));
  const show = async (selection, entries = rows) => {
    await act(() => tree.update(createElement(CommandWindow, { registry, isActive: false },
      createElement(FilesTable, {
        rows: entries, selected: selection, path: "", title: "Home", emptyText: "Empty", testID: "files",
        sort: { column: "name", direction: "ascending" },
        onOpen: name => opened.push(name), onSelect: names => selected.push(names), onSort: () => {},
      }))));
    return tree.root.findByType(Table).props;
  };
  const table = await show([]);
  assert.deepEqual(rows.map(table.isOpenable), [true, false, false, false]);
  assert.equal(registry.invoke(Open), false);
  assert.equal(shortcut("a"), true);
  assert.deepEqual(selected, [["Work", "notes", "Alias", "pipe"]]);
  table.onOpen(["Work"]);
  assert.deepEqual(opened, ["Work"]);
  await show(["Work"]);
  assert.equal(shortcut("o"), true);
  const grid = tree.root.findByProps({ role: "grid" });
  await act(() => grid.props.onKeyDown({ key: "ArrowDown" }));
  assert.deepEqual(selected.at(-1), ["notes"]);
  assert.deepEqual(opened, ["Work", "Work"]);
  for (const selection of [["notes"], ["Work", "notes"], ["gone"]]) {
    const current = await show(selection);
    assert.equal(shortcut("ArrowDown"), false);
    current.onOpen(selection);
  }
  const changed = await show(["Work"], [{ name: "Work", kind: "file" }, file]);
  assert.equal(changed.isOpenable(changed.rows[0]), false);
  assert.equal(registry.invoke(Open), false);
  changed.onOpen(["Work"]);
  await show([], []);
  assert.equal(shortcut("a"), false);
  assert.equal(shortcut("o"), false);
  assert.deepEqual(opened, ["Work", "Work"]);
});
