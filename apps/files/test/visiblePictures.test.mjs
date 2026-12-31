import assert from "node:assert/strict";
import native from "node:fs";
import { mkdir, mkdtemp, open, rename, rm, utimes, writeFile } from "node:fs/promises";
import { syncBuiltinESMExports } from "node:module";
import { join } from "node:path";
import { after, test, mock } from "node:test";
import { setImmediate as settle, setTimeout as delay } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";
import { build } from "esbuild";
import { FolderCache } from "../src/folderCache.ts";

// Kit's picture reader imports React, which needs a TypeScript build.
const app = fileURLToPath(new URL("..", import.meta.url));
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "files-pictures-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "pictures.mjs");
await build({
  stdin: {
    contents: `
      export { thumbnailStore } from "./src/thumbnailStore.ts";
      export { visiblePictures } from "./src/visiblePictures.ts";
      export { readPicture } from "@rouge-kit/pictures";
    `,
    resolveDir: app,
  },
  outfile: bundle,
  platform: "node",
  format: "esm",
  bundle: true,
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
});
const { thumbnailStore, visiblePictures, readPicture } = await import(pathToFileURL(bundle).href);

const photo = "Light.jpg";
const size = { width: 32, height: 32 };
const pixels = () => ({ release: mock.fn() });

async function until(ready) {
  for (let attempt = 0; attempt < 400; attempt++) {
    if (ready()) return;
    await delay(5);
  }
  assert.fail("Expected the picture request to settle");
}

// Keep the real cache and queue. Control change delivery and the lifetime
// of the picture call. Only a generated file can be opened in this fixture.
async function fixture(t, canRead = () => true) {
  const root = process.env.FILES_TEST_ROOT ?? fileURLToPath(new URL("../../../build/", import.meta.url));
  await mkdir(root, { recursive: true });
  const home = await mkdtemp(join(root, "pictures-"));
  await writeFile(join(home, photo), "fixture");
  await writeFile(join(home, "note"), "");
  let changed;
  t.mock.method(native, "watch", (_, options, notify) => {
    changed = notify;
    return { close() {}, on() {} };
  });
  syncBuiltinESMExports();
  const files = [];
  const openCache = thumbnails => new FolderCache(home, undefined, async (parent, name) => {
    assert.equal(name, photo);
    if (!canRead()) return { kind: "failed", code: "EACCES" };
    const file = await open(join(home, photo), "r");
    files.push(file);
    return { kind: "opened", file, facts: await file.stat({ bigint: true }) };
  }, undefined, undefined, undefined, thumbnails);
  const cache = openCache();
  const calls = [];
  const queues = [];
  const create = () => {
    const queue = visiblePictures(cache, size, () => {}, request => {
      const work = Promise.withResolvers();
      calls.push({ ...request, resolve: work.resolve });
      return work.promise;
    });
    queues.push(queue);
    return queue;
  };
  t.after(async () => {
    queues.forEach(queue => queue.close());
    cache.close();
    t.mock.restoreAll();
    syncBuiltinESMExports();
    await rm(home, { recursive: true, force: true });
    for (const file of files) assert.equal(file.fd, -1);
  });
  await cache.preload("");
  const entry = () => cache.get("").entries.find(row => row.name === photo);
  const show = queue => queue.update("", new Map([[photo, entry()]]), [photo], cache.get(""));
  const refresh = async key => {
    changed("rename", key);
    await cache.preload("");
  };
  return { home, cache, openCache, calls, create, entry, show, refresh, files };
}

