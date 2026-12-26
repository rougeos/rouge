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
import { folderWriter } from "./folderWriter.mjs";
import { chooserWindows, fileRequestServer } from "./chooserInput.mjs";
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
      export { useDialogRows } from "./src/useDialogRows.ts";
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
const { LiveDb, FilesWindows, FolderCacheContext, useFolder, useDialogRows, useQuickLookItem } = await import(pathToFileURL(bundle).href);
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

async function choosers(t, read) {
  const { cache, home, name, other, event, close } = await session(t);
  const filters = [
    { name: "Pictures", kinds: [], patterns: ["*.jpg"] },
    { name: "Second", kinds: [], patterns: [other] },
  ];
  const gate = Promise.withResolvers();
  let paused = false;
  const match = async names => {
    if (paused) await gate.promise;
    return { kind: "matched", matches: { fits: (row, index) => index ? names[row] === other : names[row].endsWith(".jpg") } };
  };
  const proof = key => ({ kind: "identified", identity: Buffer.from(key) });
  const identify = async (_, names) => ({ directory: proof("home"), entries: names.map(proof) });
  const { server, get } = fileRequestServer({
    cache,
    requestDialog: (dialog, signal, check) => dialogRequest(cache, dialog, signal, match, { identify, check }),
  });
  const pins = [];
  const requests = ["open", "save"].map(kind => {
    const caller = new AbortController();
    const answer = server.choose({
      kind, id: kind, filters, ...(kind === "save" ? { name: "note" } : { picks: "files", allowsSeveral: true }),
    }, {
      signal: caller.signal,
      async pinChoice(pick) {
        pins.push(pick);
        return { kind: "pinned", choice: {} };
      },
      releaseChoice() {},
    });
    const { dialog } = get().find(view => view.id === kind);
    return { caller, answer, dialog };
  });
  const inputs = await chooserWindows(...get());
  requests.forEach((request, i) => {
    inputs[i].shown();
    request.input = inputs[i].input;
  });
  function View({ request, state }) {
    const [showing, show] = useState(false);
    const table = useDialogRows(request.dialog, state, cache, size, showing, read);
    useLayoutEffect(() => {
      const confirm = replace => request.input(() => table.links.confirm(replace));
      request.current = { ...table, show, links: { ...table.links, confirm } };
      return () => { request.current = undefined; };
    });
    return null;
  }
  function Chooser({ request }) {
    const { subscribe, get } = request.dialog;
    const state = useSyncExternalStore(subscribe, get);
    return state && h(View, { request, state });
  }
  let tree;
  await act(() => {
    tree = create(requests.map((request, key) => h(Chooser, { key, request })));
  });
  t.after(async () => {
    gate.resolve();
    await act(() => tree.unmount());
    for (const request of requests) request.caller.abort();
    await Promise.all(requests.map(request => request.answer));
    close();
  });
  await until(() => requests.every(r => r.dialog.get()?.snapshot && !r.dialog.get().isMatching));
  const refresh = async () => act(async () => {
    await writeFile(join(home, "new"), "");
    event("rename", "new");
    await cache.preload("");
  });
  const [attach, save] = requests;
  return {
    attach, save, cache, name, other, pins, proof, home, refresh,
    unmount: () => tree.unmount(), pause: () => { paused = true; }, resume: gate.resolve,
  };
}

