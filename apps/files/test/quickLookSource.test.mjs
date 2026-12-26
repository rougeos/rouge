import assert from "node:assert/strict";
import native from "node:fs";
import { mkdir, mkdtemp, open, rename, rm, writeFile } from "node:fs/promises";
import { syncBuiltinESMExports } from "node:module";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { FolderCache } from "../src/folderCache.ts";
import { quickLookSource } from "../src/quickLookSource.ts";

const jpeg = "image/jpeg";

test("Quick Look keeps the selected thumbnail on scroll, never borrowing a neighbour's pixels", async () => {
  const literal = { name: "\\xFF.jpg", kind: "file" };
  const bytes = { name: "\0ff2e6a7067", label: literal.name, kind: "file" };
  const visible = new Map();
  const requests = [];
  const source = quickLookSource({
    async openForQuickLook(path, entry) {
      requests.push([path, entry.name]);
      return { fd: 1, close: async () => {} };
    },
  }, { picture: (path, entry) => visible.get(entry) });

  const initial = source.select("Work", bytes, jpeg);
  const pixels = {};
  visible.set(bytes, pixels);
  const withPicture = source.select("Work", bytes, jpeg);
  assert.equal(withPicture.id, initial.id);
  assert.equal(withPicture.thumbnail, pixels);
  visible.clear();
  assert.equal(source.select("Work", bytes, jpeg), withPicture);
  const shown = await withPicture.open(new AbortController().signal);
  await shown.close();
  const other = source.select("Work", literal, jpeg);
  assert.equal(other.name, initial.name);
  assert.notEqual(other.id, initial.id);
  assert.equal(other.thumbnail, undefined);
  visible.set(bytes, pixels);
  assert.equal(source.select("Work", literal, jpeg), other);
  await assert.rejects(initial.open(new AbortController().signal), { name: "AbortError" });
  const second = await other.open(new AbortController().signal);
  await second.close();
  assert.deepEqual(requests, [["Work", bytes.name], ["Work", literal.name]]);
  assert.equal(source.select("Work", undefined, jpeg), undefined);
  assert.equal(source.select("Work", { name: "folder", kind: "directory" }, jpeg), undefined);
  await assert.rejects(other.open(new AbortController().signal), { name: "AbortError" });
});

test("a late handoff closes once after changing selection, cancelling or dismissing the panel", async () => {
  const photo = { name: "photo.jpg", kind: "file" };
  let active;
  let closes = 0;
  const source = quickLookSource({
    async openForQuickLook(path, entry, signal) {
      active = signal;
      return { fd: 1, close: async () => { closes++; } };
    },
  }, { picture: () => undefined });
  const ids = new Set();
  for (const end of ["step", "abort", "dismiss"]) {
    const panel = new AbortController();
    const item = source.select("", photo, jpeg);
    ids.add(item.id);
    const pending = item.open(panel.signal);
    if (end === "step") source.select("", { name: "next.jpg", kind: "file" }, jpeg);
    if (end === "abort") panel.abort();
    if (end === "dismiss") source.close();
    assert.equal(active.aborted, true);
    await assert.rejects(pending, { name: "AbortError" });
    source.close();
    await assert.rejects(item.open(new AbortController().signal), { name: "AbortError" });
  }
  assert.equal(ids.size, 3);
  assert.equal(closes, 3);
});

