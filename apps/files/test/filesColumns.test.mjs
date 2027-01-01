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
import { byteNames } from "../src/byteNames.ts";
import { installIconHost } from "./iconHost.mjs";

installIconHost();

const app = fileURLToPath(new URL("..", import.meta.url));
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "files-columns-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "columns.mjs");
await build({
  stdin: {
    contents: `export { Files } from "./src/files.tsx";
      export { FilesToolbar } from "./src/filesToolbar.tsx";
      export { FilesWindowContext } from "./src/useWindowState.ts";
      export { FilesWindows } from "./src/windowState.ts";
      export { FolderCache } from "./src/folderCache.ts";
      export { FolderCacheContext } from "./src/useFolder.ts";
      export { Open, Rename } from "./src/commands.ts";
      export { LiveDb } from "@rouge-kit/live-query";
      export { CommandWindow, SelectAll } from "@rouge-kit/commands";
      export { drawnIcons, EmptyState, Icon, List } from "@rouge-kit/components";
      export { Image, native } from "@rouge-kit/react";`,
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
  Files, FilesToolbar, FilesWindowContext, FilesWindows, FolderCache, FolderCacheContext,
  Open, Rename, LiveDb, CommandWindow, SelectAll, drawnIcons, EmptyState, Icon, List, Image, native,
} = await import(pathToFileURL(bundle).href);

async function mount(t, cache, initial) {
  globalThis.IS_REACT_ACT_ENVIRONMENT = true;
  const db = await LiveDb.open(":memory:");
  const browser = new FilesWindows(db).open();
  browser.view.set("columns");
  if (initial) browser.update(initial);
  t.mock.method(native, "publishCommands", () => {});
  const reveal = t.mock.method(native, "reveal", () => {});
  const focus = t.mock.method(native, "focusFirst", async () => true);
  let tree;
  t.after(async () => {
    await act(() => tree?.unmount());
    cache.close?.();
    browser.finish("ended");
    db.raw.close();
    delete globalThis.IS_REACT_ACT_ENVIRONMENT;
  });
  await act(() => {
    tree = create(createElement(FolderCacheContext.Provider, { value: cache },
      createElement(FilesWindowContext.Provider, { value: browser }, createElement(Files, { testID: "files" }))), {
      createNodeMock: node => /^files-columns-.*(pane|details)$/.test(node.props.testID)
        ? { id: node.props.testID } : null,
    });
  });
  const pane = tree.root.findByProps({ name: "table", isFocusScope: true });
  const scope = pane.find(node => typeof node.type === "string" && node.props.onFocusWithin);
  await act(() => scope.props.onFocusWithin(true));
  const { registry } = tree.root.findByType(CommandWindow).props;
  const host = id => tree.root.find(node => typeof node.type === "string" && node.props.testID === id).props;
  const lists = () => tree.root.findAllByType(List).filter(node => node.props.testID.startsWith("files-columns-"));
  const column = index => lists()[index].props;
  const toolbar = () => tree.root.findByType(FilesToolbar).props;
  return {
    tree, toolbar, column, host, state: browser.get,
    columns: () => lists().map(node => String(node.props.label)),
    focused: () => focus.mock.calls.map(call => call.arguments[0].id),
    revealed: () => reveal.mock.calls.at(-1).arguments[0].id,
    select: (index, ...keys) => act(() => column(index).onSelectionChange(keys)),
    arrow: (index, key, mods) => act(() => host(`files-columns-${index}-pane`).onKeyDown({ key, ...mods })),
    key: (index, key) => act(() => host(`files-columns-${index}`).onKeyDown({ key })),
    command: (command, expected = true) => act(() => { assert.equal(registry.invoke(command), expected); }),
  };
}

test("Columns keeps search in the active folder, visits siblings and restores Back and Forward", async t => {
  const home = await mkdtemp(join(dir, "home-"));
  await mkdir(join(home, "Work/Notes"), { recursive: true });
  await mkdir(join(home, "Photos"));
  await writeFile(join(home, "Work/Read me.txt"), "");
  const cache = new FolderCache(home);
  const ui = await mount(t, cache);
  // Start cold. A watch can retire a preload even before the first
  // commit. Wait for both the cache and each mounted list before acting.
  const loaded = async (...paths) => {
    for (let attempt = 0; attempt < 300; attempt++) {
      const labels = ui.columns();
      if (!ui.tree.root.findAllByType(EmptyState).some(node => node.props.isLoading)
        && paths.every((path, index) => cache.get(path) && labels[index]
          && String(ui.column(index).emptyText) !== "Opening folder…")) {
        for (const path of paths) assert.equal(cache.get(path).error, undefined);
        return;
      }
      await act(async () => { await delay(10); });
    }
    assert.fail(`Folder listings did not settle for ${JSON.stringify(paths)}`);
  };
  await loaded("");
  await act(() => ui.toolbar().onSearch("work"));
  await ui.key(0, "ArrowDown");
  await loaded("", "Work");
  assert.deepEqual(ui.columns(), ["Files", "Work"]);
  assert.deepEqual(ui.column(0).items.map(item => item.id), ["Work"]);
  assert.deepEqual(ui.column(1).items.map(item => item.id), ["Notes", "Read me.txt"]);
  assert.equal(ui.column(0).items[0].icon, drawnIcons.folder);
  assert.equal(ui.column(1).items[1].icon, drawnIcons.text);
  assert.equal(String(ui.toolbar().title), "Work");
  assert.equal(ui.column(0).shouldAutoFocus, true);
  assert.equal(ui.column(1).shouldAutoFocus, undefined);
  assert.equal(ui.revealed(), "files-columns-1-pane");
  assert.deepEqual(ui.focused(), []);
  await ui.arrow(0, "ArrowRight", { cmd: true });
  assert.equal(ui.state().path, "");
  await loaded("", "Work");
  await ui.arrow(0, "ArrowRight");
  assert.equal(ui.state().path, "Work");
  assert.equal(ui.toolbar().search, "");
  assert.deepEqual(ui.focused(), ["files-columns-1-pane"]);
  await loaded("", "Work");
  await ui.key(1, "ArrowDown");
  await loaded("", "Work", "Work/Notes");
  assert.deepEqual(ui.columns(), ["Files", "Work", "Notes"]);
  assert.equal(ui.column(0).reveal, "Work");
  assert.equal(ui.column(1).reveal, "Notes");
  await ui.command(Open);
  assert.equal(ui.state().path, "Work/Notes");
  await loaded("", "Work", "Work/Notes");
  await ui.arrow(2, "ArrowLeft");
  await loaded("", "Work", "Work/Notes");
  assert.equal(ui.state().path, "Work");
  assert.deepEqual(ui.state().selected, ["Notes"]);
  assert.deepEqual(ui.focused(), ["files-columns-1-pane", "files-columns-2-pane", "files-columns-1-pane"]);
  await ui.select(0, "Photos");
  await loaded("", "Photos");
  assert.deepEqual(ui.columns(), ["Files", "Photos"]);
  assert.equal(ui.focused().at(-1), "files-columns-0-pane");
  await act(() => ui.toolbar().onStep(-1));
  await loaded("", "Work", "Work/Notes");
  assert.deepEqual(ui.columns(), ["Files", "Work", "Notes"]);
  await act(() => ui.toolbar().onStep(1));
  await loaded("", "Photos");
  assert.deepEqual(ui.columns(), ["Files", "Photos"]);
  await ui.command(SelectAll);
  assert.deepEqual(ui.state().selected, ["Photos", "Work"]);
  assert.deepEqual(ui.columns(), ["Files"]);
  await ui.command(Open, false);
});

// Keep the real Files window and navigation. Vary when a listing is
// published independently from when the cache stops accepting its rows.
function listings(entries) {
  const snapshots = new Map(entries);
  const readers = new Map();
  return {
    get: path => snapshots.get(path),
    subscribe(path, notify) {
      const set = readers.get(path) ?? new Set();
      set.add(notify);
      readers.set(path, set);
      return () => set.delete(notify);
    },
    preload: async () => {},
    readers: path => readers.get(path)?.size ?? 0,
    replace(path, snapshot) { snapshots.set(path, snapshot); },
    publish(path, snapshot) {
      snapshots.set(path, snapshot);
      return act(() => { readers.get(path)?.forEach(notify => notify()); });
    },
  };
}

test("a slow child gets focus on entry only, and an ancestor survives a missing folder", async t => {
  const home = { entries: [{ name: "Drafts", kind: "directory" }] };
  const cache = listings([["", home]]);
  const ui = await mount(t, cache, { selected: ["Drafts"] });
  assert.equal(cache.readers(""), 2); // Favorites and browser, no third active subscription.
  assert.equal(cache.readers("Drafts"), 1);
  assert.equal(String(ui.column(1).emptyText), "Opening folder…");
  await ui.select(1, "late");
  assert.equal(ui.state().path, "");
  await ui.arrow(0, "ArrowRight");
  assert.equal(ui.state().path, "Drafts");
  assert.deepEqual(ui.focused(), ["files-columns-1-pane"]);
  assert.equal(cache.readers("Drafts"), 1);
  await cache.publish("Drafts", { entries: [{ name: "late", kind: "file" }] });
  await ui.key(1, "ArrowDown");
  assert.equal(ui.revealed(), "files-columns-details");
  assert.equal(String(ui.toolbar().title), "Drafts");
  assert.deepEqual(ui.focused(), ["files-columns-1-pane"]);
  await cache.publish("Drafts", { entries: [], error: "ENOENT" });
  assert.equal(String(ui.host("files-columns-1-empty")["aria-label"]), "Can’t Open This Folder");
  await cache.publish("", { entries: [{ name: "Drafts", kind: "file" }] });
  assert.deepEqual(ui.column(0).selected, []);
  await ui.arrow(1, "ArrowLeft");
  assert.equal(ui.state().path, "");
  assert.deepEqual(ui.state().selected, []);
  assert.deepEqual(ui.columns(), ["Files"]);
  assert.equal(cache.readers("Drafts"), 0);
});

test("Rename holds the active column until the edited item disappears", async t => {
  const folders = () => ({ entries: [{ name: "Work", kind: "directory" }] });
  const cache = listings([["", folders()], ["Work", folders()], ["Work/Work", folders()]]);
  const prepareRename = t.mock.fn(async () => assert.fail);
  cache.edits = { prepareRename };
  const ui = await mount(t, cache, { path: "Work", selected: ["Work"] });
  await ui.command(Rename);
  assert.equal(ui.column(0).edit, undefined);
  assert.equal(ui.column(1).edit.item, "Work");
  assert.equal(ui.column(2).edit, undefined);
  await ui.command(Open, false);
  await ui.command(SelectAll, false);
  await ui.arrow(1, "ArrowLeft");
  await ui.arrow(1, "ArrowRight");
  assert.equal(ui.state().path, "Work");
  assert.equal(ui.toolbar().canGoBack, false);
  await act(() => ui.host("files-columns-1-edit").onChangeText("Draft"));
  await ui.select(0, "Work");
  assert.equal(ui.column(1).edit.text, "Draft");
  await cache.publish("Work", { entries: [] });
  assert.equal(prepareRename.mock.calls[0].arguments[3].aborted, true);
  assert.equal(ui.column(1).edit, undefined);
  assert.deepEqual(ui.column(1).selected, []);
  assert.deepEqual(ui.columns(), ["Files", "Work"]);
  await ui.arrow(1, "ArrowLeft");
  assert.equal(ui.state().path, "");
  assert.deepEqual(ui.state().selected, ["Work"]);
});

test("neighbor visits reject changed listings and preserve distinct byte names", async t => {
  const [raw, literal] = byteNames([{ name: Buffer.of(255) }, { name: Buffer.from("\\xFF") }]);
  const home = { entries: [{ name: "Work", kind: "directory" }] };
  const work = { entries: [{ ...raw, kind: "directory" }, { ...literal, kind: "file" }] };
  const cache = listings([["", home], ["Work", work], [`Work/${raw.name}`, { entries: [] }]]);
  const ui = await mount(t, cache, { selected: ["Work"] });
  const retired = ui.column(1).onSelectionChange;
  assert.deepEqual(ui.column(1).items.map(item => [item.id, item.title]), [
    [raw.name, raw.label], [literal.name, literal.label],
  ]);
  await ui.select(1, raw.label);
  cache.replace("Work", { entries: work.entries });
  await ui.select(1, raw.name);
  cache.replace("Work", work);
  cache.replace("", undefined);
  await ui.select(1, raw.name);
  await ui.arrow(0, "ArrowRight");
  assert.equal(ui.state().path, "");
  assert.deepEqual(ui.focused(), []);
  assert.equal(ui.toolbar().canGoBack, false);
  await cache.publish("", home);
  await ui.select(1, raw.name);
  assert.deepEqual(ui.columns(), ["Files", "Work", raw.label]);
  assert.deepEqual(ui.state().selected, [raw.name]);
  await ui.arrow(1, "ArrowRight");
  assert.equal(ui.state().path, `Work/${raw.name}`);
  assert.equal(String(ui.column(2).label), raw.label);
  assert.equal(String(ui.host("files-columns-2-empty")["aria-label"]), "This Folder Is Empty");
  await act(() => ui.toolbar().onStep(-1));
  await act(() => ui.toolbar().onStep(-1));
  await act(() => retired([literal.name]));
  assert.deepEqual(ui.columns(), ["Files", "Work"]);
  assert.equal(ui.toolbar().canGoForward, true);
  await ui.select(1, literal.name);
  assert.deepEqual(ui.state().selected, [literal.name]);
  assert.equal(ui.revealed(), "files-columns-details");
  await ui.command(Open, false);
});

test("a long trail reads the end, then the ancestors scrolled into view, with one visit for a multi-selection", async t => {
  const parts = Array.from({ length: 32 }, (_, i) => `Folder ${i}`);
  const at = depth => parts.slice(0, depth).join("/");
  const entries = parts.map((name, i) => [at(i), { entries: [{ name, kind: "directory" }, { name: "extra", kind: "file" }] }]);
  const cache = listings([...entries, [at(parts.length), { entries: [] }]]);
  const ui = await mount(t, cache, { path: at(parts.length) });
  assert.equal(ui.revealed(), "files-columns-32-pane");
  assert.ok(ui.columns().length < 16);
  assert.equal(cache.readers(at(4)), 0);
  assert.equal(cache.readers(at(31)), 1);
  const strip = ui.tree.root.find(node => typeof node.type === "string" && node.props.testID === "files-columns");
  await act(() => strip.props.onScroll({ x: 235 * 4, y: 0 }));
  assert.equal(cache.readers(at(4)), 1);
  assert.equal(cache.readers(at(32)), 1);
  const ancestor = ui.columns().indexOf("Folder 3");
  assert.deepEqual(ui.column(ancestor).selected, ["Folder 4"]);
  await ui.select(ancestor, "Folder 4", "extra");
  assert.equal(ui.state().path, at(4));
  assert.deepEqual(ui.state().selected, ["Folder 4", "extra"]);
  // The strip keeps its width until a double press could have ended, then shows the end.
  assert.equal(ui.revealed(), "files-columns-32-pane");
  await act(() => new Promise(resolve => setTimeout(resolve, 600)));
  assert.equal(ui.revealed(), "files-columns-4-pane");
  assert.deepEqual(ui.focused(), ["files-columns-4-pane"]);
  assert.equal(cache.readers(at(31)), 0);
  await act(() => ui.toolbar().onStep(-1));
  assert.equal(ui.state().path, at(32));
  assert.equal(ui.toolbar().canGoBack, false);
});

test("only a single pictured file uses the preview queue and a late result cannot replace a new one", async t => {
  const entries = ["A.jpg", "B.png", "C.md"].map(name => ({ name, kind: "file" }));
  const cache = listings([["", { entries }]]);
  const reads = [];
  cache.readThumbnail = (path, entry, signal, decode) => decode(entry, {}, "home", request => {
    const work = Promise.withResolvers();
    reads.push({ path, entry, signal, request, finish: work.resolve });
    return work.promise;
  });
  t.after(() => { for (const read of reads) read.finish({ kind: "canceled" }); });
  const ui = await mount(t, cache);
  await ui.select(0, "A.jpg", "B.png");
  await ui.select(0, "C.md");
  assert.equal(reads.length, 0);
  const details = () => ui.tree.root.findByProps({ testID: "files-columns-details" });
  const glyph = () => details().findByType(Icon).props;
  assert.equal(glyph().size, 64);
  assert.equal(glyph().icon.name, "file-text");
  await ui.select(0, "A.jpg");
  assert.equal(glyph().icon.name, "image");
  await ui.select(0, "B.png");
  assert.deepEqual(reads.map(read => read.entry), entries.slice(0, 2));
  assert.equal(reads[0].signal.aborted, true);
  assert.deepEqual(reads[1].request.size, { width: 203, height: 160 });
  const current = { release: t.mock.fn() }, stale = { release: t.mock.fn() };
  await act(() => reads[1].finish({ kind: "picture", image: current }));
  await act(() => reads[0].finish({ kind: "picture", image: stale }));
  assert.equal(details().findAllByType(Icon).length, 0);
  const preview = details().findByType(Image).props;
  assert.equal(preview.isDecorative, true);
  assert.equal(preview.source.pixels, current);
  assert.equal(preview.fit, "contain");
  assert.equal(stale.release.mock.callCount(), 1);
  await ui.select(0, "A.jpg", "B.png");
  assert.equal(ui.tree.root.findAllByType(Image).length, 0);
  assert.equal(reads.length, 2);
});