test("chooser Select All keeps 1,001 files without submitting and pins exactly 1,000 after search", async t => {
  const { attach, name, other, home, refresh, pins, proof } = await choosers(t);
  const { dialog } = attach;
  const extra = Array.from({ length: 999 }, (_, i) => `First${i + 1}.jpg`);
  await mkdir(join(home, "First Photos"));
  for (const file of extra) await writeFile(join(home, file), "");
  await refresh();
  await until(() => attach.current.rows.length === 1002);
  await act(() => attach.current.links.selectAll());
  await act(() => attach.current.links.confirm());
  assert.deepEqual(dialog.get().selected, [name, ...extra, other]);
  assert.deepEqual(pins, []);

  await act(() => attach.current.links.select([]));
  const stale = attach.current.links;
  await act(() => {
    dialog.setFilter(dialog.get(), 1);
    stale.selectAll();
  });
  assert.deepEqual(dialog.get().selected, []);
  await act(() => attach.current.links.selectAll());
  assert.deepEqual(dialog.get().selected, [other]);
  await act(() => dialog.setFilter(dialog.get(), 0));
  await act(() => attach.current.navigation.setSearch("first"));
  await act(() => attach.current.links.selectAll());
  assert.deepEqual(dialog.get().selected, [name, ...extra]);
  await act(() => attach.current.links.confirm());
  assert.equal(dialog.get(), undefined);
  assert.deepEqual(await attach.answer, { kind: "chosen", choice: {}, filter: 0 });
  assert.deepEqual(pins, [{
    folder: Buffer.from(home), folderIdentity: proof("home"),
    items: [name, ...extra].map(key => ({ name: Buffer.from(key), identity: proof(key) })),
  }]);
});

test("Attach explains the limit and asks for a fresh selection when filtering leaves 1,000 files", async t => {
  const { attach, save, name, other, home, refresh, pins, proof, cache } = await choosers(t);
  const { dialog } = attach;
  const observe = t.mock.method(cache, "observeChoice");
  const extra = Array.from({ length: 998 }, (_, i) => `First${i + 1}.jpg`);
  for (const file of extra) await writeFile(join(home, file), "");
  await rm(join(home, "note")); // refresh adds one non-picture file.
  await refresh();
  await until(() => attach.current.rows.length === 1000);
  await act(() => dialog.setFilter(dialog.get(), undefined));
  assert.equal(attach.current.links.openChoice, undefined);
  await act(() => attach.current.links.selectAll());
  const large = dialog.get();
  await act(() => attach.current.links.confirm());
  assert.equal(large.selected.length, 1001);
  assert.equal(dialog.get(), large);
  assert.deepEqual(pins, []);
  assert.deepEqual(attach.current.links.openChoice, { kind: "tooMany", limit: 1000 });
  assert.equal(save.current.links.openChoice, undefined);

  const files = [name, ...extra, other];
  await act(() => dialog.setFilter(large, 0));
  assert.deepEqual(dialog.get().selected, files);
  assert.deepEqual(attach.current.links.openChoice, { kind: "reselect" });
  await act(() => attach.current.links.confirm());
  assert.equal(observe.mock.callCount(), 0);
  assert.deepEqual(pins, []);
  await act(() => attach.current.links.selectAll());
  assert.deepEqual(attach.current.links.openChoice, { kind: "eligible" });
  await act(() => attach.current.links.confirm());
  assert.equal(observe.mock.callCount(), 1);
  assert.equal(dialog.get(), undefined);
  assert.deepEqual(await attach.answer, { kind: "chosen", choice: {}, filter: 0 });
  assert.deepEqual(pins, [{
    folder: Buffer.from(home), folderIdentity: proof("home"),
    items: files.map(key => ({ name: Buffer.from(key), identity: proof(key) })),
  }]);
});

test("Open choice asks again only if the current observation fails", async t => {
  const { attach, name, other, pins, cache } = await choosers(t);
  const late = Promise.withResolvers();
  const observe = t.mock.method(cache, "observeChoice");
  observe.mock.mockImplementationOnce(async () => undefined);
  observe.mock.mockImplementationOnce(() => late.promise, 1);
  await act(async () => { attach.current.links.select([name]); });
  assert.deepEqual(attach.current.links.openChoice, { kind: "reselect" });
  await act(() => attach.current.links.confirm());
  assert.deepEqual(pins, []);
  await act(() => attach.current.links.select([name]));
  await act(() => attach.current.links.select([other]));
  await act(async () => { late.resolve(undefined); });
  assert.deepEqual(attach.current.links.openChoice, { kind: "eligible" });
  await act(() => attach.current.links.confirm());
  assert.equal(attach.dialog.get(), undefined);
  assert.equal(pins.length, 1);
  assert.deepEqual(pins[0].items.map(item => item.name), [Buffer.from(other)]);
});

