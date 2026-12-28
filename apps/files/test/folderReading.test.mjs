import assert from "node:assert/strict";
import { EventEmitter } from "node:events";
import native from "node:fs";
import fs, { mkdir, mkdtemp, rename, rm, utimes, writeFile } from "node:fs/promises";
import { syncBuiltinESMExports } from "node:module";
import { join } from "node:path";
import { after, test } from "node:test";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";
import { build } from "esbuild";
import { createElement } from "react";
import { act, create } from "react-test-renderer";
import { FolderCache } from "../src/folderCache.ts";

const app = fileURLToPath(new URL("..", import.meta.url));
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "files-reading-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "order.mjs");
await build({
  entryPoints: [join(app, "src/useListOrder.ts")],
  outfile: bundle,
  platform: "node",
  format: "esm",
  bundle: true,
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
});
const { useListOrder } = await import(pathToFileURL(bundle).href);
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

async function until(ready) {
  for (let i = 0; i < 300; i++) {
    if (ready()) return;
    await act(async () => { await delay(5); });
  }
  assert.fail("Timed out waiting for a folder reading");
}

// Control only delivery of the watch. Use real listings and entry lookups.
async function fixture(t, count = 1, links = 0) {
  const home = await mkdtemp(join(dir, "home-"));
  const cache = new FolderCache(home);
  const watcher = new EventEmitter();
  watcher.close = () => watcher.removeAllListeners();
  t.mock.method(native, "watch", (_path, _opts, send) => watcher.on("change", send));
  syncBuiltinESMExports();
  t.after(() => {
    cache.close();
    t.mock.restoreAll();
    syncBuiltinESMExports();
  });
  for (let i = 0; i < count; i++) await writeFile(join(home, "file" + i), "");
  for (let i = 0; i < links; i++) await fs.link(join(home, "file0"), join(home, "link" + i));
  await cache.prepareForOpen("");
  const listing = cache.get("");
  const change = name => watcher.emit("change", "change", name);
  const current = () => cache.sortReading("", listing);
  return { home, cache, watcher, listing, current, change };
}

test("two List orders share the reading and withdraw a late edit even after both agreed", async t => {
  const { cache, home, change, listing } = await fixture(t, 11);
  await writeFile(join(home, "file1"), "abc");
  await utimes(join(home, "file1"), 2, 2);
  const read = t.mock.method(cache, "observeDetails");
  const views = [];
  function View({ index, column, search = "", direction = "ascending" }) {
    views[index] = useListOrder(cache, "", listing, search, column, direction);
    return null;
  }
  const show = search => [createElement(View, { key: 0, index: 0, column: "size", search }),
    createElement(View, { key: 1, index: 1, column: "modified", direction: "descending" })];
  let tree;
  await act(() => { tree = create(show("")); });
  try {
    await until(() => views.every(view => view.kind === "ready"));
    const old = views[0].details;
    assert.equal(views[1].details, old);
    assert.equal(views[1].rows.at(-1).name, "file1");
    assert.equal(views[0].rows.at(-1).name, "file1");
    await act(() => tree.update(show("file1")));
    assert.deepEqual(views[0].rows.map(row => row.name), ["file10", "file1"]);
    assert.equal(read.mock.callCount(), 11);
    await writeFile(join(home, "file10"), "longer");
    await utimes(join(home, "file10"), 1, 1);
    await act(() => { change("file10"); });
    assert.deepEqual(views.map(view => view.kind), ["pending", "pending"]);
    await until(() => views.every(view => view.kind === "ready"));
    assert.equal(views[0].details, views[1].details);
    assert.equal(old.get("file10").size, 0n);
    assert.equal(views[0].details.get("file10").size, 6n);
    assert.equal(views[1].rows.at(-1).name, "file10");
    assert.deepEqual(views[0].rows.map(row => row.name), ["file1", "file10"]);
    assert.equal(read.mock.callCount(), 12);
  } finally {
    await act(() => tree.unmount());
  }
  assert.equal(cache.sortReading("", listing), "pending");
});

test("a missed lookup stays partial, and an uncertain change stops the reading", async t => {
  const { cache, change, listing } = await fixture(t, 2);
  const lstat = fs.lstat;
  t.mock.method(fs, "lstat", async (path, options) => {
    if (Buffer.isBuffer(path) && path.toString().endsWith("/file0")) throw new Error("unavailable");
    return lstat(path, options);
  });
  syncBuiltinESMExports();
  let view, tree;
  function View() {
    view = useListOrder(cache, "", listing, "", "size", "descending");
    return null;
  }
  await act(() => { tree = create(createElement(View)); });
  try {
    await until(() => view.kind !== "pending");
    assert.equal(view.kind, "partial");
    assert.deepEqual(view.rows.map(row => row.name), ["file1", "file0"]);
    assert.equal(view.details.get("file1").size, 0n);
    assert.equal(view.details.get("file0"), undefined);
    await act(() => { change(null); });
    assert.deepEqual(view, { kind: "stopped" });
  } finally {
    await act(() => tree.unmount());
  }
});

