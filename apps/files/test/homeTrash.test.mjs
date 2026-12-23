import assert from "node:assert/strict";
import fs from "node:fs";
import { mkdir, mkdtemp, open, readFile, rename, rm, symlink, writeFile } from "node:fs/promises";
import { syncBuiltinESMExports } from "node:module";
import { join } from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { FolderCache } from "../src/folderCache.ts";
import { originalPath, readTrashItem } from "../src/homeTrash.ts";

const key = ".Trash-1000";
const files = key + "/files";
const info = key + "/info";
const parent = Buffer.of(1);
const item = Buffer.of(2);
const target = { key: "note 2", path: "Work", name: "note", parent, item };
const record = { kind: "read", path: Buffer.from("Work/note"), item, parent };
const identified = identity => ({ kind: "identified", identity });

// No native call or real Trash. The test supplies each Kit reply, and
// controls changes to the generated directories independently of watches.
async function fixture(t) {
  const build = process.env.FILES_TEST_ROOT ?? fileURLToPath(new URL("../../../build/", import.meta.url));
  await mkdir(build, { recursive: true });
  const root = await mkdtemp(join(build, "home-trash-"));
  for (const path of ["Work", files, info]) await mkdir(join(root, path), { recursive: true });
  const note = join(root, "Work/note");
  await writeFile(note, "new");
  await writeFile(join(root, files, "note"), "old");
  const cache = new FolderCache(root);
  const directory = await open(join(root, key));
  const trash = { directory, key, fs: {
    identifyEntries: async (_, names) => ({ directory: identified(parent), entries: names.map(() => identified(item)) }),
    readTrashRecord: async () => record,
    moveToTrash: assert.fail,
    putBack: assert.fail,
  } };
  t.mock.method(fs, "watch", () => { throw new Error("no watches"); });
  syncBuiltinESMExports();
  t.after(async () => {
    cache.close();
    t.mock.restoreAll();
    syncBuiltinESMExports();
    await directory.close();
    await rm(root, { recursive: true, force: true });
  });
  await cache.preload("Work");
  return { cache, root, note, trash, listing: cache.get("Work") };
}

test("Undo uses the numbered name and exact original after reopening, even without watches", async t => {
  const { cache, root, note, trash, listing } = await fixture(t);
  const second = join(root, files, target.key);
  const metadata = join(root, info, "note 2.trashinfo");
  await Promise.all([cache.preload(files), cache.preload(info)]);
  let source;
  trash.fs.moveToTrash = async (from, handle, location) => {
    source = from.directory;
    assert.equal(handle, trash.directory);
    assert.deepEqual(from.name, Buffer.from("note"));
    assert.deepEqual(location.path, record.path);
    assert.ok(location.deletedAt instanceof Date);
    await writeFile(metadata, "record", { flag: "wx" });
    await writeFile(second, "new", { flag: "wx" });
    await rm(note);
    return { kind: "trashed", name: Buffer.from(target.key) };
  };
  assert.deepEqual(await cache.moveToTrash(trash, "Work", listing, "note"), { kind: "trashed", undo: target });
  assert.equal(source.fd, -1);
  assert.deepEqual(cache.get("Work").entries, []);
  assert.deepEqual(cache.get(files).entries.map(row => row.name).sort(), ["note", "note 2"]);
  assert.equal(cache.get(info).entries.length, 1);
  cache.close();

  const next = new FolderCache(root);
  t.after(() => next.close());
  await Promise.all([next.preload("Work"), next.preload(files), next.preload(info)]);
  trash.fs.readTrashRecord = async (handle, name) => {
    assert.equal(handle, trash.directory);
    assert.deepEqual(name, Buffer.from(target.key));
    return record;
  };
  const read = await readTrashItem(trash, target.key);
  assert.deepEqual(read, { kind: "read", target });
  let destination;
  trash.fs.putBack = async (handle, name, to, options) => {
    destination = to.directory;
    assert.equal(handle, trash.directory);
    assert.deepEqual(name, Buffer.from(target.key));
    assert.deepEqual(options, { item });
    assert.deepEqual(to.name, Buffer.from("note"));
    await writeFile(note, "new", { flag: "wx" });
    await rm(second);
    return { kind: "restored", isRecordLeft: true };
  };
  assert.deepEqual(await next.putBack(trash, read.target), { kind: "restored", isRecordLeft: true });
  assert.equal(destination.fd, -1);
  assert.equal(next.get("Work").entries[0].name, "note");
  assert.deepEqual(next.get(files).entries.map(row => row.name), ["note"]);
  assert.equal(next.get(info).entries.length, 1);
  assert.equal(await readFile(join(root, files, "note"), "utf8"), "old");
});