test("Attach preview compares selected files without reordering or observing them again", async t => {
  const { attach, save, cache, name, other, pins, proof, home } = await choosers(t);
  const { dialog } = attach;
  const observe = t.mock.method(cache, "observeChoice");
  await act(() => {
    attach.current.links.select([name, other]);
    attach.current.show(true);
    save.current.links.select([name]);
    save.current.show(true);
  });
  const state = dialog.get();
  const draft = save.dialog.get();
  const target = { request: dialog, snapshot: state.snapshot, name };
  assert.equal(state.snapshot, draft.snapshot);
  assert.equal(attach.current.item, undefined);
  await act(() => attach.current.show(target));
  const first = attach.current.item;
  assert.equal(first?.name, name);
  await act(() => attach.current.show({ ...target, name: other }));
  const next = attach.current.item;
  assert.equal(next.name, other);
  await assert.rejects(first.open(signal), { name: "AbortError" });
  assert.equal(dialog.get(), state);

  await act(() => { dialog.update(state, { direction: "descending" }); });
  assert.deepEqual(attach.current.rows.map(row => row.name), [other, name]);
  assert.equal(attach.current.item.id, next.id);
  await act(() => attach.current.show(false));
  assert.equal(attach.current.item, undefined);
  await assert.rejects(next.open(signal), { name: "AbortError" });
  assert.deepEqual(dialog.get().selected, [name, other]);
  assert.deepEqual(pins, []);
  await act(() => attach.current.links.confirm());
  assert.equal((await attach.answer).kind, "chosen");
  assert.equal(observe.mock.callCount(), 1);
  assert.deepEqual(pins, [{
    folder: Buffer.from(home), folderIdentity: proof("home"),
    items: [name, other].map(key => ({ name: Buffer.from(key), identity: proof(key) })),
  }]);
  assert.equal(save.dialog.get(), draft);
  assert.equal(save.current.item.name, name);
  assert.equal(draft.name, "note");
});

test("Attach preview rejects another request and never switches silently to the remaining file", async t => {
  const { attach, save, name, other, pins } = await choosers(t);
  const { dialog } = attach;
  await act(() => attach.current.links.select([name, other]));
  const target = { request: dialog, snapshot: dialog.get().snapshot, name };
  assert.equal(save.dialog.get().snapshot, target.snapshot);
  await act(() => attach.current.show({ ...target, request: save.dialog }));
  assert.equal(attach.current.item, undefined);
  await act(() => attach.current.show(target));
  assert.equal(attach.current.item?.name, name);
  await act(() => dialog.setFilter(dialog.get(), 1));
  assert.deepEqual(dialog.get().selected, [other]);
  assert.equal(attach.current.item, undefined);
  await act(() => dialog.setFilter(dialog.get(), 0));
  assert.equal(attach.current.item, undefined);
  await act(() => attach.current.show(true));
  assert.equal(attach.current.item.name, other);
  assert.deepEqual(pins, []);
});

test("Attach preview ends on a new listing even when it reuses the same row", async t => {
  const { attach, name, other, pause, resume, refresh, pins } = await choosers(t);
  const { dialog } = attach;
  await act(() => attach.current.links.select([name, other]));
  const target = { request: dialog, snapshot: dialog.get().snapshot, name };
  const row = attach.current.rows[0];
  await act(() => attach.current.show(target));
  const old = attach.current.item;
  assert.equal(old?.name, name);
  pause();
  await refresh();
  await until(() => dialog.get().isMatching);
  assert.equal(attach.current.item, undefined);
  await act(async () => { resume(); });
  await until(() => !dialog.get().isMatching);
  assert.notEqual(dialog.get().snapshot, target.snapshot);
  assert.equal(attach.current.rows[0], row);
  assert.equal(attach.current.item, undefined);
  await assert.rejects(old.open(signal), { name: "AbortError" });
  await act(() => attach.current.links.confirm());
  assert.deepEqual(pins, []);
});