test("a folder refresh keeps an unrelated picture but an edit during a read or replacement retires it", async t => {
  const root = process.env.FILES_TEST_ROOT ?? fileURLToPath(new URL("../../../build/", import.meta.url));
  await mkdir(root, { recursive: true });
  const home = await mkdtemp(join(root, "quick-look-"));
  const name = "Photo.jpg";
  const photo = join(home, name);
  await writeFile(photo, "first");
  await writeFile(join(home, "note"), "other");
  let event;
  t.mock.method(native, "watch", (path, options, notify) => {
    event = notify;
    return { close() {}, on() {} };
  });
  syncBuiltinESMExports();

  // Keep the real Files listing and reader. Only the native open is
  // controlled, with a generated file and a pause during the second read.
  const files = [];
  const started = Promise.withResolvers();
  const resume = Promise.withResolvers();
  const cache = new FolderCache(home, undefined, async (parent, key) => {
    assert.equal(key, name);
    const file = await open(photo, "r");
    files.push(file);
    if (files.length === 2) {
      started.resolve();
      await resume.promise;
    }
    return { kind: "opened", file, facts: await file.stat({ bigint: true }) };
  });
  t.after(async () => {
    resume.resolve();
    cache.close();
    t.mock.restoreAll();
    syncBuiltinESMExports();
    await rm(home, { recursive: true, force: true });
    for (const file of files) assert.equal(file.fd, -1);
  });

  await cache.preload("");
  const selected = () => cache.get("").entries.find(row => row.name === name);
  const first = selected();
  const thumbnail = {};
  const source = quickLookSource(cache, { picture: (path, entry) => entry === first ? thumbnail : undefined });
  const initial = source.select("", first, jpeg);
  await rename(join(home, "note"), join(home, "moved"));
  event("rename", "note");
  await cache.preload("");
  assert.equal(source.select("", selected(), jpeg), initial);
  const signal = new AbortController().signal;
  const shown = await initial.open(signal);
  assert.equal(native.readFileSync(shown.fd, "utf8"), "first");
  await shown.close();

  source.close();
  const reopened = source.select("", selected(), jpeg);
  assert.notEqual(reopened.id, initial.id);
  const pending = reopened.open(signal);
  await started.promise;
  await writeFile(photo, "edited");
  event("change", name);
  await cache.preload("");
  const edited = source.select("", selected(), jpeg);
  assert.notEqual(edited.id, reopened.id);
  assert.equal(edited.thumbnail, undefined);
  resume.resolve();
  await assert.rejects(pending, { name: "AbortError" });
  assert.equal(files[1].fd, -1);

  await writeFile(join(home, "incoming"), "replacement");
  await rename(join(home, "incoming"), photo);
  event("rename", name);
  await cache.preload("");
  const replacement = source.select("", selected(), jpeg);
  assert.notEqual(replacement.id, edited.id);
  assert.equal(replacement.thumbnail, undefined);
  await assert.rejects(edited.open(signal), { name: "AbortError" });
  const current = await replacement.open(signal);
  source.close();
  assert.equal(native.readFileSync(current.fd, "utf8"), "replacement");
  await current.close();
});

test("Linux passes the actual byte name through the shared reader, even beside its literal escape", {
  skip: process.platform !== "linux",
}, async t => {
  const root = process.env.FILES_TEST_ROOT ?? fileURLToPath(new URL("../../../build/", import.meta.url));
  await mkdir(root, { recursive: true });
  const home = await mkdtemp(join(root, "quick-look-bytes-"));
  const raw = Buffer.from([255, ...Buffer.from(".jpg")]);
  const literal = "\\xFF.jpg";
  await writeFile(Buffer.concat([Buffer.from(home + "/"), raw]), "bytes");
  await writeFile(join(home, literal), "literal");
  const cache = new FolderCache(home, undefined, async (parent, key) => {
    const target = Buffer.concat([Buffer.from('/proc/self/fd/' + parent.fd + '/'), Buffer.from(key)]);
    const file = await open(target, "r");
    return { kind: "opened", file, facts: await file.stat({ bigint: true }) };
  });
  t.after(async () => {
    cache.close();
    await rm(home, { recursive: true, force: true });
  });
  await cache.preload("");
  const source = quickLookSource(cache, { picture: () => undefined });
  const entries = cache.get("").entries;
  assert.equal(entries.length, 2);
  for (const row of entries) {
    const item = source.select("", row, jpeg);
    const file = await item.open(new AbortController().signal);
    try {
      assert.equal(native.readFileSync(file.fd, "utf8"), row.name === literal ? "literal" : "bytes");
    } finally {
      await file.close();
    }
  }
  source.close();
});