test("raw parent, leaf and Trash keys cannot turn into their literal escape labels", async () => {
  const path = Buffer.of(0xff, 47, 0xfe);
  const trash = { key, fs: { readTrashRecord: async (_, name) => {
    assert.deepEqual(name, Buffer.of(0xfd));
    return { ...record, path };
  } } };
  const read = await readTrashItem(trash, "\0fd");
  assert.deepEqual(read.target, { key: "\0fd", path: "\0ff", name: "\0fe", parent, item });
  assert.deepEqual(originalPath(trash, read.target.path, read.target.name), path);
  assert.deepEqual(originalPath(trash, "\\xFF", "\\xFE"), Buffer.from("\\xFF/\\xFE"));
});

test("incomplete or redirected records and protected locations never reach a move", async t => {
  const { cache, trash } = await fixture(t);
  for (const path of [undefined, "", "/note", "Work//note", "Work/", "./note", "../note", "a\0b", key, files + "/note"]) {
    trash.fs.readTrashRecord = async () => ({ ...record, path: path && Buffer.from(path) });
    assert.equal((await cache.putBack(trash, target)).kind, "noRecord");
  }
  for (const change of [{ kind: "missing" }, { kind: "unreadable" }, { parent: undefined }, { item: Buffer.alloc(0) }]) {
    trash.fs.readTrashRecord = async () => ({ ...record, ...change });
    assert.equal((await cache.putBack(trash, target)).kind, "noRecord");
  }
  assert.equal((await cache.moveToTrash(trash, "", {}, key)).kind, "invalidName");
  assert.equal((await cache.moveToTrash(trash, files, {}, "note")).kind, "invalidName");
  assert.deepEqual(originalPath(trash, "nested", key), Buffer.from("nested/" + key));
});

test("reused Trash name, changed directory and conflicts never replace a file", async t => {
  const { cache, trash, root, note } = await fixture(t);
  for (const [change, kind] of [[{ item: parent }, "otherItem"], [{ parent: item }, "otherParent"],
    [{ path: Buffer.from("Work/other") }, "otherParent"]]) {
    trash.fs.readTrashRecord = async () => ({ ...record, ...change });
    assert.equal((await cache.putBack(trash, target)).kind, kind);
  }
  trash.fs.readTrashRecord = async () => record;
  const identify = trash.fs.identifyEntries;
  trash.fs.identifyEntries = async () => ({ directory: identified(item), entries: [] });
  assert.equal((await cache.putBack(trash, target)).kind, "otherParent");
  trash.fs.identifyEntries = identify;
  await symlink("Work", join(root, "Redirect"));
  for (const path of ["Gone", "Redirect"]) {
    trash.fs.readTrashRecord = async () => ({ ...record, path: Buffer.from(path + "/note") });
    assert.equal((await cache.putBack(trash, { ...target, path })).kind, "otherParent");
  }
  trash.fs.readTrashRecord = async () => record;
  const second = join(root, files, target.key);
  await writeFile(second, "discarded");
  let calls = 0;
  for (const kind of ["exists", "missing", "otherItem", "otherVolume", "unsupported"]) {
    trash.fs.putBack = async () => { calls++; return { kind }; };
    assert.equal((await cache.putBack(trash, target)).kind, kind);
  }
  assert.equal(calls, 5);
  assert.equal(await readFile(note, "utf8"), "new");
  assert.equal(await readFile(second, "utf8"), "discarded");
});

test("refused, changed or unproven sources stay in place", async t => {
  const { cache, trash, listing, root, note } = await fixture(t);
  for (const kind of ["unsupported", "noTrash", "otherVolume", "missing"]) {
    trash.fs.moveToTrash = async () => ({ kind });
    assert.equal((await cache.moveToTrash(trash, "Work", listing, "note")).kind, kind);
  }
  trash.fs.moveToTrash = assert.fail;
  const identify = trash.fs.identifyEntries;
  trash.fs.identifyEntries = async () => ({ directory: identified(parent), entries: [{ kind: "unavailable" }] });
  assert.equal((await cache.moveToTrash(trash, "Work", listing, "note")).kind, "unsupported");
  trash.fs.identifyEntries = identify;
  await writeFile(join(root, "Work/changed"), "");
  fs.utimesSync(join(root, "Work"), 1, 1);
  await assert.rejects(cache.moveToTrash(trash, "Work", listing, "note"), { code: "ESTALE" });
  assert.equal(await readFile(note, "utf8"), "new");
});