test("chooser rows hide pictures while a refreshed listing waits for the filter, then narrow by search", async t => {
  const { cache, save, name, other, pause, resume, refresh } = await choosers(t);
  const read = t.mock.method(cache, "readThumbnail", async () => undefined);
  await act(() => {
    save.current.links.select([name]);
    save.current.show(true);
  });
  const old = save.current.item;
  assert.equal(old.name, name);
  pause();
  await refresh();
  await until(() => save.dialog.get().isMatching);
  assert.deepEqual(save.dialog.get().selected, [name]);
  assert.deepEqual(save.current.rows, []);
  assert(save.current.links.isDisabled(name));
  assert.equal(save.current.item, undefined);
  await assert.rejects(old.open(signal), { name: "AbortError" });
  await act(async () => { resume(); });
  await until(() => !save.dialog.get().isMatching);
  assert.equal(save.current.item.name, name);
  await act(() => save.current.navigation.setSearch("second"));
  assert.deepEqual(save.current.rows.map(row => row.name), [other]);
  assert(save.current.links.isDisabled(name));
  assert.equal(save.current.item, undefined);
  const rows = save.current.rows;
  await act(async () => { save.current.onRowsInView([name, other]); });
  assert.equal(save.current.rows, rows);
  assert.deepEqual(read.mock.calls.map(call => call.arguments[1]), rows);
  assert.equal(save.dialog.get().name, "note");
});

test("chooser thumbnails keep their retry through a filter change until the full listing changes", async t => {
  const { cache, save, other, refresh } = await choosers(t);
  const read = t.mock.method(cache, "readThumbnail", async () => ({ kind: "staleListing" }));
  const first = save.dialog.get();
  await act(async () => { save.current.onRowsInView([other]); });
  assert.equal(read.mock.callCount(), 1);
  await act(async () => { save.dialog.setFilter(first, 1); });
  assert.equal(save.dialog.get().snapshot, first.snapshot);
  assert.notEqual(save.dialog.get().visible, first.visible);
  assert.equal(read.mock.callCount(), 1);
  await act(async () => { save.dialog.setFilter(save.dialog.get(), undefined); });
  assert.equal(read.mock.callCount(), 1);
  await refresh();
  await until(() => read.mock.callCount() === 2);
  assert.notEqual(save.dialog.get().snapshot, first.snapshot);
  assert.equal(read.mock.calls[1].arguments[1], read.mock.calls[0].arguments[1]);
});

test("Save retries a contradictory first read of a typed name without accepting Replace", async t => {
  const { save, name, cache, pins, proof } = await choosers(t);
  const { dialog } = save;
  const reads = t.mock.method(cache, "observeSaveName");
  const first = Promise.withResolvers();
  reads.mock.mockImplementationOnce(() => first.promise);
  t.mock.timers.enable({ apis: ["setTimeout"] });
  await act(() => { dialog.update(dialog.get(), { name }); });
  await act(() => { t.mock.timers.tick(300); });
  await act(() => dialog.setFilter(dialog.get(), 1));
  assert.equal(save.current.links.reviewDestination, undefined);
  await act(async () => { first.resolve({ directory: proof("home"), entries: [{ kind: "missing" }] }); });
  await act(() => { t.mock.timers.tick(1000); });
  t.mock.timers.reset();
  assert.equal(reads.mock.callCount(), 1);
  assert.equal(typeof save.current.links.reviewDestination, "function");
  assert.equal(dialog.get().filter, 1);
  assert.equal(dialog.get().name, name);
  assert(save.current.links.isDisabled(name));
  const retry = save.current.links;
  await act(retry.reviewDestination);
  assert.equal(save.current.links.reviewDestination, undefined);
  assert.equal(await retry.confirm(), undefined);
  assert.equal(await save.current.links.confirm("replace"), undefined);
  assert.equal(await save.current.links.confirm(), "askReplace");
  assert.deepEqual(pins, []);
  await act(() => save.current.links.confirm("replace"));
  assert.deepEqual(await save.answer, { kind: "chosen", choice: {}, filter: 1 });
  assert.equal(reads.mock.callCount(), 2);
  assert.deepEqual(pins[0].items, [{ name: Buffer.from(name), identity: proof(name) }]);
});

