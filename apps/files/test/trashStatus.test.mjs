// The state of Trash as it is told with no window, over folders of the test's own.
import assert from "node:assert/strict";
import { fstatSync } from "node:fs";
import { mkdir, mkdtemp, rename, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";
import { build } from "esbuild";

const app = fileURLToPath(new URL("..", import.meta.url));
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "files-trash-status-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "status.mjs");
await build({
  stdin: {
    contents: `export { FolderCache } from "./src/folderCache.ts";
      export { TrashStatus, TRASH_COUNT_LIMIT } from "./src/trashStatus.ts";`,
    resolveDir: app,
  },
  outfile: bundle,
  platform: "node",
  format: "esm",
  bundle: true,
  external: ["react", "react/*", "bun:*", "@rouge-kit/react/platform"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
});
const { FolderCache, TrashStatus, TRASH_COUNT_LIMIT } = await import(pathToFileURL(bundle).href);

// Every folder is itself, and no item is asked about.
const identities = [];
const unread = () => assert.fail("an item or its record was read");
const fs = {
  identifyEntries: async (handle, names) => {
    identities.push(names.length);
    return {
      directory: { kind: "identified", identity: Buffer.from(String(fstatSync(handle.fd).ino)) },
      entries: names.map(() => ({ kind: "identified", identity: Buffer.of(1) })),
    };
  },
  readTrashRecord: unread, moveToTrash: unread, putBack: unread, removeFromTrash: unread,
};

async function account(t, { isMade = true } = {}) {
  const volume = await mkdtemp(join(dir, "account-"));
  await mkdir(join(volume, "files"));
  const trash = join(volume, "trash/files");
  const make = async (path = join(volume, "trash")) => {
    await mkdir(join(path, "files"), { recursive: true });
    await mkdir(join(path, "info"), { recursive: true });
  };
  if (isMade) await make();
  const cache = new FolderCache(join(volume, "files"), fs.identifyEntries);
  const opens = { count: 0, fail: false };
  const source = {
    openHomeTrash: async at => {
      opens.count++;
      if (opens.fail) throw Object.assign(new Error(), { code: "EIO" });
      return cache.openHomeTrash(at, fs);
    },
    countTrash: cache.countTrash.bind(cache),
  };
  const status = new TrashStatus(volume, source);
  t.after(() => { status.close(); cache.close(); });
  const follow = () => {
    const told = [];
    const stop = status.follow(state => told.push({ ...state, at: performance.now() }));
    const last = () => {
      if (!told.length) return;
      const { at, ...state } = told.at(-1);
      return state;
    };
    // The state once it is `expected`.
    const becomes = async expected => {
      for (let i = 0; i < 400; i++) {
        try { assert.deepEqual(last(), expected); return; } catch { await delay(10); }
      }
      assert.deepEqual(last(), expected);
    };
    return { told, stop, last, becomes };
  };
  const add = name => writeFile(Buffer.concat([Buffer.from(trash + "/"), Buffer.from(name)]), "secret");
  return { volume, trash, make, cache, status, opens, follow, add };
}

const empty = { state: "empty" };
const unavailable = { state: "unavailable" };
const unknown = { state: "unknown" };
const full = count => ({ state: "full", count });

test("the state is empty or full with a count and nothing else", async t => {
  const { follow, add, cache, volume } = await account(t);
  const first = follow();
  await first.becomes(empty);
  // A first read that is quick is never said to be unknown.
  assert.equal(first.told.length, 1);
  await add("Report.pdf");
  await first.becomes(full(1));
  await add(".hidden");
  await mkdir(join(volume, "trash/files/Folder"), { mode: 0 });
  await first.becomes(full(3));
  assert.deepEqual(identities.filter(Boolean), []);
  for (const { at, ...state } of first.told) {
    assert.deepEqual(Object.keys(state).filter(key => key !== "state" && key !== "count"), []);
  }
  // As many as the window lists. A record without an item is none.
  await writeFile(join(volume, "trash/info/Gone.trashinfo"), "");
  const trash = await cache.openHomeTrash(volume, { ...fs, readTrashRecord: async () => ({ kind: "missing" }) });
  assert.equal((await cache.listTrash(trash)).length, 3);
  assert.equal(await cache.countTrash(trash, TRASH_COUNT_LIMIT), 3);
  await trash.directory.close();
  await rm(join(volume, "trash/files/Folder"), { recursive: true });
  await first.becomes(full(2));
});

test("the count stops at a thousand", async t => {
  const { follow, add, cache, volume } = await account(t);
  for (let i = 0; i < TRASH_COUNT_LIMIT + 5; i++) await add(`item ${i}`);
  const first = follow();
  await first.becomes(full(TRASH_COUNT_LIMIT));
  const trash = await cache.openHomeTrash(volume, fs);
  assert.equal(await cache.countTrash(trash, 10), 10);
  await trash.directory.close();
});

// macOS (FSEvents) can lose a change made the moment after a watch is set: 13 of 300 tries on a new
// folder, none after a pause. Linux (inotify) hears from the call on, and is not waited for.
const listening = () => process.platform === "darwin" && delay(100);

test("Trash made, replaced and removed while it is watched is followed", async t => {
  const { volume, trash, make, follow, add } = await account(t, { isMade: false });
  const first = follow();
  await first.becomes(unavailable);
  await listening();
  await make();
  await first.becomes(empty);
  await listening();
  await add("one");
  await first.becomes(full(1));

  await listening();
  const other = join(volume, "other");
  await make(other);
  await writeFile(join(other, "files/a"), "");
  await writeFile(join(other, "files/b"), "");
  await rename(join(volume, "trash"), join(volume, "old"));
  await rename(other, join(volume, "trash"));
  await first.becomes(full(2));
  await listening();
  await add("c");
  await first.becomes(full(3));

  // Only the folder of the items, made again.
  await listening();
  await rm(trash, { recursive: true });
  await first.becomes(unavailable);
  await listening();
  await mkdir(trash);
  await first.becomes(empty);
  await listening();
  await add("again");
  await first.becomes(full(1));

  await listening();
  await rm(join(volume, "trash/info"), { recursive: true });
  await first.becomes(unavailable);
  await listening();
  await mkdir(join(volume, "trash/info"));
  await first.becomes(full(1));
  await listening();
  await rm(join(volume, "trash"), { recursive: true });
  await first.becomes(unavailable);
  await listening();
  await make();
  await first.becomes(empty);
});

test("a first read that takes longer than a second is unknown until it answers", async t => {
  const gate = Promise.withResolvers();
  const status = new TrashStatus("/nowhere", { openHomeTrash: () => gate.promise, countTrash: unread });
  t.after(() => status.close());
  const told = [];
  status.follow(state => told.push(state));
  await delay(700);
  assert.deepEqual(told, []);
  await delay(600);
  assert.deepEqual(told, [unknown]);
  gate.resolve(undefined);
  await delay(50);
  assert.deepEqual(told, [unknown, unavailable]);
});

test("a read that failed is unknown", async t => {
  const { follow, add, opens } = await account(t);
  const first = follow();
  await first.becomes(empty);
  opens.fail = true;
  await add("one");
  await first.becomes(unknown);
  opens.fail = false;
  await add("two");
  await first.becomes(full(2));
});

test("many changes are told a few times a second, and the last one always", async t => {
  const { follow, add, trash } = await account(t);
  const first = follow();
  await first.becomes(empty);
  const start = performance.now();
  let count = 0;
  while (performance.now() - start < 1500) await add(`item ${count++}`);
  await first.becomes(full(Math.min(count, TRASH_COUNT_LIMIT)));
  const seconds = (performance.now() - start) / 1000;
  assert.ok(first.told.length <= seconds * 4 + 3, `${first.told.length} in ${seconds} s`);
  for (let i = 0; i < count; i++) await rm(join(trash, `item ${i}`));
  await first.becomes(empty);
});

test("one source serves every follower, from the first to the last", async t => {
  const { follow, add, opens, status } = await account(t);
  await delay(300);
  assert.equal(opens.count, 0);
  const first = follow();
  await first.becomes(empty);
  const reads = opens.count;
  const second = follow();
  assert.deepEqual(second.last(), empty);
  assert.equal(opens.count, reads);
  // One that fails keeps nothing from the others.
  const broken = status.follow(() => { throw new Error("broken"); });
  await add("one");
  await first.becomes(full(1));
  await second.becomes(full(1));
  broken();
  first.stop();
  await add("two");
  await second.becomes(full(2));
  second.stop();
  await delay(300);
  const idle = opens.count;
  await add("three");
  await delay(400);
  assert.equal(opens.count, idle);
  // What was read before is not given as the state now.
  const third = follow();
  assert.equal(third.last(), undefined);
  await third.becomes(full(3));
  status.close();
  await add("four");
  await delay(400);
  assert.deepEqual(third.last(), full(3));
});

test("with no account folder there is no Trash", async t => {
  const status = new TrashStatus(undefined, { openHomeTrash: unread, countTrash: unread });
  t.after(() => status.close());
  const told = [];
  status.follow(state => told.push(state));
  await delay(50);
  assert.deepEqual(told, [unavailable]);
});