test("close before delivery refuses the operation, a late success remains committed", async t => {
  for (const before of [true, false]) {
    const { cache, trash, listing } = await fixture(t);
    const gate = Promise.withResolvers();
    const started = Promise.withResolvers();
    let calls = 0;
    const identify = trash.fs.identifyEntries;
    trash.fs.identifyEntries = async (...args) => {
      if (before) { started.resolve(); await gate.promise; }
      return identify(...args);
    };
    trash.fs.moveToTrash = async () => {
      calls++;
      started.resolve();
      await gate.promise;
      return { kind: "trashed", name: Buffer.from(target.key) };
    };
    const pending = cache.moveToTrash(trash, "Work", listing, "note");
    await started.promise;
    cache.close();
    gate.resolve();
    if (before) await assert.rejects(pending, { code: "ESTALE" });
    else assert.equal((await pending).kind, "trashed");
    assert.equal(calls, before ? 0 : 1);
    assert.equal(cache.get("Work"), undefined);
  }
});

test("a parent swapped while waiting for its identity cannot receive a restore", async t => {
  const { cache, trash, root } = await fixture(t);
  trash.fs.identifyEntries = async () => {
    await rename(join(root, "Work"), join(root, "Elsewhere"));
    await mkdir(join(root, "Work"));
    return { directory: identified(parent), entries: [] };
  };
  assert.equal((await cache.putBack(trash, target)).kind, "otherParent");
  assert.equal(await readFile(join(root, "Elsewhere/note"), "utf8"), "new");
});

test("a fresh listing can reuse a row object but cannot inherit a discarded selection", async t => {
  const { cache, trash, note, root, listing } = await fixture(t);
  await rm(note);
  await writeFile(note, "replacement");
  fs.utimesSync(join(root, "Work"), 1, 1);
  await cache.preload("Work");
  assert.notEqual(cache.get("Work"), listing);
  await assert.rejects(cache.moveToTrash(trash, "Work", listing, "note"), { code: "ESTALE" });
  assert.equal(await readFile(note, "utf8"), "replacement");
});

test("a rejected operation is never retried and borrowed handles are released", async t => {
  const { cache, trash, listing } = await fixture(t);
  const handles = [];
  trash.fs.moveToTrash = async from => { handles.push(from.directory); throw new Error("lost"); };
  trash.fs.putBack = async (_, name, to) => { handles.push(to.directory); throw new Error("lost"); };
  await assert.rejects(cache.moveToTrash(trash, "Work", listing, "note"), /lost/);
  await assert.rejects(cache.putBack(trash, target), /lost/);
  assert.deepEqual(handles.map(handle => handle.fd), [-1, -1]);
  assert.notEqual(trash.directory.fd, -1);
});

test("closing during a delayed record read cannot start Put Back", async t => {
  const { cache, trash } = await fixture(t);
  const reply = Promise.withResolvers();
  trash.fs.readTrashRecord = () => reply.promise;
  const pending = cache.putBack(trash, target);
  cache.close();
  reply.resolve(record);
  await assert.rejects(pending, { code: "ESTALE" });
});

test("a byte-named parent and leaf reach the controlled operations exactly on Linux",
  { skip: process.platform !== "linux" }, async t => {
    const { root, cache, trash } = await fixture(t);
    const folder = Buffer.concat([Buffer.from(root + "/"), Buffer.of(0xff)]);
    const path = Buffer.concat([folder, Buffer.of(47, 0xfe)]);
    await mkdir(folder);
    await writeFile(path, "raw");
    await writeFile(Buffer.concat([folder, Buffer.from("/\\xFE")]), "literal");
    await cache.preload("\0ff");
    trash.fs.moveToTrash = async (from, handle, location) => {
      assert.deepEqual(from.name, Buffer.of(0xfe));
      assert.deepEqual(location.path, Buffer.of(0xff, 47, 0xfe));
      return { kind: "otherVolume" };
    };
    const move = await cache.moveToTrash(trash, "\0ff", cache.get("\0ff"), "\0fe");
    assert.equal(move.kind, "otherVolume");
    trash.fs.readTrashRecord = async () => ({ ...record, path: Buffer.of(0xff, 47, 0xfe) });
    trash.fs.putBack = async (_, name, to) => {
      assert.deepEqual(name, Buffer.of(0xfd));
      assert.deepEqual(to.name, Buffer.of(0xfe));
      return { kind: "exists" };
    };
    const restore = await cache.putBack(trash, { ...target, key: "\0fd", path: "\0ff", name: "\0fe" });
    assert.equal(restore.kind, "exists");
    assert.equal(await readFile(path, "utf8"), "raw");
  });
