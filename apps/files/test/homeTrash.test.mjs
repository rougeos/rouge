import assert from "node:assert/strict";
import fs from "node:fs";
import { mkdir, mkdtemp, open, readdir, readFile, rename, rm, stat, symlink, writeFile } from "node:fs/promises";
import { syncBuiltinESMExports } from "node:module";
import { homedir } from "node:os";
import { join } from "node:path";
import test, { after } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";
import { build as bundle } from "esbuild";
import { createElement } from "react";
import { act, create } from "react-test-renderer";
import { addonPath } from "@rouge-kit/react/addon";
import * as kit from "@rouge-kit/fs";
import { FolderCache } from "../src/folderCache.ts";
import { folderRows } from "../src/folderRows.ts";
import { originalPath, readTrashItem } from "../src/homeTrash.ts";

const files = "trash/files";
const info = "trash/info";
const parent = Buffer.of(1);
const item = Buffer.of(2);
const target = { key: "note 2", path: "Work", name: "note", parent, item };
const record = { kind: "read", path: Buffer.from("Work/note"), item, parent };
const identified = identity => ({ kind: "identified", identity });

const build = process.env.FILES_TEST_ROOT ?? fileURLToPath(new URL("../../../build/", import.meta.url));

const output = fileURLToPath(new URL("../../../build/", import.meta.url));
await mkdir(output, { recursive: true });
const dir = await mkdtemp(join(output, "trash-selection-"));
after(() => rm(dir, { recursive: true, force: true }));
const outfile = join(dir, "controller.mjs");
await bundle({
  stdin: {
    contents: `
      export { LiveDb } from "@rouge-kit/live-query";
      export { FilesWindows } from "./windowState.ts";
      export { FilesWindowContext, useWindowState } from "./useWindowState.ts";
      export { useTrashSelection } from "./useTrashSelection.ts";
    `,
    resolveDir: fileURLToPath(new URL("../src/", import.meta.url)),
  },
  outfile, platform: "node", format: "esm", bundle: true,
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
});
const { LiveDb, FilesWindows, FilesWindowContext, useWindowState, useTrashSelection } = await import(pathToFileURL(outfile).href);
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
after(() => { delete globalThis.IS_REACT_ACT_ENVIRONMENT; });

// A private generated Home on one volume. Only the native exercise
// supplies Kit itself. The others control each reply independently.
async function fixture(t, operations, base = build, moveEntry, hasWatches = false) {
  if (base === build) await mkdir(build, { recursive: true });
  const volume = await mkdtemp(join(base, "home-trash-"));
  const root = join(volume, "files");
  t.after(() => rm(volume, { recursive: true, force: true }));
  for (const path of ["files/Work", files, info]) await mkdir(join(volume, path), { recursive: true });
  const note = join(root, "Work/note");
  await writeFile(note, "new");
  if (!operations) await writeFile(join(volume, files, "note"), "old");
  const io = operations ?? {
    identifyEntries: async (_, names) => ({ directory: identified(parent), entries: names.map(() => identified(item)) }),
    readTrashRecord: async () => record,
    moveToTrash: assert.fail,
    putBack: assert.fail,
  };
  const cache = new FolderCache(root, io.identifyEntries, undefined, moveEntry);
  const trash = await cache.openHomeTrash(volume, io);
  if (!operations) assert.ok(trash);
  if (!hasWatches) {
    t.mock.method(fs, "watch", () => { throw new Error("no watches"); });
    syncBuiltinESMExports();
  }
  t.after(async () => {
    cache.close();
    t.mock.restoreAll();
    syncBuiltinESMExports();
    await trash?.directory.close();
  });
  await cache.preload("Work");
  return { cache, volume, root, note, trash, listing: cache.get("Work") };
}

async function browser(t, { cache, trash, volume }) {
  const db = await LiveDb.open(":memory:");
  const windows = new FilesWindows(db);
  const view = windows.open();
  view.update({ path: "Work", selected: ["note"] });
  const handles = [];
  const open = cache.openHomeTrash.bind(cache);
  const app = { view, windows, handles, volume };
  t.mock.method(cache, "openHomeTrash", async () => {
    const bin = await open(app.volume, trash.fs);
    if (bin) handles.push(bin.directory);
    await app.wait?.();
    return bin;
  });
  const Read = ({ search }) => {
    const { state } = useWindowState();
    const snapshot = cache.get(state.path);
    const { byName } = folderRows(snapshot, state.direction, search);
    app.current = useTrashSelection(state, snapshot, byName, cache, false, search);
    return null;
  };
  let root;
  app.render = (search = "", value = view) => act(() => {
    const child = createElement(FilesWindowContext.Provider, { value }, createElement(Read, { search }));
    if (root) root.update(child);
    else root = create(child);
  });
  t.after(async () => {
    await act(() => root.unmount());
    view.finish("ended");
    db.raw.close();
    for (const handle of handles) assert.equal(handle.fd, -1);
  });
  await app.render();
  return app;
}

test("only one visible Home selection can move, once, through its current handler", async t => {
  const home = await fixture(t);
  const app = await browser(t, home);
  const first = app.current;
  assert.equal(first.canMove, true);
  await app.render("hidden");
  assert.equal(app.current.canMove, false);
  await act(() => first.move());
  await app.render();
  for (const selected of [[], ["note", "gone"], ["gone"]]) {
    await act(() => app.view.update({ selected }));
    assert.equal(app.current.canMove, false);
    await act(() => app.current.move());
  }
  await act(() => app.view.update({ selected: ["note"] }));
  await act(() => first.move());
  assert.equal(home.cache.openHomeTrash.mock.callCount(), 0);
  app.volume = join(home.volume, "absent");
  await act(() => app.current.move());
  assert.equal(app.current.answer.kind, "noTrash");
  assert.deepEqual(await readdir(home.root), ["Work"]);
  app.volume = home.volume;
  home.trash.fs.moveToTrash = t.mock.fn(async () => { throw new Error("lost"); });
  const action = app.current.move;
  await act(async () => { await Promise.all([action(), action()]); });
  await act(() => action());
  assert.equal(app.current.answer.kind, "unknown");
  assert.equal(home.trash.fs.moveToTrash.mock.callCount(), 1);
  assert.equal(app.handles.length, 1);
  assert.equal(app.handles[0].fd, -1);
  assert.equal(await readFile(home.note, "utf8"), "new");
});

for (const change of ["selection", "away and back", "folder", "row", "window", "close", "quit"]) {
  test(`a change during the Trash open retires the move and closes its handle (${change})`, async t => {
    const home = await fixture(t);
    const app = await browser(t, home);
    const started = Promise.withResolvers();
    const gate = Promise.withResolvers();
    app.wait = () => { started.resolve(); return gate.promise; };
    const move = t.mock.method(home.cache, "moveToTrash");
    let pending;
    await act(async () => { pending = app.current.move(); await started.promise; });
    assert.equal(app.current.isPending, true);
    await act(() => app.current.move());
    assert.equal(app.handles.length, 1);
    const other = app.windows.open();
    other.update(app.view.get());
    if (change === "window") await app.render("", other);
    if (change === "row") {
      await rename(home.note, home.note + "-old");
      await writeFile(home.note, "replacement");
      await home.cache.preload("Work");
      assert.notEqual(home.cache.get("Work"), home.listing);
    }
    await act(async () => {
      if (change === "selection") app.view.update({ selected: [] });
      if (change === "away and back") {
        app.view.update({ selected: [] });
        app.view.update({ selected: ["note"] });
      }
      if (change === "folder") app.view.update({ path: "" });
      if (change === "close") app.view.finish("closed");
      if (change === "quit") app.view.finish("quit");
      gate.resolve();
      await pending;
    });
    assert.equal(move.mock.callCount(), 0);
    assert.equal(app.handles[0].fd, -1);
    assert.equal(app.current.canUndo, false);
    other.finish("ended");
  });
}

