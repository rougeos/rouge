import assert from "node:assert/strict";
import native from "node:fs";
import { mkdir, mkdtemp, open, rename, rm, writeFile } from "node:fs/promises";
import { syncBuiltinESMExports } from "node:module";
import { join } from "node:path";
import { after, test } from "node:test";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";
import { build } from "esbuild";
import { createElement as h, startTransition, StrictMode, Suspense, useEffect, useLayoutEffect, useState, useSyncExternalStore } from "react";
import { act, create } from "react-test-renderer";
import { dialogRequest } from "../src/dialogRequest.ts";
import { FolderCache } from "../src/folderCache.ts";
import { folderRows } from "../src/folderRows.ts";

const app = fileURLToPath(new URL("..", import.meta.url));
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "files-item-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "selection.mjs");
await build({
  stdin: {
    contents: `
      export { LiveDb } from "@rouge-kit/live-query";
      export { FilesWindows } from "./src/windowState.ts";
      export { FolderCacheContext, useFolder } from "./src/useFolder.ts";
      export { useQuickLookItem } from "./src/useQuickLookItem.ts";
    `,
    resolveDir: app,
  },
  outfile: bundle,
  platform: "node",
  format: "esm",
  bundle: true,
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
});
const { LiveDb, FilesWindows, FolderCacheContext, useFolder, useQuickLookItem } = await import(pathToFileURL(bundle).href);
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const signal = new AbortController().signal;
const jpeg = "image/jpeg";
const size = { width: 32, height: 32 };

async function until(ready) {
  for (let i = 0; i < 250; i++) {
    if (ready()) return;
    await act(async () => { await delay(10); });
  }
  assert.fail("Selection did not settle");
}

async function session(t) {
  const home = await mkdtemp(join(dir, "home-"));
  const name = "First.jpg";
  const other = "Second.jpg";
  await writeFile(join(home, name), "first");
  await writeFile(join(home, other), "second");
  await writeFile(join(home, "note"), "");
  let event;
  t.mock.method(native, "watch", (path, options, notify) => {
    event = notify;
    return { close() {}, on() {} };
  });
  syncBuiltinESMExports();
  const handles = [];
  const cache = new FolderCache(home, undefined, async (parent, key) => {
    assert.ok(key === name || key === other);
    const file = await open(join(home, key), "r");
    const held = { get fd() { return file.fd; }, close: t.mock.fn(() => file.close()) };
    handles.push(held);
    return { kind: "opened", file: held, facts: await file.stat({ bigint: true }) };
  });
  const db = await LiveDb.open(":memory:");
  const browser = new FilesWindows(db).open();
  const caller = new AbortController();
  const attach = dialogRequest(cache, { kind: "open" }, caller.signal);
  const save = dialogRequest(cache, { kind: "save", name: "Draft" }, signal);
  function close() {
    attach.cancel();
    save.cancel();
    browser.finish("closed");
    db.raw.close();
    cache.close();
    t.mock.restoreAll();
    syncBuiltinESMExports();
    for (const file of handles) {
      assert.equal(file.fd, -1);
      assert.equal(file.close.mock.callCount(), 1);
    }
  }
  return { cache, browser, attach, save, caller, home, name, other, close, event: (...args) => event(...args) };
}