test("two background requests including a delayed cancellation leave Quick Look independent", async t => {
  const { cache, calls, create, entry, show } = await fixture(t);
  const browser = create();
  const chooser = create();
  const next = create();
  show(browser);
  show(chooser);
  await until(() => calls.length === 2);
  for (const call of calls) {
    assert.equal(call.isBackground, true);
    assert.equal(call.fit, "contain");
    assert.equal(call.size, size);
    assert.deepEqual(call.formats, ["jpeg", "png", "avif", "svg"]);
    assert.ok(call.file.fd >= 0);
  }
  browser.update("", new Map(), []);
  show(next);
  const retired = calls.find(call => call.signal.aborted);
  const kept = calls.find(call => !call.signal.aborted);
  assert.ok(retired.file.fd >= 0);
  const foreground = await cache.openForQuickLook("", entry(), new AbortController().signal);
  assert.ok(calls.every(call => call.file.fd !== foreground.fd));
  assert.equal(calls.length, 2);
  await foreground.close();
  const late = pixels();
  retired.resolve({ kind: "picture", image: late });
  await until(() => calls.length === 3);
  assert.equal(retired.file.fd, -1);
  assert.equal(late.release.mock.callCount(), 1);
  assert.equal(browser.picture("", entry()), undefined);
  const shared = pixels();
  kept.resolve({ kind: "picture", image: shared });
  calls[2].resolve({ kind: "unsupported" });
  await until(() => chooser.picture("", entry()) === shared && calls[2].file.fd === -1);
  assert.equal(next.picture("", entry()), undefined);
  chooser.update("", new Map(), []);
  chooser.close();
  assert.equal(shared.release.mock.callCount(), 0);
});

test("a replaced picture releases the old result and an unrelated rename retains the new one", async t => {
  const { home, calls, create, entry, show, refresh } = await fixture(t);
  const queue = create();
  const first = entry();
  show(queue);
  await until(() => calls.length === 1);
  await writeFile(join(home, "incoming"), "new");
  await rename(join(home, "incoming"), join(home, photo));
  await refresh(photo);
  show(queue);
  assert.notEqual(entry(), first);
  assert.ok(calls[0].signal.aborted);
  const old = pixels();
  calls[0].resolve({ kind: "picture", image: old });
  await until(() => calls.length === 2 && old.release.mock.callCount() === 1);
  const current = pixels();
  calls[1].resolve({ kind: "picture", image: current });
  await until(() => queue.picture("", entry()) === current);
  assert.equal(queue.picture("", first), undefined);
  await rename(join(home, "note"), join(home, "other"));
  await refresh("other");
  show(queue);
  assert.equal(queue.picture("", entry()), current);
  assert.equal(calls.length, 2);
});

test("a silent write while the helper is reading discards the unpublished image", async t => {
  const { home, calls, create, entry, show } = await fixture(t);
  const queue = create();
  show(queue);
  await until(() => calls.length === 1);
  await writeFile(join(home, photo), "changed without a watch event");
  const stale = pixels();
  calls[0].resolve({ kind: "picture", image: stale });
  await until(() => stale.release.mock.callCount() === 1);
  assert.equal(queue.picture("", entry()), undefined);
  assert.equal(calls[0].file.fd, -1);
});

test("the queue discards a completed image if its row retires just before publication", async () => {
  const unpublished = pixels();
  const row = { name: photo, kind: "file" };
  const cache = {
    async readThumbnail(path, entry, signal, read) {
      const picture = await read({ fd: 1 });
      queueMicrotask(() => queue.close());
      return picture;
    },
  };
  const queue = visiblePictures(cache, size, () => assert.fail("a retired row cannot publish pixels"),
    async () => ({ kind: "picture", image: unpublished }));
  queue.update("", new Map([[photo, row]]), [photo]);
  await until(() => unpublished.release.mock.callCount() === 1);
  assert.equal(queue.picture("", row), undefined);
});

test("a full picture budget keeps the icon until the row leaves and returns", async t => {
  const { calls, create, entry, show } = await fixture(t);
  const queue = create();
  show(queue);
  await until(() => calls.length === 1);
  calls[0].resolve({ kind: "noRoom" });
  await until(() => calls[0].file.fd === -1);
  show(queue);
  await settle();
  assert.equal(calls.length, 1);
  assert.equal(queue.picture("", entry()), undefined);

  queue.update("", new Map(), []);
  show(queue);
  await until(() => calls.length === 2);
  const current = pixels();
  calls[1].resolve({ kind: "picture", image: current });
  await until(() => queue.picture("", entry()) === current);
  queue.close();
  assert.equal(current.release.mock.callCount(), 0);
});