test("an empty folder is a complete reading until the watch is lost", async t => {
  const { cache, watcher, listing, current } = await fixture(t, 0);
  const off = cache.subscribeSort("", listing, () => {});
  assert.equal(current().size, 0);
  watcher.emit("error", new Error("lost watch"));
  assert.equal(current(), "stopped");
  off();
});

test("a replacement retires a held read, and leaving cannot retire the new listing", async t => {
  const { home, cache, listing, change, current } = await fixture(t);
  const gate = Promise.withResolvers();
  const entered = Promise.withResolvers();
  const lstat = fs.lstat;
  t.mock.method(fs, "lstat", async (path, options) => {
    const result = await lstat(path, options);
    if (Buffer.isBuffer(path)) {
      entered.resolve();
      await gate.promise;
    }
    return result;
  });
  syncBuiltinESMExports();
  const old = [];
  const off = cache.subscribeSort("", listing, () => old.push(current()));
  await entered.promise;
  await writeFile(join(home, "new"), "changed");
  await rename(join(home, "new"), join(home, "file0"));
  await utimes(home, 1, 1); // Distinct listing even on a coarse timestamp filesystem.
  change("file0");
  await until(() => current() === "stopped" && cache.get("") && cache.get("") !== listing);
  const next = cache.get("");
  const leave = cache.subscribeSort("", next, () => {});
  off();
  gate.resolve();
  await until(() => cache.sortReading("", next) instanceof Map);
  assert.equal(cache.sortReading("", next).get("file0").size, 7n);
  assert.deepEqual(old, ["stopped"]);
  leave();
});

test("a brief pause permits a repair but only a long quiet period renews the allowance", async t => {
  const { cache, listing, current, change } = await fixture(t);
  let now = 0;
  t.mock.method(performance, "now", () => now);
  const off = cache.subscribeSort("", listing, () => {});
  await until(() => current() instanceof Map);
  for (const time of [0, 500, 2000, 2500, 3000]) {
    now = time;
    change("file0");
    assert.equal(current(), "pending");
    now += 100;
    await until(() => current() instanceof Map);
  }
  now = 3400;
  change("file0");
  assert.equal(current(), "stopped");
  off();
});

test("a burst can consume at most one extra batch, across multiple repairs", async t => {
  const { cache, listing, current, change } = await fixture(t, 12);
  const read = t.mock.method(cache, "observeDetails");
  const off = cache.subscribeSort("", listing, () => {});
  await until(() => current() instanceof Map);
  for (let i = 0; i < 2; i++) {
    for (const row of listing.entries) change(row.name);
    assert.equal(current(), "pending");
    await until(() => current() instanceof Map);
  }
  change("file0");
  await until(() => current() === "stopped");
  assert.equal(read.mock.callCount(), 12 + 24);
  off();
});

test("a notification for one hard link repairs both names and leaves unrelated files alone", async t => {
  const { cache, listing, home, current, change } = await fixture(t, 2, 1);
  const read = t.mock.method(cache, "observeDetails");
  const off = cache.subscribeSort("", listing, () => {});
  await until(() => current() instanceof Map);
  const original = current();
  await writeFile(join(home, "link0"), "changed");
  change("link0");
  assert.equal(current(), "pending");
  await until(() => current() instanceof Map);
  assert.equal(current().get("link0").size, 7n);
  assert.deepEqual(current().get("file0"), current().get("link0"));
  assert.equal(current().get("file1"), original.get("file1"));
  assert.equal(read.mock.callCount(), 3 + 2);
  off();
});

test("stop if an edit races the first measurement of a link", async t => {
  const { cache, listing, current, change } = await fixture(t, 1, 1);
  const seen = [];
  const off = cache.subscribeSort("", listing, () => seen.push(current()));
  change("link0");
  await until(() => current() === "stopped");
  assert.deepEqual(seen, ["stopped"]);
  off();
});

test("stop before repairing a hard-link group larger than the entire allowance", async t => {
  const { cache, listing, current, change } = await fixture(t, 1, 24);
  const read = t.mock.method(cache, "observeDetails");
  const off = cache.subscribeSort("", listing, () => {});
  await until(() => current() instanceof Map);
  change("file0");
  assert.equal(current(), "stopped");
  assert.equal(read.mock.callCount(), 25);
  off();
});