test("a new selection during the item check prevents the final Kit move", async t => {
  const home = await fixture(t);
  const app = await browser(t, home);
  const identify = home.trash.fs.identifyEntries;
  home.trash.fs.identifyEntries = async (folder, keys) => {
    if (keys.length) app.view.update({ selected: [] });
    return identify(folder, keys);
  };
  const move = t.mock.method(home.trash.fs, "moveToTrash");
  await act(() => app.current.move());
  assert.equal(move.mock.callCount(), 0);
  assert.equal(app.current.answer.kind, "staleListing");
});

test("a window closed during an Undo record read cannot start Put Back", async t => {
  const home = await fixture(t);
  const app = await browser(t, home);
  home.trash.fs.moveToTrash = async () => ({ kind: "trashed", name: Buffer.from(target.key) });
  await act(() => app.current.move());
  assert.equal(app.current.canUndo, true);
  const reading = Promise.withResolvers();
  const reply = Promise.withResolvers();
  home.trash.fs.readTrashRecord = () => { reading.resolve(); return reply.promise; };
  const restore = t.mock.method(home.trash.fs, "putBack");
  let pending;
  await act(async () => { pending = app.current.undo(); await reading.promise; });
  app.view.finish("closed");
  await act(async () => { reply.resolve(record); await pending; });
  assert.equal(restore.mock.callCount(), 0);
  assert.equal(app.handles.length, 2);
});

// The toolbar takes no typing while Undo runs, so only the controller can be given this.
test("a search that arrives while Undo runs decides what it selects", async t => {
  const home = await fixture(t);
  const app = await browser(t, home);
  const saved = join(home.volume, files, target.key);
  home.trash.fs.moveToTrash = async () => {
    await rename(home.note, saved);
    return { kind: "trashed", name: Buffer.from(target.key) };
  };
  await act(() => app.current.move());
  await act(() => app.view.update({ selected: [] }));
  const reply = Promise.withResolvers();
  const started = Promise.withResolvers();
  home.trash.fs.putBack = async () => {
    started.resolve();
    await reply.promise;
    await rename(saved, home.note);
    return { kind: "restored", isRecordLeft: false };
  };
  let pending;
  await act(async () => { pending = app.current.undo(); await started.promise; });
  await app.render("zzz");
  await act(async () => { reply.resolve(); await pending; });
  assert.equal(app.current.answer.kind, "restored");
  assert.deepEqual(app.view.get().selected, []);
});

test("Undo keeps the exact numbered move through refresh, a new selection and refusal", async t => {
  const home = await fixture(t);
  const app = await browser(t, home);
  const saved = join(home.volume, files, target.key);
  home.trash.fs.moveToTrash = async () => {
    await rename(home.note, saved);
    return { kind: "trashed", name: Buffer.from(target.key) };
  };
  await act(() => app.current.move());
  assert.equal(app.current.answer.kind, "trashed");
  assert.equal(app.current.canMove, false);
  assert.equal(app.current.canUndo, true);
  await writeFile(home.note, "occupied", { flag: "wx" });
  await home.cache.preload("Work");
  await app.render();
  home.trash.fs.moveToTrash = async () => ({ kind: "otherItem" });
  await act(() => app.current.move());
  assert.equal(app.current.answer.kind, "otherItem");
  await act(() => app.view.update({ selected: [] }));
  const restored = [];
  home.trash.fs.putBack = async (_, key, to, options) => {
    restored.push([key, to.name, options]);
    if (restored.length === 1) return { kind: "exists" };
    await rename(saved, home.note);
    return { kind: "restored", isRecordLeft: true };
  };
  const undo = app.current.undo;
  await act(async () => { await Promise.all([undo(), undo()]); });
  assert.equal(app.current.answer.kind, "exists");
  assert.equal(app.current.canUndo, true);
  assert.equal(await readFile(home.note, "utf8"), "occupied");
  await rename(home.note, home.note + "-occupied");
  await act(() => undo());
  assert.equal(restored.length, 1);
  await act(() => app.current.undo());
  assert.deepEqual(app.current.answer, { kind: "restored", isRecordLeft: true });
  assert.equal(app.current.canUndo, false);
  assert.equal(await readFile(home.note, "utf8"), "new");
  assert.deepEqual(restored, Array(2).fill([Buffer.from(target.key), Buffer.from("note"), { item }]));
  assert.equal(await readFile(join(home.volume, files, "note"), "utf8"), "old");
});

for (const [arrival, kind] of [
  ["different", "trashChanged"], ["missing", "trashChanged"],
  ["failed", "trashUnverified"], ["rejected", "trashUnverified"], ["lost folder", "trashUnverified"],
]) {
  test(`a committed Trash move with no confirmed arrival retires the earlier Undo (${arrival})`, async t => {
    const home = await fixture(t);
    const app = await browser(t, home);
    const folder = join(home.volume, files);
    const saved = join(folder, target.key);
    const next = join(folder, "note 3");
    const io = home.trash.fs;
    io.moveToTrash = async () => {
      await rename(home.note, saved);
      return { kind: "trashed", name: Buffer.from(target.key) };
    };
    await act(() => app.current.move());
    assert.equal(app.current.canUndo, true);
    const oldUndo = app.current.undo;
    await writeFile(home.note, "second", { flag: "wx" });
    await home.cache.preload("Work");
    await app.render();

    const checks = [];
    io.moveToTrash = t.mock.fn(async () => {
      await rename(home.note, next);
      if (arrival === "lost folder") await rename(folder, folder + "-aside");
      io.identifyEntries = async (handle, names) => {
        checks.push({ handle, names });
        if (arrival === "rejected") throw new Error("no answer");
        const entry = arrival === "different" ? identified(Buffer.of(3))
          : arrival === "missing" ? { kind: "missing" } : { kind: "failed", code: "EACCES" };
        return { directory: identified(parent), entries: [entry] };
      };
      return { kind: "trashed", name: Buffer.from("note 3") };
    });
    const read = t.mock.method(io, "readTrashRecord");
    await act(() => app.current.move());
    assert.deepEqual(app.current.answer, { kind, key: "note 3" });
    assert.equal(app.current.canUndo, false);
    assert.equal(app.current.canMove, false);
    await act(() => oldUndo());
    await act(() => app.current.undo());
    assert.equal(read.mock.callCount(), 0);
    assert.equal(io.moveToTrash.mock.callCount(), 1);
    assert.deepEqual(home.cache.get("Work").entries, []);
    if (arrival === "lost folder") {
      assert.deepEqual(checks, []);
      await rename(folder + "-aside", folder);
    } else {
      assert.deepEqual(checks.map(check => check.names), [[Buffer.from("note 3")]]);
      assert.equal(checks[0].handle.fd, -1);
    }
    assert.equal(await readFile(saved, "utf8"), "new");
    assert.equal(await readFile(next, "utf8"), "second");
  });
}

test("the arrival check uses the returned byte name on the Trash files directory", async t => {
  const { cache, trash, volume, listing } = await fixture(t);
  const raw = Buffer.of(0xff, 32, 50);
  let check;
  trash.fs.moveToTrash = async () => {
    trash.fs.identifyEntries = async (handle, names) => {
      check = { handle, names, ino: (await handle.stat({ bigint: true })).ino };
      return { directory: identified(parent), entries: [identified(item)] };
    };
    return { kind: "trashed", name: raw };
  };
  const result = await cache.moveToTrash(trash, "Work", listing, "note");
  assert.deepEqual(result, { kind: "trashed", undo: { ...target, key: "\0ff2032" } });
  assert.ok(check);
  assert.deepEqual(check.names, [raw]);
  assert.equal(check.ino, fs.statSync(join(volume, files), { bigint: true }).ino);
  assert.equal(check.handle.fd, -1);
});

