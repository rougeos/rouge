import assert from "node:assert/strict";
import native from "node:fs";
import { mkdir, mkdtemp, open, rename, rm, writeFile } from "node:fs/promises";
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
async function fixture(t) {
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
  return { home, cache, calls, create, entry, show, refresh };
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