test("Open can leave during a read while Save and the browser follow their own rows", async t => {
  const { cache, browser, attach, save, caller, home, name, other, event, close } = await session(t);
  const started = Promise.withResolvers();
  const release = Promise.withResolvers();
  // Hold the first generated handle after the reader has handed it off.
  const acquire = cache.openForQuickLook.bind(cache);
  let first;
  t.mock.method(cache, "openForQuickLook", async (path, entry, active) => {
    const file = await acquire(path, entry, active);
    if (!first) {
      first = file;
      started.resolve(active);
      await release.promise;
    }
    return file;
  });
  const views = new Map();
  function Selection({ store, snapshot }) {
    const state = useSyncExternalStore(store.subscribe, store.get);
    const listing = snapshot ?? state?.snapshot;
    const { byName } = folderRows(listing, "ascending", "");
    const { item } = useQuickLookItem(cache, { size, snapshot: listing }, state, byName, jpeg, true);
    useLayoutEffect(() => { views.set(store, item); });
    return null;
  }
  function Browser() {
    return h(Selection, { store: browser, snapshot: useFolder("").snapshot });
  }
  let tree;
  await act(() => {
    tree = create(h(StrictMode, null, h(FolderCacheContext.Provider, { value: cache },
      h(Browser), h(Selection, { store: attach }), h(Selection, { store: save }))));
  });
  t.after(async () => {
    release.resolve();
    await act(() => tree?.unmount());
    close();
  });
  await until(() => attach.get()?.snapshot && save.get()?.snapshot);
  await act(() => {
    browser.update({ selected: [name] });
    attach.update(attach.get(), { selected: [name] });
    save.update(save.get(), { selected: [other] });
  });
  const initial = views.get(browser);
  const chosen = views.get(attach);
  const draft = views.get(save);
  assert.notEqual(initial.id, chosen.id);
  assert.equal(draft.name, other);
  const pending = chosen.open(signal);
  const active = await started.promise;
  await act(() => caller.abort());
  assert.equal(active.aborted, true);
  assert.equal(views.get(attach), undefined);
  release.resolve();
  await assert.rejects(pending, { name: "AbortError" });
  assert.equal(first.fd, -1);
  assert.equal(views.get(browser), initial);
  assert.equal(views.get(save), draft);

  const shown = await initial.open(signal);
  await act(async () => {
    await rename(join(home, "note"), join(home, "moved"));
    event("rename", "note");
    await cache.preload("");
  });
  await until(() => cache.get("")?.entries.some(row => row.name === "moved"));
  assert.equal(views.get(browser), initial);
  await act(async () => {
    await writeFile(join(home, "new"), "replacement");
    await rename(join(home, "new"), join(home, name));
    event("rename", name);
    await cache.preload("");
  });
  await until(() => views.get(browser)?.id && views.get(browser).id !== initial.id);
  await assert.rejects(initial.open(signal), { name: "AbortError" });
  assert.equal(views.get(save), draft);
  assert.equal(save.get().name, "Draft");
  assert.equal(shown.close.mock.callCount(), 0);
  await shown.close();
  assert.equal(shown.close.mock.callCount(), 1);
  const replacement = views.get(browser);
  await act(() => tree.unmount());
  tree = undefined;
  await assert.rejects(replacement.open(signal), { name: "AbortError" });
  await assert.rejects(draft.open(signal), { name: "AbortError" });
});

