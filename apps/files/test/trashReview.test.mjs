// A reading of T2885: what goes, what stays and what is said. Its lines start with PROBE. Everything
// it touches is made by it. The first part is the head of trashView.test.mjs.
import assert from "node:assert/strict";
import { chmod, link, lstat, mkdir, mkdtemp, open, readdir, readFile, rename, rm, symlink, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { join } from "node:path";
import { execFileSync } from "node:child_process";
import { after, beforeEach, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";
import { Worker } from "node:worker_threads";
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
const dir = await mkdtemp(join(root, "files-trash-review-"));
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
      export { CommandWindow } from "@rouge-kit/commands";
      export { fake, Fakes, native } from "@rouge-kit/react";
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
  ContextMenu, Dialog, EmptyState, Sidebar, Table, native,
  fake, Fakes, OpenWithFiles, useOpenWithFiles,
} = await import(pathToFileURL(bundle).href);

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
  const folders = [files, join(files, "Documents"), join(files, "Downloads"), trash, join(volume, "trash/info")];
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
    putBack: t.mock.fn(async (_, name, to) => {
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

async function screen(t, cache, windows, key) {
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
  const fakes = [fake(useOpenWithFiles, () => ({ asked: undefined, open: () => {}, cancel: () => {} }))];
  await act(() => {
    tree = create(createElement(Fakes, { fakes }, createElement(FolderCacheContext.Provider, { value: cache },
      createElement(FilesWindowContext.Provider, { value: browser }, createElement(Files, { testID: "files" })))),
    { createNodeMock: node => /^files-(table|trash)/.test(node.props.testID) ? { id: node.props.testID } : null });
  });
  const { registry } = tree.root.findByType(CommandWindow).props;
  const table = () => tree.root.findByType(Table).props;
  const sidebar = () => tree.root.findByType(Sidebar).props;
  const dialogs = () => tree.root.findAllByType(Dialog);
  const toolbar = () => tree.root.findByType(FilesToolbar).props;
  const texts = () => JSON.stringify(tree.toJSON());
  return {
    browser, close, table, sidebar, dialogs, toolbar, texts,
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
    key: async (key, mod = false, alt = false) => {
      const pane = tree.root.findByProps({ name: "table", isFocusScope: true });
      await act(() => pane.find(node => typeof node.type === "string" && node.props.onFocusWithin).props.onFocusWithin(true));
      let ran;
      await act(() => {
        ran = registry.key({ key, cmd: mod, ctrl: mod && registry.platform === "other", alt, shift: false });
      });
      return ran;
    },
  };
}

async function trashScreen(t, account) {
  const windows = new FilesWindows(await database(t));
  const ui = await screen(t, account.openCache(), windows);
  await until(() => ui.hasTrash());
  await ui.openTrash();
  await until(() => ui.table().rows.length > 0);
  return ui;
}


const skip = process.platform !== "linux" && "Kit's native moves are Linux only";
const said = ui => ui.dialogs().length ? `${ui.dialog().title} | ${ui.dialog().description}` : "(no dialog)";
const say = (id, ...words) => console.log(`PROBE ${id} | ${words.map(w => typeof w === "string" ? w : JSON.stringify(w)).join(" | ")}`);
const pause = ms => act(() => new Promise(resolve => setTimeout(resolve, ms)));
const question = async (ui, ask) => { await act(() => ask()); await until(() => ui.dialogs().length === 1); };
function removing(t, account, reply) {
  const real = account.fs.removeFromTrash;
  account.fs.removeFromTrash = t.mock.fn(async (...args) => reply(String(args[1]), args, () => real(...args)));
}

// An account of its own on the disk, with Kit's own calls.
async function real(t) {
  const stand = globalThis.__kitHost;
  const native = createRequire(import.meta.url)(addonPath());
  globalThis.__kitHost = { ...native, drawOwnSvg: stand.drawOwnSvg };
  const volume = await mkdtemp(join(process.env.FILES_TEST_ROOT ?? dir, "review-"));
  t.after(async () => {
    await rm(volume, { recursive: true, force: true }).catch(() => {});
    globalThis.__kitHost = stand;
  });
  const files = join(volume, "files"), trash = join(volume, "trash/files"), info = join(volume, "trash/info");
  for (const path of [files, trash, info]) await mkdir(path, { recursive: true });
  const throwAway = async (name, content) => {
    if (content === undefined) await mkdir(join(files, name), { recursive: true });
    else if (typeof content === "string" || Buffer.isBuffer(content)) await writeFile(join(files, name), content);
    else {
      await mkdir(join(files, name), { recursive: true });
      for (const [key, value] of Object.entries(content)) await writeFile(join(files, name, key), value);
    }
    const bin = await open(join(volume, "trash")), from = await open(files);
    const moved = await kit.moveToTrash({ directory: from, name }, bin, { path: Buffer.from(name), deletedAt: new Date() });
    await bin.close(); await from.close();
    assert.equal(moved.kind, "trashed");
    return String(Buffer.from(moved.name ?? name));
  };
  const openCache = () => {
    const cache = new FolderCache(files);
    t.after(() => cache.close());
    const openTrash = cache.openHomeTrash.bind(cache);
    cache.openHomeTrash = () => openTrash(volume);
    cache.trashReader = {
      get: cache.get.bind(cache), preload: cache.preload.bind(cache), openHomeTrash: () => cache.openHomeTrash(),
      listTrash: cache.listTrash.bind(cache), putBack: cache.putBack.bind(cache), ...removalReader(cache),
    };
    cache.trash = {
      ...cache.trashReader, identifyForTrash: cache.identifyForTrash.bind(cache),
      moveToTrash: cache.moveToTrash.bind(cache), prepareForOpen: cache.prepareForOpen.bind(cache),
    };
    return cache;
  };
  const rows = async cache => {
    const bin = await cache.openHomeTrash();
    try { return (await cache.listTrash(bin)).map(e => ({ ...e, id: e.key, name: e.target?.name ?? e.key })); }
    finally { await bin.directory.close(); }
  };
  const left = async () => ({ files: (await readdir(trash)).sort(), info: (await readdir(info)).sort() });
  return { volume, files, trash, info, throwAway, openCache, rows, left };
}

async function shownTrash(t, cache, count, windows) {
  const ui = await screen(t, cache, windows ?? new FilesWindows(await database(t)));
  await until(() => ui.hasTrash());
  await ui.openTrash();
  await until(() => ui.table().rows.length === count);
  return ui;
}
const pressDelete = async (ui, id) => { await ui.select(id); await ui.listFocus(); await question(ui, () => ui.key("Backspace", true, true)); };
const press = async ui => { await act(() => ui.dialog().onConfirm()); await pause(700); };

// 1. Between the question and the press.
const CHANGES = {
  "replaced by another file": async a => { await writeFile(join(a.trash, "x"), "new"); await rename(join(a.trash, "x"), join(a.trash, "Item")); },
  "replaced by a folder": async a => { await rm(join(a.trash, "Item"), { recursive: true }); await mkdir(join(a.trash, "Item")); await writeFile(join(a.trash, "Item/in"), "new"); },
  "written to in place": async a => { await writeFile(join(a.trash, "Item"), "longer content"); },
  "its record replaced": async a => { const r = join(a.info, "Item.trashinfo"); const s = await readFile(r); await writeFile(r + "x", s); await rename(r + "x", r); },
  "its record gone": async a => { await rm(join(a.info, "Item.trashinfo")); },
  "put back": async (a, cache) => {
    const row = (await a.rows(cache)).find(r => r.id === "Item"); const bin = await cache.openHomeTrash();
    say("1 put back answered", (await cache.putBack(bin, row.target)).kind); await bin.directory.close();
  },
  "put back, another put under its name": async (a, cache) => { await CHANGES["put back"](a, cache); await rename(join(a.files, "Item"), join(a.files, "Kept")); await a.throwAway("Item", "another"); },
  "a new item arrives": async a => { await a.throwAway("Arrival", "new"); },
  "the whole Trash exchanged": async a => {
    await rename(join(a.volume, "trash"), join(a.volume, "old")); await mkdir(join(a.volume, "trash/files"), { recursive: true });
    await mkdir(join(a.volume, "trash/info")); await writeFile(join(a.volume, "trash/files/Item"), "other");
  },
  "its files folder exchanged": async a => { await rename(a.trash, join(a.volume, "trash/old")); await mkdir(a.trash); await writeFile(join(a.trash, "Item"), "other"); },
  "the Trash made a link": async a => { await rename(join(a.volume, "trash"), join(a.volume, "old")); await symlink(join(a.volume, "old"), join(a.volume, "trash")); },
};
for (const [name, change] of Object.entries(CHANGES)) {
  test(`1: ${name}`, { skip }, async t => {
    const a = await real(t);
    await a.throwAway("Item", "old");
    const cache = a.openCache();
    const ui = await shownTrash(t, cache, 1);
    await pressDelete(ui, "Item");
    const asked = said(ui);
    await change(a, cache);
    await press(ui);
    const old = await readdir(join(a.volume, "old")).then(() => readdir(join(a.volume, "old/files")), () => undefined);
    say(`1 ${name}`, { asked, left: await a.left().catch(e => e.code), old, files: await readdir(a.files), said: said(ui) });
  });
}
test("1: a folder gains a file before the press, and one while it is removed", { skip }, async t => {
  const a = await real(t);
  await a.throwAway("Folder", Object.fromEntries(Array.from({ length: 4000 }, (_, i) => [`f${i}`, "x"])));
  const cache = a.openCache();
  const ui = await shownTrash(t, cache, 1);
  await pressDelete(ui, "Folder");
  await writeFile(join(a.trash, "Folder/before"), "b");
  await act(() => ui.dialog().onConfirm());
  let during;
  for (let i = 0; i < 400 && !during; i++) {
    const n = await readdir(join(a.trash, "Folder")).then(x => x.length, () => 0);
    if (n && n < 4000) during = await writeFile(join(a.trash, "Folder/during"), "d").then(() => n, e => e.code);
    await new Promise(r => setTimeout(r, 1));
  }
  await pause(1200);
  say("1 folder gains files", { during, left: await readdir(join(a.trash, "Folder")).catch(e => e.code), said: said(ui) });
  if (ui.dialogs().length) { await act(() => ui.dialog().onConfirm()); }
  await pause(500);
  await ui.select("Folder");
  say("1 folder gains files, then", { note: ui.texts().includes("may be missing") });
});
test("1: Empty Trash, a later folder gains a file after the press", { skip }, async t => {
  const a = await real(t);
  for (const name of ["A", "B"]) await a.throwAway(name, Object.fromEntries(Array.from({ length: 3000 }, (_, i) => [`f${i}`, "x"])));
  const cache = a.openCache();
  const ui = await shownTrash(t, cache, 2);
  const [first, second] = ui.ids();
  await question(ui, () => ui.toolbar().trashActions.onEmpty());
  await act(() => ui.dialog().onConfirm());
  for (let i = 0; i < 1000; i++) {
    const n = await readdir(join(a.trash, first)).then(x => x.length, () => 0);
    if (n < 3000) break;
    await new Promise(r => setTimeout(r, 1));
  }
  const added = await writeFile(join(a.trash, second, "after the press"), "n").then(() => "written", e => e.code);
  await pause(1500);
  say("1 later folder gains a file after the press", { added, left: await a.left(), said: said(ui) });
});

// 2. The thing named.
for (const [name, after] of [["a file", "file"], ["a folder", "folder"]]) {
  test(`2: an item with no record, in its place ${name} since the list was read`, { skip }, async t => {
    const a = await real(t);
    await writeFile(join(a.trash, "Plain.txt"), "listed");
    const cache = a.openCache();
    const shown = await a.rows(cache);
    await rename(join(a.trash, "Plain.txt"), join(a.volume, "aside"));
    if (after === "file") await writeFile(join(a.trash, "Plain.txt"), "never listed");
    else { await mkdir(join(a.trash, "Plain.txt")); await writeFile(join(a.trash, "Plain.txt/work"), "never listed"); }
    const items = await cache.confirmTrash(shown);
    const proof = items.map(i => [i.name, i.isFolder, typeof i.proof === "string" ? i.proof : "proven"]);
    const answer = await cache.removeTrashed(items, new AbortController().signal);
    say(`2 no record, ${name} since`, { proof, removed: answer.removed.length, kept: answer.left.map(l => l.reason), left: await a.left() });
  });
  test(`2: the same in the window, ${name}`, { skip }, async t => {
    const a = await real(t);
    await writeFile(join(a.trash, "Plain.txt"), "listed");
    const cache = a.openCache();
    const ui = await shownTrash(t, cache, 1);
    await pause(400);
    await ui.select("Plain.txt"); await ui.listFocus();
    await rename(join(a.trash, "Plain.txt"), join(a.volume, "aside"));
    if (after === "file") await writeFile(join(a.trash, "Plain.txt"), "never listed");
    else { await mkdir(join(a.trash, "Plain.txt")); await writeFile(join(a.trash, "Plain.txt/work"), "never listed"); }
    await question(ui, () => ui.key("Backspace", true, true));
    const asked = said(ui);
    await press(ui);
    say(`2 in the window, ${name}`, { asked, left: await a.left(), said: said(ui) });
  });
}
test("2: names", { skip }, async t => {
  const a = await real(t);
  const long = "n".repeat(255), bad = Buffer.from([0x61, 0xff, 0x62]), odd = "a.txt” will be kept.\nSee “b\u202etxt.exe";
  await writeFile(join(a.trash, long), "long");
  await writeFile(Buffer.concat([Buffer.from(a.trash + "/"), bad]), "bad");
  await writeFile(join(a.trash, "a\\xFFb"), "looks the same");
  await writeFile(join(a.trash, odd), "odd");
  const cache = a.openCache();
  const ui = await shownTrash(t, cache, 4);
  for (const id of ui.ids()) {
    const label = ui.row(id).label ?? ui.row(id).name;
    await pressDelete(ui, id);
    const asked = said(ui).slice(0, 130);
    const before = (await a.left()).files.length;
    await press(ui);
    const gone = before - (await a.left()).files.length;
    say("2 name", { label: label.slice(0, 40), length: Buffer.byteLength(label), asked, gone, said: said(ui).slice(0, 200) });
    if (ui.dialogs().length) await act(() => ui.dialog().onConfirm());
    await pause(300);
  }
});
test("2: two of one shown name, and a list that changes under the selection", async t => {
  const account = await home(t);
  const ui = await trashScreen(t, account);
  for (const id of ["Report.pdf", "Report 2.pdf"]) {
    await pressDelete(ui, id);
    say("2 same shown name", id, said(ui));
    await act(() => ui.dialog().onCancel());
  }
  await ui.select("Report.pdf");
  const other = Buffer.of(7);
  account.identities.set("Report.pdf", identified(other));
  account.records.set("Report.pdf", { ...at("Downloads/Salary.pdf"), item: other, deletedAt: "2026-12-30T09:12:00" });
  await writeFile(join(account.trash, "tick"), "");
  await until(() => ui.ids().includes("tick"));
  const chosen = ui.table().selected;
  await ui.listFocus();
  await act(() => ui.key("Backspace", true, true));
  await pause(50);
  say("2 list changed under the selection", { stillSelected: chosen, asked: said(ui) });
});

// 3. Two windows, a close, a quit.
test("3: one asks while the other empties or puts back", { skip }, async t => {
  for (const other of ["empties", "puts back"]) {
    const a = await real(t);
    for (const name of ["One", "Two"]) await a.throwAway(name, name);
    const cache = a.openCache();
    const windows = new FilesWindows(await database(t));
    const first = await shownTrash(t, cache, 2, windows), second = await shownTrash(t, cache, 2, windows);
    await pressDelete(first, "One");
    if (other === "empties") {
      await question(second, () => second.toolbar().trashActions.onEmpty());
      await act(() => second.dialog().onConfirm());
      await act(() => first.dialog().onConfirm());
    } else {
      await second.select("One"); await second.putBack();
      await until(() => second.browser.get().path === "");
      await act(() => first.dialog().onConfirm());
    }
    await pause(900);
    say(`3 the other ${other}`, { left: await a.left(), files: await readdir(a.files), first: said(first), second: said(second) });
    await first.close(); await second.close();
  }
});
test("3: closed or quit in the middle, and the next start", { skip }, async t => {
  for (const how of ["closes", "quits"]) {
    const a = await real(t);
    await a.throwAway("Big", Object.fromEntries(Array.from({ length: 6000 }, (_, i) => [`f${i}`, "x"])));
    await a.throwAway("Small", "s");
    const cache = a.openCache();
    const ui = await shownTrash(t, cache, 2);
    await question(ui, () => ui.toolbar().trashActions.onEmpty());
    await act(() => ui.dialog().onConfirm());
    let n = 6000;
    for (let i = 0; i < 3000 && n >= 6000; i++) { n = await readdir(join(a.trash, "Big")).then(x => x.length, () => 0); await new Promise(r => setTimeout(r, 1)); }
    if (how === "closes") await ui.close(); else cache.close();
    const started = performance.now();
    while (cache.isRemovingFromTrash() && performance.now() - started < 8000) await new Promise(r => setTimeout(r, 2));
    const stop = Math.round(performance.now() - started);
    const rest = await readdir(join(a.trash, "Big")).then(x => x.length, () => 0);
    await pause(300);
    const again = a.openCache();
    const next = (await a.rows(again)).map(r => [r.id, !!r.isPartial, !!r.target]);
    say(`3 window ${how}`, { reached: n, stopMs: stop, rest, next, left: await a.left() });
    // Undo or Put Back of the half removed folder.
    const big = (await a.rows(again)).find(r => r.id === "Big");
    if (big?.target) {
      const bin = await again.openHomeTrash();
      const back = await again.putBack(bin, big.target);
      await bin.directory.close();
      say(`3 window ${how}, then put back`, back.kind, { files: await readdir(a.files), inIt: (await readdir(join(a.files, "Big"))).length });
    }
  }
});

test("3: what the other window shows while one removes, and after", { skip }, async t => {
  const a = await real(t);
  await a.throwAway("Big", Object.fromEntries(Array.from({ length: 6000 }, (_, i) => [`f${i}`, "x"])));
  for (const name of ["One", "Two"]) await a.throwAway(name, name);
  await writeFile(join(a.files, "Here"), "h");
  const cache = a.openCache();
  const windows = new FilesWindows(await database(t));
  const first = await shownTrash(t, cache, 3, windows), second = await shownTrash(t, cache, 3, windows);
  const third = await screen(t, cache, windows);
  await until(() => third.hasTrash() && third.table().rows.some(r => r.name === "Here"));
  await question(first, () => first.toolbar().trashActions.onEmpty());
  await act(() => { first.dialog().onConfirm(); });
  await act(() => new Promise(r => setTimeout(r, 30)));
  const now = ui => ({ subtitle: String(ui.toolbar().subtitle), rows: ui.table().rows.length, empty: !!ui.toolbar().trashActions?.onEmpty, undo: !!ui.toolbar().actions.onUndo });
  say("3 while one removes", { running: cache.isRemovingFromTrash(), first: now(first), second: now(second), elsewhere: now(third) });
  await pause(2500);
  say("3 after", { first: now(first), second: now(second), elsewhere: now(third), said: said(first) });
});

// 4. Undo after a removal.
test("4: Undo in this window and in another", { skip }, async t => {
  const a = await real(t);
  for (const name of ["One.txt", "Two.txt"]) await writeFile(join(a.files, name), name);
  const cache = a.openCache();
  const windows = new FilesWindows(await database(t));
  const mover = await screen(t, cache, windows);
  await until(() => mover.hasTrash() && mover.table().rows.some(r => r.name === "Two.txt"));
  await pause(400);
  await mover.select("One.txt", "Two.txt"); await mover.listFocus(); await mover.key("Delete");
  await until(() => !!mover.toolbar().actions.onUndo);
  const other = await shownTrash(t, cache, 2, windows);
  await pressDelete(other, "Two.txt");
  await press(other);
  // A new one under the same name in Trash and in Files.
  await a.throwAway("Two.txt", "new");
  for (let i = 0; i < 2 && mover.toolbar().actions.onUndo; i++) {
    await act(() => mover.toolbar().actions.onUndo()); await pause(700);
    say(`4 Undo ${i + 1}`, { said: said(mover), files: await readdir(a.files), left: await a.left() });
    if (mover.dialogs().length) { await act(() => mover.dialog().onConfirm()); await pause(100); }
  }
});

// 5. Keys and the highlighted button.
test("5: the button and where the command is heard", async t => {
  const account = await home(t);
  const ui = await trashScreen(t, account);
  await pressDelete(ui, "Report.pdf");
  const { isDefault, variant, isDestructive } = ui.button("files-removal-confirm");
  say("5 confirm", { isDefault, variant, isDestructive: isDestructive ?? "not set" }, "cancel", { isDefault: ui.button("files-removal-cancel").isDefault ?? false });
  // Asked again while it is asked; pressed twice.
  const before = said(ui);
  await ui.key("Backspace", true, true);
  const same = said(ui) === before;
  const confirm = ui.dialog().onConfirm;
  await act(() => { confirm(); confirm(); });
  await pause(300);
  say("5 twice", { same, calls: account.fs.removeFromTrash.mock.callCount() });
});

// 6. The sentences.
const EACCES = { kind: "partial", reason: "failed", code: "EACCES", removed: 2, listed: 3, isMarked: true };
const ANSWERS = {
  "changed then no answer": { "Report.pdf": { kind: "changed" }, "Report 2.pdf": new Error("lost") },
  "changed then partly removed": { "Report.pdf": { kind: "changed" }, Photos: { ...EACCES } },
  "denied whole, others kept or on another disk": {
    "Report.pdf": { kind: "failed", reason: "system", code: "EACCES" }, "Report 2.pdf": { kind: "failed", reason: "otherVolume" }, Photos: { kind: "partial", reason: "kept", removed: 5, listed: 6, isMarked: true } },
  "kept, nothing went": { Photos: { kind: "partial", reason: "kept", removed: 0, listed: 2, isMarked: false } },
  "another disk, partly": { Photos: { kind: "partial", reason: "otherVolume", removed: 1, listed: 2, isMarked: true } },
  "gone by another's hand, one changed": { "Report.pdf": { kind: "missing" }, "Report 2.pdf": { kind: "missing" }, "Notes.txt": { kind: "changed" } },
  "all gone by another's hand": { "Report.pdf": { kind: "missing" }, "Report 2.pdf": { kind: "missing" }, "Notes.txt": { kind: "missing" }, Photos: { kind: "missing" } },
  "no Trash from the second on": { "Report 2.pdf": { kind: "failed", reason: "noTrash" } },
  "too many entries": { Photos: { kind: "failed", reason: "tooMany" } },
  "no answer for the first": { "Report.pdf": new Error("lost") },
  "no answer for the last": { "Notes.txt": new Error("lost") },
};
for (const [name, answers] of Object.entries(ANSWERS)) {
  test(`6: ${name}`, async t => {
    const account = await home(t);
    removing(t, account, (key, _, real) => {
      const answer = answers[key];
      if (answer instanceof Error) throw answer;
      return answer ?? real();
    });
    const ui = await trashScreen(t, account);
    await question(ui, () => ui.toolbar().trashActions.onEmpty());
    await press(ui);
    say(`6 ${name}`, said(ui), { left: await readdir(account.trash) });
  });
}

// 7. ~/trash by other writings.
test("7: what Files takes for ~/trash", async t => {
  const account = await home(t);
  const cache = account.openCache();
  const v = account.volume;
  await symlink(join(v, "trash"), join(account.files, "bin"));
  for (const path of ["trash", "trash/", "trash//", "./trash", "files/../trash", "trash/.", "trash/files", "trash/files/Photos", "files/bin", "TRASH"]) {
    say("7 Files", path, await cache.prepareRequest([`${v}/${path}`], new AbortController().signal) ?? "refused");
  }
});

// 8. A read-only folder, and a folder in which a copy stopped.
test("8: folders that refuse", { skip }, async t => {
  const a = await real(t);
  for (const name of ["ReadOnly", "Closed"]) await a.throwAway(name, { a: "a", b: "b" });
  await mkdir(join(a.trash, "ReadOnly/deep/er"), { recursive: true });
  await writeFile(join(a.trash, "ReadOnly/deep/er/c"), "c");
  for (const [path, mode] of [["ReadOnly/a", 0o444], ["ReadOnly/deep/er", 0o555], ["ReadOnly/deep", 0o000], ["ReadOnly", 0o555], ["Closed", 0o000]]) await chmod(join(a.trash, path), mode);
  await writeFile(join(a.trash, "NoRead"), "n"); await chmod(join(a.trash, "NoRead"), 0o000);
  const cache = a.openCache();
  const ui = await shownTrash(t, cache, 3);
  await question(ui, () => ui.toolbar().trashActions.onEmpty());
  await press(ui);
  say("8 read-only and closed folders", { uid: process.getuid(), left: await a.left(), said: said(ui) });
});
test("8: a folder that is still being written to", { skip }, async t => {
  const a = await real(t);
  await a.throwAway("Copy", Object.fromEntries(Array.from({ length: 3000 }, (_, i) => [`f${i}`, "x"])));
  const cache = a.openCache();
  const ui = await shownTrash(t, cache, 1);
  let isWriting = true, written = 0;
  const writer = (async () => { while (isWriting) { await writeFile(join(a.trash, "Copy", `new${written++}`), "n").catch(() => { isWriting = false; }); await new Promise(r => setTimeout(r, 1)); } })();
  await pressDelete(ui, "Copy");
  await press(ui);
  await pause(1500);
  const gone = said(ui);
  isWriting = false; await writer;
  say("8 still being written to", { written, rest: (await readdir(join(a.trash, "Copy")).catch(() => [])).length, said: gone });
});

// 9. Many, and deep.
test("9: 5,000 items", { skip, timeout: 120000 }, async t => {
  const a = await real(t);
  for (let i = 0; i < 5000; i++) {
    await writeFile(join(a.trash, `Old ${i}.txt`), "x");
    await writeFile(join(a.info, `Old ${i}.txt.trashinfo`), `[Trash Info]\nPath=Old%20${i}.txt\nDeletionDate=2026-12-29T09:12:00\n`);
  }
  const cache = a.openCache();
  const opened = performance.now();
  const ui = await shownTrash(t, cache, 5000);
  const listMs = Math.round(performance.now() - opened);
  let worst = 0, last = performance.now();
  const timer = setInterval(() => { const now = performance.now(); worst = Math.max(worst, now - last); last = now; }, 1);
  t.after(() => clearInterval(timer));
  const asking = performance.now();
  await question(ui, () => ui.toolbar().trashActions.onEmpty());
  const askMs = Math.round(performance.now() - asking), askWorst = Math.round(worst);
  worst = 0; last = performance.now();
  const began = performance.now();
  let removal; const run = cache.removeTrashed; void run;
  await act(() => { ui.dialog().onConfirm(); });
  await new Promise(r => setTimeout(r, 400));
  const shown = { subtitle: String(ui.toolbar().subtitle), rows: ui.table().rows.length, left: (await readdir(a.trash)).length, isMoveOff: !cache.isRemovingFromTrash() };
  while (cache.isRemovingFromTrash()) await new Promise(r => setTimeout(r, 20));
  const removeMs = Math.round(performance.now() - began);
  say("9 5,000 items", { listMs, askMs, askWorstGapMs: askWorst, removeMs, worstGapMs: Math.round(worst), at400ms: shown, left: (await readdir(a.trash)).length, records: (await readdir(a.info)).length });
});
test("9: a deep folder, and a stop in it", { skip, timeout: 120000 }, async t => {
  const a = await real(t);
  const make = async (name, levels) => {
    execFileSync("python3", ["-c", `
import os, sys
fd = os.open(sys.argv[1], os.O_RDONLY)
os.mkdir(sys.argv[2], dir_fd=fd)
name = sys.argv[2]
for i in range(int(sys.argv[3])):
    down = os.open(name, os.O_RDONLY, dir_fd=fd); os.close(fd); fd = down
    os.mkdir("d", dir_fd=fd); name = "d"
`, a.trash, name, String(levels)]);
  };
  for (const levels of [1000, 3000, 8000]) {
    await make("Deep", levels);
    const cache = a.openCache();
    const items = await cache.confirmTrash((await a.rows(cache)).filter(r => r.id === "Deep"));
    const began = performance.now();
    const stop = new AbortController();
    let stopped; setTimeout(() => { stopped = performance.now(); stop.abort(); }, 3000);
    const answer = await cache.removeTrashed(items, stop.signal);
    say(`9 ${levels} levels`, { ms: Math.round(performance.now() - began), stopMs: stopped && Math.round(performance.now() - stopped), removed: answer.removed.length, left: answer.left.map(l => [l.reason, l.isPartly]) });
    for (let i = 0; i < 20 && (await readdir(a.trash)).length; i++) {
      const rest = await cache.confirmTrash((await a.rows(cache)).filter(r => r.id === "Deep"));
      if (!rest.length) break;
      await cache.removeTrashed(rest, new AbortController().signal);
    }
  }
});

// Second reading. Each name starts with R and the point it belongs to.
const REPLACEMENTS = {
  "nothing": async () => {},
  "a file over it": async a => { await writeFile(join(a.volume, "x"), "new"); await rename(join(a.volume, "x"), join(a.trash, "Item")); },
  "a folder in its place": async a => { await rename(join(a.trash, "Item"), join(a.volume, "aside")); await mkdir(join(a.trash, "Item")); await writeFile(join(a.trash, "Item/in"), "new"); },
  "a link in its place": async a => { await writeFile(join(a.files, "Mine"), "mine"); await rename(join(a.trash, "Item"), join(a.volume, "aside")); await symlink(join(a.files, "Mine"), join(a.trash, "Item")); },
  "a file over it, with a record first": async a => {
    await writeFile(join(a.volume, "x"), "new");
    await writeFile(join(a.info, "Item.trashinfo"), "[Trash Info]\nPath=Item\nDeletionDate=2026-12-30T10:00:00\n");
    await rename(join(a.volume, "x"), join(a.trash, "Item"));
  },
  "only a record": async a => { await writeFile(join(a.volume, "r"), "[Trash Info]\nPath=Other\nDeletionDate=2026-12-30T10:00:00\n"); await rename(join(a.volume, "r"), join(a.info, "Item.trashinfo")); },
  "taken out": async a => { await rename(join(a.trash, "Item"), join(a.files, "Item")); },
  "taken out, and another under its name": async a => { await rename(join(a.trash, "Item"), join(a.files, "Kept")); await writeFile(join(a.trash, "Item"), "another"); },
  "files exchanged": async a => { await rename(a.trash, join(a.volume, "trash/old")); await mkdir(a.trash); await writeFile(join(a.trash, "Item"), "other"); },
  "Trash exchanged": async a => {
    await rename(join(a.volume, "trash"), join(a.volume, "old")); await mkdir(join(a.volume, "trash/files"), { recursive: true });
    await mkdir(join(a.volume, "trash/info")); await writeFile(join(a.volume, "trash/files/Item"), "other");
  },
  "Trash made a link": async a => { await rename(join(a.volume, "trash"), join(a.volume, "old")); await symlink(join(a.volume, "old"), join(a.volume, "trash")); },
  "files made a link": async a => { await rename(a.trash, join(a.volume, "trash/old")); await symlink(join(a.volume, "trash/old"), a.trash); },
};
for (const hasRecord of [true, false]) {
  for (const when of ["listed", "asked"]) {
    test(`R1: changed after it was ${when}, ${hasRecord ? "with" : "no"} record`, { skip }, async t => {
      for (const [name, change] of Object.entries(REPLACEMENTS)) {
        const a = await real(t);
        if (hasRecord) await a.throwAway("Item", "old"); else await writeFile(join(a.trash, "Item"), "old");
        const cache = a.openCache();
        const shown = await a.rows(cache);
        if (when === "listed") await change(a);
        const items = await cache.confirmTrash(shown);
        if (when === "asked") await change(a);
        const answer = items && await cache.removeTrashed(items, new AbortController().signal);
        const now = await readFile(join(a.trash, "Item"), "utf8").catch(e => e.code);
        say("R1", when, hasRecord ? "record" : "no record", name, {
          proof: items?.map(i => typeof i.proof === "string" ? i.proof : "proven"),
          removed: answer?.removed.length, gone: answer?.gone.length, left: answer?.left.map(l => l.reason), now,
        });
        if (name !== "nothing" && !(when === "listed" && name === "only a record")) assert.equal(answer?.removed.length ?? 0, 0, name);
      }
    });
  }
}
test("R1: a row with no identity", { skip }, async t => {
  const a = await real(t);
  await a.throwAway("Item", "old");
  const cache = a.openCache();
  const [row] = await a.rows(cache);
  for (const identity of [undefined, new Uint8Array()]) {
    const items = await cache.confirmTrash([{ ...row, identity }]);
    const answer = await cache.removeTrashed(items, new AbortController().signal);
    say("R1 no identity", { proof: items[0].proof, removed: answer.removed.length, left: await a.left() });
    assert.equal(answer.removed.length, 0);
  }
});
test("R1: a row with no identity, in the window", async t => {
  const account = await home(t);
  account.identities.set("Notes.txt", { kind: "unavailable", reason: "unsupported" });
  const ui = await trashScreen(t, account);
  await pressDelete(ui, "Notes.txt");
  say("R1 no identity, in the window", said(ui), { left: await readdir(account.trash) });
  await act(() => ui.dialog().onConfirm());
  await question(ui, () => ui.toolbar().trashActions.onEmpty());
  const asked = said(ui);
  await press(ui);
  say("R1 no identity, all", { asked, said: said(ui), left: await readdir(account.trash) });
});

// How wide the last moment is: another thread renames a file over the name at a random time within
// the call. Lost: the answer is "removed", and the other file is not there.
test("R1: the last moment", { skip, timeout: 240000 }, async t => {
  for (const hasRecord of [true, false]) {
    const a = await real(t);
    const signal = new Int32Array(new SharedArrayBuffer(8));
    const worker = new Worker(`
      const { workerData: { signal, from, to } } = require("node:worker_threads");
      const { renameSync } = require("node:fs");
      for (let n = 1; ; n++) {
        while (Atomics.load(signal, 0) < n) {}
        const end = process.hrtime.bigint() + BigInt(Atomics.load(signal, 1));
        while (process.hrtime.bigint() < end) {}
        try { renameSync(from, to); } catch {}
        Atomics.store(signal, 0, -n); Atomics.notify(signal, 0);
        while (Atomics.load(signal, 0) === -n) {}
      }`, { eval: true, workerData: { signal, from: join(a.volume, "other"), to: join(a.trash, "Item") } });
    const cache = a.openCache();
    const SPAN = 3_000_000, ROUNDS = 6000;
    const count = { rounds: 0, removedFirst: 0, changed: 0, lost: 0, other: 0 }, lostAt = [], until = Date.now() + 90_000;
    for (let n = 1; n <= ROUNDS && Date.now() < until; n++) {
      count.rounds = n;
      if (hasRecord) await a.throwAway("Item", "old"); else await writeFile(join(a.trash, "Item"), "old");
      await writeFile(join(a.volume, "other"), "new");
      const bin = await open(join(a.volume, "trash"));
      const files = await open(a.trash), info = await open(a.info);
      const [found] = (await kit.identifyEntries(files, [Buffer.from("Item")])).entries;
      const record = hasRecord ? (await kit.identifyEntries(info, [Buffer.from("Item.trashinfo")])).entries[0].identity : undefined;
      const wait = Math.floor(Math.random() * SPAN);
      Atomics.store(signal, 1, wait); Atomics.store(signal, 0, n);
      const answer = await kit.removeFromTrash(bin, Buffer.from("Item"), { item: found.identity, ...record && { record } });
      while (Atomics.load(signal, 0) !== -n) await new Promise(r => setImmediate(r));
      const now = await readFile(join(a.trash, "Item"), "utf8").catch(() => undefined);
      if (answer.kind === "removed" && now === "new") count.removedFirst++;
      else if (answer.kind === "removed" && now === undefined) { count.lost++; lostAt.push(wait); }
      else if (now === "new") count.changed++;
      else count.other++;
      await Promise.all([bin.close(), files.close(), info.close()]);
      await rm(join(a.trash, "Item"), { force: true }); await rm(join(a.info, "Item.trashinfo"), { force: true });
      Atomics.store(signal, 0, 0);
      // The thread waits for the next number.
    }
    await worker.terminate();
    lostAt.sort((x, y) => x - y);
    say("R1 the last moment", hasRecord ? "record" : "no record", count,
      { widthMicroseconds: Math.round(count.lost / count.rounds * SPAN / 100) / 10, lostBetween: [lostAt[0], lostAt.at(-1)].map(x => x && Math.round(x / 1000)) });
  }
});

// Every item its own identity.
function distinct(account) {
  let n = 20;
  for (const name of ["Report.pdf", "Report 2.pdf", "Notes.txt", "Photos"]) {
    const own = Buffer.of(n++);
    account.identities.set(name, identified(own));
    const record = account.records.get(name);
    if (record) account.records.set(name, { ...record, item: own });
  }
}
const KINDS = {
  removed: undefined,
  missing: { kind: "missing" },
  changed: { kind: "changed" },
  partly: { kind: "partial", reason: "kept", removed: 2, listed: 3, isMarked: true },
  denied: { kind: "failed", reason: "system", code: "EACCES" },
  otherDisk: { kind: "failed", reason: "otherVolume" },
  unknown: new Error("lost"),
  noTrash: { kind: "failed", reason: "noTrash" },
};
test("R4: every pair of answers, and what is said", { timeout: 240000 }, async t => {
  for (const one of Object.keys(KINDS)) for (const two of Object.keys(KINDS)) {
    const account = await home(t);
    distinct(account);
    const tried = [];
    removing(t, account, async (key, _, real) => {
      const kind = [one, two][tried.length] ?? "removed";
      tried.push(kind);
      const answer = KINDS[kind];
      if (answer instanceof Error) throw answer;
      return answer ?? real();
    });
    const ui = await trashScreen(t, account);
    await question(ui, () => ui.toolbar().trashActions.onEmpty());
    await act(() => ui.dialog().onConfirm());
    await pause(60);
    const text = said(ui);
    say("R4 pair", `${one} + ${two}`, `tried ${tried.length} of 4`, text);
    const number = Number(/Deleted (\d+) of 4/.exec(text)?.[1] ?? 0), truth = tried.filter(k => k === "removed").length;
    if (ui.dialogs().length) assert.equal(number, truth, `${one} + ${two}`);
    else assert.equal(truth, 4, `silent: ${one} + ${two}`);
    if (text.includes("Nothing was deleted")) assert.ok(!tried.some(k => ["removed", "unknown", "partly", "missing"].includes(k)), text);
    await ui.close();
  }
});
test("R4: a folder taken out of Trash by another program in the middle of its removal", { skip }, async t => {
  const a = await real(t);
  await a.throwAway("Folder", Object.fromEntries(Array.from({ length: 12000 }, (_, i) => [`f${i}`, "x"])));
  const cache = a.openCache();
  const ui = await shownTrash(t, cache, 1);
  await pressDelete(ui, "Folder");
  await act(() => ui.dialog().onConfirm());
  let moved;
  for (let i = 0; i < 2000 && !moved; i++) {
    const n = await readdir(join(a.trash, "Folder")).then(x => x.length, () => 0);
    if (n < 12000) moved = await rename(join(a.trash, "Folder"), join(a.files, "Folder")).then(() => "moved", e => e.code);
  }
  await pause(1200);
  say("R4 taken out half removed", { moved, trash: await a.left(), kept: await readdir(join(a.files, "Folder")).then(x => x.length, e => e.code), said: said(ui) });
});
test("R4: two names of one file", { skip }, async t => {
  for (const how of ["Empty Trash", "one after the other"]) {
    const a = await real(t);
    await writeFile(join(a.trash, "One"), "same"); await link(join(a.trash, "One"), join(a.trash, "Two"));
    const cache = a.openCache();
    const ui = await shownTrash(t, cache, 2);
    if (how === "Empty Trash") {
      await question(ui, () => ui.toolbar().trashActions.onEmpty());
    } else {
      await pressDelete(ui, "One"); await press(ui);
      await until(() => ui.table().rows.length === 1);
      await pressDelete(ui, "Two");
    }
    await rename(join(a.trash, "Two"), join(a.files, "Two"));
    await press(ui);
    say("R4 two names of one file", how, { trash: await a.left(), files: await readdir(a.files), said: said(ui) });
  }
});
test("R4: removed with no answer, then asked by the other window", { skip }, async t => {
  const a = await real(t);
  await a.throwAway("One", "one");
  const cache = a.openCache();
  const open_ = cache.openHomeTrash;
  let isLost = false;
  cache.openHomeTrash = async () => {
    const trash = await open_();
    return trash && { ...trash, fs: { ...trash.fs, removeFromTrash: async (...args) => {
      const answer = await trash.fs.removeFromTrash(...args);
      if (isLost) { isLost = false; throw new Error("lost"); }
      return answer;
    } } };
  };
  const windows = new FilesWindows(await database(t));
  const first = await shownTrash(t, cache, 1, windows), second = await shownTrash(t, cache, 1, windows);
  await pressDelete(first, "One"); await pressDelete(second, "One");
  isLost = true;
  await press(first); await press(second);
  say("R4 no answer, then the other window", { trash: await a.left(), first: said(first), second: said(second) });
});

test("R5: put back or taken out before the press, and before the question", { skip }, async t => {
  for (const when of ["the press", "the question"]) {
    const a = await real(t);
    for (const name of ["One", "Two"]) await a.throwAway(name, name);
    const cache = a.openCache();
    const ui = await shownTrash(t, cache, 2);
    await ui.select("One"); await ui.listFocus();
    if (when === "the press") await question(ui, () => ui.key("Backspace", true, true));
    await rename(join(a.trash, "One"), join(a.files, "One"));
    if (when === "the press") await press(ui);
    else await act(() => ui.key("Backspace", true, true));
    const soon = said(ui);
    await pause(1000);
    say("R5 gone before", when, { soon, said: said(ui), rows: ui.ids(), selected: ui.table().selected });
    if (ui.dialogs().length) await act(() => ui.dialog().onConfirm());
    await pressDelete(ui, "Two");
    say("R5 and the next", when, said(ui));
  }
});

test("R6: equal name, folder and minute", { skip }, async t => {
  for (const pick of [0, 1]) {
    const a = await real(t);
    while (new Date().getSeconds() > 50) await new Promise(r => setTimeout(r, 1000));
    await a.throwAway("Item", "first"); await new Promise(r => setTimeout(r, 1100)); await a.throwAway("Item", "second");
    const cache = a.openCache();
    const ui = await shownTrash(t, cache, 2);
    const texts = [];
    for (const id of ui.ids()) { await pressDelete(ui, id); texts.push(said(ui)); await act(() => ui.dialog().onCancel()); }
    const id = ui.ids()[pick], held = await readFile(join(a.trash, id), "utf8");
    await pressDelete(ui, id); await press(ui);
    const rest = await a.left();
    say("R6", { isSameText: texts[0] === texts[1], text: texts[pick], chosen: [id, held], left: rest, content: await readFile(join(a.trash, rest.files[0]), "utf8"), said: said(ui) });
    assert.notEqual(await readFile(join(a.trash, rest.files[0]), "utf8"), held);
  }
});

test("R7: the selection and the item under it", { skip }, async t => {
  for (const how of ["over it", "away for a while", "window shut"]) {
    const a = await real(t);
    for (const name of ["One", "Two"]) await a.throwAway(name, name);
    const cache = a.openCache();
    const windows = new FilesWindows(await database(t));
    let ui = await shownTrash(t, cache, 2, windows);
    await ui.select("One");
    await pause(50);
    if (how === "window shut") { ui.browser.flush?.(); }
    if (how === "away for a while") {
      await rename(join(a.trash, "One"), join(a.volume, "aside"));
      await until(() => !ui.ids().includes("One"));
      await writeFile(join(a.trash, "One"), "another");
      await until(() => ui.ids().includes("One"));
    } else if (how === "over it") {
      await writeFile(join(a.volume, "x"), "another"); await rename(join(a.volume, "x"), join(a.trash, "One"));
    } else {
      await act(() => ui.sidebar().onSelect(""));
      await pause(100);
      await writeFile(join(a.volume, "x"), "another"); await rename(join(a.volume, "x"), join(a.trash, "One"));
      await ui.openTrash();
    }
    await pause(900);
    say("R7", how, { selected: ui.table().selected });
    await ui.close();
  }
});
test("R2: the button", async t => {
  const account = await home(t);
  const ui = await trashScreen(t, account);
  for (const ask of [() => pressDelete(ui, "Notes.txt"), () => question(ui, () => ui.toolbar().trashActions.onEmpty())]) {
    await ask();
    const { isDestructive, isDefault, variant } = ui.button("files-removal-confirm");
    say("R2 button", said(ui).split(" |")[0], { isDestructive, isDefault, variant });
    await act(() => ui.dialog().onCancel());
  }
});

test("R7: the menu of a row whose item is replaced while it is open", { skip }, async t => {
  const a = await real(t);
  await writeFile(join(a.trash, "One"), "first");
  const ui = await shownTrash(t, a.openCache(), 1);
  await pause(300);
  const asked = ui.menu().entries(["One"]).map(e => e.value ?? "-");
  await writeFile(join(a.volume, "x"), "another, longer"); await rename(join(a.volume, "x"), join(a.trash, "One"));
  const before = JSON.stringify(ui.row("One").size);
  await until(() => JSON.stringify(ui.row("One").size) !== before);
  await question(ui, () => ui.menu().onAction("delete", ["One"]));
  const text = said(ui);
  await press(ui);
  say("R7 the menu", { asked, text, left: await a.left() });
});
test("R7: the selection after the next start", { skip }, async t => {
  const a = await real(t);
  for (const name of ["One", "Two"]) await a.throwAway(name, name);
  const db = await database(t), cache = a.openCache();
  const ui = await shownTrash(t, cache, 2, new FilesWindows(db));
  await ui.select("One"); await pause(400);
  const key = ui.browser.key;
  await act(() => ui.close?.toString());
  await writeFile(join(a.volume, "x"), "another"); 
  cache.close();
  await rename(join(a.volume, "x"), join(a.trash, "One"));
  const stored = db.raw.prepare("SELECT * FROM open_windows").all();
  const next = await screen(t, a.openCache(), new FilesWindows(db), key);
  await pause(1500);
  say("R7 the next start", { stored, selected: next.hasTrash() && next.texts().includes("another") , table: next.table().selected, rows: next.ids() });
});
test("R4: Trash removed by another hand, and the rest taken out after no answer", { skip }, async t => {
  for (const how of ["trash", "trash/files"]) {
    const a = await real(t);
    for (const name of ["One", "Two"]) await a.throwAway(name, name);
    const ui = await shownTrash(t, a.openCache(), 2);
    await question(ui, () => ui.toolbar().trashActions.onEmpty());
    await rm(join(a.volume, how), { recursive: true });
    await press(ui);
    say("R4 removed by another", how, said(ui));
  }
  const a = await real(t);
  for (const name of ["One", "Two", "Zed"]) await a.throwAway(name, name);
  const cache = a.openCache();
  const ui = await shownTrash(t, cache, 3);
  const [first, ...others] = ui.ids();
  await question(ui, () => ui.toolbar().trashActions.onEmpty());
  for (const name of others) await rename(join(a.trash, name), join(a.files, name));
  cache.openHomeTrash = async () => { throw Object.assign(new Error("EMFILE"), { code: "EMFILE" }); };
  await press(ui);
  say("R4 no answer, the rest taken out before", { first, files: await readdir(a.files), left: await a.left(), said: said(ui) });
});