test("cancelled background work closes its file after Kit settles", async t => {
  const { calls, create, entry, show } = await fixture(t);
  const queue = create();
  show(queue);
  await until(() => calls.length === 1);
  queue.close();
  assert.equal(calls[0].signal.aborted, true);
  assert.ok(calls[0].file.fd >= 0);
  const answer = await readPicture(calls[0]);
  assert.deepEqual(answer, { kind: "canceled" });
  assert.ok(calls[0].file.fd >= 0);
  calls[0].resolve(answer);
  await until(() => calls[0].file.fd === -1);
  assert.equal(queue.picture("", entry()), undefined);
});

test("the default reader leaves the icon when Kit has no helper", { skip: process.platform !== "darwin" }, async t => {
  const { cache, home, entry, show } = await fixture(t);
  const file = await open(join(home, photo), "r");
  try {
    const request = {
      file, size, fit: "contain", formats: ["jpeg"], isBackground: true, signal: new AbortController().signal,
    };
    assert.deepEqual(await readPicture(request), { kind: "unsupported" });
    assert.ok(file.fd >= 0);
  } finally {
    await file.close();
  }

  const read = t.mock.method(cache, "readThumbnail");
  const queue = visiblePictures(cache, size, () => assert.fail("no image to publish"));
  t.after(() => queue.close());
  show(queue);
  await until(() => read.mock.callCount() === 1);
  assert.equal(await read.mock.calls[0].result, undefined);
  assert.equal(queue.picture("", entry()), undefined);
});

// Use the real folder reader and queue. A generated file's first byte stands
// for its color, and the test host records native copies and releases.
async function thumbnails(t, canRead) {
  const { cache, openCache, entry, show, files, refresh, home } = await fixture(t, canRead);
  const previous = globalThis.__kitHost;
  const copies = [];
  globalThis.__kitHost = {
    putPixels(width, height, rgba) {
      if (width * height * 4 !== rgba.length) return "corrupt";
      const copy = { color: rgba[0], release: mock.fn() };
      copies.push(copy);
      return { id: copies.length, release: copy.release };
    },
  };
  const records = new Map();
  const id = ({ opening, path, name, size, facts: f }) => JSON.stringify([
    opening, path, name, size.width, size.height, ...[f.dev, f.ino, f.size, f.mtimeNs, f.ctimeNs].map(String),
  ]);
  const store = {
    get: mock.fn(async key => records.get(id(key))),
    put: mock.fn(async (key, pixels) => {
      records.set(id(key), structuredClone(pixels, { transfer: [pixels.rgba.buffer] }));
    }),
  };
  const decode = mock.fn(async ({ file }) => {
    const rgba = Uint8Array.of(0, 0, 0, 255);
    native.readSync(file.fd, rgba, 0, 1, 0);
    return { kind: "pixels", pixels: { width: 1, height: 1, rgba } };
  });
  const reads = t.mock.method(cache, "readThumbnail");
  const queues = [];
  t.after(() => {
    queues.forEach(queue => queue.close());
    globalThis.__kitHost = previous;
  });
  async function visit(bounds = size, source = store) {
    const queue = visiblePictures(cache, bounds, () => {}, source, decode);
    queues.push(queue);
    const index = reads.mock.callCount();
    show(queue);
    await until(() => reads.mock.callCount() > index);
    await Promise.allSettled([reads.mock.calls[index].result]);
    await settle();
    return queue.picture("", entry());
  }
  return { visit, copies, decode, files, store, queues, refresh, home, openCache };
}

test("each hit checks the open file twice and makes a fresh image without decoding", async t => {
  const { visit, copies, decode, files, store, home, refresh } = await thumbnails(t);
  const first = await visit();
  assert.equal(files.length, 2);
  const hit = await visit();
  assert.ok(first && hit && first !== hit);
  assert.equal(files.length, 4);
  assert.equal(decode.mock.callCount(), 1);
  assert.equal(store.put.mock.callCount(), 1);
  assert.equal(store.get.mock.calls[0].arguments[0].name, photo);
  assert.equal(store.get.mock.calls[0].arguments[0].path, "");
  assert.equal(copies[0].color, copies[1].color);
  await visit({ width: 32, height: 31 });
  await visit({ width: 31, height: 32 });
  assert.equal(decode.mock.callCount(), 3);
  await writeFile(join(home, photo), "updated");
  await utimes(join(home, photo), 1, 1);
  await visit();
  await writeFile(join(home, "new"), "another");
  await rename(join(home, "new"), join(home, photo));
  await refresh(photo);
  await visit();
  assert.equal(decode.mock.callCount(), 5);
  assert.deepEqual(copies.map(p => p.color), ["f", "f", "f", "f", "u", "a"].map(c => c.charCodeAt(0)));
  assert.ok(copies.every(copy => copy.release.mock.callCount() === 0));
});

