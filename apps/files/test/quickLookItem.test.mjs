import assert from "node:assert/strict";
import native from "node:fs";
import { mkdir, mkdtemp, open, rename, rm, writeFile } from "node:fs/promises";
import { syncBuiltinESMExports } from "node:module";
import { join } from "node:path";
import { after, test } from "node:test";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";
import { build } from "esbuild";
import { createElement as h, startTransition, StrictMode, Suspense, useLayoutEffect, useState, useSyncExternalStore } from "react";
import { act, create } from "react-test-renderer";
import { dialogRequest } from "../src/dialogRequest.ts";
import { FolderCache } from "../src/folderCache.ts";
import { folderRows } from "../src/folderRows.ts";
import { FilesWindows } from "../src/windowState.ts";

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
      export { FolderCacheContext, useFolder } from "./src/useFolder.ts";
      export { useQuickLookItem } from "./src/useQuickLookItem.ts";
    `,
    resolveDir: app,
  },
  outfile: bundle,
  platform: "node",
  format: "esm",
  bundle: true,
  external: ["react", "react/*", "bun:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
});
const { LiveDb, FolderCacheContext, useFolder, useQuickLookItem } = await import(pathToFileURL(bundle).href);
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const signal = new AbortController().signal;
const jpeg = "image/jpeg";

async function until(ready) {
  for (let i = 0; i < 250; i++) {
    if (ready()) return;
    await act(async () => { await delay(10); });
  }
  assert.fail("Selection did not settle");
}

test("Open can leave during a read while Save and the browser follow their own rows", async t => {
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
  const cache = new FolderCache(home);
  const db = await LiveDb.open(":memory:");
  const browser = new FilesWindows(db).open();
  const caller = new AbortController();
  const attach = dialogRequest(cache, { kind: "open" }, caller.signal);
  const save = dialogRequest(cache, { kind: "save", name: "Draft" }, signal);
  const thumbnails = { picture: () => undefined };
  const files = [];
  const started = Promise.withResolvers();
  const release = Promise.withResolvers();
  // Hold the first generated handle after the reader has handed it off.
  const reader = {
    async openForQuickLook(path, entry, active) {
      assert.equal(path, "");
      const file = await open(join(home, entry.name), "r");
      const close = t.mock.fn(() => file.close());
      files.push({ file, close });
      if (files.length === 1) {
        started.resolve(active);
        await release.promise;
      }
      return { fd: file.fd, close };
    },
  };
  const views = new Map();
  function Selection({ store, snapshot }) {
    const state = useSyncExternalStore(store.subscribe, store.get);
    const listing = snapshot ?? state?.snapshot;
    const { byName } = folderRows(listing, "ascending", "");
    const { item } = useQuickLookItem(reader, thumbnails, state, byName, jpeg, true);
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
    attach.cancel();
    save.cancel();
    browser.finish("closed");
    db.raw.close();
    cache.close();
    t.mock.restoreAll();
    syncBuiltinESMExports();
    for (const { file, close } of files) {
      assert.equal(file.fd, -1);
      assert.equal(close.mock.callCount(), 1);
    }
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
  assert.equal(files[0].file.fd, -1);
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

test("only a commit can retire a showing, including with equal labels in Strict Mode", async () => {
  const bytes = { name: "\0ff2e6a7067", label: "\\xFF.jpg", kind: "file" };
  const literal = { name: bytes.label, kind: "file" };
  const folder = { name: "Work", kind: "directory" };
  const listing = { entries: [bytes, literal, folder] };
  const never = new Promise(() => {});
  const lookups = [];
  let thumbnail;
  const thumbnails = { picture: (path, entry) => {
    lookups.push(entry);
    return entry === bytes ? thumbnail : undefined;
  } };
  const started = Promise.withResolvers();
  const gate = Promise.withResolvers();
  let opens = 0, closes = 0;
  const reader = {
    async openForQuickLook(path, entry, active) {
      opens++;
      assert.equal(entry, bytes);
      started.resolve(active);
      await gate.promise;
      return { fd: 1, close: async () => { closes++; } };
    },
  };
  let tree, set, item;
  let attempts = 0, speculative;
  function View() {
    const [choice, update] = useState({});
    const { path = "", selected = [bytes.name], search = "", isShowing = true } = choice;
    const { byName } = folderRows(listing, "ascending", search);
    const next = useQuickLookItem(reader, thumbnails, { path, selected }, byName, jpeg, isShowing);
    useLayoutEffect(() => { set = update; item = next.item; });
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
  thumbnail = {};
  await act(() => set({ selected: [bytes.name] }));
  assert.equal(item.id, initial.id);
  assert.equal(item.thumbnail, thumbnail);
  assert.equal(active.aborted, false);
  assert.equal(opens, 1);
  const withThumbnail = item;
  thumbnail = undefined;
  await act(() => set({ selected: [bytes.name] }));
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
  const thumbnails = { picture: () => undefined };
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
    const { item } = useQuickLookItem(reader, thumbnails, state, new Map([[entry.name, entry]]), jpeg, true);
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