for (const [arrival, kind] of [
  ["different", "restoreChanged"], ["missing", "restoreChanged"],
  ["failed", "restoreUnverified"], ["rejected", "restoreUnverified"], ["moved parent", "restoreUnverified"],
]) {
  test(`a committed Put Back consumes Undo even without a confirmed arrival (${arrival})`, async t => {
    const home = await fixture(t);
    const app = await browser(t, home);
    const io = home.trash.fs;
    const saved = join(home.volume, files, target.key);
    io.moveToTrash = async () => {
      await rename(home.note, saved);
      return { kind: "trashed", name: Buffer.from(target.key) };
    };
    await act(() => app.current.move());
    assert.equal(app.current.canUndo, true);
    const checks = [];
    let destination;
    io.putBack = t.mock.fn(async (_, key, to) => {
      assert.deepEqual(key, Buffer.from(target.key));
      destination = to.directory;
      await rename(saved, home.note);
      if (arrival === "missing") await rename(home.note, home.note + "-saved");
      if (arrival === "different") {
        // Replace it as the refresh publishes. Checking only before the
        // refresh would still confirm the original at the old name.
        const stop = home.cache.subscribe("Work", () => {
          stop();
          fs.renameSync(home.note, home.note + "-saved");
          fs.writeFileSync(home.note, "replacement", { flag: "wx" });
        });
      }
      io.identifyEntries = async (handle, names) => {
        checks.push({ handle, names });
        if (arrival === "rejected") throw new Error("no reply");
        if (arrival === "moved parent") {
          await rename(join(home.root, "Work"), join(home.root, "Away"));
          await mkdir(join(home.root, "Work"));
          await writeFile(join(home.root, "Work/peer"), "other");
        }
        const entry = arrival === "failed" ? { kind: "failed", code: "EACCES" }
          : arrival === "missing" ? { kind: "missing" }
          : identified(fs.existsSync(home.note + "-saved") ? Buffer.of(3) : item);
        return { directory: identified(parent), entries: [entry] };
      };
      return { kind: "restored", isRecordLeft: true };
    });
    const undo = app.current.undo;
    await act(() => undo());
    assert.deepEqual(app.current.answer, { kind, isRecordLeft: true });
    assert.equal(app.current.canUndo, false);
    await act(() => undo());
    await act(() => app.current.undo());
    assert.equal(io.putBack.mock.callCount(), 1);
    assert.equal(destination.fd, -1);
    assert.equal(checks[0].handle, destination);
    assert.deepEqual(checks.map(check => check.names), [[Buffer.from(target.name)]]);
    const names = home.cache.get("Work").entries.map(row => row.name).sort();
    assert.deepEqual(names, (await readdir(join(home.root, "Work"))).sort());
    const original = arrival === "moved parent" ? join(home.root, "Away/note")
      : arrival === "different" || arrival === "missing" ? home.note + "-saved" : home.note;
    assert.equal(await readFile(original, "utf8"), "new");
    if (arrival === "different") assert.equal(await readFile(home.note, "utf8"), "replacement");
  });
}

test("a late Put Back checks the original byte name on its borrowed handle after close", async t => {
  const { cache, trash } = await fixture(t);
  const started = Promise.withResolvers();
  const reply = Promise.withResolvers();
  const checks = [];
  trash.fs.readTrashRecord = async () => ({ ...record, path: Buffer.concat([Buffer.from("Work/"), Buffer.of(0xfe)]) });
  trash.fs.putBack = async (_, key, to) => {
    assert.deepEqual(key, Buffer.of(0xfd));
    assert.deepEqual(to.name, Buffer.of(0xfe));
    started.resolve(to.directory);
    trash.fs.identifyEntries = async (handle, names) => {
      checks.push({ handle, names });
      return { directory: identified(parent), entries: [identified(item)] };
    };
    return reply.promise;
  };
  const pending = cache.putBack(trash, { ...target, key: "\0fd", name: "\0fe" });
  const destination = await started.promise;
  cache.close();
  reply.resolve({ kind: "restored", isRecordLeft: false });
  assert.deepEqual(await pending, { kind: "restored", isRecordLeft: false });
  assert.deepEqual(checks.map(check => check.names), [[Buffer.of(0xfe)]]);
  assert.equal(checks[0].handle, destination);
  assert.equal(destination.fd, -1);
});

test("an account folder without a Trash has no fallback", async t => {
  const cache = new FolderCache(build);
  const attempts = [];
  const probe = t.mock.method(fs.promises, "open", async path => {
    attempts.push(path);
    throw Object.assign(new Error(), { code: "ENOENT" });
  });
  syncBuiltinESMExports();
  try {
    assert.equal(await cache.openHomeTrash(), undefined);
    assert.deepEqual(attempts, process.platform === "linux" ? [homedir()] : []);
  } finally {
    probe.mock.restore();
    syncBuiltinESMExports();
    cache.close();
  }
});

test("no substitute Trash when the private view is absent, linked or unrelated", async t => {
  const { cache, volume, root, trash } = await fixture(t);
  const { fs } = trash;
  const absent = join(volume, "absent");
  assert.equal(await cache.openHomeTrash(absent, fs), undefined);
  await assert.rejects(readdir(absent), { code: "ENOENT" });

  const other = new FolderCache(join(root, "Work"));
  t.after(() => other.close());
  assert.equal(await other.openHomeTrash(volume, fs), undefined);
  for (const path of ["files", "trash", files, info]) {
    const entry = join(volume, path);
    const saved = entry + "-saved";
    await rename(entry, saved);
    assert.equal(await cache.openHomeTrash(volume, fs), undefined);
    await writeFile(entry, "ordinary file", { flag: "wx" });
    assert.equal(await cache.openHomeTrash(volume, fs), undefined);
    assert.equal(await readFile(entry, "utf8"), "ordinary file");
    await rm(entry);
    await symlink(saved, entry);
    assert.equal(await cache.openHomeTrash(volume, fs), undefined);
    await rm(entry);
    await rename(saved, entry);
  }
  assert.deepEqual(await readdir(root), ["Work"]);
  assert.deepEqual(await readdir(join(volume, info)), []);
});

test("Trash lists payloads after reopening and keeps each numbered move separate", async t => {
  const { cache, volume, root, trash } = await fixture(t);
  cache.close();
  await writeFile(join(volume, info, "orphan.trashinfo"), "never listed");
  await writeFile(join(volume, files, "note 2"), "newer");
  const next = new FolderCache(root);
  t.after(() => next.close());
  const fresh = await next.openHomeTrash(volume, trash.fs);
  t.after(() => fresh.directory.close());
  const second = Buffer.of(3);
  const deletedAt = "2024-02-29T13:04:05";
  let payload;
  fresh.fs.identifyEntries = async (folder, names) => {
    payload = folder;
    return { directory: identified(parent), entries: names.map(n => identified(String(n) === "note" ? item : second)) };
  };
  fresh.fs.readTrashRecord = async (handle, key) => {
    assert.equal(handle, fresh.directory);
    assert.ok(["note", "note 2"].includes(String(key)));
    return String(key) === "note" ? { ...record, deletedAt } : { ...record, item: second, deletedAt: "2023-02-29T13:04:05" };
  };
  const rows = await next.listTrash(fresh);
  assert.equal(payload.fd, -1);
  assert.notEqual(fresh.directory.fd, -1);
  assert.deepEqual(rows.toSorted((a, b) => a.key.localeCompare(b.key)), [
    { key: "note", kind: "file", identity: item, target: { ...target, key: "note" }, deletedAt },
    { key: "note 2", kind: "file", identity: second, target: { ...target, item: second }, deletedAt: undefined },
  ]);
});