test("no lookup without access and no publication after losing access, on a hit or miss", async t => {
  let allowed = 2;
  const { visit, copies, decode, store, files } = await thumbnails(t, () => allowed-- > 0);
  assert.ok(await visit());
  assert.equal(await visit(), undefined);
  assert.equal(store.get.mock.callCount(), 1);
  allowed = 1;
  assert.equal(await visit(), undefined);
  allowed = 1;
  assert.equal(await visit({ width: 8, height: 8 }), undefined);
  assert.equal(decode.mock.callCount(), 2);
  assert.equal(store.put.mock.callCount(), 1);
  assert.deepEqual(copies.map(copy => copy.release.mock.callCount()), [0, 1, 1]);
  assert.ok(files.every(file => file.fd === -1));
});

test("an in-place edit while a hit is pending discards it and a canceled miss never writes", async t => {
  const { visit, home, copies, store, decode, queues } = await thumbnails(t);
  assert.ok(await visit());
  store.get.mock.mockImplementationOnce(async () => {
    await writeFile(join(home, photo), "a fresh image");
    return { width: 1, height: 1, rgba: new Uint8Array(4) };
  });
  assert.equal(await visit(), undefined);
  assert.equal(copies[1].release.mock.callCount(), 1);
  decode.mock.mockImplementationOnce(async () => {
    queues.at(-1).close();
    return { kind: "pixels", pixels: { width: 1, height: 1, rgba: new Uint8Array(4) } };
  });
  assert.equal(await visit(), undefined);
  store.get.mock.mockImplementationOnce(async () => { queues.at(-1).close(); });
  assert.equal(await visit(), undefined);
  assert.equal(decode.mock.callCount(), 2);
  assert.equal(copies.length, 2);
  assert.equal(store.put.mock.callCount(), 1);
});

test("a damaged or unavailable store falls back to the borrowed original and never delays publication", async t => {
  const { visit, copies, store, decode, files } = await thumbnails(t);
  store.get.mock.mockImplementationOnce(async () => ({ width: 1, height: 1, rgba: new Uint8Array(3) }));
  store.put.mock.mockImplementationOnce(async () => { throw new Error("full"); });
  assert.ok(await visit());
  store.get.mock.mockImplementationOnce(async () => ({ width: 33, height: 1, rgba: new Uint8Array(132) }));
  store.put.mock.mockImplementationOnce(() => { throw new Error("unavailable"); });
  assert.ok(await visit());
  const write = Promise.withResolvers();
  store.get.mock.mockImplementationOnce(async () => { throw new Error("damaged"); });
  store.put.mock.mockImplementationOnce(() => write.promise);
  assert.ok(await visit());
  write.resolve();
  assert.equal(decode.mock.callCount(), 3);
  assert.equal(files.length, 6);
  assert.ok(files.every(file => file.fd === -1));
  assert.deepEqual(copies.map(copy => copy.color), Array(3).fill("f".charCodeAt(0)));
});

test("canceling during the recheck releases a copied hit, and a full budget never starts a second decode", async t => {
  let opens = 0;
  const { visit, queues, copies, decode, store } = await thumbnails(t, () => {
    if (++opens === 4) queues.at(-1).close();
    return true;
  });
  assert.ok(await visit());
  assert.equal(await visit(), undefined);
  assert.equal(copies[1].release.mock.callCount(), 1);
  globalThis.__kitHost.putPixels = () => "tooLarge";
  assert.equal(await visit(), undefined);
  assert.equal(decode.mock.callCount(), 1);
  assert.equal(store.put.mock.callCount(), 1);
});