test("a browser and two requests share two background slots without reopening Quick Look", async t => {
  const { cache, browser, attach, save, caller, home, name, other, event, close } = await session(t);
  const views = new Map();
  const reads = [];
  const opened = [];
  const pending = store => reads.find(call => call.store === store);
  const readFor = store => request => {
    const work = Promise.withResolvers();
    reads.push({ ...request, store, resolve: work.resolve });
    return work.promise;
  };
  const readers = new Map([browser, attach, save].map(store => [store, readFor(store)]));
  function View({ store, snapshot }) {
    const state = useSyncExternalStore(store.subscribe, store.get);
    const listing = snapshot ?? state?.snapshot;
    const { byName } = folderRows(listing, "ascending", "");
    const [showing, show] = useState(false);
    const pictures = useQuickLookItem(cache, { size, snapshot: listing, read: readers.get(store) },
      state, byName, jpeg, showing);
    useLayoutEffect(() => {
      views.set(store, { ...pictures, show, row: key => pictures.picture(byName.get(key)) });
    });
    // The panel takes one handle per showing and owns it after handoff.
    useEffect(() => {
      if (pictures.item) opened.push(pictures.item.open(signal));
    }, [pictures.item?.id]);
    return null;
  }
  function Browser() {
    return h(View, { store: browser, snapshot: useFolder("").snapshot });
  }
  let tree;
  await act(() => {
    tree = create(h(StrictMode, null, h(FolderCacheContext.Provider, { value: cache },
      h(Browser), h(View, { store: attach }), h(View, { store: save }))));
  });
  t.after(async () => {
    await act(() => tree.unmount());
    for (const call of reads) call.resolve({ kind: "canceled" });
    for (const result of opened) {
      const file = await result;
      if (file.fd >= 0) await file.close();
    }
    close();
  });
  await until(() => attach.get()?.snapshot && save.get()?.snapshot);
  const table = () => views.get(browser);
  await act(() => {
    browser.update({ selected: [name] });
    save.update(save.get(), { name: "Keep.txt", selected: [other] });
    table().onRowsInView([name]);
    views.get(attach).onRowsInView([name]);
  });
  await until(() => reads.length === 2);
  await act(() => {
    views.get(save).onRowsInView([other]);
    table().show(true);
    caller.abort();
  });
  const first = table().item;
  const foreground = await opened[0];
  assert.equal(reads.length, 2);
  assert.equal(pending(attach).signal.aborted, true);
  assert.equal(pending(browser).signal.aborted, false);
  const late = { release: t.mock.fn() };
  pending(attach).resolve({ kind: "picture", image: late });
  await until(() => pending(save));
  assert.equal(late.release.mock.callCount(), 1);
  assert.equal(pending(attach).file.fd, -1);
  assert.ok(reads.every(call => call.isBackground));
  pending(save).resolve({ kind: "noRoom" });
  const image = { release: t.mock.fn() };
  pending(browser).resolve({ kind: "picture", image });
  await until(() => table().item?.thumbnail === image && pending(save).file.fd === -1);
  assert.equal(table().row(name), image);
  assert.equal(views.get(save).row(other), undefined);
  assert.equal(table().item.id, first.id);
  await act(() => {
    table().onRowsInView([]);
    views.get(save).onRowsInView([other]);
  });
  assert.equal(table().row(name), undefined);
  assert.equal(table().item.thumbnail, image);
  assert.equal(image.release.mock.callCount(), 0);
  assert.equal(reads.length, 3);
  assert.equal(opened.length, 1);
  await foreground.close();

  await act(() => table().onRowsInView([name]));
  await until(() => reads.length === 4);
  await act(async () => {
    await writeFile(join(home, "incoming"), "replacement");
    await rename(join(home, "incoming"), join(home, name));
    event("rename", name);
    await cache.preload("");
  });
  await until(() => reads.length === 5 && opened.length === 2);
  assert.equal(reads[3].signal.aborted, true);
  assert.notEqual(table().item.id, first.id);
  assert.equal(table().item.thumbnail, undefined);
  await assert.rejects(first.open(signal), { name: "AbortError" });
  const stale = { release: t.mock.fn() };
  reads[3].resolve({ kind: "picture", image: stale });
  await until(() => stale.release.mock.callCount() === 1);
  const next = await opened[1];
  await act(() => table().show(false));
  assert.equal(table().item, undefined);
  assert.equal(reads[4].signal.aborted, false);
  // Scrolling and completion can happen before another React commit.
  const abandoned = { release: t.mock.fn() };
  await act(() => {
    table().onRowsInView([]);
    assert.equal(reads[4].signal.aborted, true);
    reads[4].resolve({ kind: "picture", image: abandoned });
  });
  await until(() => abandoned.release.mock.callCount() === 1);
  assert.equal(table().row(name), undefined);
  await act(() => table().onRowsInView([name]));
  await until(() => reads.length === 6);
  const replacement = { release: t.mock.fn() };
  reads[5].resolve({ kind: "picture", image: replacement });
  await until(() => table().row(name) === replacement);
  assert.equal(table().item, undefined);
  assert.equal(opened.length, 2);
  assert.equal(save.get().name, "Keep.txt");
  assert.equal(next.close.mock.callCount(), 0);
  await next.close();
});