test("Save review after another dialog creates a folder keeps the hidden conflict and the draft", {
  skip: process.platform !== "linux",
}, async t => {
  const { save, attach, cache, other, home, proof, pins, pause, resume } = await choosers(t);
  folderWriter(t, cache);
  const sibling = dialogRequest(cache, { kind: "save", name: "Other" }, new AbortController().signal);
  t.after(() => sibling.cancel());
  await until(() => sibling.get().snapshot);
  await act(() => save.current.links.select([other]));
  const before = save.current.links;
  assert.equal(await before.confirm(), "askReplace");
  const reads = t.mock.method(cache, "observeSaveName");
  pause();
  await act(() => cache.createFolder(sibling.get().path, "Album"));
  await until(() => save.dialog.get().isMatching);
  assert.equal(save.current.links.reviewDestination, undefined);
  await act(async () => { resume(); });
  await until(() => !save.dialog.get().isMatching);
  const shown = save.dialog.get();
  assert.deepEqual([shown.path, shown.filter, shown.name, shown.selected], ["", 0, "note", [other]]);
  assert(save.current.links.isDisabled("note"));
  assert.equal(await before.confirm("replace"), undefined);
  assert.equal(await save.current.links.confirm(), undefined);
  assert.equal(reads.mock.callCount(), 0);
  assert.deepEqual(pins, []);
  const stale = save.current.links.reviewDestination;
  assert.equal(typeof stale, "function");
  assert.equal(attach.current.links.reviewDestination, undefined);

  await act(() => save.dialog.setFilter(shown, 1));
  await act(stale);
  assert.equal(reads.mock.callCount(), 0);
  const current = save.current.links;
  await act(current.reviewDestination);
  assert.equal(save.current.links.reviewDestination, undefined);
  assert.equal(await current.confirm(), undefined);
  assert.equal(await save.current.links.confirm("replace"), undefined);
  assert.equal(await save.current.links.confirm(), "askReplace");
  assert.deepEqual(pins, []);
  await act(() => save.current.links.confirm("replace"));
  assert.equal((await save.answer).kind, "chosen");
  assert.equal(reads.mock.callCount(), 1);
  assert.deepEqual(pins, [{
    folder: Buffer.from(home), folderIdentity: proof("home"), items: [{ name: Buffer.from("note"), identity: proof("note") }],
  }]);
  assert.equal(sibling.get().name, "Other");
});

test("chooser cancellation retires late pixels while Save keeps its own preview and exact hidden draft", async t => {
  const pending = Promise.withResolvers();
  const image = { release: t.mock.fn() };
  let held;
  const { attach, save, name, other, pins, proof, home } = await choosers(t, request => {
    held = request;
    return pending.promise;
  });
  await act(() => {
    attach.current.links.select([name]);
    attach.current.show(true);
    attach.current.onRowsInView([name]);
    save.current.links.select([other]);
    save.current.show(true);
  });
  await until(() => held);
  assert.equal(attach.current.item.name, name);
  const item = save.current.item;
  assert.equal(item.name, other);
  assert.equal(item.kind, jpeg);
  await act(() => attach.caller.abort());
  assert.equal((await attach.answer).kind, "canceled");
  assert(held.signal.aborted);
  pending.resolve({ kind: "picture", image });
  await until(() => held.file.fd === -1 && image.release.mock.callCount() === 1);
  assert.equal(save.current.item, item);
  const state = save.dialog.get();
  await act(() => save.current.show(false));
  assert.equal(save.current.item, undefined);
  assert.equal(save.dialog.get(), state);
  assert.deepEqual(state.selected, [other]);
  assert.equal(state.name, "note");
  assert(save.current.links.isDisabled("note"));
  const old = save.current.links;
  assert.equal(await old.confirm(), "askReplace");
  await act(() => save.dialog.setFilter(state, 1));
  await old.confirm("replace");
  await save.current.links.confirm("replace");
  assert.deepEqual(pins, []);
  assert.equal(await save.current.links.confirm(), "askReplace");
  await act(() => save.current.links.confirm("replace"));
  assert.equal((await save.answer).kind, "chosen");
  assert.deepEqual(pins, [{
    folder: Buffer.from(home), folderIdentity: proof("home"), items: [{ name: Buffer.from("note"), identity: proof("note") }],
  }]);
});