test("faults closing a borrowed file discard the image and prevent a new cache entry", async t => {
  const { visit, copies, store, decode, files } = await thumbnails(t);
  decode.mock.mockImplementationOnce(async ({ file }) => {
    const close = file.close.bind(file);
    file.close = async () => {
      await close();
      throw new Error("close failed");
    };
    return { kind: "pixels", pixels: { width: 1, height: 1, rgba: new Uint8Array(4) } };
  });
  assert.equal(await visit(), undefined);
  assert.equal(files.length, 2);
  assert.equal(copies[0].release.mock.callCount(), 1);
  assert.equal(store.put.mock.callCount(), 0);
});

test("one pending save per store across queues, with no waiting or backlog after recovery", async t => {
  const { visit, queues, store, files } = await thumbnails(t);
  const grid = { width: 192, height: 192 };
  const first = Promise.withResolvers();
  const next = Promise.withResolvers();
  store.put.mock.mockImplementationOnce(() => first.promise);
  assert.ok(await visit());
  assert.ok(await visit(grid));
  assert.equal(store.put.mock.callCount(), 1);
  assert.ok(files.every(file => file.fd === -1));
  queues.forEach(queue => queue.close());

  // A replacement queue still shares the pending write. A different store does not.
  assert.ok(await visit());
  assert.equal(store.put.mock.callCount(), 1);
  const other = { get: store.get, put: mock.fn(async () => {}) };
  assert.ok(await visit(size, other));
  assert.equal(other.put.mock.callCount(), 1);
  first.reject(new Error("unavailable"));
  await settle();
  assert.equal(store.put.mock.callCount(), 1);

  store.put.mock.mockImplementationOnce(() => next.promise);
  assert.ok(await visit(grid));
  assert.ok(await visit());
  assert.equal(store.put.mock.callCount(), 2);
  next.resolve();
  await settle();
  assert.equal(store.put.mock.callCount(), 2);
  assert.ok(await visit());
  assert.equal(store.put.mock.callCount(), 3);
});

test("canceled lookups let other queues decode while both store reads are still pending", async t => {
  const { visit, queues, files, copies, store, decode } = await thumbnails(t);
  const hit = Promise.withResolvers();
  const failure = Promise.withResolvers();
  store.get.mock.mockImplementationOnce(() => hit.promise);
  const first = visit();
  await until(() => store.get.mock.callCount() === 1);
  store.get.mock.mockImplementationOnce(() => failure.promise);
  const second = visit();
  await until(() => store.get.mock.callCount() === 2);
  assert.ok(files.length === 2 && files.every(file => file.fd >= 0));
  queues.forEach(queue => queue.close());
  assert.ok(store.get.mock.calls.every(call => call.arguments[1].aborted));
  await until(() => files.every(file => file.fd === -1));
  assert.deepEqual(await Promise.all([first, second]), [undefined, undefined]);

  assert.ok(await visit());
  assert.ok(await visit());
  assert.equal(store.get.mock.callCount(), 2);
  assert.equal(decode.mock.callCount(), 2);
  hit.resolve({ width: 1, height: 1, rgba: new Uint8Array(4) });
  failure.reject(new Error("unavailable"));
  await settle();
  assert.equal(copies.length, 2);
  assert.equal(store.put.mock.callCount(), 2);
  assert.ok(await visit());
  assert.equal(store.get.mock.callCount(), 3);
  assert.equal(decode.mock.callCount(), 2);
});

test("a canceled decoder keeps the original until it returns from a cache miss", async t => {
  const { visit, queues, files, copies, store, decode } = await thumbnails(t);
  const result = Promise.withResolvers();
  decode.mock.mockImplementationOnce(() => result.promise);
  const reading = visit();
  await until(() => decode.mock.callCount() === 1);
  queues[0].close();
  await settle();
  assert.ok(files[0].fd >= 0);
  result.resolve({ kind: "pixels", pixels: { width: 1, height: 1, rgba: new Uint8Array(4) } });
  assert.equal(await reading, undefined);
  assert.equal(files[0].fd, -1);
  assert.equal(copies.length, 0);
  assert.equal(store.put.mock.callCount(), 0);
});