test("only a matching mark warns about possible missing contents, even without a Put Back path", async t => {
  const { cache, trash, volume } = await fixture(t);
  await mkdir(join(volume, files, target.key));
  let answer = { ...record, isPartial: true };
  trash.fs.readTrashRecord = async (_, name) => String(name) === target.key ? answer : { kind: "missing" };
  const row = async () => (await cache.listTrash(trash)).find(entry => entry.key === target.key);
  const read = () => readTrashItem(trash, target.key);
  assert.deepEqual(await row(), { kind: "directory", identity: item, key: target.key, target, deletedAt: undefined, isPartial: true });
  assert.deepEqual(await read(), { kind: "read", target, isPartial: true });

  for (const field of ["parent", "path"]) {
    answer = { ...record, isPartial: true, [field]: undefined };
    assert.deepEqual(await row(), { kind: "directory", identity: item, key: target.key, target: undefined, deletedAt: undefined, isPartial: true });
    assert.deepEqual(await read(), { kind: "incomplete", isPartial: true });
  }
  for (answer of [{ ...record, isPartial: false }, record]) {
    assert.equal((await row()).isPartial, undefined);
    assert.deepEqual(await read(), { kind: "read", target });
  }
  for (answer of [{ kind: "missing" }, { kind: "unreadable" }, { ...record, isPartial: true, item: undefined }]) {
    assert.equal((await row()).isPartial, undefined);
    assert.equal((await read()).isPartial, undefined);
  }
});

test("a fresh marked read checks the current payload and closes only the files folder", async t => {
  const { cache, trash, volume } = await fixture(t);
  await mkdir(join(volume, files, target.key));
  trash.fs.readTrashRecord = async () => ({ ...record, isPartial: true });
  let current = identified(item);
  let payload;
  trash.fs.identifyEntries = async (folder, names) => {
    payload = folder;
    return { directory: identified(parent), entries: names.map(() => current) };
  };
  const rows = await cache.listTrash(trash);
  assert.equal(rows.find(row => row.key === target.key).isPartial, true);
  for (current of [identified(parent), { kind: "unavailable" }, { kind: "failed", code: "EACCES" }, { kind: "missing" }]) {
    payload = undefined;
    const read = await readTrashItem(trash, target.key);
    assert.equal(read.isPartial, undefined);
    assert.equal(payload.fd, -1);
    assert.notEqual(trash.directory.fd, -1);
  }
  current = identified(parent);
  assert.ok((await cache.listTrash(trash)).every(row => row.isPartial === undefined && !row.target));
});

test("a warning cannot follow the files folder when it is replaced during identification", async t => {
  const { trash, volume } = await fixture(t);
  const original = join(volume, files);
  await mkdir(join(original, target.key));
  trash.fs.readTrashRecord = async () => ({ ...record, isPartial: true });
  let payload;
  let checkedNames;
  trash.fs.identifyEntries = async (folder, names) => {
    payload = folder;
    checkedNames = names;
    await rename(original, join(volume, "previous"));
    await mkdir(original);
    await mkdir(join(original, target.key));
    return { directory: identified(parent), entries: [identified(item)] };
  };
  const read = await readTrashItem(trash, target.key);
  assert.deepEqual(checkedNames, [Buffer.from(target.key)]);
  assert.deepEqual(await readdir(join(volume, "previous", target.key)), []);
  assert.deepEqual(await readdir(join(original, target.key)), []);
  assert.equal(read.isPartial, undefined);
  assert.equal(payload.fd, -1);
  assert.notEqual(trash.directory.fd, -1);
});

test("unverified payloads stay visible without trusting a stale name or following a link", async t => {
  const { cache, trash, volume, note } = await fixture(t);
  await mkdir(join(volume, files, "folder"));
  await symlink(note, join(volume, files, "link"));
  const deletedAt = "2026-12-30T12:34:56";
  for (const change of [{ kind: "missing" }, { kind: "unreadable" }, { kind: "failed", code: "EACCES" },
    { item: parent }, { item: undefined }, { path: Buffer.from("/elsewhere") }, { parent: undefined }]) {
    trash.fs.readTrashRecord = async () => ({ ...record, deletedAt, ...change });
    const rows = await cache.listTrash(trash);
    assert.deepEqual(Object.fromEntries(rows.map(row => [row.key, row.kind])), { folder: "directory", link: "symlink", note: "file" });
    assert.ok(rows.every(row => !row.target));
    assert.ok(rows.every(row => row.deletedAt === (Object.hasOwn(change, "path") || Object.hasOwn(change, "parent")
      ? deletedAt : undefined)));
  }
  assert.equal(await readFile(note, "utf8"), "new");
});

test("empty Trash differs from a missing, replaced or redirected private folder", async t => {
  const { cache, volume, trash } = await fixture(t);
  await rm(join(volume, files, "note"));
  await writeFile(join(volume, info, "orphan.trashinfo"), "unpaired record");
  trash.fs.readTrashRecord = assert.fail;
  assert.deepEqual(await cache.listTrash(trash), []);
  for (const path of [files, info, "trash"]) {
    const entry = join(volume, path);
    const saved = entry + "-saved";
    await rename(entry, saved);
    assert.equal(await cache.listTrash(trash), undefined);
    await symlink(saved, entry);
    assert.equal(await cache.listTrash(trash), undefined);
    await rm(entry);
    await rename(saved, entry);
  }
});

test("a change during a Trash read invalidates all rows and releases the payload folder", async t => {
  const { cache, volume, trash } = await fixture(t);
  let payload;
  trash.fs.identifyEntries = async folder => {
    payload = folder;
    await writeFile(join(volume, files, "arrival"), "more");
    return { directory: identified(parent), entries: [identified(item)] };
  };
  await assert.rejects(cache.listTrash(trash), { code: "ESTALE" });
  assert.equal(payload.fd, -1);
});

test("a lost Trash read never produces a partial listing or closes the caller's handle", async t => {
  const { cache, volume, trash } = await fixture(t);
  await writeFile(join(volume, files, "another"), "more");
  trash.fs.readTrashRecord = async (_, name) => String(name) === "note" ? record : { kind: "noTrash" };
  assert.equal(await cache.listTrash(trash), undefined);
  const reading = Promise.withResolvers();
  const reply = Promise.withResolvers();
  trash.fs.readTrashRecord = async () => { reading.resolve(); return reply.promise; };
  const pending = cache.listTrash(trash);
  await reading.promise;
  cache.close();
  reply.resolve(record);
  await assert.rejects(pending, { code: "ESTALE" });
  assert.notEqual(trash.directory.fd, -1);
});

test("a rejected record waits for the rest of its batch before the caller can close Trash", async t => {
  const { cache, volume, trash } = await fixture(t);
  await writeFile(join(volume, files, "another"), "more");
  const reading = Promise.withResolvers();
  const reply = Promise.withResolvers();
  const error = Object.assign(new Error("denied"), { code: "EACCES" });
  trash.fs.readTrashRecord = async (_, name) => {
    if (String(name) === "note") throw error;
    reading.resolve();
    return reply.promise;
  };
  let settled = false;
  const pending = assert.rejects(cache.listTrash(trash), error).finally(() => { settled = true; });
  await reading.promise;
  await new Promise(resolve => setImmediate(resolve));
  assert.equal(settled, false);
  assert.notEqual(trash.directory.fd, -1);
  reply.resolve(record);
  await pending;
  assert.notEqual(trash.directory.fd, -1);
});

test("canceling during the final identity check drops all Trash rows and releases the folder", async t => {
  const { cache, trash } = await fixture(t);
  const controller = new AbortController();
  let payload;
  trash.fs.identifyEntries = async folder => {
    payload = folder;
    controller.abort();
    return { directory: identified(parent), entries: [identified(item)] };
  };
  await assert.rejects(cache.listTrash(trash, controller.signal), { name: "AbortError" });
  assert.equal(payload.fd, -1);
  assert.notEqual(trash.directory.fd, -1);
});

