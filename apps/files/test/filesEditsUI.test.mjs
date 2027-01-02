import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { after, beforeEach, test } from "node:test";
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
const dir = await mkdtemp(join(root, "files-edits-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "edits.mjs");
await build({
  stdin: {
    contents: `export { Actions, Columns, KeepInDock } from "./src/files.canvas.tsx";
      export { dockFolders } from "@rouge-kit/system/dock-folders";
      export { folders } from "@rouge-kit/system";
      export { Files } from "./src/files.tsx";
      export { FilesWindow } from "./src/filesWindow.tsx";
      export { WindowStorageDialog } from "./src/windowStorageDialog.tsx";
      export { FilesWindowContext } from "./src/useWindowState.ts";
      export { FolderCacheContext } from "./src/useFolder.ts";
      export { FolderCache } from "./src/folderCache.ts";
      export { FilesWindows } from "./src/windowState.ts";
      export { LiveDb } from "@rouge-kit/live-query";
      export { FilesToolbar } from "./src/filesToolbar.tsx";
      export { CommandWindow } from "@rouge-kit/commands";
      export { native } from "@rouge-kit/react";
      export { Button, ContextMenu, Dialog, EmptyState, IconGrid, List, Sidebar, Table } from "@rouge-kit/components";`,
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
  Actions, Columns, KeepInDock, dockFolders, folders, Files, FilesWindowContext, FilesWindows, FolderCacheContext, FolderCache, LiveDb,
  FilesWindow, WindowStorageDialog, FilesToolbar, CommandWindow, Button, ContextMenu, Dialog, EmptyState, IconGrid, List, Sidebar, Table, native,
} = await import(pathToFileURL(bundle).href);

globalThis.IS_REACT_ACT_ENVIRONMENT = true;
after(() => { delete globalThis.IS_REACT_ACT_ENVIRONMENT; });
beforeEach(t => {
  t.mock.method(native, "publishCommands", () => {});
  t.mock.method(native, "reveal", () => {});
  t.mock.method(native, "focus", () => {});
  t.mock.method(native, "focusFirst", async () => true);
});

async function preview(t, screen = Actions.render()) {
  let tree;
  t.after(async () => {
    await act(() => tree?.unmount());
  });
  await act(() => {
    tree = create(screen, {
      createNodeMock: node => /^files-((table|icons|columns-\d+)(-edit|-pane)?|name-control|toolbar-search)$/.test(node.props.testID)
        ? { id: node.props.testID } : null,
    });
  });
  const { registry } = tree.root.findByType(CommandWindow).props;
  const focusPane = name => {
    const pane = tree.root.findByProps({ name, isFocusScope: true });
    const scope = pane.find(node => typeof node.type === "string" && node.props.onFocusWithin);
    return act(() => scope.props.onFocusWithin(true));
  };
  await focusPane("table");
  const key = async (key, mod = false) => {
    let ran;
    await act(() => {
      ran = registry.key({ key, cmd: mod, ctrl: mod && registry.platform === "other", alt: false, shift: mod });
    });
    return ran;
  };
  const host = testID => tree.root.find(node => typeof node.type === "string" && node.props.testID === testID).props;
  const field = () => tree.root.find(node => typeof node.type === "string" && node.props.testID?.endsWith("-edit")).props;
  const table = () => tree.root.findByType(Table).props;
  const focusedFirst = () => native.focusFirst.mock.calls.map(call => call.arguments[0].id);
  return {
    table, field, host, focus: native.focus, registry, focusPane,
    sidebar: () => tree.root.findByType(Sidebar).props,
    // Every column has a menu: the one of the window's folder has its list take the keyboard.
    menu: () => {
      const menus = tree.root.findAllByType(ContextMenu).filter(menu => menu.props.testID.endsWith("-context"));
      return (menus.find(menu => menu.findAllByType(List).some(list => list.props.shouldAutoFocus)) ?? menus[0]).props;
    },
    sidebarMenu: () => tree.root.findAllByType(ContextMenu).find(menu => menu.props.testID === "files-sidebar-folder-menu").props,
    hasHost: testID => tree.root.findAll(node => typeof node.type === "string" && node.props.testID === testID).length > 0,
    recoveryActions: () => tree.root.findAllByType(EmptyState)
      .flatMap(state => state.findAllByType(Button).map(button => button.props.testID)),
    pressRecovery: id => act(() => {
      const button = host(id);
      button.onFocus();
      button.onPress();
    }),
    toggleSidebar: () => act(() => host("files-toolbar-sidebar").onPress()),
    switchTo: view => act(() => host(`files-toolbar-view-${view}`).onPress()),
    icons: () => tree.root.findByType(IconGrid).props,
    column: index => tree.root.findAllByType(List).find(node => node.props.testID === `files-columns-${index}`).props,
    focusedPanes: () => focusedFirst().filter(id => !id?.endsWith("-edit")),
    /** How often a field in its row took the focus: as it opened, and each time it was given it back. */
    fieldFocuses: () => focusedFirst().filter(id => id?.endsWith("-edit")).length,
    dialog: () => tree.root.findByType(Dialog).props,
    dialogs: () => tree.root.findAllByType(Dialog),
    toolbar: () => tree.root.findByType(FilesToolbar).props,
    select: (...keys) => act(() => table().onSelectionChange(keys)),
    rename: () => key("Enter"),
    createFolder: () => key("n", true),
    type: text => act(() => field().onChangeText(text)),
    submit: () => act(() => field().onSubmit(field().defaultValue)),
    escape: () => act(() => field().onKeyDown({ key: "Escape" })),
  };
}

async function browserPreview(t, cache, path, disks, isAppWindow = false) {
  const db = await LiveDb.open(":memory:");
  const windows = new FilesWindows(db);
  const browser = windows.open();
  browser.activate();
  browser.update({ path });
  const ui = await preview(t, createElement(FolderCacheContext.Provider, { value: cache },
    createElement(FilesWindowContext.Provider, { value: browser }, createElement(Files, { testID: "files", disks, isAppWindow }))));
  t.after(() => {
    browser.finish("ended");
    db.raw.close();
  });
  return { windows, browser, ui };
}

test("a slow drive leaves Home selectable and cannot interrupt a new search or folder draft", async t => {
  const listing = { entries: [] };
  const cache = {
    get: () => listing,
    subscribe: () => () => {},
    edits: { prepareCreateFolder: async () => assert.fail },
  };
  const requests = [];
  let show;
  const { ui } = await browserPreview(t, cache, "", {
    state: {
      family: "files-test", name: "disks",
      observe(read) { show = read; return () => {}; },
    },
    open(_, { signal }) {
      const { promise, resolve } = Promise.withResolvers();
      requests.push({ signal, resolve });
      return promise;
    },
  });
  await act(async () => {
    show({ disks: [{
      attachment: "d", number: 1, kind: "disk", size: 1024, alsoOpenFor: [],
      takingOut: { now: "notSafe", since: 1 },
      volumes: [{ volume: "v", name: { text: "Studio" }, number: 1, size: 1024, state: "closed" }],
    }], ejected: [], vanished: [] });
  });
  const choose = id => act(() => ui.sidebar().onSelect(id));
  await choose("disk-v");
  assert.equal(ui.sidebar().selected, "disk-v");
  await choose("/");
  assert.equal(ui.sidebar().selected, "/");
  assert.ok(requests[0].signal.aborted);
  await choose("disk-v");
  await act(() => ui.toolbar().onSearch("Notes"));
  assert.ok(requests[1].signal.aborted);
  assert.equal(ui.toolbar().search, "Notes");
  await act(() => ui.toolbar().onSearch(""));
  await choose("disk-v");
  assert.equal(await ui.createFolder(), true);
  assert.ok(requests[2].signal.aborted);
  await act(async () => requests.forEach(request => request.resolve({ kind: "notKnown" })));
  assert.equal(ui.sidebar().selected, "/");
  assert.equal(String(ui.dialog().title), "New Folder");
});

test("Retry survives an identical failed read and keeps the search until Clear Search", async t => {
  // A deep visit keeps Home's watcher from discovering the new folder before Retry.
  const home = await mkdtemp(join(dir, "home-"));
  const path = "Work/Notes";
  await mkdir(join(home, "Work"));
  const cache = new FolderCache(home);
  const { browser, ui } = await browserPreview(t, cache, path);
  t.after(() => cache.close());
  await act(async () => { await Promise.all([cache.preload(""), cache.preload(path)]); });
  // A late Home watcher event for creating Work can already be
  // refreshing this folder. Read what the mounted browser sees.
  const failure = cache.get(path, true);
  assert.equal(failure.error, "ENOENT");
  await act(() => ui.toolbar().onSearch("draft"));
  const status = () => ui.host("files-table-empty");
  assert.equal(String(status()["aria-label"]), "Can’t Open This Folder");
  assert.equal(String(status()["aria-description"]), "The folder couldn’t be found at this location.");
  assert.deepEqual(ui.recoveryActions(), ["files-table-empty-parent", "files-table-empty-retry"]);

  // Join the read the button started. A separate preload could hide a broken button.
  const preload = t.mock.method(cache, "preload");
  const retry = () => act(async () => {
    ui.host("files-table-empty-retry").onPress();
    await preload.mock.calls.at(-1).result;
  });
  await retry();
  assert.equal(cache.get(path, true), failure);
  assert.equal(String(status()["aria-label"]), "Can’t Open This Folder");
  await mkdir(join(home, path));
  await writeFile(join(home, path, "Minutes.txt"), "");
  await retry();
  assert.deepEqual(preload.mock.calls.map(call => call.arguments), [[path], [path]]);
  assert.equal(browser.get().path, path);
  assert.equal(ui.toolbar().canGoBack, false);
  assert.equal(ui.toolbar().search, "draft");
  assert.equal(String(status()["aria-label"]), "No Matching Items");
  assert.deepEqual(ui.recoveryActions(), ["files-table-empty-clear"]);
  await ui.pressRecovery("files-table-empty-clear");
  assert.equal(ui.focus.mock.calls.at(-1).arguments[0].id, "files-table");
  assert.equal(ui.toolbar().search, "");
  assert.deepEqual(ui.table().rows.map(row => row.name), ["Minutes.txt"]);
  assert.deepEqual(ui.recoveryActions(), []);
});

test("Go Up leaves a failed folder and a late retry cannot finish Home’s newer read", async t => {
  const denied = { entries: [], error: "EACCES" };
  const home = { entries: [], error: "EIO" };
  const first = Promise.withResolvers();
  const second = Promise.withResolvers();
  const cache = {
    get: path => path ? denied : home,
    subscribe: () => () => {},
    preload: t.mock.fn(path => path ? first.promise : second.promise),
  };
  const { browser, ui } = await browserPreview(t, cache, "Work");
  const status = () => ui.host("files-table-empty");
  assert.equal(String(status()["aria-description"]), "You don’t have permission to open this folder.");
  await act(() => ui.host("files-table-empty-parent").onPress());
  assert.equal(browser.get().path, "");
  assert.equal(status()["aria-description"], undefined);
  // The Files folder has Home above it.
  assert.deepEqual(ui.recoveryActions(), ["files-table-empty-parent", "files-table-empty-retry"]);
  await act(() => ui.toolbar().onStep(-1));
  assert.equal(browser.get().path, "Work");
  const retry = () => act(() => { ui.host("files-table-empty-retry").onPress(); });
  await retry();
  assert.equal(ui.host("files-table-empty-loading").role, "status");
  assert.deepEqual(ui.recoveryActions(), []);
  await act(() => ui.toolbar().onStep(1));
  assert.equal(browser.get().path, "");
  await retry();
  assert.deepEqual(cache.preload.mock.calls.map(call => call.arguments), [["Work"], [""]]);
  await act(async () => { first.resolve(); });
  assert.equal(ui.host("files-table-empty-loading").role, "status");
  await act(async () => { second.reject(new Error("read declined")); });
  assert.equal(status()["aria-description"], undefined);
  assert.deepEqual(ui.recoveryActions(), ["files-table-empty-parent", "files-table-empty-retry"]);
});

test("Large Icons and Columns keep recovery actions in the active folder", async t => {
  const home = { entries: [{ name: "Work", kind: "directory" }] };
  const empty = { entries: [] };
  const cache = { get: path => path ? empty : home, subscribe: () => () => {}, preload: async () => {} };
  const { ui } = await browserPreview(t, cache, "Work");
  await ui.switchTo("icons");
  assert.deepEqual(ui.icons().items, []);
  assert.deepEqual(ui.recoveryActions(), ["files-icons-empty-parent"]);
  await ui.pressRecovery("files-icons-empty-parent");
  assert.equal(ui.focus.mock.calls.at(-1).arguments[0].id, "files-icons");
  assert.deepEqual(ui.icons().selected, ["Work"]);
  await act(() => ui.toolbar().onSearch("draft"));
  assert.deepEqual(ui.recoveryActions(), ["files-icons-empty-clear"]);
  await ui.switchTo("columns");
  assert.deepEqual(ui.column(0).items, []);
  assert.deepEqual(ui.recoveryActions(), ["files-columns-0-empty-clear"]);
  await ui.pressRecovery("files-columns-0-empty-clear");
  assert.equal(ui.focus.mock.calls.at(-1).arguments[0].id, "files-columns-0");
  assert.equal(ui.toolbar().search, "");
  assert.deepEqual(ui.column(0).items.map(row => row.id), ["Work"]);
});

test("switching folder views preserves the visit, byte keys, sort, search and history in one window", async t => {
  const [raw, literal] = byteNames([
    { name: Buffer.concat([Buffer.from("Atlas"), Buffer.of(255)]) },
    { name: Buffer.from("Atlas\\xFF") },
  ]);
  const folders = new Map([
    ["", { entries: [{ name: "Projects", kind: "directory" }] }],
    ["Projects", { entries: [raw, literal, { name: "Other" }].map(row => ({ ...row, kind: "directory" })) }],
    [`Projects/${raw.name}`, { entries: [{ name: "Maps", kind: "directory" }] }],
  ]);
  const prepareRename = t.mock.fn(async () => assert.fail);
  const cache = {
    get: path => folders.get(path), subscribe: () => () => {}, preload: async () => {},
    edits: { prepareRename },
  };
  const { windows, browser, ui } = await browserPreview(t, cache, "Projects");
  assert.equal(ui.host("files-toolbar-view-list")["aria-checked"], true);
  await act(() => ui.table().onSort({ column: "name", direction: "descending" }));
  await act(() => ui.toolbar().onSearch("atlas"));
  await ui.select(raw.name);
  const original = browser.get();
  const visit = browser.visit;
  const names = ui.table().rows.map(row => row.name);
  assert.deepEqual(new Set(names), new Set([raw.name, literal.name]));
  await ui.switchTo("icons");
  await ui.toggleSidebar();
  assert.equal(browser.sidebar.get().isCollapsed, true);
  assert.equal(browser.view.get(), "icons");
  assert.deepEqual(ui.icons().items.map(ui.icons().itemKey), names);
  assert.deepEqual(ui.icons().selected, [raw.name]);
  assert.equal(ui.toolbar().title, "Projects");
  assert.equal(await ui.rename(), true);
  assert.equal(ui.icons().edit.item, raw.name);
  assert.equal(ui.field().defaultValue, raw.label);
  await ui.escape();
  const other = windows.open();
  assert.equal(other.view.get(), "icons");
  await ui.switchTo("columns");
  await ui.toggleSidebar();
  assert.equal(browser.sidebar.get().isCollapsed, false);
  assert.equal(browser.get(), original);
  assert.equal(browser.visit, visit);
  assert.equal(browser.view.get(), "columns");
  assert.equal(other.view.get(), "icons");
  other.finish("ended");
  assert.equal(ui.toolbar().search, "atlas");
  assert.equal(ui.toolbar().title, raw.label);
  assert.deepEqual(ui.column(1).items.map(item => item.id), names);
  assert.deepEqual(ui.column(1).selected, [raw.name]);
  assert.equal(await ui.rename(), true);
  assert.equal(ui.toolbar().title, raw.label);
  assert.equal(ui.column(0).edit, undefined);
  assert.equal(ui.column(1).edit.item, raw.name);
  assert.equal(ui.column(2).edit, undefined);
  assert.equal(ui.field().defaultValue, raw.label);
  assert.deepEqual(prepareRename.mock.calls.map(call => call.arguments.slice(0, 2)),
    [["Projects", raw.name], ["Projects", raw.name]]);
  await ui.escape();
  await act(() => ui.column(2).onSelectionChange(["Maps"]));
  assert.equal(browser.get().path, `Projects/${raw.name}`);
  assert.equal(ui.toolbar().title, "Maps");
  await ui.switchTo("list");
  assert.equal(ui.toolbar().title, raw.label);
  await act(() => ui.toolbar().onStep(-1));
  assert.deepEqual(ui.table().sort, { column: "name", direction: "descending" });
  assert.deepEqual(ui.table().rows.map(row => row.name), names);
  assert.deepEqual(ui.table().selected, [raw.name]);
  assert.equal(ui.toolbar().search, "atlas");
  await act(() => browser.view.set("icons"));
  assert.equal(ui.host("files-toolbar-view-icons")["aria-checked"], true);
  await act(() => ui.toolbar().onStep(1));
  assert.deepEqual(ui.icons().selected, ["Maps"]);
  assert.equal(ui.toolbar().search, "");
  assert.deepEqual(ui.registry.snapshot().errors, []);
});

test("reopening two windows restores the individual pickers and leaves their saved views alone during Rename", async t => {
  const file = join(dir, "views.db");
  const db = await LiveDb.open(file);
  const windows = new FilesWindows(db);
  const first = windows.open();
  const second = windows.open();
  first.view.set("icons");
  second.view.set("columns");
  first.sidebar.resize(420);
  second.sidebar.resize(280);
  second.sidebar.setCollapsed(true);
  second.activate();
  first.finish("quit");
  second.finish("quit");
  db.raw.close();

  const reopened = await LiveDb.open(file);
  const restored = new FilesWindows(reopened);
  const listing = { entries: [{ name: "Lake.jpg", kind: "file" }] };
  const cache = {
    get: () => listing, subscribe: () => () => {},
    edits: { prepareRename: async () => assert.fail },
  };
  const browsers = [restored.open(second.key), restored.open(first.key)];
  const [columns, icons] = browsers.map(browser => {
    browser.update({ selected: ["Lake.jpg"] });
    return createElement(FolderCacheContext.Provider, { value: cache },
      createElement(FilesWindowContext.Provider, { value: browser }, createElement(Files, { testID: "files" })));
  });
  const a = await preview(t, columns);
  const b = await preview(t, icons);
  t.after(() => {
    for (const browser of browsers) browser.finish("ended");
    reopened.raw.close();
  });
  assert.equal(a.host("files-split-sidebar").style.w, 0);
  await a.toggleSidebar();
  assert.equal(a.host("files-split-sidebar").style.w, 280);
  // An older preference outside the UI limits is bounded only for display.
  assert.equal(b.host("files-split-sidebar").style.w, 320);
  assert.equal(browsers[1].sidebar.get().width, 420);
  assert.deepEqual(a.column(0).selected, ["Lake.jpg"]);
  assert.deepEqual(b.icons().selected, ["Lake.jpg"]);
  assert.equal(await b.rename(), true);
  assert.equal(b.field().defaultValue, "Lake.jpg");
  assert.deepEqual(b.field().initialSelection, { start: 0, end: 4 });
  await b.type("Coast");
  await b.toggleSidebar();
  assert.equal(b.icons().edit.text, "Coast");
  assert.equal(a.host("files-split-sidebar").style.w, 280);
  assert.equal(browsers[1].view.get(), "icons");
  assert.equal(a.host("files-toolbar-view-columns")["aria-checked"], true);
  await b.escape();
  await a.switchTo("list");
  assert.equal(b.host("files-toolbar-view-icons")["aria-checked"], true);
});

test("a neighboring canvas column can become the active folder and create a child there", async t => {
  const ui = await preview(t, Columns.render());
  assert.equal(ui.toolbar().title, "Atlas");
  await act(() => ui.column(2).onSelectionChange(["Maps"]));
  assert.equal(ui.toolbar().title, "Maps");
  assert.equal(await ui.createFolder(), true);
  assert.equal(String(ui.dialog().description), "Create a folder in “Atlas”.");
  assert.equal(ui.host("files-toolbar-view-list").onPress, undefined);
  await act(() => ui.host("files-name-field").onSubmit("Plans"));
  assert.deepEqual(ui.column(2).selected, ["Plans"]);
  assert.equal(ui.focusedPanes().at(-1), "files-columns-2-pane");
  assert.equal(ui.toolbar().title, "Plans");
});

for (const view of ["list", "icons", "columns"]) {
  test(`Return leaves the ${view} selection alone while the sidebar has focus`, async t => {
    const ui = await preview(t);
    if (view !== "list") await ui.switchTo(view);
    const listing = () => view === "list" ? ui.table() : view === "icons" ? ui.icons() : ui.column(0);
    await ui.focusPane("sidebar");
    assert.equal(await ui.rename(), false);
    assert.equal(listing().edit, undefined);
    assert.deepEqual(listing().selected, ["Lake at dusk.jpg"]);
    await ui.focusPane("table");
    assert.equal(await ui.rename(), true);
    assert.equal(ui.field().defaultValue, view === "list" ? "Lake at dusk" : "Lake at dusk.jpg");
  });
}

for (const view of ["icons", "columns"]) {
  test(`Rename edits in place in ${view} through a conflict, cancel and save`, async t => {
    const ui = await preview(t);
    await ui.switchTo(view);
    const listing = () => view === "icons" ? ui.icons() : ui.column(0);
    const fieldID = listing().testID + "-edit";
    assert.equal(await ui.rename(), true);
    assert.equal(listing().edit.item, "Lake at dusk.jpg");
    assert.equal(ui.field().testID, fieldID);
    assert.equal(ui.field().defaultValue, "Lake at dusk.jpg");
    assert.deepEqual(ui.field().initialSelection, { start: 0, end: 12 });
    assert.equal(ui.host(`files-toolbar-view-${view}`)["aria-checked"], true);
    assert.equal(ui.host("files-toolbar-view-list").onPress, undefined);
    await ui.type("Map.jpg");
    await ui.submit();
    assert.equal(String(listing().edit.error), "An item with this name already exists.");
    assert.equal(ui.host(fieldID + "-error").overlay.anchor, fieldID);
    await ui.escape();
    assert.equal(listing().edit, undefined);
    assert.deepEqual(listing().selected, ["Lake at dusk.jpg"]);
    await ui.rename();
    await ui.type("Dawn.jpg");
    await ui.submit();
    assert.equal(listing().edit, undefined);
    assert.deepEqual(listing().selected, ["Dawn.jpg"]);
    assert.deepEqual(ui.focusedPanes(), []);
    assert.equal(ui.host(`files-toolbar-view-${view}`)["aria-checked"], true);
  });

  test(`extension confirmation returns to the same draft and selection in ${view}`, async t => {
    const ui = await preview(t);
    await ui.switchTo(view);
    const listing = () => view === "icons" ? ui.icons() : ui.column(0);
    await ui.rename();
    await ui.type("Dawn.png.jpg");
    await ui.submit();
    assert.equal(listing().edit, undefined);
    assert.equal(String(ui.dialog().confirmLabel), "Use “.png”");
    assert.equal(String(ui.dialog().alternate.label), "Keep “.png.jpg”");
    await act(() => ui.dialog().onCancel());
    assert.equal(listing().edit.item, "Lake at dusk.jpg");
    assert.equal(ui.field().defaultValue, "Dawn.png.jpg");
    assert.deepEqual(ui.field().initialSelection, { start: 5, end: 8 });
    assert.equal(ui.fieldFocuses(), 2);
    await ui.submit();
    await act(() => ui.dialog().onConfirm());
    assert.deepEqual(listing().selected, ["Dawn.png"]);
    assert.deepEqual(ui.focusedPanes(), [view === "icons" ? "files-table-pane" : "files-columns-0-pane"]);
  });
}

test("File and Mod+N open one window per press and respect the browser’s edits", async t => {
  const db = await LiveDb.open(":memory:");
  const browser = new FilesWindows(db).open();
  browser.update({ selected: ["Dawn.jpg"] });
  const listing = { entries: [{ name: "Dawn.jpg", kind: "file" }] };
  const cache = {
    get: () => listing,
    subscribe: () => () => {},
    edits: { prepareCreateFolder: async () => assert.fail, prepareRename: async () => assert.fail },
  };
  const onNewWindow = t.mock.fn();
  const ui = await preview(t, createElement(FolderCacheContext.Provider, { value: cache },
    createElement(FilesWindowContext.Provider, { value: browser },
      createElement(Files, { isAppWindow: true, testID: "files", onNewWindow }))));
  t.after(() => {
    browser.finish("ended");
    db.raw.close();
  });
  const { registry } = ui;
  const entry = () => registry.snapshot().menus.find(menu => menu.title === "File").items
    .find(item => item.id === "file.newWindow");
  const choose = () => registry.invokeMenuItem(registry.menus[0].items, entry().value);
  const key = { key: "n", cmd: true, ctrl: registry.platform === "other", alt: false, shift: false };
  assert.equal(ui.hasHost("files-toolbar-rename"), false);
  assert.equal(ui.hasHost("files-toolbar-actions"), false);
  assert.equal(ui.hasHost("files-toolbar-new-folder"), true);
  const renameItem = registry.snapshot().menus.find(menu => menu.title === "File").items.find(item => item.id === "file.rename");
  assert.deepEqual([renameItem.title, renameItem.shortcut, renameItem.isEnabled], ["Rename", "Enter", true]);
  assert.equal(entry().title, "New Window");
  assert.equal(entry().shortcut, "Mod+N");
  assert.equal(entry().isEnabled, true);
  assert.equal(choose(), true);
  await act(() => registry.setField({ can: ["selectAll"], edit: assert.fail }));
  assert.equal(registry.key(key), true);
  assert.equal(registry.key({ ...key, repeat: true }), false);
  assert.equal(onNewWindow.mock.callCount(), 2);
  await act(() => registry.setField(undefined));

  assert.equal(await ui.createFolder(), true);
  assert.equal(String(ui.dialog().title), "New Folder");
  assert.equal(entry().isEnabled, false);
  assert.equal(choose(), false);
  assert.equal(registry.key(key), false);
  await act(() => ui.dialog().onCancel());
  assert.equal(entry().isEnabled, true);
  await ui.rename();
  await ui.type("Dawn.png");
  assert.equal(registry.key(key), false);
  await ui.submit();
  assert.equal(choose(), false);
  assert.equal(registry.key(key), false);
  await act(() => ui.dialog().onCancel());
  await ui.escape();
  assert.equal(registry.key(key), true);
  assert.equal(onNewWindow.mock.callCount(), 3);
  assert.deepEqual(ui.table().selected, ["Dawn.jpg"]);
  assert.deepEqual(registry.snapshot().errors, []);
});

for (const view of ["list", "icons", "columns"]) {
  test(`the ${view} menu renames its own item in place, independent of the old selection`, async t => {
    const listing = { entries: [
      { name: "Old.txt", kind: "file" }, { name: "Lake.jpg", kind: "file" },
      { name: "Link", kind: "symlink" }, { name: "Music", kind: "directory" },
    ] };
    const home = { entries: [{ name: "Work", kind: "directory" }] };
    const prepareRename = t.mock.fn(async () => assert.fail);
    const cache = {
      get: path => path ? listing : home, subscribe: () => () => {}, preload: async () => {},
      edits: { prepareRename },
    };
    const { browser, ui } = await browserPreview(t, cache, "Work");
    await ui.select("Old.txt");
    if (view !== "list") await ui.switchTo(view);
    const pane = () => view === "list" ? ui.table() : view === "icons" ? ui.icons() : ui.column(1);
    assert.equal(ui.menu().testID, pane().testID + "-context");
    for (const keys of [[], ["Link"], ["missing"], ["Old.txt", "Lake.jpg"]]) {
      assert.deepEqual(ui.menu().entries(keys), []);
      await act(() => ui.menu().onAction("rename", keys));
    }
    assert.deepEqual(ui.menu().entries(["Music"]).map(item => item.value), ["open", "rename"]);
    assert.deepEqual(ui.menu().entries(["Lake.jpg"]).map(item => String(item.label)), ["Rename"]);
    assert.deepEqual(browser.get().selected, ["Old.txt"]);
    assert.equal(prepareRename.mock.callCount(), 0);
    await act(() => ui.menu().onAction("rename", ["Lake.jpg"]));
    assert.deepEqual(prepareRename.mock.calls[0].arguments.slice(0, 3), ["Work", "Lake.jpg", listing]);
    assert.deepEqual(pane().selected, ["Lake.jpg"]);
    assert.equal(ui.field().testID, pane().testID + "-edit");
    assert.equal(ui.field().defaultValue, view === "list" ? "Lake" : "Lake.jpg");
    assert.deepEqual(ui.field().initialSelection, { start: 0, end: 4 });
    assert.deepEqual(ui.menu().entries(["Old.txt"]), []);
    await act(() => ui.menu().onAction("rename", ["Old.txt"]));
    assert.equal(prepareRename.mock.callCount(), 1);
    await ui.escape();
    assert.equal(browser.view.get(), view);
    assert.deepEqual(browser.get().selected, ["Lake.jpg"]);
    assert.equal(prepareRename.mock.calls[0].arguments[3].aborted, true);
  });
}

// Exercise the real subscriptions and both menus with changes delivered
// independently of the writer's answer, as with a change in the dock itself.
async function dockPreview(t, listing, parent = "") {
  let show, away, standard;
  t.mock.method(dockFolders, "observe", (read, missing) => {
    show = read;
    away = missing;
    return () => {};
  });
  t.mock.method(folders.standard, "observe", read => {
    standard = read;
    return () => {};
  });
  const writes = [];
  const cache = {
    get: () => listing, subscribe: () => () => {}, preload: async () => {},
    edits: { prepareRename: async () => assert.fail() },
    keepInDock: async (path, isKept) => {
      writes.push([path, isKept]);
      return isKept ? "notAllowed" : "unknown";
    },
  };
  const { browser, ui } = await browserPreview(t, cache, parent);
  await act(() => standard({ downloads: "Downloads" }));
  ui.standard = found => act(() => standard(found));
  return {
    browser, ui, writes,
    show: next => act(() => show(next)),
    away: () => act(() => away()),
    redirect: path => act(() => standard({ downloads: path })),
    replace: next => { listing = next; },
  };
}

test("the sidebar has Files and the account's standard folders, as Open and Save do (T3060)", async t => {
  const listing = { entries: ["Desktop", "Documents", "Downloads", "Projects"].map(name => ({ name, kind: "directory" })) };
  const { ui } = await dockPreview(t, listing);
  const places = () => ui.sidebar().sections[0].items.map(item => [item.id, String(item.label)]);
  assert.deepEqual(places(), [["/", "Files"], ["Downloads", "Downloads"]], "no place for a role the account has not");
  await ui.standard({ documents: "Documents", downloads: "Downloads", projects: "Projects" });
  assert.deepEqual(places(), [["/", "Files"], ["Documents", "Documents"], ["Downloads", "Downloads"], ["Projects", "Projects"]]);
});

const labels = (menu, ...keys) => menu.entries(keys).map(item => String(item.label));
const pick = (menu, value, key) => act(() => menu.onAction(value, [key]));

// Feed the real browser a new listing before the move reports its result,
// as when a folder watch sees the change before the caller does.
async function trashPreview(t) {
  const home = { entries: [{ name: "Work", kind: "directory" }] };
  const initial = { entries: [{ name: "Note.txt", kind: "file" }, { name: "Map.txt", kind: "file" }] };
  let listing = initial;
  const listeners = new Set();
  const show = entries => {
    listing = { entries };
    for (const notify of listeners) {
      notify();
    }
  };
  const get = path => path ? listing : home;
  const writeEdit = t.mock.fn(assert.fail);
  t.after(() => assert.equal(writeEdit.mock.callCount(), 0));
  const trash = {
    get,
    openHomeTrash: t.mock.fn(async () => ({ directory: { close: async () => {} } })),
    moveToTrash: t.mock.fn(async (_, path, snapshot, name) => {
      show(snapshot.entries.filter(row => row.name !== name));
      return { kind: "trashed", undo: { key: name + " 2", path, name, item: Buffer.of(1), parent: Buffer.of(2) } };
    }),
    identifyForTrash: t.mock.fn(async (_, path, snapshot, names) =>
      names.map(() => ({ kind: "identified", item: Buffer.of(1), parent: Buffer.of(2) }))),
    prepareForOpen: async () => {},
    putBack: t.mock.fn(async () => {
      show(initial.entries);
      return { kind: "restored", isRecordLeft: false };
    }),
  };
  const { ui, browser } = await browserPreview(t, {
    get, trash, preload: async () => {},
    subscribe(path, notify) {
      if (path === "Work") {
        listeners.add(notify);
      }
      return () => listeners.delete(notify);
    },
    edits: { prepareRename: async () => writeEdit, prepareCreateFolder: async () => writeEdit },
  }, "Work", undefined, true);
  await ui.select("Note.txt");
  await act(() => ui.host("files-table-pane").onFocusWithin(true));
  const { registry } = ui;
  const item = id => registry.snapshot().menus.find(menu => menu.title === (id === "edit.undo" ? "Edit" : "File"))
    .items.find(entry => entry.id === id);
  const key = (key, options) => registry.key({
    key, cmd: false, ctrl: !!options?.cmd && registry.platform === "other", shift: false, alt: false, ...options,
  });
  return { ui, browser, initial, show, trash, item, key };
}

// A folder whose items really leave and come back, each with an identity of its
// own, so that what Undo confirms can differ from what has the name afterwards.
async function returnPreview(t, view, count = 4) {
  const names = Array.from({ length: count }, (_, i) => `Note ${String(i + 1).padStart(3, "0")}.txt`);
  const identities = new Map(names.map(name => [name, Buffer.from(name)]));
  const present = new Set(names);
  const entriesNow = () => ({ entries: names.filter(name => present.has(name)).map(name => ({ name, kind: "file" })) });
  let listing = entriesNow();
  const other = { entries: [{ name: "Elsewhere.txt", kind: "file" }] };
  const home = { entries: [{ name: "Other", kind: "directory" }, { name: "Work", kind: "directory" }] };
  const listeners = new Set();
  const show = () => {
    listing = entriesNow();
    for (const notify of listeners) notify();
  };
  const get = path => path === "Work" ? listing : path ? other : home;
  const trash = {
    get,
    openHomeTrash: async () => ({ directory: { close: async () => {} } }),
    moveToTrash: t.mock.fn(async (_, path, snapshot, name) => {
      present.delete(name);
      show();
      return { kind: "trashed", undo: { key: name, path, name, item: Buffer.from(name), parent: Buffer.of(2) } };
    }),
    identifyForTrash: t.mock.fn(async (_, path, snapshot, wanted) => wanted.map(name => present.has(name)
      ? { kind: "identified", item: identities.get(name), parent: Buffer.of(2) }
      : { kind: "missing" })),
    prepareForOpen: async () => {},
    putBack: t.mock.fn(async (_, { name }) => {
      present.add(name);
      show();
      return { kind: "restored", isRecordLeft: false };
    }),
  };
  const { ui, browser } = await browserPreview(t, {
    get, trash, preload: async () => {},
    subscribe(path, notify) {
      if (path === "Work") listeners.add(notify);
      return () => listeners.delete(notify);
    },
    edits: { prepareRename: async () => assert.fail, prepareCreateFolder: async () => assert.fail },
  }, "Work", undefined, true);
  if (view !== "list") await ui.switchTo(view);
  const shown = () => view === "list" ? ui.table() : view === "icons" ? ui.icons() : ui.column(1);
  const focus = async () => {
    await act(() => ui.host("files-table-pane").onFocusWithin(true));
    if (view === "columns") await act(() => ui.host("files-columns-1-pane").onFocusWithin(true));
  };
  const select = (...keys) => act(() => shown().onSelectionChange(keys));
  const undoItem = () => ui.registry.snapshot().menus.find(menu => menu.title === "Edit").items
    .find(entry => entry.id === "edit.undo");
  const move = async (...keys) => {
    await focus();
    await select(...keys);
    await act(async () => { ui.menu().onAction("moveToTrash", keys); });
  };
  const undo = () => act(async () => { assert.equal(ui.registry.runMenuItem(undoItem().number), true); });
  return { names, identities, present, ui, browser, trash, shown, select, focus, undoItem, move, undo };
}

for (const view of ["list", "icons"]) {
  const sweep = (shown, keys, isFinal) => act(() => shown().onSelectionChange(keys, isFinal));

  test(`a drag over the rows is drawn as it goes and saved once, at its end (${view})`, async t => {
    const { names, shown, select, ui, browser } = await returnPreview(t, view);
    await select(names[3]);
    const saves = [];
    t.after(browser.subscribe(() => saves.push(browser.get().selected)));
    await sweep(shown, [], false);
    assert.deepEqual(shown().selected, []);
    await sweep(shown, [names[0]], false);
    assert.deepEqual(shown().selected, [names[0]]);
    // The one row touched so far is not scrolled to: it would move under the pointer.
    assert.equal(shown().reveal, undefined);
    await sweep(shown, [names[0], names[1]], false);
    assert.equal(String(ui.toolbar().subtitle), "2 items selected");
    assert.deepEqual(browser.get().selected, [names[3]]);
    assert.equal(saves.length, 0);
    await sweep(shown, [names[0], names[1]], true);
    assert.deepEqual(saves, [[names[0], names[1]]]);
    assert.deepEqual(shown().selected, [names[0], names[1]]);
  });

  test(`no command acts on the saved selection while a drag shows another (${view})`, async t => {
    const { names, shown, select, focus, ui, trash } = await returnPreview(t, view);
    await select(names[3]);
    await focus();
    const { registry } = ui;
    const isEnabled = id => registry.snapshot().menus.flatMap(menu => menu.items).find(item => item.id === id).isEnabled;
    const before = ["file.moveToTrash", "file.rename"].map(isEnabled);
    assert.deepEqual(before, [true, true]);
    await sweep(shown, [names[0]], false);
    assert.deepEqual(["file.moveToTrash", "file.rename"].map(isEnabled), [false, false]);
    await ui.rename();
    assert.equal(ui.hasHost(view === "list" ? "files-table-edit" : "files-icons-edit"), false);
    await act(async () => { ui.menu().onAction("moveToTrash", [names[3]]); });
    assert.equal(trash.moveToTrash.mock.callCount(), 0);
    // Escape ends it with what was selected before.
    await sweep(shown, [names[3]], true);
    assert.deepEqual(["file.moveToTrash", "file.rename"].map(isEnabled), [true, true]);
  });

  test(`a list replaced under the drag leaves the saved selection and its commands (${view})`, async t => {
    const { names, shown, select, focus, ui, browser } = await returnPreview(t, view);
    await select(names[3]);
    await focus();
    await sweep(shown, [names[0]], false);
    const other = view === "list" ? "icons" : "list";
    await ui.switchTo(other);
    const now = () => other === "icons" ? ui.icons() : ui.table();
    assert.deepEqual(now().selected, [names[3]]);
    assert.equal(now().reveal, names[3]);
    // And coming back does not bring the drag back.
    await ui.switchTo(view);
    assert.deepEqual(shown().selected, [names[3]]);
    await ui.rename();
    assert.equal(ui.hasHost(view === "list" ? "files-table-edit" : "files-icons-edit"), true);
    assert.deepEqual(browser.get().selected, [names[3]]);
  });

  test(`a selection that cannot be saved at the end of a drag is not shown as if it were (${view})`, async t => {
    const { names, shown, select, browser } = await returnPreview(t, view);
    await select(names[3]);
    const { update } = browser;
    let isFull = true;
    browser.update = change => {
      if (isFull) throw new Error("disk full");
      return update(change);
    };
    await sweep(shown, [names[0]], false);
    await act(() => assert.throws(() => shown().onSelectionChange([names[0]], true), /disk full/));
    isFull = false;
    assert.deepEqual(shown().selected, [names[3]]);
  });
}

for (const view of ["list", "icons", "columns"]) {
  test(`Undo selects the one item it put back and brings it into view (${view})`, async t => {
    const { names, shown, move, undo } = await returnPreview(t, view);
    await move(names[2]);
    assert.deepEqual(shown().selected, []);
    await undo();
    assert.deepEqual(shown().selected, [names[2]]);
    assert.equal(shown().reveal, names[2]);
  });

  test(`Undo selects several items it put back and brings the first into view (${view})`, async t => {
    const { names, shown, select, move, undo } = await returnPreview(t, view);
    await move(names[3], names[1]);
    await undo();
    assert.deepEqual([...shown().selected].sort(), [names[1], names[3]]);
    assert.equal(shown().reveal, names[1]);
    // The next choice is the person's, and the list stays where it is.
    await select(names[0], names[2]);
    assert.equal(shown().reveal, undefined);
  });

  test(`Undo in a list of hundreds brings what came back into view (${view})`, async t => {
    const { names, shown, move, undo } = await returnPreview(t, view, 400);
    await move(names[380], names[390]);
    await undo();
    assert.deepEqual([...shown().selected].sort(), [names[380], names[390]]);
    assert.equal(shown().reveal, names[380]);
  });

  test(`a partial Undo selects only what came back, and the next Undo adds the rest (${view})`, async t => {
    const { names, shown, trash, move, undo, ui } = await returnPreview(t, view);
    await move(names[0], names[1], names[2]);
    const put = trash.putBack;
    trash.putBack = async (...args) => args[1].name === names[1] ? { kind: "missing" } : put(...args);
    await undo();
    assert.deepEqual(shown().selected, [names[2]]);
    await act(() => ui.dialog().onConfirm());
    await undo();
    assert.deepEqual([...shown().selected].sort(), [names[0], names[2]]);
    assert.equal(shown().reveal, names[0]);
  });

  test(`Undo does not select a different item that now has the name (${view})`, async t => {
    const { names, identities, shown, trash, move, undo } = await returnPreview(t, view);
    await move(names[0], names[1]);
    const put = trash.putBack;
    trash.putBack = async (...args) => {
      const result = await put(...args);
      identities.set(names[1], Buffer.from("a replacement"));
      return result;
    };
    await undo();
    assert.deepEqual(shown().selected, [names[0]]);
  });

  test(`Undo leaves another folder and its selection alone (${view})`, async t => {
    const { names, browser, move, undo, trash } = await returnPreview(t, view);
    await move(names[0]);
    await act(() => browser.update({ path: "Other", selected: ["Elsewhere.txt"] }));
    await undo();
    assert.equal(trash.putBack.mock.callCount(), 1);
    assert.equal(browser.get().path, "Other");
    assert.deepEqual(browser.get().selected, ["Elsewhere.txt"]);
  });

  test(`Undo leaves a selection made after the move alone (${view})`, async t => {
    const { names, shown, select, move, undo } = await returnPreview(t, view);
    await move(names[0]);
    await select(names[3]);
    await undo();
    assert.deepEqual(shown().selected, [names[3]]);
  });

  test(`Undo leaves a selection made while it runs alone (${view})`, async t => {
    // The rows take no press while Undo runs. What can still change the choice
    // comes from outside the list, such as another app asking to show an item.
    const { names, shown, browser, trash, move, undoItem, ui } = await returnPreview(t, view);
    await move(names[0]);
    const reply = Promise.withResolvers();
    const put = trash.putBack;
    trash.putBack = async (...args) => { await reply.promise; return put(...args); };
    await act(async () => { ui.registry.runMenuItem(undoItem().number); });
    await act(() => browser.update({ selected: [names[3]] }));
    await act(async () => reply.resolve());
    assert.deepEqual(shown().selected, [names[3]]);
  });

  test(`Undo during a search selects only what the search shows (${view})`, async t => {
    const { names, shown, browser, ui, move, undo } = await returnPreview(t, view);
    await move(names[0], names[1]);
    await act(() => ui.toolbar().onSearch("002"));
    await undo();
    assert.deepEqual(browser.get().selected, [names[1]]);
    assert.deepEqual(shown().selected, [names[1]]);
    assert.equal(shown().reveal, names[1]);
  });
}

test("Undo is off while items are still moving, and for an earlier move too", async t => {
  const { names, trash, move, undoItem, focus, select, ui } = await returnPreview(t, "list");
  await move(names[0]);
  assert.equal(undoItem().isEnabled, true);
  const reply = Promise.withResolvers();
  const first = trash.moveToTrash;
  trash.moveToTrash = async (...args) => { await reply.promise; return first(...args); };
  await focus();
  await select(names[1]);
  await act(async () => { ui.menu().onAction("moveToTrash", [names[1]]); });
  assert.equal(undoItem().isEnabled, false);
  assert.equal(ui.registry.runMenuItem(undoItem().number), false);
  await act(async () => reply.resolve());
  assert.equal(undoItem().isEnabled, true);
  assert.equal(trash.putBack.mock.callCount(), 0);
});

test("File moves the selected item and Undo restores that exact move after a refresh and a new selection", async t => {
  const { ui, initial, trash, item, key } = await trashPreview(t);
  const move = item("file.moveToTrash");
  assert.equal(move.title, "Move to Trash");
  assert.equal(move.shortcut, "Mod+Backspace");
  assert.equal(move.isEnabled, true);
  assert.equal(item("edit.undo").isEnabled, false);
  await act(async () => { assert.equal(ui.registry.runMenuItem(move.number), true); });
  assert.deepEqual(trash.moveToTrash.mock.calls[0].arguments.slice(1, 4), ["Work", initial, "Note.txt"]);
  assert.deepEqual(ui.table().selected, []);
  assert.equal(item("file.moveToTrash").isEnabled, false);
  await ui.select("Map.txt");
  assert.equal(item("edit.undo").isEnabled, true);
  const edit = t.mock.fn();
  await act(() => {
    ui.host("files-table-pane").onFocusWithin(false);
    ui.registry.setField({ can: ["undo"], edit });
  });
  assert.equal(key("Delete"), false);
  assert.equal(key("Backspace", { cmd: true }), false);
  assert.equal(key("z", { cmd: true }), true);
  assert.deepEqual(edit.mock.calls[0].arguments, ["undo"]);
  assert.equal(trash.putBack.mock.callCount(), 0);
  await act(() => {
    ui.registry.setField(undefined);
    ui.host("files-table-pane").onFocusWithin(true);
  });
  assert.equal(key("z", { cmd: true, repeat: true }), false);
  await act(async () => { assert.equal(key("z", { cmd: true }), true); });
  assert.equal(trash.putBack.mock.calls[0].arguments[1].key, "Note.txt 2");
  assert.equal(item("edit.undo").isEnabled, false);
  assert.equal(key("z", { cmd: true }), false);
  assert.equal(trash.putBack.mock.callCount(), 1);
  assert.deepEqual(ui.registry.snapshot().errors, []);
});

for (const view of ["list", "icons", "columns"]) {
  test(`the ${view} menu moves its own row and leaves a different selection alone`, async t => {
    const { ui, browser, initial, trash } = await trashPreview(t);
    if (view !== "list") {
      await ui.switchTo(view);
    }
    for (const keys of [[], ["missing"], ["Map.txt", "missing"]]) {
      assert.ok(!labels(ui.menu(), ...keys).includes("Move to Trash"));
      await act(() => ui.menu().onAction("moveToTrash", keys));
    }
    assert.equal(trash.openHomeTrash.mock.callCount(), 0);
    assert.ok(labels(ui.menu(), "Map.txt").includes("Move to Trash"));
    await act(async () => ui.menu().onAction("moveToTrash", ["Map.txt"]));
    assert.equal(trash.moveToTrash.mock.callCount(), 1);
    assert.deepEqual(trash.moveToTrash.mock.calls[0].arguments.slice(1, 4), ["Work", initial, "Map.txt"]);
    assert.deepEqual(browser.get().selected, ["Note.txt"]);
  });
}

for (const view of ["list", "icons", "columns"]) {
  test(`the ${view} view moves a whole selection from the key or a selected row's menu`, async t => {
    const { ui, browser, trash, item, key } = await trashPreview(t);
    if (view !== "list") {
      await ui.switchTo(view);
      await act(() => ui.host("files-table-pane").onFocusWithin(true));
      if (view === "columns") await act(() => ui.host("files-columns-1-pane").onFocusWithin(true));
    }
    const select = () => view === "list" ? ui.select("Map.txt", "Note.txt") : act(() =>
      (view === "icons" ? ui.icons() : ui.column(1)).onSelectionChange(["Map.txt", "Note.txt"]));
    await select();
    assert.equal(item("file.moveToTrash").isEnabled, true);
    assert.ok(labels(ui.menu(), "Map.txt", "Note.txt").includes("Move to Trash"));
    await act(async () => ui.menu().onAction("moveToTrash", ["Map.txt", "Note.txt"]));
    assert.deepEqual(trash.moveToTrash.mock.calls.map(call => call.arguments[3]), ["Map.txt", "Note.txt"]);
    assert.deepEqual(browser.get().selected, []);
    assert.equal(ui.dialogs().length, 0);
    await act(async () => { assert.equal(ui.registry.runMenuItem(item("edit.undo").number), true); });
    assert.deepEqual(trash.putBack.mock.calls.map(call => call.arguments[1].name), ["Note.txt", "Map.txt"]);
    await select();
    await act(async () => { assert.equal(key("Delete"), true); });
    assert.equal(trash.moveToTrash.mock.callCount(), 4);
  });
}

test("Delete leaves several selected items alone outside the list and while renaming", async t => {
  const { ui, key, trash, item } = await trashPreview(t);
  await ui.select("Map.txt", "Note.txt");
  await act(() => ui.host("files-table-pane").onFocusWithin(false));
  assert.equal(key("Delete"), false);
  assert.equal(key("Backspace", { cmd: true }), false);
  assert.equal(item("file.moveToTrash").isEnabled, false);
  await act(() => ui.host("files-table-pane").onFocusWithin(true));
  await ui.select("Map.txt");
  assert.equal(await ui.rename(), true);
  assert.equal(key("Delete"), false);
  assert.equal(trash.openHomeTrash.mock.callCount(), 0);
});

test("a partial move says how many went, which item stopped it and why", async t => {
  const { ui, key, trash, item, show, initial } = await trashPreview(t);
  const move = trash.moveToTrash.mock.calls;
  const first = trash.moveToTrash;
  trash.moveToTrash = t.mock.fn(async (...args) => move.length || args[3] === "Map.txt"
    ? { kind: "failed", code: "EACCES" } : first(...args));
  await ui.select("Note.txt", "Map.txt");
  await act(async () => { assert.equal(key("Delete"), true); });
  assert.equal(String(ui.dialog().title), "Trash");
  assert.equal(String(ui.dialog().description),
    "Moved 1 of 2 items to Trash. Stopped at “Map.txt”. You don’t have permission to make this change.");
  await act(() => ui.dialog().onConfirm());
  assert.equal(item("edit.undo").isEnabled, true);
});

test("a delayed Move to Trash press cannot move a replacement with the same name or a new selection", async t => {
  t.mock.method(native, "hasSystemMenus", () => false);
  const { ui, show, initial, trash } = await trashPreview(t);
  await act(() => ui.host("files-table").onKeyDown({ key: "ContextMenu" }));
  const command = "files-table-context-menu-moveToTrash";
  const held = ui.host(command).onPress;
  await act(() => show(initial.entries.map(row => ({ ...row }))));
  assert.equal(ui.hasHost("files-table-context-menu"), false);
  assert.deepEqual(ui.table().selected, ["Note.txt"]);
  await act(() => held());
  await act(() => ui.host("files-table").onKeyDown({ key: "ContextMenu" }));
  const earlier = ui.host(command).onPress;
  await ui.select("Map.txt");
  assert.equal(ui.hasHost(command), false);
  await act(() => earlier());
  assert.equal(trash.openHomeTrash.mock.callCount(), 0);
});

test("Delete in Columns only moves from the focused active folder", async t => {
  const { ui, key, trash } = await trashPreview(t);
  await ui.switchTo("columns");
  await act(() => ui.host("files-columns-0-pane").onFocusWithin(true));
  assert.equal(key("Delete"), false);
  assert.equal(trash.openHomeTrash.mock.callCount(), 0);
  await act(() => ui.host("files-columns-1-pane").onFocusWithin(true));
  await act(async () => { assert.equal(key("Delete"), true); });
  assert.equal(trash.moveToTrash.mock.calls[0].arguments[3], "Note.txt");
});

test("Delete and Mod+Backspace require one focused row and ignore repeats, editing and dialogs", async t => {
  const { ui, key, trash, item } = await trashPreview(t);
  const blocked = () => {
    assert.equal(key("Delete"), false);
    assert.equal(key("Backspace", { cmd: true }), false);
    assert.equal(item("file.moveToTrash").isEnabled, false);
  };
  assert.equal(key("Delete", { repeat: true }), false);
  assert.equal(key("Backspace"), false);
  assert.equal(key("Backspace", { cmd: true, repeat: true }), false);
  assert.equal(key("Backspace", { cmd: true, alt: true }), false);
  assert.equal(key("Delete", { shift: true }), false);
  await ui.select("Map.txt");
  await ui.focusPane("sidebar");
  blocked();
  await ui.focusPane("table");
  await act(() => ui.host("files-table-pane").onFocusWithin(false));
  blocked();
  await act(() => ui.host("files-table-pane").onFocusWithin(true));
  assert.equal(await ui.rename(), true);
  blocked();
  await ui.escape();
  assert.equal(await ui.createFolder(), true);
  blocked();
  await act(() => ui.dialog().onCancel());
  assert.equal(trash.openHomeTrash.mock.callCount(), 0);
  await act(async () => { assert.equal(key("Delete"), true); });
  assert.equal(trash.moveToTrash.mock.calls[0].arguments[3], "Map.txt");
  await act(async () => { assert.equal(ui.registry.runMenuItem(item("edit.undo").number), true); });
  assert.equal(trash.putBack.mock.calls[0].arguments[1].key, "Map.txt 2");
});

test("Mod+Backspace explains an unavailable Trash and leaves the item selected", async t => {
  const { ui, key, trash, item } = await trashPreview(t);
  const lookup = Promise.withResolvers();
  trash.openHomeTrash.mock.mockImplementation(() => lookup.promise);
  await act(() => { assert.equal(key("Backspace", { cmd: true }), true); });
  assert.equal(item("file.moveToTrash").isEnabled, false);
  assert.equal(key("Delete"), false);
  await act(async () => lookup.resolve(undefined));
  assert.equal(String(ui.dialog().title), "Trash Unavailable");
  assert.match(String(ui.dialog().description), /sign(ing)? out/i);
  assert.equal(item("edit.undo").isEnabled, false);
  assert.equal(key("Delete"), false);
  await act(() => ui.dialog().onConfirm());
  assert.equal(ui.dialogs().length, 0);
  assert.equal(trash.openHomeTrash.mock.callCount(), 1);
  assert.equal(trash.moveToTrash.mock.callCount(), 0);
  assert.deepEqual(ui.table().selected, ["Note.txt"]);
});

test("a lost reply on the second move prevents Undo from restoring the first file by mistake", async t => {
  const { ui, key, item, trash } = await trashPreview(t);
  await act(async () => { assert.equal(key("Delete"), true); });
  assert.equal(item("edit.undo").isEnabled, true);
  await ui.select("Map.txt");
  trash.moveToTrash.mock.mockImplementation(async () => { throw new Error("reply lost"); });
  await act(async () => { assert.equal(key("Delete"), true); });
  assert.equal(trash.moveToTrash.mock.callCount(), 2);
  assert.match(String(ui.dialog().description), /whether the item moved/);
  await act(() => ui.dialog().onConfirm());
  assert.equal(item("edit.undo").isEnabled, false);
  assert.equal(key("z", { cmd: true }), false);
  assert.equal(trash.putBack.mock.callCount(), 0);
});

test("the Dock preview changes only its sample, in the list and sidebar together", async t => {
  t.mock.method(dockFolders, "observe", () => assert.fail("preview consulted the real dock"));
  const ui = await preview(t, KeepInDock.render());
  assert.deepEqual(labels(ui.sidebarMenu(), "Downloads"), ["Remove from Dock"]);
  await pick(ui.sidebarMenu(), "removeFromDock", "Downloads");
  assert.deepEqual(labels(ui.menu(), "Downloads"), ["Open", "Rename", "Add to Dock"]);
  await pick(ui.menu(), "addToDock", "Downloads");
  assert.deepEqual(labels(ui.sidebarMenu(), "Downloads"), ["Remove from Dock"]);
  assert.deepEqual(ui.table().selected, ["Documents"]);
});

test("both menus follow the dock, including a missing helper and a stale Add or Remove", async t => {
  const listing = { entries: [
    { name: "Downloads", kind: "directory" }, { name: "Documents", kind: "directory" },
    { name: "Work", kind: "directory" }, { name: "Note", kind: "file" }, { name: "Alias", kind: "symlink" },
  ] };
  const { browser, ui, writes, show, away, redirect } = await dockPreview(t, listing);
  await ui.select("Documents");
  const before = browser.get();
  const favorites = ui.sidebar().sections[0].items;
  assert.deepEqual(labels(ui.menu(), "Downloads"), ["Open", "Rename"]);
  await away();
  assert.deepEqual(labels(ui.sidebarMenu(), "Downloads"), []);
  await show([{ word: "downloads" }]);
  assert.deepEqual(labels(ui.menu(), "Downloads"), ["Open", "Rename", "Remove from Dock"]);
  assert.deepEqual(labels(ui.sidebarMenu(), "Downloads"), ["Remove from Dock"]);
  for (const key of ["/", "disk-d", "Work", "Note"]) assert.deepEqual(labels(ui.sidebarMenu(), key), []);
  for (const keys of [[], ["Alias"], ["Work", "Downloads"], ["gone"]]) assert.deepEqual(labels(ui.menu(), ...keys), []);
  assert.deepEqual(labels(ui.menu(), "Note"), ["Rename"]);
  await pick(ui.sidebarMenu(), "removeFromDock", "Downloads");
  assert.deepEqual(labels(ui.menu(), "Downloads"), ["Open", "Rename", "Remove from Dock"]);
  await show([]);
  await pick(ui.sidebarMenu(), "removeFromDock", "Downloads");
  assert.deepEqual(labels(ui.menu(), "Downloads"), ["Open", "Rename", "Add to Dock"]);
  await pick(ui.menu(), "addToDock", "Downloads");
  assert.deepEqual(labels(ui.sidebarMenu(), "Downloads"), ["Add to Dock"]);
  await show([{ word: "downloads" }]);
  await pick(ui.menu(), "addToDock", "Downloads");
  await redirect("Work");
  // The sidebar's Downloads follows the account, as the dock's does.
  assert.deepEqual(ui.sidebar().sections[0].items.map(item => item.id), ["/", "Work"]);
  assert.deepEqual(labels(ui.sidebarMenu(), "Work"), ["Remove from Dock"]);
  assert.deepEqual(labels(ui.menu(), "Work"), ["Open", "Rename", "Remove from Dock"]);
  await away();
  await pick(ui.menu(), "removeFromDock", "Work");
  assert.deepEqual(writes, [["Downloads", false], ["Downloads", true]]);
  assert.equal(browser.get(), before);
  await redirect("Downloads");
  assert.deepEqual(ui.sidebar().sections[0].items, favorites);
  assert.equal(ui.table().edit, undefined);
});

test("the open folder menu follows the dock without reversing a press in flight", async t => {
  t.mock.method(native, "hasSystemMenus", () => false);
  const listing = { entries: [{ name: "Work", kind: "directory" }] };
  const { ui, writes, show } = await dockPreview(t, listing);
  await ui.select("Work");
  await show([]);
  const open = () => act(() => ui.host("files-table").onKeyDown({ key: "ContextMenu" }));
  await open();
  const held = ui.host("files-table-context-menu-addToDock").onPress;
  await show([{ path: "Work" }]);
  assert.equal(String(ui.host("files-table-context-menu-removeFromDock")["aria-label"]), "Remove from Dock");
  await act(() => held());
  assert.deepEqual(writes, []);
  await open();
  await act(() => ui.host("files-table-context-menu-removeFromDock").onPress());
  assert.deepEqual(writes, [["Work", false]]);
  assert.deepEqual(ui.table().selected, ["Work"]);
});

test("when the dock is full only removal is available, including from the sidebar keyboard menu", async t => {
  t.mock.method(native, "hasSystemMenus", () => false);
  const listing = { entries: [{ name: "Downloads", kind: "directory" }, { name: "Work", kind: "directory" }] };
  const { ui, writes, show } = await dockPreview(t, listing, "Downloads");
  await show([{ word: "downloads" }, ...Array.from({ length: 31 }, (_, i) => ({ path: "Project " + i }))]);
  assert.deepEqual(labels(ui.menu(), "Work"), ["Open", "Rename"]);
  await act(() => ui.host("files-sidebar").onKeyDown({ key: "ContextMenu" }));
  await act(() => ui.host("files-sidebar-folder-menu-menu-removeFromDock").onPress());
  assert.deepEqual(writes, [["Downloads", false]]);
  assert.equal(ui.sidebar().selected, "Downloads");
});

test("a Dock choice uses every byte in its parent and row, and expires with that listing", async t => {
  const listing = { entries: [
    { name: "\\xFF", kind: "directory" },
    { name: "\0ff", kind: "directory" },
  ] };
  const { browser, ui, writes, show, replace } = await dockPreview(t, listing, "Work/\0fe");
  const path = Buffer.concat([Buffer.from("Work/"), Buffer.of(254, 47, 255)]);
  await show([{ path }]);
  assert.deepEqual(labels(ui.menu(), "\0ff"), ["Open", "Rename", "Remove from Dock"]);
  assert.deepEqual(labels(ui.menu(), "\\xFF"), ["Open", "Rename", "Add to Dock"]);
  await pick(ui.menu(), "removeFromDock", "\0ff");
  await act(() => ui.menu().onOpenChange(true));
  await act(() => browser.update({ path: "Other" }));
  await pick(ui.menu(), "addToDock", "\0ff");
  await act(() => ui.menu().onOpenChange(false));
  replace({ entries: [{ name: "\0ff", kind: "file" }] });
  await pick(ui.menu(), "addToDock", "\0ff");
  assert.deepEqual(writes, [[path, false]]);
});

test("dismissing a menu or changing folders leaves no pending rename, even with the same name", async t => {
  t.mock.method(native, "hasSystemMenus", () => false);
  const home = { entries: [{ name: "Note.txt", kind: "file" }] };
  const next = { entries: [{ name: "Note.txt", kind: "file" }] };
  const prepareRename = t.mock.fn(async () => assert.fail);
  const cache = {
    get: path => path ? next : home, subscribe: () => () => {},
    edits: { prepareRename },
  };
  const { browser, ui } = await browserPreview(t, cache, "");
  await ui.select("Note.txt");
  const initial = browser.get();
  const menuID = "files-table-context-menu";
  const open = () => act(() => ui.host("files-table").onKeyDown({ key: "ContextMenu" }));
  await act(() => ui.host("files-table-context").onContextMenu({ x: 30, y: 30 }));
  assert.equal(ui.hasHost(menuID), false);
  await open();
  assert.equal(String(ui.host(menuID + "-rename")["aria-label"]), "Rename");
  await act(() => ui.host(menuID).onDismiss());
  assert.equal(ui.hasHost(menuID), false);
  assert.equal(browser.get(), initial);
  await open();
  const held = ui.host(menuID + "-rename").onPress;
  await act(() => browser.update({ path: "Other", selected: ["Note.txt"] }));
  assert.equal(ui.hasHost(menuID), false);
  await act(() => held());
  assert.equal(prepareRename.mock.callCount(), 0);
  assert.equal(ui.table().edit, undefined);
  await open();
  await act(() => ui.host(menuID + "-rename").onPress());
  assert.equal(prepareRename.mock.calls[0].arguments[0], "Other");
  assert.equal(ui.field().defaultValue, "Note");
});

test("Return edits the displayed name and Cancel restores the draft and selected ending", async t => {
  const ui = await preview(t);
  assert.equal(await ui.rename(), true);
  assert.equal(ui.field().defaultValue, "Lake at dusk");
  assert.deepEqual(ui.field().initialSelection, { start: 0, end: 12 });
  assert.equal(await ui.rename(), false);
  assert.equal(await ui.createFolder(), false);
  await ui.type("River.PNG");
  await ui.submit();
  assert.equal(ui.table().edit, undefined);
  assert.equal(String(ui.dialog().confirmLabel), "Use “.PNG”");
  assert.equal(String(ui.dialog().alternate.label), "Keep “.PNG.jpg”");
  assert.match(String(ui.dialog().description), /“Lake at dusk.jpg” to “River.PNG” or “River.PNG.jpg”/);
  await act(() => ui.dialog().onCancel());
  assert.equal(ui.fieldFocuses(), 2);
  assert.deepEqual(ui.focusedPanes(), []);
  assert.equal(ui.field().defaultValue, "River.PNG");
  assert.deepEqual(ui.field().initialSelection, { start: 6, end: 9 });
  await ui.submit();
  await act(() => ui.dialog().onConfirm());
  assert.deepEqual(ui.table().selected, ["River.PNG"]);
  assert.deepEqual(ui.focusedPanes(), ["files-table-pane"]);
  assert.equal(ui.table().rows.find(row => row.name === "River.PNG").label, "River");
});

test("visible Map.jpg keeps the same two choices even when blur and a row press coincide", async t => {
  const ui = await preview(t);
  await ui.select("Map.jpg");
  assert.equal(await ui.rename(), true);
  assert.equal(ui.field().defaultValue, "Map.jpg");
  assert.deepEqual(ui.field().initialSelection, { start: 0, end: 3 });
  await ui.type("Map.png.jpg");
  await act(() => {
    ui.field().onFocus();
    ui.field().onBlur();
    ui.table().onSelectionChange(["Projects"]);
    ui.table().onOpen(["Projects"]);
  });
  assert.equal(String(ui.dialog().confirmLabel), "Use “.png”");
  assert.equal(String(ui.dialog().alternate.label), "Keep “.png.jpg”");
  assert.deepEqual(ui.table().selected, ["Map.jpg"]);
  await act(() => ui.dialog().onCancel());
  assert.equal(ui.field().defaultValue, "Map.png.jpg");
  assert.deepEqual(ui.field().initialSelection, { start: 4, end: 7 });
  await ui.submit();
  await act(() => ui.dialog().alternate.onPress());
  assert.deepEqual(ui.table().selected, ["Map.png.jpg"]);
  assert.deepEqual(ui.focusedPanes(), ["files-table-pane"]);
  await ui.rename();
  assert.equal(ui.field().defaultValue, "Map.png.jpg");
  await ui.submit();
  assert.equal(ui.table().edit, undefined);
  assert.deepEqual(ui.table().selected, ["Map.png.jpg"]);
});

test("a filtered-out name still blocks just the conflicting extension choice", async t => {
  const ui = await preview(t);
  await act(() => ui.toolbar().onSearch("Lake"));
  await ui.select("Lake at dusk.jpg");
  await ui.rename();
  await ui.type("Map.pdf.jpg");
  await ui.submit();
  assert.equal(ui.dialog().isConfirmDisabled, true);
  assert.equal(ui.dialog().alternate.isDisabled, false);
  await act(() => ui.dialog().alternate.onPress());
  assert.equal(ui.toolbar().search, "");
  assert.deepEqual(ui.table().selected, ["Map.pdf.jpg"]);
  assert.ok(ui.table().rows.some(row => row.name === "Map.pdf"));
});

test("ordinary stem edits stay quiet and invalid drafts keep the field and its reason", async t => {
  const ui = await preview(t);
  await ui.rename();
  await ui.type("Map");
  await ui.submit();
  assert.equal(String(ui.table().edit.error), "An item with this name already exists.");
  assert.equal(ui.host("files-table-edit-error").overlay.anchor, "files-table-edit");
  await ui.type("Sun/rise");
  assert.equal(ui.table().edit.error, undefined);
  await ui.submit();
  assert.match(String(ui.table().edit.error), /slash/);
  await ui.escape();
  assert.equal(ui.table().edit, undefined);
  assert.deepEqual(ui.table().selected, ["Lake at dusk.jpg"]);
  await ui.rename();
  await ui.type("Sun.rise");
  await ui.submit();
  assert.deepEqual(ui.table().selected, ["Sun.rise.jpg"]);
  assert.deepEqual(ui.focusedPanes(), []);
});

test("direct extension removal warns and restores a collapsed caret on Cancel", async t => {
  const ui = await preview(t);
  await ui.select("Map.jpg");
  await ui.rename();
  await ui.type("Map");
  await ui.submit();
  assert.equal(String(ui.dialog().confirmLabel), "Remove Extension");
  assert.equal(ui.dialog().alternate, undefined);
  await act(() => ui.dialog().onCancel());
  assert.deepEqual(ui.field().initialSelection, { start: 3, end: 3 });
  await ui.type("Map.jpg");
  await ui.submit();
  assert.deepEqual(ui.table().selected, ["Map.jpg"]);
});

test("New Folder explains a rejected name on Create or Return, then clears the reason on edit", async t => {
  const ui = await preview(t);
  await ui.createFolder();
  const field = () => ui.host("files-name-field");
  assert.equal(ui.dialog().isConfirmDisabled, false);
  assert.equal(field()["aria-invalid"], false);
  await act(() => ui.dialog().onConfirm());
  assert.equal(field()["aria-invalid"], true);
  assert.equal(String(field()["aria-description"]), "Enter a name.");
  assert.equal(native.focusFirst.mock.calls.at(-1).arguments[0].current.id, "files-name-control");
  await act(() => field().onFocus());
  assert.equal(ui.host("files-name-field-error").overlay.anchor, "files-name-field");
  await act(() => field().onChangeText("bad"));
  assert.equal(field()["aria-description"], undefined);
  await act(() => {
    field().onChangeText("bad/");
    field().onSubmit("bad/");
  });
  assert.match(String(field()["aria-description"]), /slash/);
  await act(() => field().onChangeText("Projects"));
  assert.equal(field()["aria-invalid"], false);
  await act(() => ui.dialog().onConfirm());
  assert.equal(String(field()["aria-description"]), "An item with this name already exists.");
  assert.equal(native.focusFirst.mock.callCount(), 3);
});

test("New Folder supports cancel and creates a selected folder", async t => {
  const ui = await preview(t);
  await ui.select("Map.jpg", "Map.pdf");
  assert.equal(await ui.rename(), false);
  assert.equal(await ui.createFolder(), true);
  const field = () => ui.host("files-name-field");
  await act(() => field().onChangeText("Projects"));
  assert.equal(ui.dialog().isConfirmDisabled, false);
  assert.equal(field()["aria-invalid"], false);
  await act(() => ui.dialog().onCancel());
  assert.deepEqual(ui.table().selected, ["Map.jpg", "Map.pdf"]);
  assert.deepEqual(ui.focusedPanes(), []);
  await act(() => ui.toolbar().actions.onNewFolder());
  await act(() => field().onChangeText("Flowers.jp"));
  assert.equal(ui.dialog().isConfirmDisabled, false);
  await act(() => {
    field().onChangeText("Flowers.jpg");
    field().onSubmit("Flowers.jpg");
  });
  assert.deepEqual(ui.table().selected, ["Flowers.jpg"]);
  assert.deepEqual(ui.focusedPanes(), ["files-table-pane"]);
  assert.equal(ui.table().rows.find(row => row.name === "Flowers.jpg").kind, "directory");
  await ui.rename();
  assert.deepEqual(ui.field().initialSelection, { start: 0, end: 11 });
  await ui.type("Flowers.png");
  await ui.submit();
  assert.deepEqual(ui.table().selected, ["Flowers.png"]);
  assert.deepEqual(ui.focusedPanes(), ["files-table-pane"]);
});

test("New Folder retries a late conflict only after editing and reports disk failures separately", async t => {
  const db = await LiveDb.open(":memory:");
  const browser = new FilesWindows(db).open();
  const listing = { entries: [] };
  const pending = Promise.withResolvers();
  const apply = t.mock.fn(async name => {
    if (name === "Taken") return pending.promise;
    throw Object.assign(new Error(), { code: "ENOSPC" });
  });
  const cache = {
    get: () => listing,
    subscribe: () => () => {},
    edits: { prepareCreateFolder: async () => apply },
  };
  const ui = await preview(t, createElement(FolderCacheContext.Provider, { value: cache },
    createElement(FilesWindowContext.Provider, { value: browser }, createElement(Files, { testID: "files", isAppWindow: true }))));
  t.after(() => {
    browser.finish("ended");
    db.raw.close();
  });
  await ui.createFolder();
  const field = () => ui.host("files-name-field");
  await act(() => field().onChangeText("Taken"));
  await act(() => ui.dialog().onConfirm());
  assert.equal(ui.dialog().isConfirmDisabled, true);
  await act(() => pending.reject(Object.assign(new Error(), { code: "EEXIST" })));
  assert.equal(String(field()["aria-description"]), "An item with this name already exists.");
  assert.equal(native.focusFirst.mock.calls.at(-1).arguments[0].current.id, "files-name-control");
  await act(() => field().onSubmit("Taken"));
  assert.equal(apply.mock.callCount(), 1);
  await act(() => field().onChangeText("Available"));
  assert.equal(field()["aria-invalid"], false);
  await act(() => ui.dialog().onConfirm());
  assert.equal(apply.mock.callCount(), 2);
  assert.equal(String(ui.dialog().description), "There isn’t enough space on the disk.");
});

test("a late conflict restores the draft, a completed write with no verification only offers dismissal", async t => {
  const db = await LiveDb.open(":memory:");
  const browser = new FilesWindows(db).open();
  browser.update({ selected: ["Dawn.jpg"] });
  const listing = { entries: [{ name: "Dawn.jpg", kind: "file" }] };
  const pending = Promise.withResolvers();
  const apply = t.mock.fn(async name => name === "Noon.jpg" ? pending.promise : "unverified");
  const cache = {
    get: () => listing,
    subscribe: () => () => {},
    edits: { prepareRename: t.mock.fn(async () => apply) },
  };
  const ui = await preview(t, createElement(FolderCacheContext.Provider, { value: cache },
    createElement(FilesWindowContext.Provider, { value: browser }, createElement(Files, { testID: "files", isAppWindow: true }))));
  t.after(() => {
    browser.finish("ended");
    db.raw.close();
  });
  await ui.rename();
  await ui.type("Noon");
  await ui.submit();
  assert.equal(await ui.rename(), false);
  assert.equal(await ui.createFolder(), false);
  await act(() => pending.reject(Object.assign(new Error(), { code: "EEXIST" })));
  assert.equal(ui.field().defaultValue, "Noon");
  assert.equal(ui.fieldFocuses(), 2);
  assert.deepEqual(ui.field().initialSelection, { start: 0, end: 4 });
  assert.equal(String(ui.table().edit.error), "An item with this name already exists.");
  await ui.submit();
  assert.equal(apply.mock.callCount(), 1);
  await ui.type("Afternoon");
  await ui.submit();
  assert.equal(cache.edits.prepareRename.mock.callCount(), 1);
  assert.equal(ui.table().edit, undefined);
  assert.match(String(ui.dialog().description), /couldn’t verify/);
  assert.equal(ui.dialog().alternate, undefined);
  assert.equal(ui.dialog().onCancel, undefined);
  await act(() => ui.dialog().onConfirm());
  assert.equal(ui.registry.snapshot().commands.find(entry => entry.id === "file.rename").isEnabled, true);
  assert.deepEqual(apply.mock.calls.map(call => call.arguments[0]), ["Noon.jpg", "Afternoon.jpg"]);
});

test("a pending dialog focuses its completed selection once and leaves a later visit alone", async t => {
  const db = await LiveDb.open(":memory:");
  const browser = new FilesWindows(db).open();
  browser.update({ selected: ["Dawn.jpg"] });
  const rename = Promise.withResolvers();
  const create = Promise.withResolvers();
  let listing = { entries: [{ name: "Dawn.jpg", kind: "file" }] };
  const cache = {
    get: () => listing,
    subscribe: () => () => {},
    edits: {
      prepareRename: async () => () => rename.promise,
      prepareCreateFolder: async () => () => create.promise,
    },
  };
  const ui = await preview(t, createElement(FolderCacheContext.Provider, { value: cache },
    createElement(FilesWindowContext.Provider, { value: browser }, createElement(Files, { testID: "files", isAppWindow: true }))));
  t.after(() => {
    browser.finish("ended");
    db.raw.close();
  });
  await ui.rename();
  await ui.type("Day.png");
  await ui.submit();
  await act(() => ui.dialog().onConfirm());
  assert.deepEqual(ui.focusedPanes(), []);
  await act(async () => {
    listing = { entries: [{ name: "Day.png", kind: "file" }] };
    rename.resolve("confirmed");
    await rename.promise;
  });
  assert.deepEqual(ui.table().selected, ["Day.png"]);
  assert.deepEqual(ui.focusedPanes(), ["files-table-pane"]);
  await ui.createFolder();
  await act(() => ui.host("files-name-field").onChangeText("Album"));
  await act(() => { ui.dialog().onConfirm(); });
  await act(() => {
    listing = { entries: [{ name: "Album", kind: "directory" }] };
    browser.update({ path: "Pictures", selected: ["Album"] });
  });
  await act(async () => {
    create.resolve("confirmed");
    await create.promise;
  });
  assert.deepEqual(ui.table().selected, ["Album"]);
  assert.deepEqual(ui.focusedPanes(), ["files-table-pane"]);
});

// T2031. A drive's row has no words, so what went wrong is said in a dialog.
async function drivePreview(t, drives) {
  const listing = { entries: [] };
  const cache = { get: () => listing, subscribe: () => () => {}, edits: { prepareCreateFolder: async () => assert.fail } };
  const ejects = [], opens = [];
  const request = (list, id) => {
    const { promise, resolve } = Promise.withResolvers();
    list.push({ id, resolve: reply => act(async () => resolve(reply)) });
    return promise;
  };
  let read;
  const { ui } = await browserPreview(t, cache, "", {
    state: { family: "files-test", name: `disks-${t.name}`, observe(hear) { read = hear; return () => {}; } },
    open: id => request(opens, id),
    eject: id => request(ejects, id),
  });
  const show = disks => act(async () => read({ disks, ejected: [], vanished: [] }));
  await show(drives);
  return { ui, show, ejects, opens, eject: id => act(() => ui.sidebar().onAction(id, "eject")) };
}

const drive = (attachment, name, number = 1, parts = [name]) => ({
  attachment, name: { text: name }, number, kind: "disk", size: 1024, alsoOpenFor: [],
  takingOut: { now: "notSafe", since: 1 },
  volumes: parts.map((part, i) => ({ volume: `${attachment}-${i}`, name: { text: part }, number: 1, size: 1024, state: "closed" })),
});
const said = dialog => [String(dialog.title), String(dialog.description).replace(/[\u2068\u2069]/g, "")];

test("each way an eject or an opening fails has its dialog, which Cancel closes and Try Again repeats", async t => {
  const { ui, ejects, opens, eject } = await drivePreview(t, [drive("d", "Travel", 1, ["Photos", "Music"])]);
  const unplug = ["Disk Not Ejected", "“Travel” couldn’t be ejected. Don’t unplug it yet."];
  for (const [reply, words] of [
    [{ kind: "failed", eject: 1 }, ["Disk Not Ejected", "“Travel” couldn’t be ejected. Some changes may not be saved on it."]],
    [{ kind: "notKnown" }, unplug],
    [{ kind: "refused", reason: "behind" }, unplug],
    [{ kind: "unavailable", reason: "busy" }, unplug],
  ]) {
    await eject("disk-d-0");
    assert.equal(ui.dialogs().length, 0);
    await ejects.at(-1).resolve(reply);
    assert.deepEqual(said(ui.dialog()), words);
    assert.equal(String(ui.dialog().confirmLabel), "Try Again");
    const sent = ejects.length;
    await act(() => ui.dialog().onConfirm());
    assert.equal(ui.dialogs().length, 0);
    assert.equal(ejects.length, sent + 1);
    await ejects.at(-1).resolve(reply);
    await act(() => ui.dialog().onCancel());
    assert.equal(ui.dialogs().length, 0);
    assert.equal(ejects.length, sent + 1);
  }

  await act(() => ui.sidebar().onSelect("disk-d-1"));
  await opens.at(-1).resolve({ kind: "notOpened" });
  assert.deepEqual(said(ui.dialog()), ["Disk Not Opened", "“Travel” couldn’t be opened."]);
  await act(() => ui.dialog().onConfirm());
  assert.deepEqual(opens.map(({ id }) => id), ["d-1", "d-1"]);
  await opens.at(-1).resolve({ kind: "notOpened" });
  await act(() => ui.dialog().onCancel());
  assert.equal(ui.dialogs().length, 0);

  // A drive that an app still uses has the system's dialog, not one of ours.
  await eject("disk-d-0");
  await ejects.at(-1).resolve({ kind: "busy", eject: 2, volumes: ["d-0"], heldBy: [] });
  assert.equal(ui.dialogs().length, 0);
});

test("a drive with a number is named by it, and takes its dialog with it when it leaves", async t => {
  const { ui, show, ejects, eject } = await drivePreview(t, [drive("a", "Atlas"), drive("b", "Atlas", 2)]);
  for (const [reply, words] of [
    [{ kind: "failed", eject: 1 }, "Disk 2 couldn’t be ejected. Some changes may not be saved on it."],
    [{ kind: "notKnown" }, "Disk 2 couldn’t be ejected. Don’t unplug it yet."],
  ]) {
    await eject("disk-b-0");
    await ejects.at(-1).resolve(reply);
    assert.equal(said(ui.dialog())[1], words);
    await show([drive("a", "Atlas")]);
    assert.equal(ui.dialogs().length, 0);
    await show([drive("a", "Atlas"), drive("b", "Atlas", 2)]);
    assert.equal(ui.dialogs().length, 0);
  }
});

test("a drive's dialog waits until the folder's own dialog is closed", async t => {
  const { ui, ejects, eject } = await drivePreview(t, [drive("d", "Travel")]);
  await eject("disk-d-0");
  assert.equal(await ui.createFolder(), true);
  await ejects[0].resolve({ kind: "failed", eject: 1 });
  assert.deepEqual(ui.dialogs().map(node => String(node.props.title)), ["New Folder"]);
  await act(() => ui.dialog().onCancel());
  assert.deepEqual(ui.dialogs().map(node => String(node.props.title)), ["Disk Not Ejected"]);
});

test("Find gives the search field the keyboard with its words selected, and leaves a name being edited alone", async t => {
  const asked = [];
  // Whether the field's words are selected is what typing goes by.
  let isSelected = false;
  native.focus.mock.mockImplementation(node => asked.push(["focus", node.id]));
  t.mock.method(native, "edit", (node, edit) => { isSelected = edit === "selectAll"; asked.push([edit, node.id]); });
  const ui = await preview(t);
  const find = async () => {
    let took;
    await act(() => {
      took = ui.registry.key({ key: "f", cmd: true, ctrl: ui.registry.platform === "other", alt: false, shift: false });
    });
    return took;
  };
  const type = text => act(() => {
    ui.toolbar().onSearch(isSelected ? text : ui.toolbar().search + text);
    isSelected = false;
  });
  await type("o");
  // From the list, from the sidebar, and from the search field itself.
  for (const [pane, isInField, words] of [["table", false, "a"], ["sidebar", false, "e"], ["table", true, "i"]]) {
    await ui.focusPane(pane);
    await act(() => ui.registry.setField(isInField ? { can: ["selectAll"], edit: () => {} } : undefined));
    asked.length = 0;
    assert.equal(await find(), true);
    assert.deepEqual(asked, [["focus", "files-toolbar-search"], ["selectAll", "files-toolbar-search"]]);
    await type(words);
    assert.equal(ui.toolbar().search, words);
  }
  await act(() => ui.registry.setField(undefined));
  await ui.focusPane("table");
  await act(() => ui.toolbar().onSearch(""));

  // A name being edited in the list, and then the New Folder dialog.
  await ui.select("Lake at dusk.jpg");
  assert.equal(await ui.rename(), true);
  asked.length = 0;
  assert.equal(await find(), false);
  assert.deepEqual(asked, []);
  assert.ok(ui.field());
  await ui.escape();
  assert.equal(await ui.createFolder(), true);
  assert.equal(await find(), false);
  assert.deepEqual(asked, []);
  await act(() => ui.dialog().onCancel());
  assert.equal(await find(), true);
});

test("the question of a window that cannot be saved holds the commands of the window it is asked in", async t => {
  const db = await LiveDb.open(":memory:");
  const browser = new FilesWindows(db).open();
  browser.activate();
  const listing = { entries: [{ name: "Work", kind: "directory" }] };
  const cache = {
    get: () => listing, subscribe: () => () => {}, preload: async () => {},
    readThumbnail: async () => undefined, observeDetails: () => () => {},
  };
  const answers = [];
  const question = createElement(WindowStorageDialog, {
    folder: "Work", reason: "inUse", retry: "ready", testID: "files-window-storage",
    onOpenTemporary: () => {}, onRetry: () => {}, onCancel: () => answers.push("cancel"),
  });
  const frame = dialog => createElement(FilesWindow, {
    id: "window", isRestorable: true, shownSize: { current: undefined }, dialog,
    onResizeEnd: () => {}, onShown: () => {}, onClose: () => {},
  }, createElement(FolderCacheContext.Provider, { value: cache },
    createElement(FilesWindowContext.Provider, { value: browser }, createElement(Files, { testID: "files", isAppWindow: true }))));
  t.after(() => {
    browser.finish("ended");
    db.raw.close();
  });
  let tree;
  t.after(() => act(() => tree?.unmount()));
  await act(() => { tree = create(frame(question), { createNodeMock: () => null }); });
  const { registry } = tree.root.findByType(CommandWindow).props;
  const closes = [];
  await act(() => registry.setWindowActions({ close: () => closes.push("close"), quit: () => {} }));
  const pressClose = async () => {
    await act(() => {
      registry.key({ key: "w", cmd: true, ctrl: registry.platform === "other", alt: false, shift: false });
    });
    return closes.length;
  };
  assert.equal(tree.root.findAllByType(Dialog).length, 1);
  assert.equal(await pressClose(), 0, "the window stays under its question");
  await act(() => tree.update(frame(undefined)));
  assert.equal(tree.root.findAllByType(Dialog).length, 0);
  assert.equal(await pressClose(), 1);
  assert.deepEqual(answers, []);
});