// Only this private folder is recognizable as the app cache. Never borrow
// the session's XDG folders, even while running the tests on an installed OS.
async function storage(t) {
  const root = await mkdtemp(join(dir, "app-"));
  const id = "org.example.ThumbnailTest";
  const path = join(root, id, "cache");
  const previous = process.env;
  process.env = { ...previous, KIT_APP_ID: id, XDG_CACHE_HOME: path, XDG_DATA_HOME: root };
  const stores = [];
  t.after(async () => {
    process.env = previous;
    await Promise.all(stores.map(store => store.close()));
  });
  assert.equal(thumbnailStore(), undefined);
  assert.deepEqual(native.readdirSync(root), []);
  await mkdir(path, { recursive: true });
  assert.equal(thumbnailStore(100_000_001), undefined);
  const start = (bytes = 32768) => {
    const store = thumbnailStore(bytes);
    assert.ok(store);
    stores.push(store);
    return store;
  };
  return { path, start };
}

test("only Home can reuse a picture across openings, and only in its own account", async t => {
  const { openCache, decode, copies } = await thumbnails(t);
  const { start } = await storage(t);
  const store = start();
  const gate = Promise.withResolvers();
  const put = store.put;
  const writes = t.mock.method(store, "put");
  writes.mock.mockImplementationOnce(async (...args) => {
    await gate.promise;
    await put(...args);
  });

  // Reopen one file to keep every name and stat field identical. Give the
  // first opening a distinct color and finish its save after it has closed.
  decode.mock.mockImplementationOnce(async () => ({
    kind: "pixels", pixels: { width: 1, height: 1, rgba: Uint8Array.of(7, 0, 0, 255) },
  }));
  const show = async (isHome, shared = store) => {
    const cache = openCache({ isHome, store: shared });
    const queue = visiblePictures(cache, size, () => {}, undefined, decode);
    try {
      await cache.preload("");
      const snapshot = cache.get("");
      const entry = snapshot.entries.find(row => row.name === photo);
      queue.update("", new Map([[photo, entry]]), [photo], snapshot);
      await until(() => queue.picture("", entry));
    } finally {
      queue.close();
      cache.close();
    }
  };
  await show(false);
  gate.resolve();
  await writes.mock.calls[0].result;
  await show(false);
  await writes.mock.calls[1].result;
  await show(true);
  await writes.mock.calls[2].result;
  await show(true);
  assert.equal(decode.mock.callCount(), 3);
  await store.close();

  const other = await mkdtemp(join(dir, "other-"));
  process.env.XDG_CACHE_HOME = join(other, process.env.KIT_APP_ID, "cache");
  await mkdir(process.env.XDG_CACHE_HOME, { recursive: true });
  await show(true, start());
  assert.equal(decode.mock.callCount(), 4);
  assert.deepEqual(copies.map(p => p.color), [7, ...Array(4).fill("f".charCodeAt(0))]);
});

test("List reopens a saved picture only with the current original and pixel bounds", async t => {
  let allowed = true;
  const { visit, home, refresh, files, copies, decode } = await thumbnails(t, () => allowed);
  const { path, start } = await storage(t);
  const first = start();
  assert.deepEqual(native.readdirSync(path), []);
  await visit(size, first);
  await first.close();
  const next = start();
  await visit(size, next);
  assert.equal(files.length, 4);
  assert.equal(decode.mock.callCount(), 1);
  allowed = false;
  assert.equal(await visit(size, next), undefined);
  assert.equal(copies.length, 2);
  allowed = true;
  await visit({ width: 16, height: 16 }, next);
  await next.close();
  const both = start();
  await visit(size, both);
  await visit({ width: 16, height: 16 }, both);
  assert.equal(decode.mock.callCount(), 2);
  await writeFile(join(home, photo), "updated");
  await utimes(join(home, photo), 1, 1);
  await visit(size, both);
  await both.close();
  await writeFile(join(home, "new"), "another");
  await rename(join(home, "new"), join(home, photo));
  await refresh(photo);
  await visit(size, start());
  assert.equal(decode.mock.callCount(), 4);
  assert.deepEqual(copies.map(p => p.color), [..."fffffua"].map(c => c.charCodeAt(0)));
});

