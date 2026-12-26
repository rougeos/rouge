import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { setTimeout as delay } from "node:timers/promises";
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
      export { Files } from "./src/files.tsx";
      export { FilesToolbar } from "./src/filesToolbar.tsx";
      export { FolderCacheContext } from "./src/useFolder.ts";
      export { FilesWindowContext } from "./src/useWindowState.ts";
      export { startFiles } from "./src/startFiles.tsx";
      export { FilesWindows } from "./src/windowState.ts";
      export { LiveDb } from "@rouge-kit/live-query";
      export { FILES_KEYMAP, Open } from "./src/commands.ts";
      export { CommandRegistry, CommandWindow } from "@rouge-kit/commands";
      export { native } from "@rouge-kit/react";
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
const {
  Files, FilesTable, FilesToolbar, FolderCacheContext, FilesWindowContext, FILES_KEYMAP, Open,
  CommandRegistry, CommandWindow, Table, startFiles, FilesWindows, LiveDb, native,
} = await import(pathToFileURL(bundle).href);

test("Browse Home offers Open on directory rows and only for one selected folder", async t => {
  globalThis.IS_REACT_ACT_ENVIRONMENT = true;
  const registry = new CommandRegistry({ keymap: FILES_KEYMAP, platform: "other" });
  const shortcut = key => registry.key({ key, cmd: true, ctrl: true, alt: false, shift: false });
  const opened = [];
  const selected = [];
  const folder = { name: "Work", kind: "directory" };
  const file = { name: "notes", kind: "file" };
  const rows = [folder, file, { name: "Alias", kind: "symlink" }, { name: "pipe", kind: "other" }];
  let tree;
  await act(() => { tree = create(null); });
  t.after(async () => {
    await act(() => tree.unmount());
    delete globalThis.IS_REACT_ACT_ENVIRONMENT;
  });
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

test("a reopened browser answers Open, opens an unselected folder and restores selection with Back", async t => {
  const home = await mkdtemp(join(dir, "home-"));
  await mkdir(join(home, "Study"));
  await writeFile(join(home, "Readme.txt"), "");
  await writeFile(join(home, "Study/Marker.txt"), "");
  // Keep the browser, Table's row template and Kit's event dispatch together.
  const ops = [];
  const replies = [];
  let send;
  const previous = globalThis.__kitHost;
  globalThis.__kitHost = {
    connect(listener) { send = event => listener(JSON.stringify(event)); },
    apply(batch) { ops.push(...JSON.parse(batch).ops); },
    request(json) {
      const message = JSON.parse(json);
      if (message.op === "launched") replies.push(message);
      return "null";
    },
    dropBytes() {},
  };
  t.after(() => {
    send?.({ t: "closing", reason: "quit" });
    globalThis.__kitHost = previous;
  });
  const db = await LiveDb.open(":memory:");
  const windows = new FilesWindows(db);
  const last = windows.create("Study");
  windows.retire(last);
  const session = await startFiles(home, db);
  await session.open();
  const [key] = windows.keys();
  const row = name => ops.findLast(op => op[0] === "rd" && op[4].some(item => item.key === name));
  const until = async ready => {
    for (let i = 0; !ready() && i < 200; i++) await delay(10);
    assert.ok(ready());
  };
  await until(() => row("Readme.txt"));
  // Kit resolves the Open answer to a root by its first frame's ID.
  const browser = ops.find(op => op[0] === "c" && op[2] === "window");
  assert.equal(browser[3].window.id, last);
  assert.notEqual(key, last);
  send({ t: "launch", kind: "open", paths: [home], ask: 1 });
  await until(() => replies.length);
  assert.deepEqual(replies, [{ op: "launched", ask: 1, root: browser[1] }]);
  const id = row("Readme.txt")[1];
  send({ t: "row", id, key: "Readme.txt", action: 0 });
  await until(() => row("Readme.txt")[4].some(item => item.key === "Readme.txt" && item.isSelected));
  // Table's named Open follows the press and selects before opening.
  send({ t: "row", id, key: "Study", action: 1 });
  assert.equal(windows.get(key).path, "Study");
  await until(() => row("Marker.txt"));
  const back = ops.find(op => op[0] === "c" && op[3].id === "files-toolbar-back");
  send({ t: "press", id: back[1] });
  assert.equal(windows.get(key).path, "");
  assert.deepEqual(windows.get(key).selected, ["Study"]);
});

test("Open refuses a displayed directory while its parent listing is stale or replaced", async t => {
  globalThis.IS_REACT_ACT_ENVIRONMENT = true;
  const db = await LiveDb.open(":memory:");
  t.mock.method(native, "publishCommands", () => {});
  const browser = new FilesWindows(db).open();
  browser.update({ path: "Project", selected: ["Pictures"] });
  const original = { entries: [{ name: "Pictures", kind: "directory" }] };
  const home = { entries: [] };
  let current = original, notify, tree;
  const cache = {
    get(path, displayed) {
      if (path !== "Project") return home;
      return current ?? (displayed ? original : undefined);
    },
    subscribe(path, listener) {
      if (path === "Project") notify = listener;
      return () => {};
    },
  };
  t.after(async () => {
    await act(() => tree?.unmount());
    browser.finish("ended");
    db.raw.close();
    delete globalThis.IS_REACT_ACT_ENVIRONMENT;
  });
  await act(() => {
    tree = create(createElement(FolderCacheContext.Provider, { value: cache },
      createElement(FilesWindowContext.Provider, { value: browser }, createElement(Files, { testID: "files" }))));
  });
  const table = () => tree.root.findByType(Table).props;
  const toolbar = () => tree.root.findByType(FilesToolbar).props;
  const { registry } = tree.root.findByType(CommandWindow).props;
  const pane = tree.root.findByProps({ name: "table", isFocusScope: true });
  const focus = pane.find(node => typeof node.type === "string" && node.props.onFocusWithin);
  await act(() => focus.props.onFocusWithin(true));
  const shown = browser.get();
  // A pending read hides the old snapshot from commands. A replacement
  // can also be ready in the cache before React commits the next rows.
  const old = table();
  for (const next of [
    undefined,
    { entries: [], error: "ENOENT" },
    { entries: [{ name: "Pictures", kind: "file" }] },
    { entries: original.entries },
  ]) {
    current = next;
    await act(() => { assert.equal(registry.invoke(Open), true); });
    assert.equal(browser.get(), shown);
    await act(() => table().onOpen(["Pictures"]));
    assert.equal(browser.get(), shown);
    assert.equal(toolbar().canGoBack, false);
  }
  await act(() => notify());
  await act(() => old.onOpen(["Pictures"]));
  assert.equal(browser.get(), shown);
  await act(() => { assert.equal(registry.invoke(Open), true); });
  assert.equal(browser.get().path, "Project/Pictures");
  assert.equal(toolbar().canGoBack, true);
});
