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
const { visiblePictures, readPicture } = await import(pathToFileURL(bundle).href);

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
  const cache = new FolderCache(home, undefined, async (parent, name) => {
    assert.equal(name, photo);
    if (!canRead()) return { kind: "failed", code: "EACCES" };
    const file = await open(join(home, photo), "r");
    files.push(file);
    return { kind: "opened", file, facts: await file.stat({ bigint: true }) };
  });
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
  return { home, cache, calls, create, entry, show, refresh, files };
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
  const { cache, entry, show, files, refresh, home } = await fixture(t, canRead);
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
  const id = ({ path, name, size, facts: f }) => JSON.stringify([
    path, name, size.width, size.height, ...[f.dev, f.ino, f.size, f.mtimeNs, f.ctimeNs].map(String),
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
  return { visit, copies, decode, files, store, queues, refresh, home };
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