test("Trash reads every batch, stops on cancellation and never sends the whole bin at once", async t => {
  const { cache, volume, trash } = await fixture(t);
  for (let i = 0; i < 50; i++) await writeFile(join(volume, files, String(i)), "");
  const identify = t.mock.method(trash.fs, "identifyEntries");
  const rows = await cache.listTrash(trash);
  assert.equal(rows.length, 51);
  assert.equal(new Set(rows.map(row => row.key)).size, 51);
  assert.ok(identify.mock.callCount() > 1);
  assert.ok(identify.mock.calls.every(call => call.arguments[0].fd === -1));
  const controller = new AbortController();
  const read = t.mock.method(trash.fs, "readTrashRecord", async () => { controller.abort(); return record; });
  await assert.rejects(cache.listTrash(trash, controller.signal), { name: "AbortError" });
  assert.ok(read.mock.callCount() < rows.length);
  cache.close();
  await assert.rejects(cache.listTrash(trash), { code: "ESTALE" });
});

test("the two views must prove the same folder even with matching stamps", async t => {
  const { cache, volume, trash, listing, note } = await fixture(t);
  const identify = trash.fs.identifyEntries;
  for (const other of [identified(item), { kind: "unavailable", reason: "fileSystem" }]) {
    let calls = 0;
    trash.fs.identifyEntries = async (...args) => ++calls % 2
      ? identify(...args) : { directory: other, entries: [] };
    assert.equal(await cache.openHomeTrash(volume, trash.fs), undefined);
    if (other.kind === "identified") {
      await assert.rejects(cache.moveToTrash(trash, "Work", listing, "note"), { code: "ESTALE" });
    } else {
      assert.deepEqual(await cache.moveToTrash(trash, "Work", listing, "note"), { kind: "unsupported" });
    }
    assert.equal((await cache.putBack(trash, target)).kind, "otherParent");
  }
  assert.equal(await readFile(note, "utf8"), "new");
});

test("ordinary folder names in Home refresh including their cached descendants", async t => {
  const { cache, volume, root, trash } = await fixture(t);
  for (const name of ["files", "trash", ".Trash-1000"]) {
    const folder = join(root, name);
    const saved = join(volume, files, name);
    await mkdir(folder);
    await writeFile(join(folder, "inside"), "original");
    await cache.preload(name);
    await cache.preload("");
    trash.fs.moveToTrash = async (_, handle, location) => {
      assert.deepEqual(location.path, Buffer.from(name));
      await rename(folder, saved);
      return { kind: "trashed", name: Buffer.from(name) };
    };
    const move = await cache.moveToTrash(trash, "", cache.get(""), name);
    assert.equal(move.kind, "trashed");
    assert.equal(cache.get("").entries.some(row => row.name === name), false);
    assert.equal(cache.get(name)?.entries[0], undefined);
    trash.fs.readTrashRecord = async () => ({ ...record, path: Buffer.from(name) });
    trash.fs.putBack = async () => {
      await rename(saved, folder);
      return { kind: "restored", isRecordLeft: false };
    };
    assert.equal((await cache.putBack(trash, move.undo)).kind, "restored");
    assert.equal(cache.get("").entries.some(row => row.name === name), true);
    await cache.prepareForOpen(name);
    assert.equal(cache.get(name).entries[0].name, "inside");
  }
});