for (const nextSize of [size, { width: 48, height: 32 }, { width: 32, height: 48 }]) {
  const anotherDialog = nextSize === size;
  const change = anotherDialog ? "a new dialog" : `a resize to ${nextSize.width} × ${nextSize.height}`;
  test(`a mounted view drops its old row picture on ${change}`, async t => {
    const entry = { name: "Image.jpg", kind: "file" };
    const snapshot = { entries: [entry] };
    const byName = new Map([[entry.name, entry]]);
    const cache = { readThumbnail: async (path, row, active, read) => read({}) };
    const calls = [];
    const image = { release: t.mock.fn() };
    const read = async request => {
      calls.push(request.size);
      return calls.length === 1 ? { kind: "picture", image } : { kind: "noRoom" };
    };
    let tree, current;
    function Table({ picture, onRowsInView, report }) {
      const row = picture(entry);
      useLayoutEffect(() => {
        current = { row, onRowsInView };
      }, [row, onRowsInView]);
      useLayoutEffect(() => {
        if (report) onRowsInView([entry.name]);
      }, [report, onRowsInView]);
      return null;
    }
    function View({ state, report, size }) {
      const table = useQuickLookItem(cache, { snapshot, size, read }, state, byName, jpeg, false);
      return state && h(Table, { ...table, report });
    }
    const state = { path: "", selected: [] };
    await act(() => { tree = create(h(View, { state, size, report: true })); });
    t.after(() => act(() => tree.unmount()));
    await until(() => current.row === image);
    assert.equal(calls.length, 1);

    if (anotherDialog) {
      const previous = current.onRowsInView;
      await act(() => tree.update(h(View, { size })));
      await act(() => tree.update(h(View, { state: { ...state }, size })));
      assert.equal(calls.length, 1);
      await act(() => previous([entry.name]));
      assert.equal(calls.length, 1);
      await act(() => current.onRowsInView([entry.name]));
    } else {
      await act(() => tree.update(h(View, { state, size: nextSize })));
    }
    await until(() => calls.length === 2);
    assert.deepEqual(calls, [size, nextSize]);
    assert.equal(current.row, undefined);
    assert.equal(image.release.mock.callCount(), 0);
  });
}

