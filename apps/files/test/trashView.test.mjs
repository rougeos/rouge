// The Trash view over real folders. The Kit replies are controlled, so that
// these run on any system; the last one uses Kit itself.
import assert from "node:assert/strict";
import { writeFileSync } from "node:fs";
import { lstat, mkdir, mkdtemp, open, readdir, readFile, rename, rm, symlink, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { join } from "node:path";
import { after, beforeEach, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { build } from "esbuild";
import { createElement } from "react";
import { act, create } from "react-test-renderer";
import * as kit from "@rouge-kit/fs";
import { addonPath } from "@rouge-kit/react/addon";
import { installIconHost } from "./iconHost.mjs";

installIconHost();

// The desktop's dialog is its own to check. Here: whether it is drawn.
const drawing = globalThis.__kitHost;

const app = fileURLToPath(new URL("..", import.meta.url));
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "files-trash-view-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "view.mjs");
await build({
  stdin: {
    contents: `export { Files } from "./src/files.tsx";
      export { FilesWindowContext } from "./src/useWindowState.ts";
      export { FolderCacheContext } from "./src/useFolder.ts";
      export { FolderCache } from "./src/folderCache.ts";
      export { FilesWindows } from "./src/windowState.ts";
      export { LiveDb } from "@rouge-kit/live-query";
      export { FilesToolbar } from "./src/filesToolbar.tsx";
      export { TrashRequest, TrashRequestContext } from "./src/trashRequest.ts";
      export { BROWSER_KEYMAP, FILES_KEYMAP, FILES_MENUS } from "./src/commands.ts";
      export { PLACE_SETTLE_MS } from "./src/useSettledPlace.ts";
      export { CommandWindow } from "@rouge-kit/commands";
      export { fake, Fakes, native, realOf } from "@rouge-kit/react";
      export { useFileClipboard } from "./src/useFileClipboard.ts";
      export { useSystemClipboard } from "./src/useSystemClipboard.ts";
      export { OpenWithFiles } from "@rouge-kit/open-with";
      export { useOpenWithFiles } from "../../desktop/apps/open-with/src/useOpenWithFiles.ts";
      export { ContextMenu, Dialog, EmptyState, Sidebar, Table } from "@rouge-kit/components";`,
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
  Files, FilesWindowContext, FilesWindows, FolderCacheContext, FolderCache, LiveDb, FilesToolbar, CommandWindow,
  ContextMenu, Dialog, EmptyState, Sidebar, Table, native, BROWSER_KEYMAP, FILES_KEYMAP, FILES_MENUS, PLACE_SETTLE_MS,
  fake, Fakes, realOf, OpenWithFiles, useOpenWithFiles, useFileClipboard, useSystemClipboard,
  TrashRequest, TrashRequestContext,
} = await import(pathToFileURL(bundle).href);

// A press here is made in a window that has been in sight: what asks mayConfirm() takes it.
const press = (globalThis.__kitInput ??= {});
press.input = { window: "the window" };
const early = async run => {
  press.input = { window: "the window", early: "focus" };
  try {
    await act(run);
  } finally {
    press.input = { window: "the window" };
  }
};

globalThis.IS_REACT_ACT_ENVIRONMENT = true;
after(() => { delete globalThis.IS_REACT_ACT_ENVIRONMENT; });
beforeEach(t => {
  t.mock.method(native, "publishCommands", () => {});
  t.mock.method(native, "reveal", () => {});
  t.mock.method(native, "show", () => {});
  t.mock.method(native, "focus", () => {});
  t.mock.method(native, "focusFirst", async () => true);
});

const parent = Buffer.of(1);
const item = Buffer.of(2);
const identified = identity => ({ kind: "identified", identity });
const at = path => ({ kind: "read", path: Buffer.from(path), item, parent });

// Two reports from different folders, notes with no record, and a folder whose
// removal was interrupted.
async function home(t) {
  const volume = await mkdtemp(join(dir, "volume-"));
  const files = join(volume, "files");
  const trash = join(volume, "trash/files");
  for (const path of ["files/Documents", "files/Downloads", "trash/files/Photos", "trash/info"]) {
    await mkdir(join(volume, path), { recursive: true });
  }
  await writeFile(join(trash, "Report.pdf"), "draft");
  await writeFile(join(trash, "Report 2.pdf"), "a longer copy");
  await writeFile(join(trash, "Notes.txt"), "notes");
  const records = new Map([
    ["Report.pdf", { ...at("Documents/Report.pdf"), deletedAt: "2026-12-29T09:12:00" }],
    ["Report 2.pdf", { ...at("Downloads/Report.pdf"), deletedAt: "2026-12-28T16:32:00" }],
    ["Photos", { ...at("Photos"), deletedAt: "2026-12-27T10:00:00", isPartial: true }],
  ]);
  // The folders an open handle can stand for, to move between.
  const folders = [files, join(files, "Documents"), join(files, "Downloads"), join(files, "Photos"), trash,
    join(volume, "trash/info")];
  const pathOf = async handle => {
    const { ino } = await handle.stat();
    for (const path of folders) {
      if ((await lstat(path).catch(() => undefined))?.ino === ino) return path;
    }
    assert.fail("unknown folder");
  };
  const identities = new Map();
  const fs = {
    // What `identities` does not name is the one item. A replaced one gets another there.
    identifyEntries: async (_, names) => ({
      directory: identified(parent), entries: names.map(name => identities.get(String(name)) ?? identified(item)),
    }),
    // Removes what it was asked to, if it is still that item.
    removeFromTrash: t.mock.fn(async (_, name, options) => {
      const key = String(name);
      const now = (identities.get(key) ?? identified(item)).identity;
      if (!Buffer.from(options.item).equals(now)) return { kind: "changed", name };
      await rm(join(trash, key), { recursive: true });
      records.delete(key);
      return { kind: "removed", entries: 1, isRecordLeft: false };
    }),
    readTrashRecord: async (_, name) => records.get(String(name)) ?? { kind: "missing" },
    moveToTrash: assert.fail,
    putBack: t.mock.fn(async (_, name, to, options) => {
      const now = (identities.get(String(name)) ?? identified(item)).identity;
      if (!Buffer.from(options.item).equals(now)) return { kind: "otherItem" };
      const target = join(await pathOf(to.directory), String(to.name));
      if (await lstat(target).catch(() => undefined)) return { kind: "exists" };
      if (!await lstat(join(trash, String(name))).catch(() => undefined)) return { kind: "missing" };
      await rename(join(trash, String(name)), target);
      return { kind: "restored", isRecordLeft: false };
    }),
  };
  const reads = { handles: [], wait: undefined };
  const openCache = () => {
    const cache = new FolderCache(files, fs.identifyEntries);
    // The account's Trash, wherever a removal asks for it, is this one.
    const openTrash = cache.openHomeTrash.bind(cache);
    cache.openHomeTrash = () => openTrash(volume, fs);
    cache.trashReader = {
      get: cache.get.bind(cache),
      preload: cache.preload.bind(cache),
      openHomeTrash: async () => {
        const bin = await cache.openHomeTrash();
        if (bin) reads.handles.push(bin.directory);
        return bin;
      },
      listTrash: async (...args) => {
        await reads.wait?.();
        return cache.listTrash(...args);
      },
      putBack: cache.putBack.bind(cache),
      ...removalReader(cache),
    };
    t.after(() => cache.close());
    return cache;
  };
  return { volume, files, trash, records, identities, fs, reads, openCache };
}

function removalReader(cache) {
  return {
    confirmTrash: cache.confirmTrash.bind(cache),
    removeTrashed: cache.removeTrashed.bind(cache),
    isRemovingFromTrash: cache.isRemovingFromTrash,
    subscribeRemoval: cache.subscribeRemoval,
  };
}

async function until(check) {
  for (let i = 0; i < 400; i++) {
    let done;
    try { done = check(); } catch { done = false; }
    if (done) return;
    await act(() => new Promise(resolve => setTimeout(resolve, 5)));
  }
  check();
  assert.fail("timed out waiting for the screen");
}

async function database(t) {
  const db = await LiveDb.open(":memory:");
  t.after(() => db.raw.close());
  return db;
}

async function screen(t, cache, windows, key, { more = [], request, ...props } = {}) {
  const browser = windows.open(key);
  let tree;
  let isOpen = true;
  const close = async () => {
    if (!isOpen) return;
    isOpen = false;
    await act(() => tree.unmount());
    browser.finish("ended");
  };
  t.after(close);
  const fakes = [fake(useOpenWithFiles, () => ({ asked: undefined, open: () => {}, cancel: () => {} })), ...more];
  await act(() => {
    tree = create(createElement(Fakes, { fakes }, createElement(FolderCacheContext.Provider, { value: cache },
      createElement(FilesWindowContext.Provider, { value: browser }, createElement(TrashRequestContext.Provider, { value: request },
        createElement(Files, { testID: "files", ...props }))))),
    { createNodeMock: node => /^files-(table|trash)/.test(node.props.testID) ? { id: node.props.testID } : null });
  });
  const { registry } = tree.root.findByType(CommandWindow).props;
  const table = () => tree.root.findByType(Table).props;
  const sidebar = () => tree.root.findByType(Sidebar).props;
  const dialogs = () => tree.root.findAllByType(Dialog);
  const toolbar = () => tree.root.findByType(FilesToolbar).props;
  const texts = () => JSON.stringify(tree.toJSON());
  return {
    browser, close, registry, table, sidebar, dialogs, toolbar, texts,
    scope: name => tree.root.findByProps({ name, isFocusScope: true }),
    menus: () => tree.root.findAllByType(ContextMenu),
    panes: () => tree.root.findAll(node => !!node.props.onFocusWithin && /^files-columns-\d+-pane$/.test(node.props.testID ?? "")),
    asking: () => tree.root.findAllByType(OpenWithFiles)[0]?.props,
    dialog: () => tree.root.findByType(Dialog).props,
    menu: () => tree.root.findAllByType(ContextMenu).find(menu => menu.props.testID.endsWith("-context")).props,
    empty: () => tree.root.findByType(EmptyState).props,
    // Move to Trash takes a key only while the listing itself has focus.
    listFocus: () => act(() => tree.root.find(node => typeof node.type === "string"
      && node.props.testID === "files-table-pane").props.onFocusWithin(true)),
    hasTrash: () => sidebar().sections.some(section => section.items.some(entry => entry.id === "/trash")),
    openTrash: () => act(() => sidebar().onSelect("/trash")),
    select: (...keys) => act(() => table().onSelectionChange(keys)),
    row: id => table().rows.find(row => row.id === id),
    ids: () => table().rows.map(row => row.id),
    putBack: () => act(() => toolbar().trashActions.onPutBack()),
    emptyTrash: () => act(() => toolbar().trashActions.onEmpty()),
    button: id => tree.root.findAll(node => node.props.testID === id && typeof node.type !== "string")[0]?.props,
    // The keyboard in the list, as the window's own first focus leaves it.
    inList: () => act(() => {
      const pane = tree.root.findByProps({ name: "table", isFocusScope: true });
      pane.find(node => typeof node.type === "string" && node.props.onFocusWithin).props.onFocusWithin(true);
      tree.root.find(node => typeof node.type === "string" && node.props.testID === "files-table-pane").props.onFocusWithin(true);
    }),
    // A key with the keyboard outside the list, in the search field or the sidebar.
    unfocused: async (key, mod, alt, shift) => {
      await act(() => tree.root.find(node => typeof node.type === "string"
        && node.props.testID === "files-table-pane").props.onFocusWithin(false));
      let ran;
      await act(() => {
        ran = registry.key({ key, cmd: mod, ctrl: mod && registry.platform === "other", alt, shift });
      });
      return ran;
    },
    // Past the moment after going into Trash or out of it, when the shared key does nothing.
    settle: () => act(() => new Promise(resolve => setTimeout(resolve, PLACE_SETTLE_MS + 50))),
    key: async (key, mod = false, alt = false, shift = false, repeat = false) => {
      const pane = tree.root.findByProps({ name: "table", isFocusScope: true });
      await act(() => pane.find(node => typeof node.type === "string" && node.props.onFocusWithin).props.onFocusWithin(true));
      let ran;
      await act(() => {
        ran = registry.key({ key, cmd: mod, ctrl: mod && registry.platform === "other", alt, shift, repeat });
      });
      return ran;
    },
  };
}

async function trashScreen(t, account, cache = account.openCache()) {
  const windows = new FilesWindows(await database(t));
  const ui = await screen(t, cache, windows);
  await until(() => ui.hasTrash());
  await ui.openTrash();
  await until(() => ui.table().rows.length > 0);
  return ui;
}

test("Trash opens from the sidebar and lists every item, telling equal names apart", async t => {
  const account = await home(t);
  const ui = await trashScreen(t, account);
  assert.equal(ui.browser.get().path, "/trash");
  assert.equal(ui.sidebar().selected, "/trash");
  assert.deepEqual(ui.ids(), ["Report.pdf", "Report 2.pdf", "Photos", "Notes.txt"]);
  const column = id => ui.table().columns.find(entry => entry.id === id);
  assert.deepEqual(ui.table().rows.map(row => [row.name, String(column("folder").value(row))]), [
    ["Report.pdf", "Documents"], ["Report.pdf", "Downloads"], ["Photos", "Files"], ["Notes.txt", "Unknown"],
  ]);
  assert.equal(ui.row("Report 2.pdf").size, 13);
  assert.equal(String(ui.toolbar().subtitle), "4 items");

  // No record: shown by name, with the reason and nothing to press.
  await ui.select("Notes.txt");
  assert.equal(ui.toolbar().trashActions.onPutBack, undefined);
  assert.ok(ui.texts().includes("original folder is unknown"));
  assert.equal(ui.menu().entries(["Notes.txt"])[0].isDisabled, true);
  // The interrupted removal belongs to this folder alone.
  assert.ok(!ui.texts().includes("may be missing"));
  await ui.select("Photos");
  assert.ok(ui.texts().includes("may be missing"));
  await ui.select("Report.pdf");
  assert.ok(!ui.texts().includes("may be missing"));
  assert.ok(account.reads.handles.every(handle => handle.fd === -1));
  // Its own reading does not set off its watches again.
  await act(() => new Promise(resolve => setTimeout(resolve, 300)));
  const reads = account.reads.handles.length;
  await act(() => new Promise(resolve => setTimeout(resolve, 300)));
  assert.equal(account.reads.handles.length, reads);
});

test("a drag over the rows of Trash is drawn as it goes, acts on nothing and is saved at its end", async t => {
  const account = await home(t);
  const ui = await trashScreen(t, account);
  await ui.select("Photos");
  const sweep = (keys, isFinal) => act(() => ui.table().onSelectionChange(keys, isFinal));
  await sweep(["Report.pdf"], false);
  await sweep(["Report.pdf", "Report 2.pdf"], false);
  assert.deepEqual(ui.table().selected, ["Report.pdf", "Report 2.pdf"]);
  assert.equal(String(ui.toolbar().subtitle), "2 items selected");
  assert.deepEqual(ui.browser.get().selected, ["Photos"]);
  assert.equal(ui.toolbar().trashActions.onPutBack, undefined);
  await ui.listFocus();
  await ui.settle();
  assert.equal(await ui.key("Backspace", true, true), false);
  await sweep(["Report.pdf", "Report 2.pdf"], true);
  assert.deepEqual(ui.browser.get().selected, ["Report.pdf", "Report 2.pdf"]);
  assert.equal(typeof ui.toolbar().trashActions.onPutBack, "function");
  assert.equal(await ui.key("Backspace", true, true), true);
  await until(() => ui.dialogs().length === 1);
});

test("Delete and the file commands do nothing in Trash", async t => {
  const account = await home(t);
  const ui = await trashScreen(t, account);
  await ui.select("Report.pdf");
  const before = await readdir(account.trash);
  await ui.settle();
  assert.equal(await ui.key("Delete"), false);
  assert.equal(await ui.key("Enter"), false);
  assert.deepEqual(ui.menu().entries(["Report.pdf"]).map(entry => entry.value).filter(Boolean), ["putBack", "delete"]);
  assert.equal(ui.toolbar().actions.canCreate, false);
  assert.equal(ui.toolbar().hasParent, false);
  assert.deepEqual(await readdir(account.trash), before);
  assert.equal(ui.dialogs().length, 0);
});

test("Copy and Paste are greyed in Trash and do nothing, whatever the clipboard holds", async t => {
  const account = await home(t);
  await writeFile(join(account.files, "Lake.jpg"), "picture");
  const cache = account.openCache();
  const clipboard = { copies: 0, reads: 0 };
  cache.clipboard = { home: account.files, paste: assert.fail };
  // Which folder was given the means to copy and paste.
  const writers = new Map();
  const real = realOf(useFileClipboard);
  const more = [
    fake(useFileClipboard, (path, snapshot, byName, writer, ...rest) => {
      writers.set(path, writer);
      return real(path, snapshot, byName, writer, ...rest);
    }),
    fake(useSystemClipboard, () => ({
      hasFiles: true,
      copy: async () => { clipboard.copies++; return true; },
      read: async () => { clipboard.reads++; return { files: [], text: undefined }; },
    })),
  ];
  const ui = await screen(t, cache, new FilesWindows(await database(t)), undefined, { more, isAppWindow: true });
  const { registry } = ui;
  const edit = () => Object.fromEntries(registry.snapshot().menus.flatMap(menu => menu.items)
    .filter(entry => ["edit.copy", "edit.paste"].includes(entry.id)).map(entry => [entry.id, entry.isEnabled]));
  await until(() => ui.table().rows.some(row => row.name === "Lake.jpg") && ui.hasTrash());
  // In a folder both are there to choose.
  await ui.select("Lake.jpg");
  await ui.listFocus();
  // The menu bar asks the pane with the keyboard: a key that is no command gives it that.
  await ui.key("F19");
  await until(() => edit()["edit.copy"] && edit()["edit.paste"]);
  await ui.openTrash();
  await until(() => ui.table().rows.length === 4);
  await ui.select("Report.pdf");
  assert.equal(await ui.key("c", true), false);
  assert.equal(await ui.key("v", true), false);
  assert.deepEqual(edit(), { "edit.copy": false, "edit.paste": false });
  for (const keys of [["Report.pdf"], []]) {
    const values = ui.menu().entries(keys).map(entry => entry.value);
    assert.ok(!values.includes("copy") && !values.includes("paste"), String(values));
  }
  assert.ok(writers.get(""));
  assert.equal(writers.get("/trash"), undefined);
  assert.deepEqual(clipboard, { copies: 0, reads: 0 });
});

function opening(t) {
  const sent = [];
  globalThis.__kitHost = {
    ...drawing,
    takePress: () => ({ press: 1 }),
    OpenRequest: class {
      press() {}
      giveUp() { return [{ kind: "canceled" }]; }
    },
    openFiles: paths => new Promise(resolve => {
      sent.push({ paths, answer: result => act(async () => resolve([result])) });
    }),
  };
  t.after(() => { globalThis.__kitHost = drawing; });
  return sent;
}

test("opening is off in Trash, and what it asks waits behind the Trash's own question", async t => {
  const account = await home(t);
  await writeFile(join(account.files, "Lake.jpg"), "picture");
  await writeFile(join(account.files, "Documents", "Report.pdf"), "occupant");
  const sent = opening(t);
  const windows = new FilesWindows(await database(t));
  const ui = await screen(t, account.openCache(), windows);
  const open = () => act(() => { ui.table().onSelectionChange(["Lake.jpg"]); ui.table().onOpen(["Lake.jpg"]); });
  await until(() => ui.table().rows.some(row => row.name === "Lake.jpg") && ui.hasTrash());
  await open();
  await ui.openTrash();
  await until(() => ui.table().rows.length === 4);
  assert.equal(ui.table().onOpen, undefined, "no double press or Return opens");
  await ui.select("Report.pdf");
  await ui.putBack();
  await until(() => ui.dialogs().length === 1);
  const viewer = { id: "sample.view", name: "Preview" };
  await sent[0].answer({ kind: "needsChoice", reason: "noDefault", fileKind: "image/jpeg", apps: [viewer] });
  assert.equal(ui.asking(), undefined);
  assert.equal(ui.dialogs().length, 1);
  await act(() => ui.dialog().onCancel());
  assert.ok(ui.asking(), "Open With follows");

  await act(() => ui.asking().onChosen(viewer.id));
  assert.equal(String(ui.toolbar().subtitle), "1 item selected", "Trash keeps its own count while a file opens");
  await act(() => ui.asking().onDone({ kind: "canceled" }));

  await act(() => ui.sidebar().onSelect("/"));
  await until(() => ui.table().rows.some(row => row.name === "Lake.jpg"));
  await open();
  await ui.openTrash();
  await until(() => ui.table().rows.length === 4);
  await ui.select("Report.pdf");
  await ui.putBack();
  await until(() => ui.dialogs().length === 1);
  await sent[1].answer({ kind: "startFailed", app: viewer });
  assert.equal(ui.dialogs().length, 1);
  assert.equal(String(ui.dialog().title), "Keep Both Files?");
  await act(() => ui.dialog().onCancel());
  assert.equal(String(ui.dialog().title), "Couldn’t Open");
});

test("Put Back works after the window is closed and reopened, and shows the item where it was", async t => {
  const account = await home(t);
  const windows = new FilesWindows(await database(t));
  const first = await screen(t, account.openCache(), windows);
  await until(() => first.hasTrash());
  await first.openTrash();
  await until(() => first.table().rows.length === 4);
  await first.select("Report 2.pdf");
  const { key } = first.browser;
  await first.close();

  const ui = await screen(t, account.openCache(), windows, key);
  assert.equal(ui.browser.get().path, "/trash");
  await until(() => ui.table().rows.length === 4);
  await ui.select("Report 2.pdf");
  await ui.putBack();
  await until(() => ui.browser.get().path === "Downloads");
  assert.deepEqual(ui.browser.get().selected, ["Report.pdf"]);
  assert.equal(await readFile(join(account.files, "Downloads/Report.pdf"), "utf8"), "a longer copy");
  assert.equal(await readFile(join(account.trash, "Report.pdf"), "utf8"), "draft");
  assert.equal(account.fs.putBack.mock.callCount(), 1);
});

test("a taken name offers Keep Both and checks the new name again at confirmation", async t => {
  const account = await home(t);
  const documents = join(account.files, "Documents");
  await writeFile(join(documents, "Report.pdf"), "occupant");
  const ui = await trashScreen(t, account);
  await ui.select("Report.pdf");
  await ui.putBack();
  await until(() => ui.dialogs().length === 1);
  assert.equal(String(ui.dialog().title), "Keep Both Files?");
  assert.ok(String(ui.dialog().description).includes("Report 2.pdf"));
  // Another file takes the proposed name while the question is open.
  await writeFile(join(documents, "Report 2.pdf"), "later");
  await act(() => ui.dialog().onConfirm());
  await until(() => String(ui.dialog().description).includes("Report 3.pdf"));
  assert.equal(await readFile(join(documents, "Report 2.pdf"), "utf8"), "later");
  await act(() => ui.dialog().onConfirm());
  await until(() => ui.browser.get().path === "Documents");
  assert.equal(await readFile(join(documents, "Report 3.pdf"), "utf8"), "draft");
  assert.equal(await readFile(join(documents, "Report.pdf"), "utf8"), "occupant");
});

test("Cancel on Keep Both leaves both files where they are", async t => {
  const account = await home(t);
  await writeFile(join(account.files, "Documents/Report.pdf"), "occupant");
  const ui = await trashScreen(t, account);
  await ui.select("Report.pdf");
  await ui.putBack();
  await until(() => ui.dialogs().length === 1);
  await act(() => ui.dialog().onCancel());
  assert.equal(ui.dialogs().length, 0);
  assert.equal(ui.browser.get().path, "/trash");
  assert.equal(account.fs.putBack.mock.callCount(), 1);
});

test("a folder that is gone is named as the reason", async t => {
  const account = await home(t);
  await rm(join(account.files, "Documents"), { recursive: true });
  const ui = await trashScreen(t, account);
  await ui.select("Report.pdf");
  await ui.putBack();
  await until(() => ui.dialogs().length === 1);
  assert.ok(String(ui.dialog().description).includes("gone or has been replaced"));
  assert.equal(account.fs.putBack.mock.callCount(), 0);
});

test("the list follows items that arrive and leave from elsewhere", async t => {
  const account = await home(t);
  const ui = await trashScreen(t, account);
  await ui.select("Report.pdf");
  await writeFile(join(account.trash, "Arrival.txt"), "new");
  await until(() => ui.ids().includes("Arrival.txt"));
  await rename(join(account.trash, "Report.pdf"), join(account.files, "Documents/Report.pdf"));
  await until(() => !ui.ids().includes("Report.pdf"));
  assert.equal(ui.toolbar().trashActions.onPutBack, undefined);
  assert.ok(account.reads.handles.every(handle => handle.fd === -1));
});

test("a long run of changes from elsewhere neither fails the list nor reads for each one", async t => {
  const account = await home(t);
  const ui = await trashScreen(t, account);
  const pause = (ms = 10) => new Promise(resolve => setTimeout(resolve, ms));
  const counts = [];
  // Every read is overtaken by another arrival, as while another window moves many items.
  let arrivals = 0;
  account.reads.wait = async () => {
    counts.push(ui.table().rows.length);
    if (arrivals < 8) {
      await writeFile(join(account.trash, `Arrival ${++arrivals}.txt`), "new");
      // A watch on a Mac can report this much later than one on Linux.
      await pause(150);
      throw Object.assign(new Error(), { code: "ESTALE" });
    }
  };
  await writeFile(join(account.trash, "Arrival 0.txt"), "new");
  for (let i = 0; i < 500 && !ui.table().rows.some(row => row.name === "Arrival 8.txt"); i++) {
    await act(() => new Promise(resolve => setTimeout(resolve, 10)));
  }
  assert.ok(ui.table().rows.some(row => row.name === "Arrival 8.txt"));
  assert.ok(counts.every(count => count > 0), "the list stayed up: " + counts);

  account.reads.wait = async () => { counts.push("read"); };
  counts.length = 0;
  for (let i = 0; i < 30; i++) {
    await writeFile(join(account.trash, `Later ${i}.txt`), "new");
    await act(() => pause());
  }
  await until(() => ui.table().rows.some(row => row.name === "Later 29.txt"));
  assert.ok(counts.length <= 5, `${counts.length} reads for 30 arrivals`);
});

test("an item another window restored is not put back twice", async t => {
  const account = await home(t);
  const ui = await trashScreen(t, account);
  await ui.select("Report.pdf");
  const press = ui.toolbar().trashActions.onPutBack;
  await rename(join(account.trash, "Report.pdf"), join(account.files, "Documents/Elsewhere.pdf"));
  account.records.delete("Report.pdf");
  await act(() => press());
  await until(() => ui.dialogs().length === 1);
  assert.ok(String(ui.dialog().description).includes("couldn’t verify where"));
  assert.deepEqual(await readdir(join(account.files, "Documents")), ["Elsewhere.pdf"]);
});

test("repeated presses send one request, and a lost reply is reported and never retried", async t => {
  const account = await home(t);
  const reply = Promise.withResolvers();
  account.fs.putBack = t.mock.fn(async () => reply.promise);
  const ui = await trashScreen(t, account);
  await ui.select("Report.pdf");
  const press = ui.toolbar().trashActions.onPutBack;
  await act(() => { press(); press(); });
  await until(() => account.fs.putBack.mock.callCount() === 1);
  assert.equal(ui.toolbar().trashActions.onPutBack, undefined);
  await act(() => press());
  const read = account.reads.handles.length;
  await act(async () => reply.reject(new Error("lost")));
  await until(() => ui.dialogs().length === 1);
  assert.ok(String(ui.dialog().description).includes("couldn’t confirm"));
  await until(() => account.reads.handles.length > read);
  assert.equal(account.fs.putBack.mock.callCount(), 1);
});

test("leaving Trash or closing the window during a read drops it and releases the folder", async t => {
  const account = await home(t);
  const ui = await trashScreen(t, account);
  let gate = Promise.withResolvers();
  let waiting = 0;
  account.reads.wait = () => { waiting++; return gate.promise; };
  await writeFile(join(account.trash, "Arrival.txt"), "new");
  await until(() => waiting === 1);
  await act(() => ui.sidebar().onSelect("/"));
  await act(async () => gate.resolve());
  assert.equal(ui.browser.get().path, "");
  await until(() => account.reads.handles.every(handle => handle.fd === -1));

  gate = Promise.withResolvers();
  await ui.openTrash();
  await until(() => waiting === 2);
  assert.equal(ui.table().rows.length, 0);
  await ui.close();
  await act(async () => gate.resolve());
  await until(() => account.reads.handles.every(handle => handle.fd === -1));
  assert.equal(waiting, 2);
});

test("leaving Trash before the move is sent cancels Put Back", async t => {
  const account = await home(t);
  const record = Promise.withResolvers();
  const read = account.fs.readTrashRecord;
  let isHeld = false;
  account.fs.readTrashRecord = async (...args) => {
    if (isHeld) await record.promise;
    return read(...args);
  };
  const ui = await trashScreen(t, account);
  await ui.select("Report.pdf");
  isHeld = true;
  await ui.putBack();
  await act(() => ui.sidebar().onSelect("/"));
  await act(async () => record.resolve());
  await until(() => account.reads.handles.every(handle => handle.fd === -1));
  assert.equal(account.fs.putBack.mock.callCount(), 0);
  assert.equal(ui.dialogs().length, 0);
});

test("without a private Trash there is no sidebar entry, and a window left there says why", async t => {
  const account = await home(t);
  await rm(join(account.volume, "trash"), { recursive: true });
  const windows = new FilesWindows(await database(t));
  const key = windows.create("/trash");
  const ui = await screen(t, account.openCache(), windows, key);
  await until(() => String(ui.empty().title) === "Trash Unavailable");
  assert.equal(ui.hasTrash(), false);
  assert.equal(String(ui.toolbar().subtitle), "Unavailable");
  assert.deepEqual((await readdir(account.volume)).sort(), ["files"]);
});

test("a window on Trash is saved as the top of Files, so an earlier Files can open it", async t => {
  const db = await database(t);
  const windows = new FilesWindows(db);
  const key = windows.create("/trash");
  const row = () => db.get("SELECT path, selected FROM open_windows WHERE window_key = ?", [key]);
  assert.equal(row().path, "");
  assert.equal(JSON.parse(row().selected)[0].length, 256);
  assert.equal(db.get("PRAGMA user_version").user_version, 8);
  const view = windows.open(key);
  assert.equal(view.get().path, "/trash");
  assert.deepEqual(view.get().selected, []);
  view.update({ selected: ["Report.pdf"] });
  assert.deepEqual(view.get(), { path: "/trash", selected: ["Report.pdf"], direction: "ascending" });
  view.update({ path: "Downloads" });
  assert.equal(row().path, "Downloads");
  assert.equal(row().selected, "[]");
  view.finish("ended");
});

// A window that can move to Trash as well as show it, with two more files in Files.
async function movingScreen(t, names) {
  const account = await home(t);
  for (const name of ["One.txt", "Two.txt"]) await writeFile(join(account.files, name), name);
  account.fs.moveToTrash = t.mock.fn(async (from, _, record) => {
    const name = String(from.name);
    await rename(join(account.files, name), join(account.trash, name));
    account.records.set(name, { kind: "read", path: record.path, item, parent });
    return { kind: "trashed", name: Buffer.from(name) };
  });
  const cache = account.openCache();
  cache.trash = {
    ...cache.trashReader,
    identifyForTrash: cache.identifyForTrash.bind(cache),
    moveToTrash: cache.moveToTrash.bind(cache),
    prepareForOpen: cache.prepareForOpen.bind(cache),
  };
  const ui = await screen(t, cache, new FilesWindows(await database(t)));
  const listed = () => ui.table().rows.map(row => row.name);
  await until(() => ui.hasTrash() && listed().includes("Two.txt"));
  // A press on a listing that is being read again is refused, and Files says so: press again, as a
  // person would.
  for (let press = 1; ; press++) {
    await ui.select(...names);
    await ui.listFocus();
    await ui.key("Delete");
    await until(() => ui.dialogs().length || !!ui.toolbar().actions.onUndo && !listed().includes(names.at(-1)));
    if (!ui.dialogs().length) break;
    assert.ok(press < 10 && account.fs.moveToTrash.mock.callCount() === 0, String(ui.dialog().description));
    await act(() => ui.dialog().onConfirm());
  }
  await ui.openTrash();
  await until(() => names.every(name => ui.ids().includes(name)));
  return { account, ui, undo: () => act(() => ui.toolbar().actions.onUndo()) };
}

// macOS has one stream for all of a process's watches, and starts it anew when any is added or
// closed, as Files' watch of its folder is during an Undo: what changes meanwhile is never told. So
// there, another change follows until the list has caught up. Linux's watches stand alone, and there
// the Undo's own change has to do.
async function followed(account, check) {
  await until(() => {
    if (check()) return true;
    if (process.platform === "darwin") writeFileSync(join(account.trash, "later"), String(Math.random()));
    return false;
  });
}

const inFiles = async account => (await readdir(account.files)).filter(name => name.endsWith(".txt")).sort();

test("an item put back from Trash leaves the window's Undo, and the rest stay in it", async t => {
  const { account, ui, undo } = await movingScreen(t, ["One.txt", "Two.txt"]);
  await ui.select("One.txt");
  await ui.putBack();
  await until(() => ui.browser.get().path === "");
  await undo();
  await until(() => ui.table().rows.some(row => row.name === "Two.txt") && ui.table().rows.some(row => row.name === "One.txt"));
  assert.equal(ui.dialogs().length, 0);
  assert.equal(ui.toolbar().actions.onUndo, undefined);
  assert.deepEqual(await inFiles(account), ["One.txt", "Two.txt"]);
});

test("putting back the only item of the last move leaves nothing to Undo", async t => {
  const { ui } = await movingScreen(t, ["One.txt"]);
  await ui.select("One.txt");
  await ui.putBack();
  await until(() => ui.browser.get().path === "" && ui.table().rows.some(row => row.name === "One.txt"));
  assert.equal(ui.toolbar().actions.onUndo, undefined);
});

test("the Trash list follows an Undo made while it is shown", async t => {
  const { account, ui, undo } = await movingScreen(t, ["One.txt", "Two.txt"]);
  await undo();
  await followed(account, () => !ui.ids().includes("One.txt") && !ui.ids().includes("Two.txt"));
  assert.equal(ui.browser.get().path, "/trash");
  assert.equal(ui.dialogs().length, 0);
  assert.deepEqual(await inFiles(account), ["One.txt", "Two.txt"]);
});

test("Move to Trash is off in Trash for a window that can move", async t => {
  const { account, ui } = await movingScreen(t, ["One.txt"]);
  await ui.select("One.txt");
  const moves = account.fs.moveToTrash.mock.callCount();
  await ui.settle();
  assert.equal(await ui.key("Delete"), false);
  assert.deepEqual(ui.menu().entries(["One.txt"]).map(entry => entry.value).filter(Boolean), ["putBack", "delete"]);
  assert.equal(account.fs.moveToTrash.mock.callCount(), moves);
});

const skip = process.platform !== "linux" && "Kit's native moves are Linux only";

test("Kit moves two files of one name and the view puts one back", { skip }, async t => {
  // The other tests draw through a stand-in host. Kit's moves need the real module.
  const stand = globalThis.__kitHost;
  const real = createRequire(import.meta.url)(addonPath());
  globalThis.__kitHost = { ...real, drawOwnSvg: stand.drawOwnSvg };
  t.after(() => { globalThis.__kitHost = stand; });
  const volume = await mkdtemp(join(process.env.FILES_TEST_ROOT ?? dir, "native-"));
  t.after(() => rm(volume, { recursive: true, force: true }));
  const files = join(volume, "files");
  for (const path of ["files/Documents", "files/Downloads", "trash/files", "trash/info"]) {
    await mkdir(join(volume, path), { recursive: true });
  }
  const trash = await open(join(volume, "trash"));
  t.after(() => trash.close());
  for (const folder of ["Documents", "Downloads"]) {
    await writeFile(join(files, folder, "Report.pdf"), folder);
    const from = await open(join(files, folder));
    const moved = await kit.moveToTrash({ directory: from, name: "Report.pdf" }, trash,
      { path: Buffer.from(folder + "/Report.pdf"), deletedAt: new Date() });
    await from.close();
    assert.equal(moved.kind, "trashed");
  }
  const cache = new FolderCache(files);
  t.after(() => cache.close());
  cache.trashReader = {
    get: cache.get.bind(cache),
    preload: cache.preload.bind(cache),
    openHomeTrash: () => cache.openHomeTrash(volume),
    listTrash: cache.listTrash.bind(cache),
    putBack: cache.putBack.bind(cache),
    ...removalReader(cache),
  };
  const ui = await screen(t, cache, new FilesWindows(await database(t)));
  await until(() => ui.hasTrash());
  await ui.openTrash();
  await until(() => ui.table().rows.length === 2);
  const chosen = ui.table().rows.find(row => row.folder === "Downloads");
  await writeFile(join(files, "Downloads/Report.pdf"), "occupant");
  await ui.select(chosen.id);
  await ui.putBack();
  await until(() => ui.dialogs().length === 1);
  await act(() => ui.dialog().onConfirm());
  await until(() => ui.browser.get().path === "Downloads");
  assert.equal(await readFile(join(files, "Downloads/Report 2.pdf"), "utf8"), "Downloads");
  assert.equal(await readFile(join(files, "Downloads/Report.pdf"), "utf8"), "occupant");
  assert.equal((await readdir(join(volume, "trash/files"))).length, 1);
});

// Delete Immediately and Empty Trash.

const EVERYTHING = "Files couldn’t delete everything. Some items may be gone or missing contents. Check Trash.";
const held = async account => (await readdir(account.trash)).sort();
const said = ui => `${ui.dialog().title} | ${ui.dialog().description}`;
const removals = account => account.fs.removeFromTrash.mock.calls.map(call => String(call.arguments[1]));

async function question(ui, ask) {
  await act(() => ask());
  await until(() => ui.dialogs().length === 1);
}

// Replaces the fake removal, keeping it to fall back on.
function removing(t, account, reply) {
  const real = account.fs.removeFromTrash;
  account.fs.removeFromTrash = t.mock.fn(async (...args) => reply(String(args[1]), args, () => real(...args)));
}

test("Empty Trash removes only what the question was about, and Cancel removes nothing", async t => {
  const account = await home(t);
  const ui = await trashScreen(t, account);
  await question(ui, () => ui.toolbar().trashActions.onEmpty());
  assert.equal(said(ui), "Empty Trash? | All 4 items in Trash will be permanently deleted, including everything in "
    + "each folder when deletion starts. You can’t undo this.");
  await act(() => ui.dialog().onCancel());
  assert.equal(ui.dialogs().length, 0);
  assert.equal(account.fs.removeFromTrash.mock.callCount(), 0);

  await question(ui, () => ui.toolbar().trashActions.onEmpty());
  await writeFile(join(account.trash, "Arrival.txt"), "came while asked");
  await until(() => ui.ids().includes("Arrival.txt"));
  await act(() => ui.dialog().onConfirm());
  await until(() => ui.ids().join() === "Arrival.txt");
  assert.deepEqual(await held(account), ["Arrival.txt"]);
  assert.deepEqual(removals(account).sort(), ["Notes.txt", "Photos", "Report 2.pdf", "Report.pdf"]);
  assert.equal(ui.dialogs().length, 0);
});

test("an item that took the name after the question stays, and is named", async t => {
  const account = await home(t);
  const ui = await trashScreen(t, account);
  await ui.select("Report.pdf");
  await ui.listFocus();
  await question(ui, () => ui.key("Backspace", true, true));
  assert.equal(said(ui), "Delete Immediately? | “Report.pdf” will be permanently deleted. Original folder: Documents. You can’t undo this.");
  account.identities.set("Report.pdf", identified(Buffer.of(9)));
  await act(() => ui.dialog().onConfirm());
  await until(() => ui.dialogs().length === 1 && String(ui.dialog().title) === "Couldn’t Delete");
  assert.equal(String(ui.dialog().description),
    "Files didn’t delete “Report.pdf”. Original folder: Documents. The item in Trash has changed. Check Trash and try again.");
  assert.ok((await held(account)).includes("Report.pdf"));
});

test("an item that is no longer the listed one is not asked about", async t => {
  const account = await home(t);
  const ui = await trashScreen(t, account);
  await ui.select("Report.pdf");
  account.identities.set("Report.pdf", identified(Buffer.of(9)));
  await ui.listFocus();
  await question(ui, () => ui.key("Backspace", true, true));
  assert.equal(String(ui.dialog().title), "Couldn’t Delete");
  assert.equal(ui.dialog().onCancel, undefined);
  assert.equal(account.fs.removeFromTrash.mock.callCount(), 0);
});

test("the row's menu deletes a folder, and the chosen action is the highlighted one", async t => {
  const account = await home(t);
  const ui = await trashScreen(t, account);
  const entry = ui.menu().entries(["Photos"]).at(-1);
  assert.equal(String(entry.label), "Delete Immediately…");
  await question(ui, () => ui.menu().onAction("delete", ["Photos"]));
  assert.ok(said(ui).includes("The folder “Photos” will be permanently deleted"));
  for (const ask of [undefined, () => ui.toolbar().trashActions.onEmpty()]) {
    if (ask) {
      await act(() => ui.dialog().onCancel());
      await question(ui, ask);
    }
    const confirm = ui.button("files-removal-confirm");
    assert.equal(confirm.isDefault, true, "Return presses the chosen action");
    assert.equal(confirm.variant, "primary");
    assert.equal(confirm.isDestructive, true, "a press that only brings the window forward removes nothing");
    const cancel = ui.button("files-removal-cancel");
    assert.equal(cancel.isCancel, true, "Escape cancels");
    assert.ok(!cancel.isDefault && cancel.variant !== "primary");
  }
});

test("what could not be removed is said with what is left, and nothing is tried again", async t => {
  const account = await home(t);
  removing(t, account, (name, _, real) => name === "Photos"
    ? { kind: "partial", reason: "failed", code: "EACCES", removed: 2, listed: 3, isMarked: true } : real());
  const ui = await trashScreen(t, account);
  await question(ui, () => ui.toolbar().trashActions.onEmpty());
  await act(() => ui.dialog().onConfirm());
  await until(() => ui.dialogs().length === 1 && String(ui.dialog().title) === "Couldn’t Delete");
  assert.equal(String(ui.dialog().description), "“Photos” is still in Trash. "
    + "Some of its contents may already be deleted. You don’t have permission to make this change.");
  await until(() => ui.ids().join() === "Photos");
  await act(() => new Promise(resolve => setTimeout(resolve, 100)));
  assert.equal(account.fs.removeFromTrash.mock.callCount(), 4);
  await act(() => ui.dialog().onConfirm());
  assert.equal(ui.dialogs().length, 0);
});

test("with no answer Files says it cannot tell, and stops there", async t => {
  const account = await home(t);
  removing(t, account, (name, _, real) => {
    if (name === "Report 2.pdf") throw new Error("lost");
    return real();
  });
  const ui = await trashScreen(t, account);
  await question(ui, () => ui.toolbar().trashActions.onEmpty());
  await act(() => ui.dialog().onConfirm());
  await until(() => ui.dialogs().length === 1 && String(ui.dialog().title) === "Couldn’t Delete");
  assert.equal(String(ui.dialog().description), EVERYTHING);
  assert.deepEqual(removals(account), ["Report.pdf", "Report 2.pdf"]);
  assert.equal(account.fs.removeFromTrash.mock.callCount(), 2);
  assert.deepEqual(await held(account), ["Notes.txt", "Photos", "Report 2.pdf"]);
});

// A removal that stays at one item until released, or until it is told to stop.
function stalled(t, account, at) {
  const release = Promise.withResolvers();
  const seen = { release: () => release.resolve(), signal: undefined, isAt: false };
  removing(t, account, async (name, [, , options], real) => {
    if (name !== at) return real();
    seen.signal = options.signal;
    seen.isAt = true;
    const stopped = new Promise(resolve => options.signal.addEventListener("abort", () => resolve(true)));
    if (await Promise.race([release.promise, stopped])) return { kind: "stopped", removed: 0, listed: 1, isMarked: false };
    return real();
  });
  return seen;
}

test("closing the window stops the removal and loses nothing that was not reached", async t => {
  const account = await home(t);
  const at = stalled(t, account, "Report 2.pdf");
  const ui = await trashScreen(t, account);
  await question(ui, () => ui.toolbar().trashActions.onEmpty());
  await act(() => ui.dialog().onConfirm());
  await until(() => at.isAt);
  assert.equal(String(ui.toolbar().subtitle), "Deleting…");
  await ui.close();
  await until(() => at.signal.aborted);
  await until(() => account.reads.handles.every(handle => handle.fd === -1));
  await act(() => new Promise(resolve => setTimeout(resolve, 100)));
  assert.equal(account.fs.removeFromTrash.mock.callCount(), 2);
  assert.deepEqual(await held(account), ["Notes.txt", "Photos", "Report 2.pdf"]);
});

test("while one window removes, another cannot move to Trash or put back, and what is sent anyway waits", async t => {
  const account = await home(t);
  await writeFile(join(account.files, "One.txt"), "one");
  account.fs.moveToTrash = t.mock.fn(async () => ({ kind: "missing" }));
  const at = stalled(t, account, "Report.pdf");
  const cache = account.openCache();
  cache.trash = {
    ...cache.trashReader,
    identifyForTrash: cache.identifyForTrash.bind(cache),
    moveToTrash: cache.moveToTrash.bind(cache),
    prepareForOpen: cache.prepareForOpen.bind(cache),
  };
  const windows = new FilesWindows(await database(t));
  const first = await screen(t, cache, windows);
  const second = await screen(t, cache, windows);
  await until(() => first.hasTrash() && second.hasTrash() && second.table().rows.some(row => row.name === "One.txt"));
  await act(() => new Promise(resolve => setTimeout(resolve, 300)));
  await second.select("One.txt");
  await second.listFocus();
  await first.openTrash();
  await until(() => first.table().rows.length === 4);
  await first.select("Report.pdf");
  await first.listFocus();
  await question(first, () => first.key("Backspace", true, true));
  await act(() => first.dialog().onConfirm());
  await until(() => at.isAt);

  assert.equal(await second.key("Delete"), false);
  assert.ok(!second.menu().entries(["One.txt"]).some(entry => entry.value === "moveToTrash"));
  // Sent all the same, as by a press that was already on its way.
  await cache.prepareForOpen("");
  const moving = cache.moveToTrash(await cache.openHomeTrash(), "", cache.get(""), "One.txt");
  const restoring = cache.putBack(await cache.openHomeTrash(), {
    key: "Report 2.pdf", path: "Downloads", name: "Report.pdf", parent, item,
  });
  await second.openTrash();
  await until(() => second.table().rows.length === 4);
  await second.select("Report 2.pdf");
  assert.equal(second.toolbar().trashActions.onPutBack, undefined);
  assert.equal(second.toolbar().trashActions.onEmpty, undefined);
  assert.equal(second.menu().entries(["Report 2.pdf"])[0].isDisabled, true);
  assert.equal(await second.key("Backspace", true, true), false);
  assert.equal(account.fs.putBack.mock.callCount(), 0);
  assert.equal(account.fs.moveToTrash.mock.callCount(), 0);

  await act(async () => { at.release(); await moving; await restoring; });
  assert.equal(account.fs.moveToTrash.mock.callCount(), 1);
  assert.equal(account.fs.putBack.mock.callCount(), 1);
  await until(() => !!second.toolbar().trashActions.onEmpty);
});

test("a removal waits for a Put Back that is under way", async t => {
  const account = await home(t);
  const reply = Promise.withResolvers();
  const restore = account.fs.putBack;
  account.fs.putBack = t.mock.fn(async (...args) => { await reply.promise; return restore(...args); });
  const cache = account.openCache();
  const restoring = cache.putBack(await cache.openHomeTrash(), {
    key: "Report 2.pdf", path: "Downloads", name: "Report.pdf", parent, item,
  });
  await until(() => account.fs.putBack.mock.callCount() === 1);
  const items = await cache.confirmTrash([{ id: "Report.pdf", name: "Report.pdf", kind: "file", identity: item }]);
  const removal = cache.removeTrashed(items, new AbortController().signal);
  await act(() => new Promise(resolve => setTimeout(resolve, 100)));
  assert.equal(account.fs.removeFromTrash.mock.callCount(), 0);
  reply.resolve();
  assert.equal((await restoring).kind, "restored");
  assert.equal((await removal).removed.length, 1);
});

test("a request for ~/trash is for the Trash view, and for nothing else beside Files", async t => {
  const account = await home(t);
  const cache = account.openCache();
  const asked = path => cache.prepareRequest([path], new AbortController().signal);
  const trash = join(account.volume, "trash");
  assert.equal(await asked(trash), "/trash");
  assert.equal(await asked(trash + "/"), "/trash");
  assert.equal(await asked(Buffer.from(trash)), "/trash");
  for (const path of [join(trash, "files"), trash + "x", join(account.volume, "config"), account.volume]) {
    assert.equal(await asked(path), undefined, path);
  }
  assert.equal(await asked(account.files), "");
});

test("nothing outside Trash can be removed", async t => {
  const account = await home(t);
  await writeFile(join(account.files, "Keep.txt"), "keep");
  const cache = account.openCache();
  const row = id => ({ id, name: id, kind: "file", identity: item });
  assert.deepEqual(await cache.confirmTrash([row(".."), row("."), row("../../files/Keep.txt")]), []);
  const forged = { key: "../../files/Keep.txt", name: "Keep.txt", isFolder: false, proof: { item } };
  const answer = await cache.removeTrashed([forged], new AbortController().signal);
  assert.equal(answer.removed.length, 0);
  assert.equal(account.fs.removeFromTrash.mock.callCount(), 0);

  // A link in the Trash's place is not the Trash.
  const items = await cache.confirmTrash([row("Notes.txt")]);
  await rename(join(account.volume, "trash"), join(account.volume, "elsewhere"));
  await symlink(join(account.volume, "elsewhere"), join(account.volume, "trash"));
  assert.equal(await cache.confirmTrash([row("Notes.txt")]), undefined);
  const through = await cache.removeTrashed(items, new AbortController().signal);
  assert.deepEqual(through.left.map(entry => entry.reason), ["noTrash"]);
  assert.equal(account.fs.removeFromTrash.mock.callCount(), 0);
  assert.equal(await readFile(join(account.files, "Keep.txt"), "utf8"), "keep");
});

test("outside the Trash view nothing deletes for good", async t => {
  const account = await home(t);
  await writeFile(join(account.files, "Keep.txt"), "keep");
  const windows = new FilesWindows(await database(t));
  const ui = await screen(t, account.openCache(), windows);
  await until(() => ui.table().rows.some(row => row.name === "Keep.txt"));
  await ui.select("Keep.txt");
  assert.equal(await ui.key("Backspace", true, true), false);
  assert.equal(ui.toolbar().trashActions, undefined);
  assert.equal(ui.dialogs().length, 0);
});

test("a large Trash is emptied without holding the window, and is not read for each item", async t => {
  const account = await home(t);
  const names = Array.from({ length: 1500 }, (_, i) => `Old ${i}.txt`);
  await Promise.all(names.map(name => writeFile(join(account.trash, name), "x")));
  const ui = await trashScreen(t, account);
  let reads = 0;
  account.reads.wait = async () => { reads++; };
  await question(ui, () => ui.toolbar().trashActions.onEmpty());
  assert.match(said(ui), /All 1,?504 items/);
  let ticks = 0;
  const timer = setInterval(() => { ticks++; }, 1);
  t.after(() => clearInterval(timer));
  await act(() => ui.dialog().onConfirm());
  for (let i = 0; i < 2000 && ui.table().rows.length; i++) {
    await act(() => new Promise(resolve => setTimeout(resolve, 10)));
  }
  clearInterval(timer);
  assert.equal(ui.table().rows.length, 0);
  assert.deepEqual(await held(account), []);
  assert.ok(ticks > 10, `${ticks} ticks`);
  assert.ok(reads <= 3, `${reads} reads`);
  assert.equal(String(ui.toolbar().subtitle), "0 items");
});

// Delete Immediately of one row, as far as the question or the refusal.
async function askDelete(ui, id) {
  await ui.select(id);
  await ui.listFocus();
  await question(ui, () => ui.key("Backspace", true, true));
}

// Empty Trash and the press, as far as what is said of it.
async function emptied(ui) {
  await question(ui, () => ui.toolbar().trashActions.onEmpty());
  await act(() => ui.dialog().onConfirm());
  await until(() => ui.dialogs().length === 1 && !String(ui.dialog().title).endsWith("?"));
  return String(ui.dialog().description);
}

test("an item with no record that was replaced after it was listed is never removed", async t => {
  const account = await home(t);
  const ui = await trashScreen(t, account);
  account.identities.set("Notes.txt", identified(Buffer.of(9)));
  await askDelete(ui, "Notes.txt");
  assert.equal(String(ui.dialog().description),
    "Files didn’t delete “Notes.txt”. The item in Trash has changed. Check Trash and try again.");
  assert.equal(account.fs.removeFromTrash.mock.callCount(), 0);
});

test("a row stands for its own item and kind, and one read with no identity is refused", async t => {
  const account = await home(t);
  const cache = account.openCache();
  const row = { id: "Notes.txt", name: "Notes.txt", kind: "file", identity: item };
  const proof = async shown => (await cache.confirmTrash([shown]))[0].proof;
  assert.equal(typeof await proof(row), "object");
  assert.equal(await proof({ ...row, identity: undefined }), "unsupported");
  await rm(join(account.trash, "Notes.txt"));
  await mkdir(join(account.trash, "Notes.txt"));
  assert.equal(await proof(row), "changed", "the question would have named a file");
});

test("two items of one shown name are told apart by where they were, or else by when", async t => {
  const account = await home(t);
  account.records.set("Report 2.pdf", { ...at("Documents/Report.pdf"), deletedAt: "2026-12-29T08:00:00" });
  const ui = await trashScreen(t, account);
  await askDelete(ui, "Report 2.pdf");
  assert.match(String(ui.dialog().description), /deleted\. Date trashed: .+\. You can’t undo this\.$/);
  assert.doesNotMatch(String(ui.dialog().description), /Original folder/);
});

test("what had left Trash by the press is said, and never as deleted by Files", async t => {
  const account = await home(t);
  removing(t, account, (name, _, real) => name === "Report.pdf" ? { kind: "missing" } : real());
  const ui = await trashScreen(t, account);
  assert.equal(await emptied(ui), "“Report.pdf” was no longer in Trash. "
    + "Original folder: Documents. Files didn’t delete it.");
});

test("when all had left Trash, Files says that it deleted none of them", async t => {
  const account = await home(t);
  removing(t, account, () => ({ kind: "missing" }));
  const ui = await trashScreen(t, account);
  assert.equal(await emptied(ui), "4 items were no longer in Trash. Files didn’t delete them. "
    + "The first is “Report.pdf”. Original folder: Documents.");
});

test("what this session's other window deleted is not said to be another's doing", async t => {
  const account = await home(t);
  let calls = 0;
  removing(t, account, (name, _, real) => calls++ ? { kind: "missing" } : real());
  const cache = account.openCache();
  const items = await cache.confirmTrash([{ id: "Report.pdf", name: "Report.pdf", kind: "file", identity: item }]);
  const { signal } = new AbortController();
  await cache.removeTrashed(items, signal);
  const second = await cache.removeTrashed(items, signal);
  assert.deepEqual([second.removed.length, second.gone.length, second.left.length], [1, 0, 0]);
  // Another name of the same file shares its identity. Its going is not this session's doing.
  const other = await cache.confirmTrash([{ id: "Notes.txt", name: "Notes.txt", kind: "file", identity: item }]);
  const third = await cache.removeTrashed(other, signal);
  assert.deepEqual([third.removed.length, third.gone.length], [0, 1]);
});

const denied = { kind: "failed", reason: "system", code: "EACCES" };
const halfway = { kind: "partial", reason: "failed", code: "EACCES", removed: 2, listed: 3, isMarked: true };
const PERMISSION = "You don’t have permission to make this change.";
for (const [name, answers, text] of [
  ["a changed one, then no answer", { "Report.pdf": { kind: "changed" }, "Report 2.pdf": new Error("lost") }, EVERYTHING],
  ["a changed one, then one partly deleted", { "Report.pdf": { kind: "changed" }, Photos: halfway }, EVERYTHING],
  ["two reasons", { "Report.pdf": denied, "Report 2.pdf": { kind: "failed", reason: "otherVolume" } },
    "Files didn’t delete 2 items. Check Trash."],
  ["one reason that holds for both", { "Report.pdf": denied, "Report 2.pdf": denied },
    `Files didn’t delete 2 items. ${PERMISSION}`],
  ["one reason told of one item", { "Report.pdf": { kind: "changed" }, "Report 2.pdf": { kind: "changed" } },
    "Files didn’t delete 2 items. Check Trash."],
  ["one stayed and one had left", { "Report.pdf": { kind: "missing" }, Photos: denied },
    `“Photos” is still in Trash. ${PERMISSION}`],
]) {
  test(`what is said of what stayed: ${name}`, async t => {
    const account = await home(t);
    removing(t, account, (key, _, real) => {
      if (answers[key] instanceof Error) throw answers[key];
      return answers[key] ?? real();
    });
    assert.equal(await emptied(await trashScreen(t, account)), text);
  });
}

const ANSWERS = {
  removed: undefined,
  missing: { kind: "missing" },
  changed: { kind: "changed" },
  partly: halfway,
  denied,
  otherDisk: { kind: "failed", reason: "otherVolume" },
  unknown: new Error("lost"),
  noTrash: { kind: "failed", reason: "noTrash" },
};

test("every pair of answers says what is true of it, in two sentences or so", { timeout: 240000 }, async t => {
  for (const one of Object.keys(ANSWERS)) for (const two of Object.keys(ANSWERS)) {
    const account = await home(t);
    const names = ["Report.pdf", "Report 2.pdf", "Notes.txt", "Photos"];
    names.forEach((name, n) => {
      const own = Buffer.of(20 + n);
      account.identities.set(name, identified(own));
      const record = account.records.get(name);
      if (record) account.records.set(name, { ...record, item: own });
    });
    const tried = [];
    removing(t, account, (_, __, real) => {
      const kind = [one, two][tried.length] ?? "removed";
      tried.push(kind);
      if (ANSWERS[kind] instanceof Error) throw ANSWERS[kind];
      return ANSWERS[kind] ?? real();
    });
    const cache = account.openCache();
    const remove = cache.trashReader.removeTrashed;
    let removal;
    cache.trashReader.removeTrashed = (...args) => removal = remove(...args);
    const ui = await trashScreen(t, account, cache);
    await question(ui, () => ui.toolbar().trashActions.onEmpty());
    await act(() => ui.dialog().onConfirm());
    // The removal itself. The window has taken its answer once this has been waited for.
    await act(() => removal);
    const pair = `${one} + ${two}`;
    const went = tried.filter(kind => kind === "removed" || kind === "missing").length;
    const left = names.length - went;
    if (!ui.dialogs().length) {
      assert.deepEqual(tried, ["removed", "removed", "removed", "removed"], pair);
    } else {
      const text = String(ui.dialog().description);
      if (left > 1 && tried.some(kind => kind === "partly" || kind === "unknown")) {
        assert.equal(text, EVERYTHING, pair);
      } else if (left > 1) {
        assert.ok(text.startsWith(`Files didn’t delete ${left} items. `), `${pair}: ${text}`);
        assert.doesNotMatch(text, /still|“/, pair);
      } else if (!left) {
        assert.match(text, /no longer in Trash\..*Files didn’t delete/, pair);
      }
      assert.doesNotMatch(text, /Deleted \d|Nothing was|other item/, pair);
    }
    await ui.close();
  }
});

test("the selection in Trash stays with its item, not with the name", async t => {
  const account = await home(t);
  const ui = await trashScreen(t, account);
  await ui.select("Report.pdf");
  const other = Buffer.of(7);
  account.identities.set("Report.pdf", identified(other));
  account.records.set("Report.pdf", { ...at("Downloads/Salary.pdf"), item: other });
  await writeFile(join(account.trash, "tick"), "");
  await until(() => ui.ids().includes("tick"));
  assert.deepEqual(ui.table().selected, []);
});

// An account of its own on the disk, with Kit's own calls.
async function onDisk(t) {
  const stand = globalThis.__kitHost;
  const native = createRequire(import.meta.url)(addonPath());
  globalThis.__kitHost = { ...native, drawOwnSvg: stand.drawOwnSvg };
  const volume = await mkdtemp(join(process.env.FILES_TEST_ROOT ?? dir, "changed-"));
  t.after(async () => {
    await rm(volume, { recursive: true, force: true });
    globalThis.__kitHost = stand;
  });
  const files = join(volume, "files"), trash = join(volume, "trash/files");
  for (const path of [files, trash, join(volume, "trash/info")]) await mkdir(path, { recursive: true });
  const throwAway = async content => {
    await writeFile(join(files, "Item"), content);
    const bin = await open(join(volume, "trash")), from = await open(files);
    const moved = await kit.moveToTrash({ directory: from, name: "Item" }, bin,
      { path: Buffer.from("Item"), deletedAt: new Date() });
    await bin.close();
    await from.close();
    assert.equal(moved.kind, "trashed");
  };
  const cache = new FolderCache(files);
  t.after(() => cache.close());
  const openTrash = cache.openHomeTrash.bind(cache);
  cache.openHomeTrash = () => openTrash(volume);
  const rows = async () => {
    const bin = await cache.openHomeTrash();
    try {
      return (await cache.listTrash(bin)).map(entry => ({ ...entry, id: entry.key, name: entry.key }));
    } finally {
      await bin.directory.close();
    }
  };
  const putBack = async () => {
    const [row] = await rows();
    const bin = await cache.openHomeTrash();
    assert.equal((await cache.putBack(bin, row.target)).kind, "restored");
    await bin.directory.close();
  };
  return { volume, files, trash, cache, throwAway, rows, putBack };
}

const CHANGES = {
  "put back": [async a => a.putBack(), "gone"],
  "put back, and another under its name": [async a => {
    await a.putBack();
    await rename(join(a.files, "Item"), join(a.files, "Kept"));
    await a.throwAway("another");
  }, "changed"],
  "replaced": [async a => {
    await writeFile(join(a.trash, "new"), "new");
    await rename(join(a.trash, "new"), join(a.trash, "Item"));
  }, "changed"],
  "its files folder exchanged": [async a => {
    await rename(a.trash, join(a.volume, "trash/old"));
    await mkdir(a.trash);
    await writeFile(join(a.trash, "Item"), "other");
  }, "changed"],
  "the Trash made a link": [async a => {
    await rename(join(a.volume, "trash"), join(a.volume, "elsewhere"));
    await symlink(join(a.volume, "elsewhere"), join(a.volume, "trash"));
  }, "noTrash"],
};
for (const [name, [change, answer]] of Object.entries(CHANGES)) {
  test(`between the question and the press, ${name}: nothing is removed`, { skip }, async t => {
    const a = await onDisk(t);
    await a.throwAway("old");
    const items = await a.cache.confirmTrash(await a.rows());
    await change(a);
    const result = await a.cache.removeTrashed(items, new AbortController().signal);
    assert.deepEqual([result.removed.length, answer === "gone" ? "gone" : result.left[0]?.reason], [0, answer]);
    assert.equal(result.gone.length, answer === "gone" ? 1 : 0);
  });
}

test("Kit empties a real Trash of the account, follows no link and keeps what arrived", { skip }, async t => {
  const stand = globalThis.__kitHost;
  const real = createRequire(import.meta.url)(addonPath());
  globalThis.__kitHost = { ...real, drawOwnSvg: stand.drawOwnSvg };
  t.after(() => { globalThis.__kitHost = stand; });
  const volume = await mkdtemp(join(process.env.FILES_TEST_ROOT ?? dir, "removal-"));
  t.after(() => rm(volume, { recursive: true, force: true }));
  const files = join(volume, "files");
  for (const path of ["files/Outside", "files/Old", "trash/files", "trash/info"]) {
    await mkdir(join(volume, path), { recursive: true });
  }
  await writeFile(join(files, "Outside/Keep.txt"), "keep");
  await symlink(join(files, "Outside"), join(files, "Old/way out"));
  await writeFile(join(files, "Note.txt"), "note");
  await symlink(join(files, "Outside"), join(files, "Link"));
  const trash = await open(join(volume, "trash"));
  t.after(() => trash.close());
  const from = await open(files);
  for (const name of ["Old", "Note.txt", "Link"]) {
    const moved = await kit.moveToTrash({ directory: from, name }, trash, { path: Buffer.from(name), deletedAt: new Date() });
    assert.equal(moved.kind, "trashed");
  }
  await from.close();
  const cache = new FolderCache(files);
  t.after(() => cache.close());
  const openTrash = cache.openHomeTrash.bind(cache);
  cache.openHomeTrash = () => openTrash(volume);
  cache.trashReader = {
    get: cache.get.bind(cache),
    preload: cache.preload.bind(cache),
    openHomeTrash: () => cache.openHomeTrash(),
    listTrash: cache.listTrash.bind(cache),
    putBack: cache.putBack.bind(cache),
    ...removalReader(cache),
  };
  const ui = await screen(t, cache, new FilesWindows(await database(t)));
  await until(() => ui.hasTrash());
  await ui.openTrash();
  await until(() => ui.table().rows.length === 3);
  await ui.select("Note.txt");
  await ui.listFocus();
  await question(ui, () => ui.key("Backspace", true, true));
  await act(() => ui.dialog().onConfirm());
  await until(() => ui.table().rows.length === 2);
  await question(ui, () => ui.toolbar().trashActions.onEmpty());
  await writeFile(join(volume, "trash/files/Arrival.txt"), "later");
  await act(() => ui.dialog().onConfirm());
  await until(() => ui.ids().join() === "Arrival.txt");
  assert.deepEqual(await readdir(join(volume, "trash/files")), ["Arrival.txt"]);
  assert.deepEqual(await readdir(join(volume, "trash/info")), []);
  assert.equal(await readFile(join(files, "Outside/Keep.txt"), "utf8"), "keep");
  assert.equal(ui.dialogs().length, 0);
});

// T3165. The menu bar's items and their keys.

const menus = ui => Object.fromEntries(ui.registry.snapshot().menus.map(menu => [menu.title,
  menu.items.filter(entry => entry.kind !== "separator").map(entry => [entry.title, entry.isEnabled])]));
const enabled = (ui, menu) => menus(ui)[menu].filter(([, isEnabled]) => isEnabled).map(([title]) => title);

test("the menu bar has every command, with its key under Command and under Control", async t => {
  const account = await home(t);
  await writeFile(join(account.files, "Keep.txt"), "keep");
  const cache = account.openCache();
  cache.edits = { prepareCreateFolder: async () => assert.fail, prepareRename: async () => assert.fail };
  const ui = await screen(t, cache, new FilesWindows(await database(t)), undefined, { isAppWindow: true });
  await until(() => ui.table().rows.length);
  await ui.inList();
  const published = ui.registry.snapshot().menus;
  assert.deepEqual(published.map(menu => menu.title), ["File", "Edit", "View", "Go"]);
  const listed = published.flatMap(menu => menu.items.filter(entry => entry.kind !== "separator")
    .map(entry => [menu.title, entry.title, entry.id]));
  const expected = [
    ["File", "New Window", "Mod+N"], ["File", "New Folder", "Shift+Mod+N"], ["File", "Open", "Mod+O"], ["File", "Rename", "Enter"],
    ["File", "Move to Trash", "Mod+Backspace"], ["File", "Put Back", "Mod+Backspace"],
    ["File", "Delete Immediately…", "Alt+Mod+Backspace"], ["File", "Empty Trash…", "Shift+Mod+Backspace"],
    ["File", "Eject", "Mod+E"], ["File", "Close Window", "Mod+W"],
    ["Edit", "Undo", "Mod+Z"], ["Edit", "Cut", "Mod+X"], ["Edit", "Copy", "Mod+C"], ["Edit", "Paste", "Mod+V"],
    ["Edit", "Select All", "Mod+A"], ["Edit", "Find", "Mod+F"],
    ["View", "as Icons", "Mod+1"], ["View", "as List", "Mod+2"], ["View", "as Columns", "Mod+3"],
    ["View", "Hide Sidebar", { mac: "Ctrl+Mod+S", other: "Alt+Mod+S" }],
    ["Go", "Back", "Mod+["], ["Go", "Forward", "Mod+]"], ["Go", "Enclosing Folder", "Mod+Up"], ["Go", "Files", "Shift+Mod+H"],
  ];
  assert.deepEqual(listed.map(([menu, title]) => [menu, title]), expected.map(([menu, title]) => [menu, title]));
  for (const [index, [, title, id]] of listed.entries()) {
    for (const platform of ["mac", "other"]) {
      const key = expected[index][2];
      assert.equal(BROWSER_KEYMAP.shortcut(id, platform), key[platform] ?? key, `${title} (${platform})`);
    }
  }
  // With nothing selected, in the top folder, with no disk and no history.
  assert.deepEqual(enabled(ui, "File"), ["New Folder", "Close Window"]);
  assert.deepEqual(enabled(ui, "Edit"), ["Select All", "Find"]);
  assert.deepEqual(enabled(ui, "View"), ["as Icons", "as List", "as Columns", "Hide Sidebar"]);
  assert.deepEqual(enabled(ui, "Go"), []);
  await ui.select("Keep.txt");
  await ui.inList();
  assert.ok(enabled(ui, "File").includes("Rename"));

  await ui.openTrash();
  await until(() => ui.table().rows.some(row => row.id === "Report.pdf"));
  await ui.settle();
  await ui.inList();
  assert.deepEqual(enabled(ui, "File"), ["Empty Trash…", "Close Window"]);
  assert.deepEqual(enabled(ui, "Edit"), ["Select All", "Find"]);
  assert.deepEqual(enabled(ui, "View"), ["Hide Sidebar"]);
  assert.deepEqual(enabled(ui, "Go"), ["Back", "Files"]);
  await ui.select("Report.pdf");
  assert.deepEqual(enabled(ui, "File"), ["Put Back", "Delete Immediately…", "Empty Trash…", "Close Window"]);
  await ui.select("Notes.txt");
  assert.deepEqual(enabled(ui, "File"), ["Delete Immediately…", "Empty Trash…", "Close Window"]);
});

for (const isCommandLogo of [true, false]) {
  test(`view, sidebar and place keys work from everywhere, with ${isCommandLogo ? "Command" : "Control"} chosen`, async t => {
    const host = globalThis.__kitHost;
    const before = host.isCommandLogo;
    host.isCommandLogo = () => isCommandLogo;
    t.after(() => { host.isCommandLogo = before; });
    const account = await home(t);
    const windows = new FilesWindows(await database(t));
    const ui = await screen(t, account.openCache(), windows, undefined, { isAppWindow: true });
    await until(() => ui.table().rows.length);
    const press = async (key, { alt = false, shift = false } = {}) => {
      let ran;
      const isControl = ui.registry.platform === "other" || key === "s" && !alt;
      await act(() => { ran = ui.registry.key({ key, cmd: true, ctrl: isControl, alt, shift }); });
      return ran;
    };
    const view = () => ui.toolbar().actions.view;
    const checked = () => ui.registry.snapshot().menus.find(menu => menu.title === "View").items
      .filter(entry => entry.isChecked).map(entry => entry.title);
    assert.equal(await press("1"), true);
    assert.equal(view(), "icons");
    assert.deepEqual(checked(), ["as Icons"]);
    assert.equal(await press("3"), true);
    assert.equal(view(), "columns");
    assert.equal(await press("2"), true);
    assert.equal(view(), "list");
    assert.deepEqual(checked(), ["as List"]);

    // Control-Command-S with Command (Command-Option-S is the screen reader's), Control-Alt-S with Control.
    const sidebar = () => ui.registry.platform === "mac" ? press("s") : press("s", { alt: true });
    assert.equal(await sidebar(), true);
    assert.equal(ui.toolbar().actions.isSidebarVisible, false);
    assert.equal(menus(ui).View.at(-1)[0], "Show Sidebar");
    assert.equal(await sidebar(), true);
    assert.equal(ui.toolbar().actions.isSidebarVisible, true);

    assert.equal(await press("h", { shift: true }), false, "already there");
    await act(() => ui.sidebar().onSelect("Documents"));
    assert.equal(await press("h", { shift: true }), true);
    assert.equal(ui.browser.get().path, "");
    // Eject has no disk to act on.
    assert.equal(await press("e"), false);
  });
}

test("Mod+Backspace puts back in Trash and moves in a folder, and a double or held press never does the other", async t => {
  const { account, ui } = await movingScreen(t, ["One.txt"]);
  await ui.select("One.txt");
  const moves = account.fs.moveToTrash.mock.callCount();
  // Just gone into Trash.
  assert.equal(await ui.key("Backspace", true), false);
  await ui.settle();
  assert.equal(await ui.key("Backspace", true, false, false, true), false, "held");
  assert.equal(account.fs.putBack.mock.callCount(), 0);
  assert.equal(await ui.key("Backspace", true), true);
  await until(() => ui.browser.get().path === "" && ui.table().rows.some(row => row.name === "One.txt")
    && ui.table().selected.includes("One.txt"));
  // Just out of Trash, with what came back selected: the second press of a double press.
  assert.equal(await ui.key("Backspace", true), false);
  assert.equal(await ui.key("Delete"), false);
  assert.equal(account.fs.moveToTrash.mock.callCount(), moves);
  await ui.settle();
  assert.equal(await ui.key("Backspace", true, false, false, true), false, "held");
  assert.equal(await ui.key("Delete", false, false, false, true), false, "held");
  assert.equal(account.fs.moveToTrash.mock.callCount(), moves);
  assert.equal(await ui.key("Backspace", true), true);
  await until(() => account.fs.moveToTrash.mock.callCount() === moves + 1);
});

test("Empty Trash by its key asks and removes nothing, and the list's keys need the list", async t => {
  const account = await home(t);
  const ui = await trashScreen(t, account);
  await ui.settle();
  await ui.select("Report.pdf");
  const presses = [["Backspace", true, false, false], ["Backspace", true, true, false], ["Backspace", true, false, true]];
  // Without the list's keyboard, none of them.
  for (const [key, mod, alt, shift] of presses) {
    assert.equal(await ui.unfocused(key, mod, alt, shift), false, String([alt, shift]));
    assert.equal(await ui.key(key, mod, alt, shift, true), false, "held");
  }
  assert.equal(account.fs.putBack.mock.callCount(), 0);
  assert.equal(ui.dialogs().length, 0);
  await ui.listFocus();
  assert.equal(await ui.key("Backspace", true, false, true), true);
  await until(() => ui.dialogs().length === 1);
  assert.match(said(ui), /Empty Trash/);
  // The question takes every key of the window.
  for (const [key, mod, alt, shift] of presses) {
    assert.equal(await ui.key(key, mod, alt, shift), false);
  }
  assert.equal(account.fs.removeFromTrash.mock.callCount(), 0);
  assert.equal((await readdir(account.trash)).length, 4);
});

// T3185. Paste needs the folder that is shown, not a place in its list.

async function pasteScreen(t, view) {
  const account = await home(t);
  await mkdir(join(account.files, "Documents", "Inner"), { recursive: true });
  await writeFile(join(account.files, "Keep.txt"), "keep");
  const cache = account.openCache();
  const pasted = [];
  cache.clipboard = {
    home: account.files,
    paste: async (names, target) => { pasted.push([names, target]); return { kind: "queued", ids: [] }; },
  };
  cache.edits = { prepareCreateFolder: async () => assert.fail, prepareRename: async () => assert.fail };
  const more = [fake(useSystemClipboard, () => ({
    hasFiles: true,
    copy: async () => true,
    read: async () => ({ files: [join(account.files, "Keep.txt")], text: undefined }),
  }))];
  const ui = await screen(t, cache, new FilesWindows(await database(t)), undefined, { more, isAppWindow: true });
  await until(() => ui.table().rows.some(row => row.name === "Keep.txt"));
  const isOn = () => ui.registry.snapshot().menus.find(menu => menu.title === "Edit").items
    .find(entry => entry.id === "edit.paste").isEnabled;
  // The keyboard goes into one of the window's panes, as a click there takes it.
  const enter = name => act(() => ui.scope(name).find(node => typeof node.type === "string" && node.props.onFocusWithin)
    .props.onFocusWithin(true));
  // A key with the logo or Control held, without moving the keyboard.
  const chord = async (key, shift = false) => {
    let ran;
    await act(async () => {
      ran = ui.registry.key({ key, cmd: true, ctrl: ui.registry.platform === "other", alt: false, shift });
    });
    return ran;
  };
  const press = () => chord("v");
  if (view) {
    await chord(view);
    await until(() => ui.toolbar().actions.view === "columns");
  }
  return { ui, account, pasted, isOn, enter, press, chord };
}

test("Paste goes into the folder shown, wherever the keyboard is but in a field", async t => {
  const { ui, pasted, isOn, enter, press } = await pasteScreen(t);
  // Nothing in the window has had the keyboard yet.
  await until(() => isOn());
  assert.equal(await press(), true);
  await until(() => pasted.length === 1);
  await enter("sidebar");
  await act(() => ui.sidebar().onSelect("Documents"));
  await until(() => ui.browser.get().path === "Documents" && isOn());
  assert.equal(await press(), true);
  await until(() => pasted.length === 2);
  assert.deepEqual(pasted.map(([, target]) => target), ["", "Documents"]);
  await enter("table");
  assert.equal(isOn(), true);
  assert.equal(await press(), true);
  await until(() => pasted.length === 3);
  // A field with the keyboard keeps the key for its own text.
  const edited = [];
  await act(() => ui.registry.setField({ can: ["paste"], edit: edit => edited.push(edit) }));
  assert.equal(await press(), true);
  assert.deepEqual(edited, ["paste"]);
  assert.equal(pasted.length, 3);
});

test("Paste is off behind an open menu and a question", async t => {
  const { ui, pasted, isOn, enter, press, chord } = await pasteScreen(t);
  await until(() => isOn());
  await enter("sidebar");
  const menuOf = end => ui.menus().find(menu => menu.props.testID.endsWith(end)).props;
  for (const end of ["-sidebar-folder-menu", "-context"]) {
    await act(() => menuOf(end).onOpenChange(true));
    await until(() => !isOn());
    assert.equal(await press(), false, end);
    await act(() => menuOf(end).onOpenChange(false));
    await until(() => isOn());
  }
  assert.equal(await chord("n", true), true);
  assert.equal(ui.dialogs().length, 1);
  assert.equal(isOn(), false);
  assert.equal(await press(), false);
  assert.equal(pasted.length, 0);
});

test("in Columns, Paste is the shown folder's from its column and the sidebar, and off from another column", async t => {
  const { ui, pasted, isOn, enter, press } = await pasteScreen(t, "3");
  await enter("sidebar");
  await act(() => ui.sidebar().onSelect("Documents"));
  await until(() => ui.browser.get().path === "Documents" && isOn());
  const column = async (end, isWithin) => {
    const pane = ui.panes().find(node => node.props.testID === `files-columns-${end}-pane`);
    await act(() => pane.props.onFocusWithin(isWithin));
  };
  await column(1, true);
  assert.equal(isOn(), true);
  await column(1, false);
  await column(0, true);
  assert.equal(isOn(), false);
  assert.equal(await press(), false);
  await column(0, false);
  await enter("sidebar");
  assert.equal(isOn(), true);
  assert.equal(await press(), true);
  await until(() => pasted.length === 1);
  assert.equal(pasted[0][1], "Documents");
});

test("Select All after the sidebar selects the folder shown and takes the keyboard there", async t => {
  const focused = t.mock.method(native, "focusFirst", async () => true);
  const { ui, isOn, enter, chord } = await pasteScreen(t);
  await until(() => isOn());
  const item = () => ui.registry.snapshot().menus.find(menu => menu.title === "Edit").items
    .find(entry => entry.id === "edit.selectAll");
  await enter("sidebar");
  await until(() => item().isEnabled);
  focused.mock.resetCalls();
  assert.equal(await chord("a"), true);
  assert.deepEqual(ui.table().selected, ui.table().rows.map(row => row.name));
  assert.equal(focused.mock.callCount(), 1);
  assert.equal(focused.mock.calls[0].arguments[0].id, "files-table-pane");
  // A field with the keyboard keeps the key for its own text.
  const edited = [];
  await act(() => ui.registry.setField({ can: ["selectAll"], edit: edit => edited.push(edit) }));
  assert.equal(await chord("a"), true);
  assert.deepEqual(edited, ["selectAll"]);
  await act(() => ui.registry.setField(undefined));
  await enter("sidebar");
  const menu = ui.menus().find(node => node.props.testID.endsWith("-context")).props;
  await act(() => menu.onOpenChange(true));
  await until(() => !item().isEnabled);
  assert.equal(await chord("a"), false);
  await act(() => menu.onOpenChange(false));
  assert.equal(await chord("n", true), true);
  assert.equal(item().isEnabled, false);
  assert.equal(await chord("a"), false);
  await act(() => ui.dialog().onCancel());
  // Nothing to select.
  await enter("sidebar");
  await act(() => ui.sidebar().onSelect("Documents"));
  await act(() => ui.sidebar().onSelect("Documents"));
  await until(() => ui.browser.get().path === "Documents" && ui.table().rows.length === 1);
});

test("an Open or Save dialog has no key or menu item of the browser's", () => {
  const added = [...BROWSER_KEYMAP.commands.keys()].filter(id => !FILES_KEYMAP.commands.has(id));
  assert.deepEqual(added, ["edit.cut", "view.toggleSidebar", "go.files", "file.putBack", "file.emptyTrash", "file.eject",
    "view.asIcons", "view.asList", "view.asColumns"]);
  assert.deepEqual(FILES_MENUS.map(menu => menu.items.map(entry => entry.role)), [["close"]]);
});

// Several items of Trash at once (T3182). The selection itself is the library's Table: here is what
// Files does with it.
const THREE = ["Report.pdf", "Report 2.pdf", "Photos"];
const back = async account => (await Promise.all(["Documents", "Downloads"].map(async folder =>
  (await readdir(join(account.files, folder))).map(name => `${folder}/${name}`)))).flat().sort();
const calls = account => account.fs.putBack.mock.calls.map(call => String(call.arguments[1]));
const reported = async ui => {
  await until(() => ui.dialogs().length === 1 && String(ui.dialog().title) === "Trash");
  return String(ui.dialog().description);
};

test("Put Back sends each selected item to its own folder and leaves the others", async t => {
  const account = await home(t);
  const ui = await trashScreen(t, account);
  await ui.select("Report.pdf", "Report 2.pdf");
  assert.deepEqual(ui.table().selected, ["Report.pdf", "Report 2.pdf"]);
  assert.equal(ui.table().selectionMode ?? "multiple", "multiple");
  await ui.settle();
  await ui.listFocus();
  assert.equal(await ui.key("Backspace", true), true);
  await until(() => ui.ids().join() === "Photos,Notes.txt");
  assert.deepEqual(await back(account), ["Documents/Report.pdf", "Downloads/Report.pdf"]);
  assert.deepEqual(calls(account), ["Report.pdf", "Report 2.pdf"]);
  // Two places: the window stays, with nothing left that has gone.
  assert.equal(ui.browser.get().path, "/trash");
  assert.deepEqual(ui.browser.get().selected, []);
  assert.equal(ui.dialogs().length, 0);
});

test("items that all go to one folder are shown there, selected", async t => {
  const account = await home(t);
  account.records.set("Report 2.pdf", at("Documents/Second.pdf"));
  const ui = await trashScreen(t, account);
  await ui.select("Report.pdf", "Report 2.pdf");
  await ui.putBack();
  await until(() => ui.browser.get().path === "Documents");
  assert.deepEqual([...ui.browser.get().selected].sort(), ["Report.pdf", "Second.pdf"]);
});

test("Put Back is off while any selected item has no original folder, by every route", async t => {
  const account = await home(t);
  const ui = await trashScreen(t, account);
  await ui.select("Report.pdf", "Notes.txt");
  await ui.settle();
  await ui.listFocus();
  assert.equal(await ui.key("Backspace", true), false);
  assert.equal(ui.toolbar().trashActions.onPutBack, undefined);
  assert.equal(ui.menu().entries(["Report.pdf", "Notes.txt"])[0].isDisabled, true);
  await act(() => ui.menu().onAction("putBack", ["Report.pdf", "Notes.txt"]));
  assert.ok(ui.texts().includes("1 has an unknown original folder"));
  assert.equal(account.fs.putBack.mock.callCount(), 0);
  assert.deepEqual(await held(account), ["Notes.txt", "Photos", "Report 2.pdf", "Report.pdf"]);
});

test("the row menu of an item outside the selection acts on that item alone", async t => {
  const account = await home(t);
  const ui = await trashScreen(t, account);
  await ui.select("Report.pdf", "Report 2.pdf");
  // What the library gives for a press on a row that is not selected.
  await question(ui, () => ui.menu().onAction("delete", ["Notes.txt"]));
  assert.ok(said(ui).includes("“Notes.txt” will be permanently deleted."));
  await act(() => ui.dialog().onConfirm());
  await until(() => !ui.ids().includes("Notes.txt"));
  assert.deepEqual(removals(account), ["Notes.txt"]);
  assert.deepEqual(ui.browser.get().selected, ["Report.pdf", "Report 2.pdf"]);
  await act(() => ui.menu().onAction("putBack", ["Photos"]));
  await until(() => ui.browser.get().path === "");
  assert.deepEqual(calls(account), ["Photos"]);
});

test("one whose folder is gone stays, is named and stays selected, and the others go back", async t => {
  const account = await home(t);
  await rm(join(account.files, "Documents"), { recursive: true });
  const ui = await trashScreen(t, account);
  await ui.select(...THREE);
  await ui.putBack();
  assert.equal(await reported(ui), "Put back 2 of 3 items. Files didn’t put back “Report.pdf” (Documents). "
    + "Files can’t put this item back because its original folder is gone or has been replaced.");
  await until(() => ui.ids().join() === "Report.pdf,Notes.txt");
  assert.deepEqual(ui.browser.get().selected, ["Report.pdf"]);
  assert.equal(await readFile(join(account.trash, "Report.pdf"), "utf8"), "draft");
});

test("taken names are asked about after the rest, and Cancel leaves them in Trash", async t => {
  const account = await home(t);
  await writeFile(join(account.files, "Documents/Report.pdf"), "occupant");
  const ui = await trashScreen(t, account);
  await ui.select(...THREE);
  await ui.putBack();
  await until(() => ui.dialogs().length === 1 && String(ui.dialog().title) === "Keep Both Files?");
  // The outermost place first.
  assert.deepEqual(calls(account), ["Photos", "Report.pdf", "Report 2.pdf"]);
  await act(() => ui.dialog().onCancel());
  assert.equal(ui.dialogs().length, 0);
  assert.equal(ui.browser.get().path, "/trash");
  await until(() => ui.ids().join() === "Report.pdf,Notes.txt");
  assert.deepEqual(ui.browser.get().selected, ["Report.pdf"]);
  assert.equal(await readFile(join(account.files, "Documents/Report.pdf"), "utf8"), "occupant");
  assert.equal(await readFile(join(account.trash, "Report.pdf"), "utf8"), "draft");
});

test("two taken names are asked about one at a time, and Keep Both keeps each", async t => {
  const account = await home(t);
  await writeFile(join(account.files, "Documents/Report.pdf"), "first");
  await writeFile(join(account.files, "Downloads/Report.pdf"), "second");
  const ui = await trashScreen(t, account);
  await ui.select("Report.pdf", "Report 2.pdf");
  await ui.putBack();
  await until(() => ui.dialogs().length === 1 && String(ui.dialog().description).includes("Documents"));
  await act(() => ui.dialog().onConfirm());
  await until(() => ui.dialogs().length === 1 && String(ui.dialog().description).includes("Downloads"));
  assert.ok(String(ui.dialog().description).includes("Report 2.pdf"));
  await act(() => ui.dialog().onConfirm());
  await until(() => ui.ids().join() === "Photos,Notes.txt");
  assert.deepEqual(await back(account), ["Documents/Report 2.pdf", "Documents/Report.pdf",
    "Downloads/Report 2.pdf", "Downloads/Report.pdf"]);
  assert.equal(ui.dialogs().length, 0);
  assert.deepEqual(ui.browser.get().selected, []);
});

test("a lost reply stops Put Back: nothing after it is sent, and nothing is said to be in Trash", async t => {
  const account = await home(t);
  const real = account.fs.putBack;
  account.fs.putBack = t.mock.fn((...args) => {
    if (String(args[1]) === "Report.pdf") throw new Error("lost");
    return real(...args);
  });
  const ui = await trashScreen(t, account);
  await ui.select(...THREE);
  await ui.putBack();
  assert.equal(await reported(ui), "Put back 1 of 3 items. Files couldn’t confirm whether “Report.pdf” "
    + "(Documents) was put back. Not tried: “Report.pdf” (Downloads).");
  assert.deepEqual(calls(account), ["Photos", "Report.pdf"]);
  assert.deepEqual(await held(account), ["Notes.txt", "Report 2.pdf", "Report.pdf"]);
});

test("several that cannot go back for one reason are named, with what is left unnamed counted", async t => {
  const account = await home(t);
  for (const name of ["Notes.txt", "Extra.txt"]) account.records.set(name, at(`Gone/${name}`));
  account.records.set("Photos", at("Gone/Photos"));
  await writeFile(join(account.trash, "Extra.txt"), "extra");
  await rm(join(account.files, "Documents"), { recursive: true });
  await rm(join(account.files, "Downloads"), { recursive: true });
  const ui = await trashScreen(t, account);
  await ui.select(...ui.ids());
  await ui.putBack();
  const text = await reported(ui);
  assert.match(text, /^Nothing was put back\. Files didn’t put back .*, (and )?2 more items\. /);
  assert.ok(text.endsWith("Their original folders are gone or have been replaced."), text);
  assert.equal((await held(account)).length, 5);
});

test("a second press while items go back sends nothing more", async t => {
  const account = await home(t);
  const real = account.fs.putBack;
  const waiting = [];
  account.fs.putBack = t.mock.fn(async (...args) => {
    await new Promise(resolve => waiting.push(resolve));
    return real(...args);
  });
  const ui = await trashScreen(t, account);
  await ui.select("Report.pdf", "Report 2.pdf");
  const press = ui.toolbar().trashActions.onPutBack;
  await act(() => { press(); press(); });
  await until(() => waiting.length === 1);
  await act(() => press());
  assert.equal(ui.toolbar().trashActions.onPutBack, undefined);
  assert.equal(ui.toolbar().trashActions.onEmpty, undefined);
  await act(() => waiting[0]());
  await until(() => waiting.length === 2);
  await act(() => waiting[1]());
  await until(() => ui.ids().join() === "Photos,Notes.txt");
  assert.equal(account.fs.putBack.mock.callCount(), 2);
});

test("leaving Trash while items go back stops before the next, and says so", async t => {
  const account = await home(t);
  const real = account.fs.putBack;
  let release;
  account.fs.putBack = t.mock.fn(async (...args) => {
    await new Promise(resolve => { release = resolve; });
    return real(...args);
  });
  const ui = await trashScreen(t, account);
  await ui.select(...THREE);
  await ui.putBack();
  await until(() => release);
  await act(() => ui.sidebar().onSelect("/"));
  await act(() => release());
  assert.equal(await reported(ui), "Put back 1 of 3 items. Not tried: “Report.pdf” (Documents) and “Report.pdf” (Downloads). "
    + "You left the folder before it finished.");
  assert.equal(account.fs.putBack.mock.callCount(), 1);
  assert.deepEqual(await held(account), ["Notes.txt", "Report 2.pdf", "Report.pdf"]);
});

test("Select All takes every item shown, from the list and from the sidebar", async t => {
  const account = await home(t);
  const ui = await trashScreen(t, account);
  await ui.settle();
  await ui.inList();
  assert.equal(await ui.key("a", true), true);
  assert.deepEqual(ui.browser.get().selected, ui.ids());
  await ui.select();
  assert.equal(await ui.unfocused("a", true, false, false), true);
  assert.deepEqual(ui.browser.get().selected, ui.ids());
});

const chosenQuestion = async (ui, ...keys) => {
  await ui.select(...keys);
  await ui.listFocus();
  await question(ui, () => ui.key("Backspace", true, true));
};

test("Delete Immediately asks once with the number, Cancel keeps all, and only those go", async t => {
  const account = await home(t);
  const ui = await trashScreen(t, account);
  await chosenQuestion(ui, ...THREE);
  assert.equal(said(ui), "Delete Immediately? | 3 items will be permanently deleted, including everything in each "
    + "folder when deletion starts. You can’t undo this.");
  await act(() => ui.dialog().onCancel());
  assert.equal(account.fs.removeFromTrash.mock.callCount(), 0);
  assert.deepEqual(ui.table().selected, THREE);

  await question(ui, () => ui.menu().onAction("delete", ["Report.pdf", "Report 2.pdf"]));
  assert.equal(said(ui), "Delete Immediately? | 2 items will be permanently deleted. You can’t undo this.");
  // A second press while it asks.
  await act(() => ui.menu().onAction("delete", ["Photos"]));
  await writeFile(join(account.trash, "Arrival.txt"), "came while asked");
  await act(() => ui.dialog().onConfirm());
  await until(() => ui.ids().join() === "Photos,Arrival.txt,Notes.txt");
  assert.deepEqual(removals(account), ["Report.pdf", "Report 2.pdf"]);
  assert.deepEqual(await held(account), ["Arrival.txt", "Notes.txt", "Photos"]);
  assert.deepEqual(ui.browser.get().selected, ["Photos"]);
  assert.equal(ui.dialogs().length, 0);
});

test("of several, one replaced after the question stays and is named", async t => {
  const account = await home(t);
  const ui = await trashScreen(t, account);
  await chosenQuestion(ui, "Report.pdf", "Report 2.pdf");
  account.identities.set("Report.pdf", identified(Buffer.of(9)));
  await act(() => ui.dialog().onConfirm());
  await until(() => ui.dialogs().length === 1 && String(ui.dialog().title) === "Couldn’t Delete");
  assert.equal(String(ui.dialog().description), "Files didn’t delete “Report.pdf”. Original folder: Documents. "
    + "The item in Trash has changed. Check Trash and try again.");
  assert.deepEqual(await held(account), ["Notes.txt", "Photos", "Report.pdf"]);
});

test("of several, what failed or had left is named, and what is left stays selected", async t => {
  const account = await home(t);
  removing(t, account, (name, _, real) => name === "Report 2.pdf" ? real()
    : name === "Notes.txt" ? { kind: "missing" } : denied);
  const ui = await trashScreen(t, account);
  await chosenQuestion(ui, "Report.pdf", "Report 2.pdf", "Photos", "Notes.txt");
  await act(() => ui.dialog().onConfirm());
  await until(() => ui.dialogs().length === 1 && String(ui.dialog().title) === "Couldn’t Delete");
  assert.equal(String(ui.dialog().description), "Files didn’t delete “Report.pdf” (Documents) and “Photos”. "
    + `${PERMISSION} No longer in Trash: “Notes.txt”.`);
  await until(() => !ui.ids().includes("Report 2.pdf"));
  assert.deepEqual(ui.browser.get().selected, ["Report.pdf", "Photos"]);
});

test("of several, one partly deleted is named and not said to be whole", async t => {
  const account = await home(t);
  removing(t, account, () => halfway);
  const ui = await trashScreen(t, account);
  await chosenQuestion(ui, "Report.pdf", "Photos");
  await act(() => ui.dialog().onConfirm());
  await until(() => ui.dialogs().length === 1 && String(ui.dialog().title) === "Couldn’t Delete");
  assert.equal(String(ui.dialog().description), "Files couldn’t finish deleting “Report.pdf” (Documents) and “Photos”. "
    + "Some items may be gone or missing contents. Check Trash.");
});

test("a selected item that was replaced leaves the selection, and the others stay in it", async t => {
  const account = await home(t);
  const ui = await trashScreen(t, account);
  await ui.select("Report.pdf", "Report 2.pdf");
  const other = Buffer.of(7);
  account.identities.set("Report.pdf", identified(other));
  account.records.set("Report.pdf", { ...at("Downloads/Salary.pdf"), item: other });
  await writeFile(join(account.trash, "tick"), "");
  await until(() => ui.ids().includes("tick"));
  assert.deepEqual(ui.table().selected, ["Report 2.pdf"]);
  assert.deepEqual(ui.browser.get().selected, ["Report 2.pdf"]);
});

test("leaving Trash while the last move runs says nothing once all have gone back", async t => {
  const account = await home(t);
  const real = account.fs.putBack;
  let release, calls = 0;
  account.fs.putBack = t.mock.fn(async (...args) => {
    const result = await real(...args);
    if (++calls === 2) await new Promise(resolve => { release = resolve; });
    return result;
  });
  const ui = await trashScreen(t, account);
  await ui.select("Report.pdf", "Report 2.pdf");
  await ui.putBack();
  await until(() => release);
  await act(() => ui.sidebar().onSelect("/"));
  await act(() => release());
  await act(() => new Promise(resolve => setTimeout(resolve, 100)));
  assert.equal(ui.dialogs().length, 0);
  assert.equal(ui.browser.get().path, "");
  assert.deepEqual(await back(account), ["Documents/Report.pdf", "Downloads/Report.pdf"]);
});

for (const [name, keys, text] of [
  ["one", ["Report.pdf"], "Files couldn’t make the change. Check the folder and try again."],
  ["two", ["Report.pdf", "Report 2.pdf"], "Put back 1 of 2 items. Files didn’t put back “Report.pdf” (Documents). "
    + "Files couldn’t make the change. Check the folder and try again."],
]) {
  test(`a folder's reader that throws at a taken name ends the run of ${name}, and Put Back works again`, async t => {
    const account = await home(t);
    const occupant = join(account.files, "Documents/Report.pdf");
    await writeFile(occupant, "occupant");
    const cache = account.openCache();
    const get = cache.trashReader.get;
    let isBroken = true;
    cache.trashReader.get = path => {
      if (isBroken) throw new Error("unreadable");
      return get(path);
    };
    const ui = await trashScreen(t, account, cache);
    await ui.select(...keys);
    await ui.putBack();
    assert.equal(await reported(ui), text);
    await act(() => ui.dialog().onConfirm());
    assert.equal(await readFile(occupant, "utf8"), "occupant");
    isBroken = false;
    await rm(occupant);
    await until(() => ui.ids().join() === (keys.length === 1
      ? "Report.pdf,Report 2.pdf,Photos,Notes.txt" : "Report.pdf,Photos,Notes.txt"));
    await ui.select("Report.pdf");
    await ui.putBack();
    await until(() => ui.browser.get().path === "Documents");
    assert.equal(await readFile(occupant, "utf8"), "draft");
  });
}

test("a folder that cannot be loaded at a taken name still asks, and says nothing is in doubt", async t => {
  const account = await home(t);
  await writeFile(join(account.files, "Documents/Report.pdf"), "occupant");
  const cache = account.openCache();
  cache.trashReader.preload = async () => { throw new Error("unreadable"); };
  const ui = await trashScreen(t, account, cache);
  await ui.select("Report.pdf");
  await ui.putBack();
  await until(() => ui.dialogs().length === 1);
  assert.equal(String(ui.dialog().title), "Keep Both Files?");
});

test("the subtitle in Trash counts what is selected, as a folder's does", async t => {
  const account = await home(t);
  const ui = await trashScreen(t, account);
  assert.equal(String(ui.toolbar().subtitle), "4 items");
  await ui.select("Report.pdf");
  assert.equal(String(ui.toolbar().subtitle), "1 item selected");
  await ui.select("Report.pdf", "Photos");
  assert.equal(String(ui.toolbar().subtitle), "2 items selected");
});

// A menu left open while another program takes an item out of Trash and another arrives under its name.
async function replacedUnderMenu(t, ...keys) {
  const account = await home(t);
  const ui = await trashScreen(t, account);
  await ui.select(...keys);
  await act(() => ui.menu().onOpenChange(true));
  const other = Buffer.of(7);
  account.identities.set("Report.pdf", identified(other));
  account.records.set("Report.pdf", { ...at("Downloads/Salary.pdf"), item: other });
  await writeFile(join(account.trash, "tick"), "");
  await until(() => ui.ids().includes("tick"));
  return { account, ui };
}

for (const keys of [["Report.pdf"], ["Report.pdf", "Report 2.pdf"]]) {
  test(`an open menu for ${keys.length} deletes nothing that took a name after it opened`, async t => {
    const { account, ui } = await replacedUnderMenu(t, ...keys);
    await act(() => ui.menu().onAction("delete", keys));
    if (keys.length === 1) {
      await act(() => new Promise(resolve => setTimeout(resolve, 50)));
      assert.equal(ui.dialogs().length, 0);
    } else {
      await until(() => ui.dialogs().length === 1);
      assert.ok(said(ui).includes("“Report.pdf” will be permanently deleted."), said(ui));
      await act(() => ui.dialog().onConfirm());
      await until(() => !ui.ids().includes("Report 2.pdf"));
    }
    assert.deepEqual(removals(account), keys.slice(1));
  });

  test(`an open menu for ${keys.length} puts back nothing that took a name after it opened`, async t => {
    const { account, ui } = await replacedUnderMenu(t, ...keys);
    await act(() => ui.menu().onAction("putBack", keys));
    await act(() => new Promise(resolve => setTimeout(resolve, 100)));
    assert.deepEqual(calls(account), keys.slice(1));
  });
}

test("leaving Trash while Keep Both is confirmed ends the run, and Put Back works again", async t => {
  const account = await home(t);
  const documents = join(account.files, "Documents");
  await writeFile(join(documents, "Report.pdf"), "occupant");
  const cache = account.openCache();
  const preload = cache.trashReader.preload;
  let reads = 0, release;
  cache.trashReader.preload = async path => {
    if (++reads === 2) await new Promise(resolve => { release = resolve; });
    return preload(path);
  };
  const ui = await trashScreen(t, account, cache);
  await ui.select("Report.pdf");
  await ui.putBack();
  await until(() => ui.dialogs().length === 1);
  await writeFile(join(documents, "Report 2.pdf"), "later");
  await act(() => ui.dialog().onConfirm());
  await until(() => release);
  await act(() => ui.sidebar().onSelect("/"));
  await act(() => release());
  await act(() => new Promise(resolve => setTimeout(resolve, 100)));
  assert.equal(ui.dialogs().length, 0);
  await ui.openTrash();
  await until(() => ui.table().rows.length === 4);
  await ui.select("Report 2.pdf");
  await ui.putBack();
  await until(() => ui.browser.get().path === "Downloads");
});

test("the window sent elsewhere while Keep Both is open says what went back, as for leaving halfway", async t => {
  const account = await home(t);
  await writeFile(join(account.files, "Documents/Report.pdf"), "occupant");
  const ui = await trashScreen(t, account);
  await ui.select("Report.pdf", "Report 2.pdf");
  await ui.putBack();
  await until(() => ui.dialogs().length === 1 && String(ui.dialog().title) === "Keep Both Files?");
  await act(() => ui.browser.update({ path: "", selected: [] }));
  assert.equal(await reported(ui), "Put back 1 of 2 items. Not tried: “Report.pdf” (Documents). "
    + "You left the folder before it finished.");
});

test("a report gives a reason only for what was tried, and names apart what was not", async t => {
  const account = await home(t);
  await rm(join(account.files, "Documents"), { recursive: true });
  const real = account.fs.putBack;
  account.fs.putBack = t.mock.fn((...args) => {
    if (String(args[1]) === "Report 2.pdf") throw new Error("lost");
    return real(...args);
  });
  account.records.set("Photos", { ...at("Downloads/Photos"), deletedAt: "2026-12-27T10:00:00" });
  const ui = await trashScreen(t, account);
  await ui.select(...THREE);
  await ui.putBack();
  assert.equal(await reported(ui), "Files couldn’t confirm whether “Report.pdf” (Downloads) was put back. "
    + "Files didn’t put back “Report.pdf” (Documents). Files can’t put this item back because its original folder "
    + "is gone or has been replaced. Not tried: “Photos”.");
});

test("Cancel at a taken name after a failure leaves a report that adds up", async t => {
  const account = await home(t);
  await writeFile(join(account.files, "Documents/Report.pdf"), "occupant");
  await rm(join(account.files, "Downloads"), { recursive: true });
  const ui = await trashScreen(t, account);
  await ui.select(...THREE);
  await ui.putBack();
  await until(() => ui.dialogs().length === 1 && String(ui.dialog().title) === "Keep Both Files?");
  // Two of one shown name: the question says which.
  assert.ok(String(ui.dialog().description).endsWith("Original folder: Documents."), ui.dialog().description);
  await act(() => ui.dialog().onCancel());
  assert.equal(await reported(ui), "Put back 1 of 3 items. Files didn’t put back “Report.pdf” (Downloads). "
    + "Files can’t put this item back because its original folder is gone or has been replaced. "
    + "Not tried: “Report.pdf” (Documents).");
});

test("a delete report tells two items of one name apart", async t => {
  const account = await home(t);
  removing(t, account, () => denied);
  const ui = await trashScreen(t, account);
  await chosenQuestion(ui, "Report.pdf", "Report 2.pdf");
  await act(() => ui.dialog().onConfirm());
  await until(() => ui.dialogs().length === 1 && String(ui.dialog().title) === "Couldn’t Delete");
  assert.equal(String(ui.dialog().description),
    `Files didn’t delete “Report.pdf” (Documents) and “Report.pdf” (Downloads). ${PERMISSION}`);
});

test("a folder goes back before what was trashed from inside it, whatever the times say", async t => {
  const account = await home(t);
  account.records.set("Photos", { ...at("Photos"), deletedAt: "2026-12-27T10:00:00" });
  account.records.set("Notes.txt", { ...at("Photos/Notes.txt"), deletedAt: "2026-12-27T10:00:00" });
  const ui = await trashScreen(t, account);
  assert.ok(ui.ids().indexOf("Notes.txt") < ui.ids().indexOf("Photos"), ui.ids().join());
  await ui.select("Notes.txt", "Photos");
  await ui.putBack();
  await until(() => ui.ids().join() === "Report.pdf,Report 2.pdf");
  assert.deepEqual(calls(account), ["Photos", "Notes.txt"]);
  assert.equal(await readFile(join(account.files, "Photos/Notes.txt"), "utf8"), "notes");
});

test("the delete question counts only what can be deleted, and names the rest afterwards", async t => {
  const account = await home(t);
  const ui = await trashScreen(t, account);
  await ui.select("Report.pdf", "Report 2.pdf", "Photos");
  account.identities.set("Photos", identified(Buffer.of(9)));
  await ui.listFocus();
  await question(ui, () => ui.key("Backspace", true, true));
  assert.equal(said(ui), "Delete Immediately? | 2 items will be permanently deleted. You can’t undo this.");
  await act(() => ui.dialog().onConfirm());
  await until(() => ui.dialogs().length === 1 && String(ui.dialog().title) === "Couldn’t Delete");
  assert.ok(String(ui.dialog().description).startsWith("Files didn’t delete “Photos”."), ui.dialog().description);
  assert.deepEqual(removals(account), ["Report.pdf", "Report 2.pdf"]);
  assert.ok((await held(account)).includes("Photos"));
});

test("a press that comes too early answers no question about Trash", async t => {
  const account = await home(t);
  await writeFile(join(account.files, "Documents/Report.pdf"), "occupant");
  const ui = await trashScreen(t, account);
  await ui.select("Report.pdf");
  await ui.putBack();
  await until(() => ui.dialogs().length === 1);
  assert.equal(ui.dialog().isUnasked, true);
  await early(() => ui.dialog().onConfirm());
  await act(() => new Promise(resolve => setTimeout(resolve, 50)));
  assert.equal(String(ui.dialog().title), "Keep Both Files?");
  assert.equal(account.fs.putBack.mock.callCount(), 1);
  await act(() => ui.dialog().onCancel());

  await chosenQuestion(ui, "Report 2.pdf");
  assert.equal(ui.dialog().isUnasked, true);
  await early(() => ui.dialog().onConfirm());
  await act(() => new Promise(resolve => setTimeout(resolve, 50)));
  assert.equal(String(ui.dialog().title), "Delete Immediately?");
  assert.equal(account.fs.removeFromTrash.mock.callCount(), 0);
  await act(() => ui.dialog().onCancel());

  await rm(join(account.files, "Downloads"), { recursive: true });
  await ui.select("Report 2.pdf");
  await ui.putBack();
  await until(() => ui.dialogs().length === 1);
  assert.equal(ui.dialog().isUnasked, true);
  await early(() => ui.dialog().onConfirm());
  assert.equal(ui.dialogs().length, 1);
});

// The database refuses what the window saves while `isFull`. The view keeps the function it was given.
function fullDisk(t, ui) {
  const disk = { isFull: false, refused: 0 };
  const save = ui.browser.update;
  t.mock.method(ui.browser, "update", (...args) => {
    if (!disk.isFull) return save.apply(ui.browser, args);
    disk.refused++;
    throw new Error("database or disk is full");
  });
  return disk;
}

// The items have moved when the window's state is saved: a save that fails must not hold the next press.
for (const [name, keys] of [["one item", ["Photos"]], ["several", ["Report.pdf", "Report 2.pdf"]]]) {
  test(`a window that cannot be saved after ${name} went back says nothing false, and Put Back works again`, async t => {
    const account = await home(t);
    const ui = await trashScreen(t, account);
    const disk = fullDisk(t, ui);
    await ui.select(...keys);
    disk.isFull = true;
    await ui.putBack();
    await until(() => !keys.some(key => ui.ids().includes(key)));
    assert.ok(disk.refused > 0);
    disk.isFull = false;
    assert.equal(ui.dialogs().length, 0);
    await ui.select("Notes.txt");
    assert.ok(ui.toolbar().trashActions.onEmpty);
    const next = keys[0] === "Photos" ? "Report.pdf" : "Photos";
    await ui.select(next);
    await ui.putBack();
    await until(() => !ui.ids().includes(next));
  });
}

test("Cancel at a question whose end cannot be saved still ends the run", async t => {
  const account = await home(t);
  await writeFile(join(account.files, "Documents/Report.pdf"), "occupant");
  const ui = await trashScreen(t, account);
  const disk = fullDisk(t, ui);
  await ui.select("Report.pdf", "Report 2.pdf");
  await ui.putBack();
  await until(() => ui.dialogs().length === 1);
  disk.isFull = true;
  await act(() => ui.dialog().onCancel());
  assert.ok(disk.refused > 0);
  disk.isFull = false;
  assert.equal(ui.dialogs().length, 0);
  await ui.select("Photos");
  await ui.putBack();
  await until(() => !ui.ids().includes("Photos"));
});

// A dialog counts from when it came up what is too early a press. The same one with other words would
// count from the question, and go unread with a second press that was meant for it.
test("the report after a question is a dialog of its own, and holds a press that comes too early", async t => {
  const account = await home(t);
  await writeFile(join(account.files, "Documents/Report.pdf"), "occupant");
  await rm(join(account.files, "Downloads"), { recursive: true });
  const ui = await trashScreen(t, account);
  await ui.select(...THREE);
  await ui.putBack();
  await until(() => ui.dialogs().length === 1 && String(ui.dialog().title) === "Keep Both Files?");
  const [asked] = ui.dialogs();
  await act(() => ui.dialog().onCancel());
  await reported(ui);
  assert.notEqual(ui.dialogs()[0], asked);
  assert.equal(ui.dialog().isUnasked, true);
  await act(() => ui.dialog().onConfirm());

  removing(t, account, () => denied);
  await chosenQuestion(ui, "Report.pdf", "Report 2.pdf");
  await act(() => ui.dialog().onConfirm());
  await until(() => ui.dialogs().length === 1 && String(ui.dialog().title) === "Couldn’t Delete");
  assert.equal(ui.dialog().isUnasked, true);
});

test("of several, each goes back or is deleted by its own identity", async t => {
  const account = await home(t);
  const own = { "Report.pdf": Buffer.of(11), "Report 2.pdf": Buffer.of(12), Photos: Buffer.of(13), "Notes.txt": Buffer.of(14) };
  for (const [name, identity] of Object.entries(own)) {
    account.identities.set(name, identified(identity));
    const record = account.records.get(name);
    if (record) account.records.set(name, { ...record, item: identity });
  }
  const ui = await trashScreen(t, account);
  const given = mock => mock.calls.map(call => [String(call.arguments[1]), Buffer.from(call.arguments.at(-1).item)[0]]);
  await ui.select("Report.pdf", "Report 2.pdf");
  await ui.putBack();
  await until(() => ui.ids().join() === "Photos,Notes.txt");
  assert.deepEqual(given(account.fs.putBack.mock), [["Report.pdf", 11], ["Report 2.pdf", 12]]);
  assert.equal(await readFile(join(account.files, "Documents/Report.pdf"), "utf8"), "draft");
  assert.equal(await readFile(join(account.files, "Downloads/Report.pdf"), "utf8"), "a longer copy");
  if (ui.dialogs().length) await act(() => ui.dialog().onConfirm());
  await chosenQuestion(ui, "Photos", "Notes.txt");
  await act(() => ui.dialog().onConfirm());
  await until(() => account.fs.removeFromTrash.mock.callCount() === 2);
  assert.deepEqual(given(account.fs.removeFromTrash.mock).sort(), [["Notes.txt", 14], ["Photos", 13]]);
});

// The launch action empty-trash, as the window answers it.
async function requested(t, account, { path = "/trash", cache = account.openCache(), ask = true } = {}) {
  const windows = new FilesWindows(await database(t));
  const request = new TrashRequest();
  if (ask) request.askToEmpty();
  const ui = await screen(t, cache, windows, windows.create(path), { request });
  return { ui, request, windows };
}

const pause = () => act(() => new Promise(resolve => setTimeout(resolve, 60)));
const title = ui => ui.dialogs().map(dialog => String(dialog.props.title));

test("a request to empty asks the question of Empty Trash once Trash is read, and removes nothing", async t => {
  const account = await home(t);
  const gate = Promise.withResolvers();
  account.reads.wait = () => gate.promise;
  const { ui, request } = await requested(t, account);
  await pause();
  // Nothing is asked before Trash is read. A second request meanwhile makes no second question.
  assert.deepEqual(title(ui), []);
  assert.equal(request.isShown, true);
  await act(() => request.askToEmpty());
  account.reads.wait = undefined;
  await act(() => gate.resolve());
  await until(() => ui.dialogs().length);
  assert.deepEqual(title(ui), ["Empty Trash?"]);
  assert.equal(request.isEmptyWanted(), false);
  assert.equal(request.isBusy, true);
  await act(() => request.askToEmpty());
  await pause();
  assert.deepEqual(title(ui), ["Empty Trash?"]);
  assert.equal(request.isEmptyWanted(), false);
  assert.equal(account.fs.removeFromTrash.mock.callCount(), 0);

  // No button is Return's, at once or later: a Return typed into Files answers nothing.
  const returns = () => ["confirm", "cancel"].map(id => ui.button(`files-removal-${id}`))
    .filter(button => button.isDefault || button.variant === "primary");
  assert.deepEqual(returns(), []);
  assert.equal(ui.button("files-removal-cancel").isCancel, true, "Escape cancels");
  // A press counts only once it has been in sight, which the dialog itself sees to.
  assert.equal(ui.dialog().isUnasked, true);

  // The question keeps its guard.
  await early(() => ui.dialog().onConfirm());
  await pause();
  assert.deepEqual(title(ui), ["Empty Trash?"]);
  assert.equal(account.fs.removeFromTrash.mock.callCount(), 0);
  await act(() => ui.dialog().onCancel());
  await pause();
  assert.deepEqual(title(ui), []);
  assert.equal(request.isBusy, false);
  assert.equal((await readdir(account.trash)).length, 4);
});

test("a request to empty an empty or unreachable Trash only shows it, and nothing waits", async t => {
  for (const state of ["empty", "unavailable", "failed"]) {
    const account = await home(t);
    const cache = account.openCache();
    if (state === "empty") {
      for (const name of await readdir(account.trash)) await rm(join(account.trash, name), { recursive: true });
    } else if (state === "unavailable") {
      await rm(join(account.volume, "trash"), { recursive: true });
    } else {
      account.reads.wait = async () => { throw new Error("no read"); };
    }
    const { ui, request } = await requested(t, account, { cache });
    await until(() => !request.isEmptyWanted());
    await pause();
    assert.deepEqual(title(ui), [], state);
    // Something arriving later raises no question.
    account.reads.wait = undefined;
    await mkdir(account.trash, { recursive: true });
    await writeFile(join(account.trash, "Late"), "");
    await pause();
    await act(() => new Promise(resolve => setTimeout(resolve, 300)));
    assert.deepEqual(title(ui), [], state);
    await ui.close();
  }
});

test("a request is dropped by a window that has left Trash, and one window's question is not joined", async t => {
  const account = await home(t);
  const away = await requested(t, account, { path: "Documents" });
  await until(() => !away.request.isEmptyWanted());
  assert.equal(away.request.isShown, false);
  await act(() => away.ui.sidebar().onSelect("/trash"));
  await until(() => away.ui.table().rows.length === 4);
  await pause();
  assert.deepEqual(title(away.ui), []);
  await away.ui.close();
  assert.equal(away.request.isShown, undefined);

  // Delete Immediately already asks: the request adds no second question and does not wait behind it.
  const { ui, request } = await requested(t, account, { ask: false });
  await until(() => ui.table().rows.length === 4);
  await ui.select("Report.pdf");
  await act(() => ui.menu().onAction("delete", ["Report.pdf"]));
  await until(() => ui.dialogs().length);
  await act(() => request.askToEmpty());
  await pause();
  assert.deepEqual(title(ui), ["Delete Immediately?"]);
  assert.equal(request.isEmptyWanted(), false);
  await act(() => ui.dialog().onCancel());
  await pause();
  assert.deepEqual(title(ui), []);

  // A question opened in Files stays as it is under a launch.
  await act(() => ui.toolbar().trashActions.onEmpty());
  await until(() => ui.dialogs().length);
  await act(() => request.askToEmpty());
  await pause();
  assert.deepEqual(title(ui), ["Empty Trash?"]);
  assert.equal(ui.button("files-removal-confirm").isDefault, true);
  assert.equal(ui.dialog().hasNoDefaultButton, undefined);
  await act(() => ui.dialog().onCancel());
  await pause();

  // A window already on Trash and read asks at once.
  await act(() => request.askToEmpty());
  await until(() => ui.dialogs().length);
  assert.deepEqual(title(ui), ["Empty Trash?"]);
  assert.equal(ui.button("files-removal-confirm").isDefault, false);
});

test("the question of a launch removes what it asked about when it is answered", async t => {
  const account = await home(t);
  const { ui } = await requested(t, account);
  await until(() => ui.dialogs().length);
  await act(() => ui.dialog().onConfirm());
  await until(() => account.fs.removeFromTrash.mock.callCount() === 4);
  await until(() => !ui.dialogs().length);
});