test("Undo uses the numbered name and exact original after reopening, even without watches", async t => {
  const { cache, volume, root, note, trash, listing } = await fixture(t);
  const second = join(volume, files, target.key);
  const metadata = join(volume, info, "note 2.trashinfo");
  let source;
  trash.fs.moveToTrash = async (from, handle, location, options) => {
    assert.deepEqual(options, { item });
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
  assert.deepEqual((await readdir(join(volume, files))).sort(), ["note", "note 2"]);
  assert.equal((await readdir(join(volume, info))).length, 1);
  cache.close();

  const next = new FolderCache(root);
  t.after(() => next.close());
  await next.preload("Work");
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
  assert.deepEqual(await readdir(join(volume, files)), ["note"]);
  assert.equal((await readdir(join(volume, info))).length, 1);
  assert.equal(await readFile(join(volume, files, "note"), "utf8"), "old");
});

test("raw parent, leaf and Trash keys cannot turn into their literal escape labels", async () => {
  const path = Buffer.of(0xff, 47, 0xfe);
  const trash = { fs: { readTrashRecord: async (_, name) => {
    assert.deepEqual(name, Buffer.of(0xfd));
    return { ...record, path };
  } } };
  const read = await readTrashItem(trash, "\0fd");
  assert.deepEqual(read.target, { key: "\0fd", path: "\0ff", name: "\0fe", parent, item });
  assert.deepEqual(originalPath(read.target.path, read.target.name), path);
  assert.deepEqual(originalPath("\\xFF", "\\xFE"), Buffer.from("\\xFF/\\xFE"));
});

test("incomplete or redirected records and invalid names never reach a move", async t => {
  const { cache, trash } = await fixture(t);
  for (const path of [undefined, "", "/note", "Work//note", "Work/", "./note", "../note", "a\0b"]) {
    trash.fs.readTrashRecord = async () => ({ ...record, path: path && Buffer.from(path) });
    assert.equal((await cache.putBack(trash, target)).kind, "noRecord");
  }
  for (const change of [{ kind: "missing" }, { kind: "unreadable" }, { parent: undefined }, { item: Buffer.alloc(0) }]) {
    trash.fs.readTrashRecord = async () => ({ ...record, ...change });
    assert.equal((await cache.putBack(trash, target)).kind, "noRecord");
  }
  assert.equal((await cache.moveToTrash(trash, "", {}, "..")).kind, "invalidName");
  assert.equal((await cache.moveToTrash(trash, "../trash/files", {}, "note")).kind, "invalidName");
});

test("reused Trash name, changed directory and conflicts never replace a file", async t => {
  const { cache, trash, volume, root, note } = await fixture(t);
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
  const second = join(volume, files, target.key);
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
  for (const kind of ["unsupported", "noTrash", "otherVolume", "missing", "otherItem"]) {
    let calls = 0;
    trash.fs.moveToTrash = async (_, handle, location, options) => {
      calls++;
      assert.deepEqual(options, { item });
      return { kind };
    };
    assert.equal((await cache.moveToTrash(trash, "Work", listing, "note")).kind, kind);
    assert.equal(calls, 1);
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

for (const first of ["Trash", "Rename"]) {
  test(first + " keeps its source through browser close until the operation settles", async t => {
    const started = Promise.withResolvers();
    const gate = Promise.withResolvers();
    const calls = [];
    const attempt = async kind => {
      calls.push(kind);
      if (calls.length === 1) {
        started.resolve();
        await gate.promise;
        throw new Error("lost reply");
      }
      return { kind: "missing" };
    };
    const home = await fixture(t, undefined, build, () => attempt("Rename"));
    home.trash.fs.moveToTrash = () => attempt("Trash");
    const app = await browser(t, home);
    const other = app.windows.open();
    other.update(app.view.get());
    t.after(() => other.finish("ended"));
    const edit = other.beginRename(home.cache, home.listing, "note");
    await edit.ready;
    const rename = () => edit.confirm("renamed");
    const trash = () => app.current.move();
    let pending;
    await act(async () => {
      pending = first === "Trash" ? trash() : assert.rejects(rename(), /lost reply/);
      await started.promise;
    });
    (first === "Trash" ? app.view : other).finish("closed");
    try {
      if (first === "Trash") await assert.rejects(rename(), { code: "EBUSY" });
      else {
        await act(trash);
        assert.deepEqual(app.current.answer, { kind: "failed", code: "EBUSY" });
      }
      assert.deepEqual(calls, [first]);
    } finally {
      gate.resolve();
      await act(() => pending);
    }
    // The failure must release the reservation without retrying either command.
    assert.deepEqual(calls, [first]);
    assert.equal((await home.cache.moveToTrash(home.trash, "Work", home.listing, "note")).kind, "missing");
    assert.deepEqual(calls, [first, "Trash"]);
  });
}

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
  const identify = trash.fs.identifyEntries;
  trash.fs.identifyEntries = async (...args) => {
    trash.fs.identifyEntries = identify;
    await rename(join(root, "Work"), join(root, "Elsewhere"));
    await mkdir(join(root, "Work"));
    return identify(...args);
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
    const { root, cache, trash, volume } = await fixture(t);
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
    await writeFile(Buffer.concat([Buffer.from(join(volume, files) + "/"), Buffer.of(0xfd)]), "raw");
    await writeFile(join(volume, files, "\\xFD"), "literal");
    trash.fs.readTrashRecord = async (_, key) => Buffer.of(0xfd).equals(key)
      ? { ...record, path: Buffer.of(0xff, 47, 0xfe) } : { kind: "missing" };
    const rows = await cache.listTrash(trash);
    assert.deepEqual(rows.find(row => row.key === "\0fd").target, { ...target, key: "\0fd", path: "\0ff", name: "\0fe" });
    assert.equal(rows.find(row => row.key === "\\xFD").target, undefined);
    trash.fs.putBack = async (_, name, to) => {
      assert.deepEqual(name, Buffer.of(0xfd));
      assert.deepEqual(to.name, Buffer.of(0xfe));
      return { kind: "exists" };
    };
    const restore = await cache.putBack(trash, { ...target, key: "\0fd", path: "\0ff", name: "\0fe" });
    assert.equal(restore.kind, "exists");
    assert.equal(await readFile(path, "utf8"), "raw");
  });

// Linux CI must exercise a matching module. A source-only checkout can
// still run the controlled checks above.
let skip = process.platform !== "linux" && "Linux Home volumes";
if (!skip && !process.env.CI) {
  try {
    addonPath();
  } catch {
    skip = "needs the Kit native module";
  }
}

test("Kit moves and restores in a disposable Home", { skip }, async t => {
  let unsupported = false;
  const exercise = async (t, base) => {
    // With no watches, the cache drops a listing or reads it again by the clock.
    // Time is the test's too: a slow disk must not decide what a check finds.
    t.mock.timers.enable({ apis: ["setTimeout"] });
    const { cache, volume, root, trash, listing, note } = await fixture(t, kit, base);
    const home = await open(root);
    const { directory } = await kit.identifyEntries(home, []).finally(() => home.close());
    if (directory.kind === "unavailable") {
      assert.equal(trash, undefined);
      assert.equal(await readFile(note, "utf8"), "new");
      for (const path of [files, info]) assert.deepEqual(await readdir(join(volume, path)), []);
      t.diagnostic(`Unsupported volume (${directory.reason}). Refused without a move or record.`);
      unsupported = true;
      return;
    }
    assert.equal(directory.kind, "identified");
    const { ino } = await stat(note);
    const first = await cache.moveToTrash(trash, "Work", listing, "note");
    assert.equal(first.kind, "trashed");
    // One rename from files/ to trash/, never a copy.
    assert.equal((await stat(join(volume, files, first.undo.key))).ino, ino);
    await writeFile(note, "second", { flag: "wx" });
    await cache.preload("Work");
    const second = await cache.moveToTrash(trash, "Work", cache.get("Work"), "note");
    assert.equal(second.kind, "trashed");
    assert.notEqual(first.undo.key, second.undo.key);
    assert.deepEqual(cache.get("Work").entries, []);
    cache.close();

    const reopened = new FolderCache(root);
    t.after(() => reopened.close());
    const fresh = await reopened.openHomeTrash(volume);
    t.after(() => fresh.directory.close());
    const rows = await reopened.listTrash(fresh);
    assert.equal(rows.length, 2);
    for (const move of [first, second]) {
      const row = rows.find(row => row.key === move.undo.key);
      assert.deepEqual(row.target, move.undo);
      assert.ok(row.deletedAt);
    }
    const read = await readTrashItem(fresh, second.undo.key);
    assert.deepEqual(read, { kind: "read", target: second.undo });
    assert.deepEqual(await reopened.putBack(fresh, read.target), { kind: "restored", isRecordLeft: false });
    assert.equal((await reopened.putBack(trash, first.undo)).kind, "exists");
    assert.equal(await readFile(note, "utf8"), "second");
    const payload = join(volume, files, first.undo.key);
    assert.equal(await readFile(payload, "utf8"), "new");

    // Replace the payload after Files has accepted its record, just before
    // Kit checks the expected identity. Leave both originals available.
    const aside = join(root, "original");
    await rename(note, join(root, "restored"));
    const changing = { ...trash, fs: { ...kit, putBack: async (...args) => {
      await rename(payload, aside);
      await writeFile(payload, "replacement", { flag: "wx" });
      return kit.putBack(...args);
    } } };
    assert.equal((await reopened.putBack(changing, first.undo)).kind, "otherItem");
    assert.equal(await readFile(aside, "utf8"), "new");
    assert.equal(await readFile(payload, "utf8"), "replacement");
    assert.equal((await readTrashItem(trash, first.undo.key)).kind, "read");
    // The row is the replacement's own: its identity, and nothing of the record of what it replaced.
    const listed = await reopened.listTrash(fresh);
    assert.deepEqual(listed.map(({ identity, ...row }) => row), [
      { key: first.undo.key, kind: "file", target: undefined, deletedAt: undefined },
    ]);
    assert.ok(listed[0].identity.length && !Buffer.from(listed[0].identity).equals(first.undo.item));
    await assert.rejects(readFile(note), { code: "ENOENT" });

    const folder = Buffer.concat([Buffer.from(root + "/"), Buffer.of(0xff)]);
    const raw = Buffer.concat([folder, Buffer.of(47, 0xfe)]);
    const literal = Buffer.concat([folder, Buffer.from("/\\xFE")]);
    await mkdir(folder);
    await writeFile(raw, "raw");
    await writeFile(literal, "literal");
    // A window holds the folder that it shows, so the cache does not let it go.
    const release = reopened.subscribe("\0ff", () => {});
    await reopened.preload("\0ff");
    // Kit syncs the record before the move. A busy disk can hold that for longer
    // than the cache waits before it lets a folder go (T3038).
    const slow = { ...trash, fs: { ...kit, moveToTrash: async (...args) => {
      const result = await kit.moveToTrash(...args);
      t.mock.timers.tick(2_000);
      return result;
    } } };
    const moved = await reopened.moveToTrash(slow, "\0ff", reopened.get("\0ff"), "\0fe");
    assert.equal(moved.kind, "trashed");
    assert.deepEqual(reopened.get("\0ff").entries.map(row => row.name), ["\\xFE"]);
    release();
    assert.equal((await reopened.putBack(trash, moved.undo)).kind, "restored");
    assert.equal(await readFile(raw, "utf8"), "raw");
    assert.equal(await readFile(literal, "utf8"), "literal");

    // Replace the source after Files has captured its proof but before
    // the native comparison. The later comparison-to-move gap is separate.
    await writeFile(note, "selected", { flag: "wx" });
    await reopened.preload("Work");
    const before = await readdir(join(volume, info));
    const saved = join(root, "earlier");
    const swapped = { ...trash, fs: { ...kit, moveToTrash: async (...args) => {
      await rename(note, saved);
      await writeFile(note, "unselected", { flag: "wx" });
      return kit.moveToTrash(...args);
    } } };
    const refused = await reopened.moveToTrash(swapped, "Work", reopened.get("Work"), "note");
    assert.equal(refused.kind, "otherItem");
    assert.equal(await readFile(note, "utf8"), "unselected");
    assert.equal(await readFile(saved, "utf8"), "selected");
    assert.deepEqual(await readdir(join(volume, info)), before);

    // A new move can reuse the selected name. Its Undo must be a new action.
    await reopened.preload("Work");
    const app = await browser(t, { cache: reopened, volume, trash: fresh });
    await act(() => app.current.move());
    assert.equal(app.current.answer.kind, "trashed");
    await writeFile(note, "occupied", { flag: "wx" });
    await act(() => app.current.undo());
    assert.equal(app.current.answer.kind, "exists");
    assert.equal(await readFile(note, "utf8"), "occupied");
    await reopened.preload("Work");
    await app.render();
    const oldUndo = app.current.undo;
    await act(() => app.current.move());
    assert.equal(app.current.answer.kind, "trashed");
    await act(() => oldUndo());
    await assert.rejects(readFile(note), { code: "ENOENT" });
    await act(() => app.current.undo());
    assert.equal(app.current.answer.kind, "restored");
    assert.equal(await readFile(note, "utf8"), "occupied");
    assert.equal(await readFile(payload, "utf8"), "replacement");
  };

  await t.test("Files test volume", t => exercise(t, build));
  // Hosted containers sometimes expose only an overlay at the checkout.
  // As in Kit's identity checks, a new memory volume fixture can exercise
  // the calls there. It proves nothing about identity after a restart.
  if (unsupported && process.env.CI && process.env.GITHUB_ACTIONS === "true") {
    unsupported = false;
    await t.test("hosted temporary memory volume", t => exercise(t, "/dev/shm"));
  }
  if (unsupported) assert.fail("UNJUDGED: no tested Home volume supplied identities");
});

// Three generated files. Identities follow each item through a rename, and
// the test can change the folder between two calls, as another app would.
async function several(t) {
  const names = ["a", "b", "c"];
  const ids = new Map(names.map((name, index) => [name, Buffer.of(10 + index)]));
  const records = new Map();
  const io = {
    identifyEntries: async (_, keys) => ({
      directory: identified(parent),
      entries: keys.map(key => ids.has(String(key)) ? identified(ids.get(String(key))) : { kind: "missing" }),
    }),
    readTrashRecord: async (_, key) => records.get(String(key)) ?? { kind: "missing" },
  };
  const home = await fixture(t, io);
  const work = join(home.root, "Work");
  const bin = join(home.volume, files);
  await rm(join(work, "note"));
  for (const name of names) await writeFile(join(work, name), "text of " + name);
  home.moves = [];
  home.restores = [];
  home.ids = ids;
  home.move = async (from, name) => {
    const key = name + " 2";
    home.moves.push(name);
    await rename(join(work, name), join(bin, key));
    ids.set(key, ids.get(name));
    ids.delete(name);
    records.set(key, { kind: "read", path: Buffer.from("Work/" + name), parent, item: ids.get(key) });
    return { kind: "trashed", name: Buffer.from(key) };
  };
  io.moveToTrash = (from, _, __, { item }) => {
    const name = String(from.name);
    assert.deepEqual(item, ids.get(name));
    return home.move(from, name);
  };
  io.putBack = async (_, key, to) => {
    const name = String(to.name);
    home.restores.push(name);
    if (fs.existsSync(join(work, name))) return { kind: "exists" };
    await rename(join(bin, String(key)), join(work, name));
    ids.set(name, ids.get(String(key)));
    ids.delete(String(key));
    return { kind: "restored", isRecordLeft: false };
  };
  await home.cache.preload("Work");
  home.listing = home.cache.get("Work");
  const app = await browser(t, home);
  await act(() => app.view.update({ selected: names }));
  const list = async () => ({
    home: (await readdir(work)).sort(),
    trash: (await readdir(bin)).sort(),
  });
  return { home, app, io, work, list, names };
}

const inodes = work => Promise.all(["a", "b", "c"].map(async name => [
  fs.statSync(join(work, name), { bigint: true }).ino, await readFile(join(work, name), "utf8"),
]));

test("several selected items go to Trash and one Undo puts them back, last first", async t => {
  const { home, app, work, list, names } = await several(t);
  const before = await inodes(work);
  assert.equal(app.current.canMove, true);
  const move = app.current.move;
  await act(async () => { await Promise.all([move(), move()]); });
  assert.equal(app.current.answer.kind, "trashed");
  assert.deepEqual(home.moves, names);
  assert.deepEqual(await list(), { home: [], trash: ["a 2", "b 2", "c 2"] });
  await act(() => app.current.undo());
  assert.equal(app.current.answer.kind, "restored");
  assert.equal(app.current.canUndo, false);
  assert.deepEqual(home.restores, ["c", "b", "a"]);
  assert.deepEqual(await inodes(work), before);
  assert.equal(app.handles.length, 2);
});

test("the first item that cannot move stops the rest, and Undo covers exactly what moved", async t => {
  const { home, app, io, list } = await several(t);
  const move = io.moveToTrash;
  io.moveToTrash = (from, ...rest) => String(from.name) === "b"
    ? { kind: "failed", code: "EACCES" } : move(from, ...rest);
  await act(() => app.current.move());
  assert.deepEqual(app.current.answer, {
    kind: "failed", code: "EACCES",
    batch: { isRestore: false, done: 1, total: 3, name: "b", isStillInTrash: false },
  });
  assert.deepEqual(home.moves, ["a"]);
  assert.deepEqual(await list(), { home: ["b", "c"], trash: ["a 2"] });
  await act(() => app.current.undo());
  assert.deepEqual(await list(), { home: ["a", "b", "c"], trash: [] });
});

test("a taken name stops Undo, says how far it got and keeps the rest to undo", async t => {
  const { home, app, work, list } = await several(t);
  await act(() => app.current.move());
  await writeFile(join(work, "b"), "newer");
  await act(() => app.current.undo());
  assert.deepEqual(app.current.answer, {
    kind: "exists", batch: { isRestore: true, done: 1, total: 3, name: "b", isStillInTrash: true },
  });
  assert.deepEqual(home.restores, ["c", "b"]);
  assert.deepEqual(await list(), { home: ["b", "c"], trash: ["a 2", "b 2"] });
  assert.equal(app.current.canUndo, true);
  assert.equal(await readFile(join(work, "b"), "utf8"), "newer");
  await rm(join(work, "b"));
  await act(() => app.current.undo());
  assert.deepEqual(await list(), { home: ["a", "b", "c"], trash: [] });
  assert.equal(await readFile(join(work, "b"), "utf8"), "text of b");
});

for (const [what, kind] of [["item and its record", "noRecord"], ["item", "missing"], ["item, its name now another’s,", "otherItem"]]) {
  test(`one ${what} gone from Trash does not keep Undo from the others`, async t => {
    const { home, app, io, work, list } = await several(t);
    await act(() => app.current.move());
    const bin = join(home.volume, files);
    await rm(join(bin, "b 2"));
    const { putBack, readTrashRecord } = io;
    if (kind === "noRecord") {
      io.readTrashRecord = async (trash, key) => String(key) === "b 2" ? { kind: "missing" } : readTrashRecord(trash, key);
    } else if (kind === "missing") {
      io.putBack = async (trash, key, to) => String(key) === "b 2" ? { kind: "missing" } : putBack(trash, key, to);
    } else {
      await writeFile(join(bin, "b 2"), "another");
      io.readTrashRecord = async (trash, key) => {
        const record = await readTrashRecord(trash, key);
        return String(key) === "b 2" ? { ...record, item: Buffer.of(99) } : record;
      };
    }
    await act(() => app.current.undo());
    assert.deepEqual(app.current.answer, {
      kind, batch: { isRestore: true, done: 1, total: 3, name: "b", isStillInTrash: false },
    });
    const rest = kind === "otherItem" ? ["b 2"] : [];
    assert.deepEqual(await list(), { home: ["c"], trash: ["a 2", ...rest] });
    assert.equal(app.current.canUndo, true);
    await act(() => app.current.undo());
    assert.equal(app.current.answer.kind, "restored");
    assert.deepEqual(await list(), { home: ["a", "c"], trash: rest });
    assert.equal(await readFile(join(work, "a"), "utf8"), "text of a");
    if (rest.length) assert.equal(await readFile(join(bin, "b 2"), "utf8"), "another");
    assert.equal(app.current.canUndo, false);
  });
}

test("several items stay where they are when Trash is unavailable", async t => {
  const { home, app, list } = await several(t);
  app.volume = join(home.volume, "absent");
  await act(() => app.current.move());
  assert.deepEqual(app.current.answer, { kind: "noTrash" });
  assert.equal(app.current.canUndo, false);
  assert.deepEqual(await list(), { home: ["a", "b", "c"], trash: [] });
});

for (const [change, kind, edit] of [
  ["another file arrives", "staleListing", ({ work }) => writeFile(join(work, "d"), "")],
  ["the next item is replaced", "otherItem", async ({ work, home }) => {
    await writeFile(join(work, "other"), "replacement");
    await rename(join(work, "other"), join(work, "b"));
    home.ids.set("b", Buffer.of(99));
  }],
  ["the next item is removed", "staleListing", ({ work }) => rm(join(work, "b"))],
]) {
  test(`a change by somebody else between two items stops the move (${change})`, async t => {
    const { home, app, io, work } = await several(t);
    const move = io.moveToTrash;
    io.moveToTrash = async (...args) => {
      const result = await move(...args);
      await edit({ work, home });
      return result;
    };
    await act(() => app.current.move());
    assert.equal(app.current.answer.kind, kind);
    assert.equal(app.current.answer.batch.done, 1);
    assert.equal(app.current.answer.batch.name, "b");
    assert.deepEqual(home.moves, ["a"]);
    assert.equal(app.current.canUndo, true);
  });
}

test("a later watch event for our own move does not stop the next one", async t => {
  const { home, app, list } = await several(t);
  const move = home.cache.moveToTrash.bind(home.cache);
  let calls = 0;
  t.mock.method(home.cache, "moveToTrash", async (...args) => {
    if (++calls === 2) throw Object.assign(new Error(), { code: "ESTALE" });
    return move(...args);
  });
  await act(() => app.current.move());
  assert.equal(app.current.answer.kind, "trashed");
  assert.deepEqual(await list(), { home: [], trash: ["a 2", "b 2", "c 2"] });
});

test("a lost reply stops the move and Undo keeps only what is known to be in Trash", async t => {
  const { home, app, io, list } = await several(t);
  const move = io.moveToTrash;
  io.moveToTrash = async (from, ...rest) => {
    const result = await move(from, ...rest);
    if (String(from.name) === "b") throw new Error("reply lost");
    return result;
  };
  await act(() => app.current.move());
  assert.deepEqual(app.current.answer, {
    kind: "unknown", batch: { isRestore: false, done: 1, total: 3, name: "b", isStillInTrash: false },
  });
  await act(() => app.current.undo());
  assert.deepEqual(home.restores, ["a"]);
  assert.deepEqual(await list(), { home: ["a", "c"], trash: ["b 2"] });
});

test("a failed check before the first of several moves does not claim a move is in doubt", async t => {
  const { app, io, list } = await several(t);
  const identify = io.identifyEntries;
  io.identifyEntries = async (folder, keys) => {
    if (keys.length > 1) throw new Error("no answer");
    return identify(folder, keys);
  };
  await act(() => app.current.move());
  assert.equal(app.current.answer.kind, "failed");
  assert.equal(app.current.answer.batch.done, 0);
  assert.equal(app.current.canUndo, false);
  assert.deepEqual(await list(), { home: ["a", "b", "c"], trash: [] });
});

test("a lost reply during Undo leaves the items not yet tried to undo", async t => {
  const { home, app, io, list } = await several(t);
  await act(() => app.current.move());
  const restore = io.putBack;
  io.putBack = async (...args) => {
    io.putBack = restore;
    await restore(...args);
    throw new Error("reply lost");
  };
  await act(() => app.current.undo());
  assert.equal(app.current.answer.kind, "unknown");
  assert.equal(app.current.answer.batch.done, 0);
  await act(() => app.current.undo());
  assert.deepEqual(home.restores, ["c", "b", "a"]);
  assert.deepEqual(await list(), { home: ["a", "b", "c"], trash: [] });
});

for (const change of ["close", "folder"]) {
  test(`leaving during a move stops before the next item (${change})`, async t => {
    const { home, app, io, list } = await several(t);
    const move = io.moveToTrash;
    const started = Promise.withResolvers();
    const gate = Promise.withResolvers();
    io.moveToTrash = async (...args) => {
      const result = await move(...args);
      started.resolve();
      await gate.promise;
      return result;
    };
    let pending;
    await act(async () => { pending = app.current.move(); await started.promise; });
    await act(async () => {
      if (change === "close") app.view.finish("closed");
      else app.view.update({ path: "" });
      gate.resolve();
      await pending;
    });
    assert.deepEqual(home.moves, ["a"]);
    assert.deepEqual(await list(), { home: ["b", "c"], trash: ["a 2"] });
    if (change === "folder") {
      assert.equal(app.current.answer.kind, "leftFolder");
      assert.equal(app.current.canUndo, true);
    }
  });
}

test("Kit moves several items and one Undo puts back the same files", { skip }, async t => {
  const home = await fixture(t, kit);
  if (!home.trash) {
    t.diagnostic("Unsupported volume. Nothing to move.");
    return;
  }
  const work = join(home.root, "Work");
  const names = ["note", ".hidden", "last"];
  await writeFile(join(work, ".hidden"), "text of .hidden");
  await writeFile(join(work, "last"), "text of last");
  await home.cache.preload("Work");
  home.listing = home.cache.get("Work");
  const app = await browser(t, home);
  await act(() => app.view.update({ selected: names }));
  const read = () => Promise.all(names.map(async name => [
    fs.statSync(join(work, name), { bigint: true }).ino, await readFile(join(work, name), "utf8"),
  ]));
  const before = await read();
  await act(() => app.current.move());
  assert.equal(app.current.answer.kind, "trashed");
  assert.deepEqual(await readdir(work), []);
  await app.render();
  await act(() => app.current.undo());
  assert.equal(app.current.answer.kind, "restored");
  assert.deepEqual(await read(), before);
});

// Each of our own renames reaches the folder's watcher while later ones run.
test("Kit moves a hundred watched items and one Undo puts them all back", { skip }, async t => {
  const home = await fixture(t, kit, build, undefined, true);
  if (!home.trash) {
    t.diagnostic("Unsupported volume. Nothing to move.");
    return;
  }
  const work = join(home.root, "Work");
  const names = Array.from({ length: 99 }, (_, index) => "file-" + index).concat("note");
  for (const name of names) await writeFile(join(work, name), "text");
  t.after(home.cache.subscribe("Work", () => {}));
  await home.cache.prepareForOpen("Work");
  home.listing = home.cache.get("Work");
  const app = await browser(t, home);
  await act(() => app.view.update({ selected: names }));
  await act(() => app.current.move());
  assert.equal(app.current.answer.kind, "trashed", JSON.stringify(app.current.answer));
  assert.deepEqual(await readdir(work), []);
  await act(() => app.current.undo());
  assert.equal(app.current.answer.kind, "restored", JSON.stringify(app.current.answer));
  assert.deepEqual((await readdir(work)).sort(), names.toSorted());
});