test("only a commit can retire a showing, including with equal labels in Strict Mode", async () => {
  const bytes = { name: "\0ff2e6a7067", label: "\\xFF.jpg", kind: "file" };
  const literal = { name: bytes.label, kind: "file" };
  const folder = { name: "Work", kind: "directory" };
  const listing = { entries: [bytes, literal, folder] };
  const never = new Promise(() => {});
  const lookups = [];
  const thumbnail = {};
  const thumbnails = { size, snapshot: listing, read: async () => ({ kind: "picture", image: thumbnail }) };
  const started = Promise.withResolvers();
  const gate = Promise.withResolvers();
  let opens = 0, closes = 0;
  const reader = {
    async readThumbnail(path, entry, signal, read) {
      lookups.push(entry);
      return read({});
    },
    async openForQuickLook(path, entry, active) {
      opens++;
      assert.equal(entry, bytes);
      started.resolve(active);
      await gate.promise;
      return { fd: 1, close: async () => { closes++; } };
    },
  };
  let tree, set, item, showRows;
  let attempts = 0, speculative;
  function View() {
    const [choice, update] = useState({});
    const { path = "", selected = [bytes.name], search = "", isShowing = true } = choice;
    const { byName } = folderRows(listing, "ascending", search);
    const next = useQuickLookItem(reader, thumbnails, { path, selected }, byName, jpeg, isShowing);
    useLayoutEffect(() => { set = update; item = next.item; showRows = next.onRowsInView; });
    if (choice.isSuspended) {
      attempts++;
      speculative = next.item;
      throw never;
    }
    return null;
  }
  await act(() => { tree = create(h(StrictMode, null, h(Suspense, { fallback: null }, h(View)))); });
  const initial = item;
  const pending = initial.open(signal);
  const active = await started.promise;
  await act(() => showRows([bytes.name]));
  await until(() => item?.thumbnail);
  assert.equal(item.id, initial.id);
  assert.equal(item.thumbnail, thumbnail);
  assert.equal(active.aborted, false);
  assert.equal(opens, 1);
  const withThumbnail = item;
  await act(() => showRows([]));
  assert.equal(item, withThumbnail);
  const before = lookups.length;
  await act(() => startTransition(() => set({ selected: [literal.name], isSuspended: true })));
  assert.ok(attempts > 0);
  await assert.rejects(speculative.open(signal), { name: "AbortError" });
  assert.equal(opens, 1);
  assert.equal(lookups.length, before);
  assert.equal(active.aborted, false);
  assert.equal(item, withThumbnail);
  await act(() => set({ selected: [literal.name] }));
  assert.equal(active.aborted, true);
  assert.equal(item.name, initial.name);
  assert.notEqual(item.id, initial.id);
  gate.resolve();
  await assert.rejects(pending, { name: "AbortError" });
  assert.equal(closes, 1);

  const selected = [literal.name];
  const shown = item;
  await act(() => set({ path: "Other", selected }));
  assert.notEqual(item.id, shown.id);
  await assert.rejects(shown.open(signal), { name: "AbortError" });
  for (const change of [{ search: "work" }, { selected: [] }, { selected: [literal.name, bytes.name] },
    { selected: [folder.name] }, { isShowing: false }]) {
    const previous = item;
    await act(() => set(change));
    assert.equal(item, undefined);
    await assert.rejects(previous.open(signal), { name: "AbortError" });
    await act(() => set({ selected }));
    assert.notEqual(item.id, previous.id);
  }
  await act(() => tree.unmount());
});

test("the shell stays mounted through a step and a same-name refresh", async () => {
  const first = { name: "First.jpg", kind: "file" };
  const second = { name: "Next.jpg", kind: "file" };
  const refreshed = { ...second };
  const commits = [];
  const opens = [];
  let mounts = 0, unmounts = 0;
  const reader = {
    async openForQuickLook(path, entry) {
      opens.push(entry);
      return { fd: 1, close: async () => {} };
    },
  };
  function Shell({ item }) {
    useLayoutEffect(() => {
      mounts++;
      return () => { unmounts++; };
    }, []);
    useLayoutEffect(() => { commits.push(item); }, [item.id]);
    return null;
  }
  function View({ entry }) {
    const state = { path: "", selected: [entry.name] };
    const snapshot = { entries: [entry] };
    const { item } = useQuickLookItem(reader, { size, snapshot }, state, new Map([[entry.name, entry]]), jpeg, true);
    return item && h(Shell, { item });
  }
  let tree;
  await act(() => { tree = create(h(View, { entry: first })); });
  await act(() => tree.update(h(View, { entry: second })));
  const afterStep = mounts;
  await act(() => tree.update(h(View, { entry: refreshed })));
  assert.deepEqual([afterStep, mounts, unmounts], [1, 1, 0]);
  assert.deepEqual(commits.map(item => item.name), [first.name, second.name, refreshed.name]);
  assert.equal(new Set(commits.map(item => item.id)).size, 3);
  await assert.rejects(commits[0].open(signal), { name: "AbortError" });
  await assert.rejects(commits[1].open(signal), { name: "AbortError" });
  await (await commits[2].open(signal)).close();
  assert.deepEqual(opens, [refreshed]);
  await act(() => tree.unmount());
  assert.equal(unmounts, 1);
});