const linux = { skip: process.platform !== "linux" };

for (const outcome of ["confirmed", "unproven", "replaced"]) {
  test("Save selects only the verified folder in the same listing (" + outcome + ")", async t => {
    const { save, cache, name, pins, home } = await choosers(t);
    const create = t.mock.method(cache, "createFolder", async (path, key) => {
      await mkdir(join(home, key));
      await cache.prepareForOpen(path);
      const verified = cache.get(path);
      if (outcome === "replaced") {
        await rename(join(home, key), join(home, "Moved"));
        await mkdir(join(home, key));
        await cache.prepareForOpen(path);
        assert.notEqual(cache.get(path), verified);
      }
      return outcome === "unproven" ? undefined : verified;
    });
    await act(() => save.current.links.select([name]));
    const isVerified = outcome === "confirmed";
    await act(async () => {
      assert.equal(await save.current.createFolder("Album"), isVerified ? "selected" : "created");
    });
    assert.equal(create.mock.callCount(), 1);
    assert.deepEqual(save.dialog.get().selected, isVerified ? ["Album"] : [name]);
    assert.equal(save.dialog.get().name, "note");
    assert.deepEqual(pins, []);
  });
}

test("Save folder waits for Open, then checks the retained draft separately in the displayed directory", linux, async t => {
  const { attach, save, name, pins, proof, home, cache } = await choosers(t);
  folderWriter(t, cache);
  await act(() => save.current.links.select([name]));
  const stale = save.current;
  await act(() => save.current.show(true));
  assert.equal(save.current.item.name, name);
  assert.equal(await attach.current.createFolder("Ignored"), "inactive");
  assert.equal(await stale.createFolder("Ignored"), "inactive");
  assert.equal(await save.current.links.confirm(), "askReplace");
  await act(async () => {
    await assert.rejects(save.current.createFolder(name), { code: "EEXIST" });
    await assert.rejects(save.current.createFolder("../bad"), { code: "EINVAL" });
  });
  assert.deepEqual(save.dialog.get().selected, [name]);
  await act(() => save.current.links.confirm("replace"));
  assert.deepEqual(pins, []);
  await act(async () => assert.equal(await save.current.createFolder("Album"), "selected"));
  assert.equal(save.current.item, undefined);
  assert.equal(save.dialog.get().path, "");
  assert.deepEqual(save.dialog.get().selected, ["Album"]);
  assert.equal(attach.dialog.get().snapshot, save.dialog.get().snapshot);
  assert.deepEqual(attach.dialog.get().selected, []);
  assert.ok(attach.current.links.isOpenable("Album"));
  assert.deepEqual(pins, []);

  // A name is not a receipt for mkdir. Open visits the displayed folder
  // and Save must check its contents, including a file that now exists.
  await rename(join(home, "Album"), join(home, "Previous"));
  await mkdir(join(home, "Album"));
  await writeFile(join(home, "Album", "note"), "existing");
  const observe = cache.observeSaveName.bind(cache);
  const inode = async file => proof(String((await file.stat()).ino));
  t.mock.method(cache, "observeSaveName", (path, name, shown, signal) =>
    observe(path, name, shown, signal, async (directory, keys) => ({
      directory: await inode(directory), entries: keys.map(proof),
    })));
  await act(() => save.current.links.open(["Album"]));
  await until(() => save.dialog.get().path === "Album" && save.dialog.get().snapshot && !save.dialog.get().isMatching);
  assert.equal(save.dialog.get().name, "note");
  assert.equal(save.dialog.get().filter, 0);
  assert.deepEqual(save.dialog.get().selected, []);
  assert.equal(await save.current.links.confirm(), "askReplace");
  assert.deepEqual(pins, []);
  await act(() => save.current.links.confirm("replace"));
  assert.equal((await save.answer).kind, "chosen");
  assert.deepEqual(pins, [{
    folder: Buffer.from(join(home, "Album")),
    folderIdentity: proof(String((await native.promises.stat(join(home, "Album"))).ino)),
    items: [{ name: Buffer.from("note"), identity: proof("note") }],
  }]);
});