test("two readers share checked pixels, a departed reader cannot display them, damaged bytes fall back", async t => {
  const { visit, queues, copies, decode } = await thumbnails(t);
  const { path, start } = await storage(t);
  const first = start();
  await visit(size, first);
  await first.close();
  const next = start();
  const gate = Promise.withResolvers();
  const read = next.get;
  const get = t.mock.method(next, "get");
  get.mock.mockImplementationOnce(async (...args) => {
    const hit = await read(...args);
    await gate.promise;
    return hit;
  });
  const left = visit(size, next);
  await until(() => get.mock.callCount() === 1);
  const right = visit(size, next);
  await until(() => get.mock.callCount() === 2);
  queues[1].close();
  assert.equal(await left, undefined);
  assert.ok(await right);
  gate.resolve();
  await settle();
  assert.equal(copies.length, 2);
  assert.equal(decode.mock.callCount(), 1);
  await next.close();

  const [file] = native.readdirSync(path);
  const { DatabaseSync } = process.getBuiltinModule("node:sqlite");
  const db = new DatabaseSync(join(path, file));
  db.exec("UPDATE pictures SET rgba = zeroblob(length(rgba))");
  db.close();
  const repair = start();
  await visit(size, repair);
  await repair.close();
  assert.equal(decode.mock.callCount(), 2);
  await visit(size, start());
  assert.equal(decode.mock.callCount(), 2);
  assert.ok(copies.every(copy => copy.color === "f".charCodeAt(0)));
});

test("a damaged cache cannot prevent a List image, and no other location is used", async t => {
  const { path, start } = await storage(t);
  const { visit, decode } = await thumbnails(t);
  await writeFile(join(path, "thumbnails.sqlite"), "not a database");
  const store = start();
  assert.ok(await visit(size, store));
  assert.ok(await visit(size, store));
  assert.equal(decode.mock.callCount(), 2);
  assert.deepEqual(native.readdirSync(path), ["thumbnails.sqlite"]);
});

test("all sizes share one byte cap and evict the least recent across reopen, with no side files", async t => {
  const { path, start } = await storage(t);
  const budget = 16 * 1024;
  const signal = new AbortController().signal;
  const key = (name, bounds) => ({
    opening: "home", path: "", name, size: bounds, facts: { dev: 1n, ino: 2n, size: 3n, mtimeNs: 4n, ctimeNs: 5n },
  });
  const list = key(photo, size);
  const icon = key(photo, { width: 192, height: 192 });
  const column = key(photo, { width: 406, height: 320 });
  const latest = key("Another.jpg", size);
  const full = { width: 32, height: 32, rgba: new Uint8Array(4096) };
  const store = start(budget);
  for (const request of [list, icon, column]) {
    await store.put(request, full);
  }
  assert.ok(await store.get(list, signal));
  await store.close();
  const next = start(budget);
  await next.put(latest, full);
  assert.equal(await next.get(icon, signal), undefined);
  for (const request of [list, column, latest]) {
    assert.ok(await next.get(request, signal));
  }
  await next.close();
  const files = native.readdirSync(path);
  assert.equal(files.length, 1);
  assert.ok(native.statSync(join(path, files[0])).size <= budget);
});

test("a stalled cache save does not hold another reader or collect more writes", async t => {
  const { start } = await storage(t);
  const { visit, files, decode } = await thumbnails(t);
  const store = start();
  const { Worker } = process.getBuiltinModule("node:worker_threads");
  const post = Worker.prototype.postMessage;
  const held = [];
  t.mock.method(Worker.prototype, "postMessage", function(message, ...rest) {
    if (message?.pixels) {
      held.push(() => post.call(this, message, ...rest));
    } else {
      post.call(this, message, ...rest);
    }
  });
  assert.ok(await visit(size, store));
  assert.equal(held.length, 1);
  assert.ok(await visit(size, store));
  assert.ok(await visit({ width: 16, height: 16 }, store));
  assert.ok(files.every(file => file.fd === -1));
  assert.equal(decode.mock.callCount(), 3);
  assert.equal(held.length, 1);
  held[0]();
  await store.close();
  const next = start();
  assert.ok(await visit(size, next));
  assert.equal(decode.mock.callCount(), 3);
});