test("Save folder selects only a visible directory, leaving search and a failed refresh alone", linux, async t => {
  const { save, home, cache, pins } = await choosers(t);
  folderWriter(t, cache);
  await act(() => save.current.navigation.setSearch("art"));
  await act(async () => assert.equal(await save.current.createFolder("Private"), "created"));
  assert.deepEqual(save.dialog.get().selected, []);
  await act(async () => assert.equal(await save.current.createFolder("Art"), "selected"));
  assert.deepEqual(save.dialog.get().selected, ["Art"]);
  assert.equal(save.current.navigation.search, "art");
  const create = cache.createFolder.bind(cache);
  t.mock.method(cache, "createFolder", async (path, name) => {
    const confirmed = await create(path, name);
    await rename(join(home, name), join(home, "Moved"));
    await writeFile(join(home, name), "");
    await cache.prepareForOpen(path);
    return confirmed;
  }, { times: 1 });
  await act(async () => assert.equal(await save.current.createFolder("Cart.jpg"), "created"));
  assert.deepEqual(save.dialog.get().selected, ["Art"]);
  assert.equal(save.current.rows.find(row => row.name === "Cart.jpg").kind, "file");
  t.mock.method(native.promises, "readdir", async () => { throw Object.assign(new Error(), { code: "EIO" }); });
  syncBuiltinESMExports();
  await act(async () => assert.equal(await save.current.createFolder("Chart"), "created"));
  assert.equal(save.dialog.get().snapshot.error, "EIO");
  assert.ok((await native.promises.stat(join(home, "Chart"))).isDirectory());
  assert.deepEqual(save.dialog.get().selected, ["Art"]);
  assert.deepEqual(pins, []);
});

for (const action of ["selection", "search", "visit", "cancel", "unmount"]) {
  test(`Save folder ignores duplicates and skips late selection after ${action}`, linux, async t => {
    const { save, cache, name, home, pins, unmount } = await choosers(t);
    folderWriter(t, cache);
    const started = Promise.withResolvers();
    const release = Promise.withResolvers();
    const create = cache.createFolder.bind(cache);
    const operation = t.mock.method(cache, "createFolder", async (path, key) => {
      const confirmed = await create(path, key);
      started.resolve();
      await release.promise;
      return confirmed;
    });
    let pending;
    await act(async () => {
      pending = save.current.createFolder("Photos");
      await started.promise;
    });
    assert.equal(await save.current.createFolder("Again"), "inactive");
    if (action === "selection") await act(() => save.current.links.select([name]));
    if (action === "search") await act(() => save.current.navigation.setSearch("photo"));
    if (action === "visit") {
      await act(() => save.current.navigation.go("Photos"));
      await until(() => save.dialog.get().snapshot);
      await act(() => save.current.navigation.step(-1));
      await until(() => save.dialog.get().snapshot);
    }
    if (action === "cancel") await act(() => save.caller.abort());
    if (action === "unmount") await act(unmount);
    await act(async () => {
      release.resolve();
      assert.equal(await pending, "created");
    });
    assert.equal(operation.mock.callCount(), 1);
    assert.ok((await native.promises.stat(join(home, "Photos"))).isDirectory());
    if (action === "cancel") assert.equal(save.dialog.get(), undefined);
    else assert.deepEqual(save.dialog.get().selected, action === "selection" ? [name] : []);
    assert.deepEqual(pins, []);
  });
}
