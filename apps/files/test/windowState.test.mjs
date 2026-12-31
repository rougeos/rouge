import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import native from "node:fs";
import { syncBuiltinESMExports } from "node:module";
import { link, mkdir, mkdtemp, readdir, readFile, realpath, rename, rm, stat, symlink, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";
import { identifyEntries, moveWithoutReplacing } from "@rouge-kit/fs";
import { addonPath } from "@rouge-kit/react/addon";
import { build } from "esbuild";
import { createElement } from "react";
import { act, create } from "react-test-renderer";
import { folderWriter } from "./folderWriter.mjs";
import { provisionData } from "./appData.mjs";
import { dialogRequest } from "../src/dialogRequest.ts";
import { FolderCache } from "../src/folderCache.ts";

// Kit uses TypeScript parameter properties, which Node cannot strip directly.
const root = fileURLToPath(new URL("../../../build/", import.meta.url));
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "files-state-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "live.mjs");
await build({
  stdin: {
    contents: `
      export { LiveDb } from "@rouge-kit/live-query";
      export { FilesWindows, visibleSelection } from "./src/windowState.ts";
      export { openFilesDb } from "./src/openFilesDb.ts";
      export { NewerFilesDatabase } from "./src/writeFilesDb.ts";
      export { FolderCacheContext, useFolder } from "./src/useFolder.ts";
      export { FilesWindowContext, useWindowState } from "./src/useWindowState.ts";
    `,
    resolveDir: fileURLToPath(new URL("..", import.meta.url)),
  },
  absWorkingDir: fileURLToPath(new URL("..", import.meta.url)),
  outfile: bundle,
  platform: "node",
  format: "esm",
  bundle: true,
  external: ["react", "react/*", "bun:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
});
const liveUrl = pathToFileURL(bundle).href;
const { LiveDb, FilesWindows, visibleSelection, openFilesDb, NewerFilesDatabase, FilesWindowContext, useWindowState, FolderCacheContext, useFolder } = await import(liveUrl);
const left = { path: "work", selected: [".draft", "gone"], direction: "descending" };
const right = { path: "work", selected: ["second"], direction: "ascending" };

test("a quit keeps two views of one folder, a close retires just its own key", async () => {
  const path = join(dir, "quit.db");
  let db = await LiveDb.open(path);
  let windows = new FilesWindows(db);
  const a = windows.create();
  const b = windows.create();
  windows.save(a, left);
  windows.save(b, right);
  db.raw.close();

  db = await LiveDb.open(path);
  windows = new FilesWindows(db);
  assert.deepEqual(windows.keys().reverse(), [b, a]);
  assert.deepEqual(windows.get(b), right);
  assert.deepEqual(windows.get(a), left);
  windows.retire(a);
  assert.throws(() => windows.save(a, left));
  db.raw.close();

  db = await LiveDb.open(path);
  windows = new FilesWindows(db);
  assert.deepEqual(windows.keys(), [b]);
  assert.equal(windows.get(a), undefined);
  assert.deepEqual(windows.get(b), right);
  db.raw.close();
});

for (const reverse of [false, true]) {
  test("only the first new window reuses the last place, reverse close order " + reverse, async t => {
    const path = join(dir, "placement-" + reverse + ".db");
    let db = await LiveDb.open(path);
    let windows = new FilesWindows(db);
    const pair = [windows.open(), windows.open()];
    const [earlier, last] = reverse ? pair.reverse() : pair;
    last.update(left);
    last.sidebar.resize(330);
    last.sidebar.setCollapsed(true);
    windows.resize(last.key, { width: 845, height: 740 });
    earlier.finish("closed");
    const extra = windows.open();
    assert.equal(extra.id, extra.key);
    assert.notEqual(extra.id, earlier.id);
    assert.notEqual(extra.id, last.id);
    extra.finish("closed");
    last.finish("closed");
    windows.retire(earlier.key); // A duplicate close cannot replace the last one.
    assert.deepEqual(windows.keys(), []);
    db.raw.close();

    db = await LiveDb.open(path);
    t.after(() => db.raw.close());
    windows = new FilesWindows(db);
    const first = windows.open();
    assert.equal(first.id, last.id);
    assert.notEqual(first.key, last.key);
    assert.deepEqual(first.get(), { path: "", selected: [], direction: "ascending" });
    assert.deepEqual(first.sidebar.get(), { width: 200, isCollapsed: false });
    assert.equal(windows.size(first.key), undefined);
    const second = windows.open();
    assert.notEqual(second.id, first.id);
    assert.equal(second.id, second.key);
    first.finish("quit");
    second.finish("ended");

    // Restores by lifetime key can arrive out of order. Another fresh
    // start before those offers must not borrow their placements.
    const fresh = windows.open();
    assert.equal(fresh.id, fresh.key);
    const b = windows.open(second.key);
    const a = windows.open(first.key);
    assert.equal(b.id, second.id);
    assert.equal(a.id, last.id);
    assert.equal(new Set([fresh.id, b.id, a.id]).size, 3);
    fresh.finish("closed");
    b.finish("closed");
    a.finish("closed");
    assert.equal(windows.nextPlacement(), last.id);
  });
}

test("a late restore keeps its own place beside the newly opened browser", async t => {
  const db = await LiveDb.open(":memory:");
  t.after(() => db.raw.close());
  const windows = new FilesWindows(db);
  const dormant = windows.open();
  dormant.update(left);
  dormant.finish("ended");
  const last = windows.open();
  last.finish("closed");
  const fresh = windows.open();
  assert.equal(fresh.id, last.id);
  assert.equal(fresh.get().path, "");
  const restore = windows.open(dormant.key);
  assert.equal(restore.id, dormant.id);
  assert.notEqual(fresh.id, restore.id);
  assert.deepEqual(windows.get(restore.key), left);
  assert.deepEqual(windows.keys(), [dormant.key, fresh.key]);
  restore.finish("closed");
  fresh.finish("closed");
});

test("a stale controller cannot change or retire the new row at its old place", async t => {
  const db = await LiveDb.open(":memory:");
  t.after(() => db.raw.close());
  const windows = new FilesWindows(db);
  const first = windows.open();
  const stale = new FilesWindows(db).open(first.key);
  first.finish("closed");
  const next = windows.open();
  assert.equal(next.id, stale.id);
  assert.notEqual(next.key, stale.key);
  next.update(right);
  next.activate();
  next.view.set("columns");
  stale.activate();
  stale.view.set("icons");
  stale.update({ direction: "descending" });
  stale.sidebar.resize(310);
  stale.sidebar.setCollapsed(true);
  windows.resize(stale.key, { width: 720, height: 580 });
  assert.throws(() => windows.save(stale.key, left), /no longer open/);
  stale.finish("closed");
  assert.deepEqual(windows.keys(), [next.key]);
  assert.deepEqual(windows.get(next.key), right);
  assert.deepEqual(next.sidebar.get(), { width: 200, isCollapsed: false });
  assert.equal(windows.size(next.key), undefined);
  const fresh = windows.open();
  assert.equal(fresh.view.get(), "columns");
  fresh.finish("closed");
  next.finish("closed");
});

test("recording a place and retiring the row fail together", async t => {
  const db = await LiveDb.open(":memory:");
  t.after(() => db.raw.close());
  const windows = new FilesWindows(db);
  const key = windows.create("work");
  db.raw.exec(`CREATE TEMP TRIGGER reject_place BEFORE INSERT ON last_closed_window
    BEGIN SELECT RAISE(ABORT, 'full'); END`);
  assert.throws(() => windows.retire(key), /full/);
  assert.equal(windows.get(key).path, "work");
  assert.equal(windows.nextPlacement(), undefined);
});

test("a failing sidebar reader cannot hide a resize from another reader", async t => {
  const db = await LiveDb.open(":memory:");
  t.after(() => db.raw.close());
  const windows = new FilesWindows(db);
  const view = windows.open();
  const failure = new Error("sidebar reader broke");
  const report = t.mock.method(console, "error", () => {});
  const stop = view.sidebar.subscribe(() => { throw failure; });
  const widths = [];
  view.sidebar.subscribe(() => widths.push(view.sidebar.get().width));
  view.sidebar.resize(240);
  assert.deepEqual(widths, [240]);
  stop();
  view.sidebar.resize(260);
  assert.deepEqual(widths, [240, 260]);
  assert.equal(report.mock.callCount(), 1);
  view.finish("quit");
  const reopened = windows.open(view.key);
  reopened.sidebar.resize(280);
  assert.deepEqual(widths, [240, 260]);
  reopened.finish("quit");
});

test("sidebar choices survive restart by window key without changing navigation", async () => {
  const file = join(dir, "sidebars.db");
  let db = await LiveDb.open(file);
  let windows = new FilesWindows(db);
  const a = windows.open();
  const b = windows.open();
  a.update(left);
  b.update(right);
  const before = a.get();
  const notices = [];
  const layout = () => a.sidebar.get();
  const other = b.sidebar.get();
  const navigation = [];
  a.subscribe(() => navigation.push(a.get()));
  a.sidebar.subscribe(() => notices.push(layout()));
  assert.deepEqual(layout(), { width: 200, isCollapsed: false });
  const writes = () => db.get("SELECT total_changes() AS n").n;
  const start = writes();
  // Layout clamps and cancelled drags are local to Kit. Only a
  // completed resize reaches the window. Never store zero as hidden.
  for (const width of [200, 0, -1, 1.2, NaN, Infinity]) a.sidebar.resize(width);
  a.sidebar.setCollapsed(false);
  assert.equal(writes(), start);
  a.sidebar.resize(420);
  a.sidebar.resize(420);
  assert.equal(writes(), start + 1);
  a.sidebar.setCollapsed(true);
  assert.equal(writes(), start + 2);
  assert.equal(a.get(), before);
  assert.equal(b.sidebar.get(), other);
  assert.throws(() => db.transaction(() => {
    a.sidebar.resize(280);
    throw new Error("cancel");
  }), /cancel/);
  db.transaction(() => {
    a.sidebar.resize(240);
    a.sidebar.resize(420);
    a.sidebar.setCollapsed(false);
    a.sidebar.setCollapsed(true);
  });
  assert.deepEqual(layout(), { width: 420, isCollapsed: true });
  b.sidebar.resize(245);
  assert.deepEqual(navigation, []);
  assert.deepEqual(notices, [{ width: 420, isCollapsed: false }, { width: 420, isCollapsed: true }]);
  a.finish("quit");
  b.finish("ended");
  a.sidebar.resize(220);
  db.raw.close();

  db = await LiveDb.open(file);
  windows = new FilesWindows(db);
  const second = windows.open(b.key);
  const first = windows.open(a.key);
  assert.deepEqual(second.sidebar.get(), { width: 245, isCollapsed: false });
  assert.deepEqual(first.sidebar.get(), { width: 420, isCollapsed: true });
  first.sidebar.setCollapsed(false);
  assert.deepEqual(first.sidebar.get(), { width: 420, isCollapsed: false });
  assert.deepEqual(windows.get(a.key), left);
  assert.deepEqual(windows.get(b.key), right);
  first.finish("closed");
  first.sidebar.resize(300);
  assert.deepEqual(windows.keys(), [b.key]);
  second.finish("ended");
  db.raw.close();
});

test("view and preferred width follow focus, independently of visits and background writes", async t => {
  const db = await LiveDb.open(":memory:");
  t.after(() => db.raw.close());
  const windows = new FilesWindows(db);
  const a = windows.open();
  a.update(left);
  const original = a.get();
  const changes = [];
  a.view.subscribe(() => changes.push(a.view.get()));
  a.activate();
  a.view.set("icons");
  a.view.set("icons");
  a.sidebar.resize(280);
  a.sidebar.setCollapsed(true);
  assert.equal(a.get(), original);
  assert.throws(() => db.transaction(() => {
    a.view.set("list");
    a.sidebar.resize(160);
    throw new Error("undo");
  }), /undo/);
  assert.deepEqual(changes, ["icons"]);
  a.update({ path: "next" });
  a.update(left);
  const b = windows.open();
  assert.equal(b.view.get(), "icons");
  assert.deepEqual(b.sidebar.get(), { width: 280, isCollapsed: false });
  assert.deepEqual(b.get(), { path: "", selected: [], direction: "ascending" });
  b.view.set("columns");
  b.sidebar.resize(250);
  b.update(right);
  assert.throws(() => db.transaction(() => {
    b.activate();
    windows.retire(b.key);
    throw new Error("undo");
  }), /undo/);
  const c = windows.open();
  assert.equal(c.view.get(), "icons");
  assert.equal(c.sidebar.get().width, 280);
  assert.deepEqual(a.get(), left);
  b.activate();
  a.view.set("list");
  a.sidebar.resize(300);
  const d = windows.open(windows.create("chosen"));
  assert.equal(d.get().path, "chosen");
  assert.equal(d.view.get(), "columns");
  assert.equal(d.sidebar.get().width, 250);
  assert.deepEqual(changes, ["icons", "list"]);
  for (const browser of [a, b, c, d]) browser.finish("ended");
});

for (const reverseFocus of [false, true]) {
  for (const reverseClose of [false, true]) {
    test(`restart and reopen with reverse focus ${reverseFocus}, reverse close ${reverseClose}`, async t => {
      const file = join(dir, `layout-${reverseFocus}-${reverseClose}.db`);
      let db = await LiveDb.open(file);
      let windows = new FilesWindows(db);
      const a = windows.open();
      const b = windows.open();
      a.view.set("icons");
      a.sidebar.resize(265);
      b.view.set("columns");
      b.sidebar.resize(180);
      const [other, last] = reverseFocus ? [b, a] : [a, b];
      other.activate();
      last.activate();
      const expected = [last.view.get(), last.sidebar.get().width];
      const choices = window => [window.view.get(), window.sidebar.get().width];
      a.finish("ended");
      b.finish("ended");
      db.raw.close();

      db = await LiveDb.open(file);
      windows = new FilesWindows(db);
      const second = windows.open(b.key);
      const first = windows.open(a.key);
      assert.deepEqual(choices(second), ["columns", 180]);
      assert.deepEqual(choices(first), ["icons", 265]);
      const fresh = windows.open();
      assert.deepEqual(choices(fresh), expected);
      fresh.finish("closed");
      const [earlier, later] = reverseClose ? [second, first] : [first, second];
      earlier.finish("closed");
      later.finish("closed");
      db.raw.close();

      db = await LiveDb.open(file);
      t.after(() => db.raw.close());
      windows = new FilesWindows(db);
      const next = windows.open();
      assert.equal(next.id, later.id);
      assert.notEqual(next.key, later.key);
      assert.deepEqual(choices(next), expected);
      next.activate();
      next.view.set("list");
      next.sidebar.resize(210);
      later.activate();
      later.view.set("icons");
      later.sidebar.resize(270);
      const again = windows.open();
      assert.deepEqual(choices(again), ["list", 210]);
      next.finish("closed");
      again.finish("closed");
    });
  }
}

test("commit publishes both windows together and rollback never publishes", async t => {
  const db = await LiveDb.open(":memory:");
  t.after(() => db.raw.close());
  const windows = new FilesWindows(db);
  const a = windows.create();
  const b = windows.create();
  const seen = [];
  const stop = windows.subscribe(a, () => seen.push([windows.get(a), windows.get(b)]));
  const selected = [...left.selected];
  db.transaction(() => {
    windows.save(a, { ...left, selected });
    windows.save(b, right);
    assert.deepEqual(seen, []);
  });
  selected.length = 0;
  assert.deepEqual(seen, [[left, right]]);
  const saved = windows.get(a);
  assert.equal(saved, seen[0][0]);
  assert.throws(() => saved.selected.push("extra"));
  assert.throws(() => db.transaction(() => {
    windows.retire(b);
    windows.save(a, right);
    throw new Error("cancel");
  }), /cancel/);
  assert.equal(windows.get(a), saved);
  assert.deepEqual(windows.get(b), right);
  assert.equal(seen.length, 1);
  stop();
});

test("restore resolves names only against their saved folder without erasing unavailable work", async t => {
  const home = join(dir, "home");
  await mkdir(join(home, "work"), { recursive: true });
  await writeFile(join(home, "work/.draft"), "");
  await writeFile(join(home, "gone"), "");
  const cache = new FolderCache(home);
  t.after(() => cache.close());
  const path = join(dir, "missing.db");
  const db = await LiveDb.open(path);
  const windows = new FilesWindows(db);
  const a = windows.create();
  const b = windows.create();
  const missing = { ...right, path: "missing" };
  windows.save(a, left);
  windows.save(b, missing);
  db.raw.close();

  const reopened = await LiveDb.open(path);
  t.after(() => reopened.raw.close());
  const restored = new FilesWindows(reopened);
  const visible = state => {
    const entries = cache.get(state.path)?.entries ?? [];
    return visibleSelection(state, new Map(entries.map(entry => [entry.name, entry])));
  };
  assert.deepEqual(visible(restored.get(a)), []);
  await Promise.all(restored.keys().map(key => cache.preload(restored.get(key).path)));
  assert.deepEqual(visible(restored.get(a)), [".draft"]);
  assert.equal(cache.get("missing").error, "ENOENT");
  assert.deepEqual(visible(restored.get(b)), []);
  assert.deepEqual(restored.get(b), missing);
  assert.deepEqual(restored.get(a), left);
  for (const invalid of ["/", "..", "ok/../away", "foo//bar", "foo\0bar", "\0ff2f", "\0ff00", "\x002e2e", "\0ffz"]) {
    assert.throws(() => restored.save(a, { ...left, path: invalid }));
    assert.throws(() => restored.save(a, { ...left, selected: [invalid] }));
  }
  reopened.run("UPDATE open_windows SET path = '..' WHERE window_key = ?", [b], ["open_windows"]);
  assert.throws(() => restored.get(b));
  assert.deepEqual(restored.get(a), left);
});

test("saved names keep exact text and byte keys and reject an unpaired surrogate before conversion", async t => {
  const db = await LiveDb.open(":memory:");
  t.after(() => db.raw.close());
  const windows = new FilesWindows(db);
  const key = windows.create();
  const selected = ["\ud83d\udcc1", "bad�", "\\xFF", "\0ff", ".profile", "a\\b", "e\u0301", "é"];
  const state = { ...left, path: selected.join("/"), selected };
  windows.save(key, state);
  assert.deepEqual(windows.get(key), state);

  for (const invalid of ["bad\ud800", "bad\udfff", ".", "..", "\0FF", "\0ff00", "\0ff2f", "bad\0", "\x0061"]) {
    assert.throws(() => windows.create(invalid));
    assert.throws(() => windows.save(key, { ...state, path: "work/" + invalid }));
    assert.throws(() => windows.save(key, { ...state, selected: [invalid] }));
  }
  assert.deepEqual(windows.keys(), [key]);
  assert.deepEqual(windows.get(key), state);

  // Existing JSON can preserve an invalid half. Refuse restore without
  // rewriting it or treating a real replacement character as suspect.
  const bad = windows.create();
  const row = () => db.raw.get("SELECT path, selected FROM open_windows WHERE window_key = ?", [bad]);
  for (const [path, selection] of [["", '["bad\\ud800"]'], ['/"\\u0000ff/bad\\udfff"', "[]"]]) {
    db.run("UPDATE open_windows SET path = ?, selected = ? WHERE window_key = ?", [path, selection, bad], ["open_windows"]);
    const saved = row();
    assert.equal(saved.path, path);
    assert.equal(saved.selected, selection);
    assert.throws(() => windows.open(bad), /Invalid Files window state/);
    assert.deepEqual(row(), saved);
    const restored = windows.open(key);
    assert.deepEqual(windows.get(key), state);
    assert.deepEqual(restored.get(), { ...state, selected: [] });
    restored.finish("ended");
  }
});

const newer = error => error instanceof NewerFilesDatabase && error.found === 9;

for (const mode of ["DELETE", "WAL"]) {
  test("Files refuses a newer database before changing its journal in " + mode, async t => {
    if (mode === "WAL") {
      try {
        process.env.KIT_ADDON ??= addonPath();
      } catch (error) {
        if (process.env.CI) throw error;
        return t.skip("leaving the log intact needs the Kit native module");
      }
    }
    const data = await provisionData(join(dir, "newer-" + mode));
    const path = join(data, "windows.sqlite");
    // Stop the WAL writer after commit, before SQLite checkpoints version 9 on close.
    const child = spawnSync(process.execPath, ["--input-type=module"], {
      input: `
        import { openFilesDb, FilesWindows } from ${JSON.stringify(liveUrl)};
        const db = await openFilesDb();
        const windows = new FilesWindows(db);
        db.raw.exec("PRAGMA journal_mode = ${mode}; PRAGMA wal_checkpoint(TRUNCATE)");
        windows.create("Saved");
        db.raw.exec("PRAGMA user_version = 9");
        ${mode === "WAL" ? 'process.kill(process.pid, "SIGKILL")' : "db.raw.close()"};
      `,
      encoding: "utf8", timeout: 5000,
    });
    if (mode === "WAL") {
      assert.equal(child.signal, "SIGKILL", child.stderr);
      assert.equal((await readFile(path)).readUInt32BE(60), 8, "only the log knows version 9");
      assert.ok((await stat(path + "-wal")).size > 0);
    } else {
      assert.equal(child.status, 0, child.stderr);
      assert.equal((await readFile(path))[18], 1, "rollback journal format");
    }
    const snapshot = async () => Promise.all((await readdir(data)).sort().map(async name =>
      [name, await readFile(join(data, name))]));
    const before = await snapshot();
    await assert.rejects(openFilesDb(), newer);
    assert.deepEqual(await snapshot(), before);
  });
}

test("Files keeps the SQLite error from a damaged database", async () => {
  const data = await provisionData(join(dir, "damaged"));
  await writeFile(join(data, "windows.sqlite"), Buffer.alloc(1536, 97));
  await assert.rejects(openFilesDb(), { errcode: 26 });
});

test("an interrupted migration rolls back and a newer version is left intact", async t => {
  const data = await provisionData(join(dir, "versions"));
  const db = await openFilesDb();
  t.after(() => db.raw.close());
  assert.throws(() => db.transaction(() => {
    new FilesWindows(db);
    throw new Error("interrupt");
  }), /interrupt/);
  assert.equal(db.get("PRAGMA user_version").user_version, 0);
  const windows = new FilesWindows(db);
  const key = windows.create();
  windows.save(key, left);
  const peer = await LiveDb.open(join(data, "windows.sqlite"));
  t.after(() => peer.raw.close());
  peer.raw.exec("PRAGMA user_version = -1");
  assert.throws(() => new FilesWindows(db), error => error.constructor === Error);
  peer.raw.exec("PRAGMA user_version = 9");
  assert.throws(() => new FilesWindows(db), newer);
  assert.throws(() => windows.save(key, right), newer);
  assert.equal(db.get("PRAGMA user_version").user_version, 9);
  assert.deepEqual(windows.get(key), left);
});

test("a killed process recovers exactly its last committed window edit", async () => {
  const path = join(dir, "interrupted.db");
  const db = await LiveDb.open(path);
  const windows = new FilesWindows(db);
  const key = windows.create();
  windows.save(key, left);
  db.raw.close();

  for (const beforeCommit of [true, false]) {
    const child = spawnSync(process.execPath, ["--input-type=module"], {
      input: `
        import { LiveDb, FilesWindows } from ${JSON.stringify(liveUrl)};
        const db = await LiveDb.open(${JSON.stringify(path)});
        const windows = new FilesWindows(db);
        db.transaction(() => {
          windows.save(${JSON.stringify(key)}, ${JSON.stringify(right)});
          if (${beforeCommit}) process.kill(process.pid, "SIGKILL");
        });
        process.kill(process.pid, "SIGKILL");
      `,
      encoding: "utf8",
      timeout: 5000,
    });
    assert.equal(child.signal, "SIGKILL", child.stderr);
    const recovered = await LiveDb.open(path);
    assert.deepEqual(new FilesWindows(recovered).get(key), beforeCommit ? left : right);
    recovered.raw.close();
  }
});

test("the first read inside a failed transaction cannot seed a stale snapshot", async t => {
  const db = await LiveDb.open(":memory:");
  t.after(() => db.raw.close());
  const windows = new FilesWindows(db);
  const key = windows.create();
  windows.save(key, left);
  assert.throws(() => db.transaction(() => {
    windows.save(key, right);
    assert.deepEqual(windows.get(key), right);
    throw new Error("abort");
  }), /abort/);
  assert.deepEqual(windows.get(key), left);
  assert.equal(windows.get(key), windows.get(key));
});

test("installed, trial and development IDs in one Home reopen only their own windows", async () => {
  const home = join(dir, "one-home");
  const shipped = "com.rougeos.Files";
  const file = join(home, "apps", shipped, "data", "windows.sqlite");
  await mkdir(join(home, "apps", shipped, "data"), { recursive: true, mode: 0o700 });
  const old = await LiveDb.open(file);
  const installed = new FilesWindows(old);
  const key = installed.create();
  installed.save(key, left);
  const size = { width: 1000, height: 680 };
  installed.resize(key, size);
  old.raw.close();
  const inode = (await stat(file)).ino;

  const keys = new Map([[shipped, key]]);
  for (const id of ["org.example.FilesTrial", shipped + ".Devel"]) {
    const data = await provisionData(home, id);
    const db = await openFilesDb();
    assert.equal(db.raw.get("PRAGMA database_list").file, join(data, "windows.sqlite"));
    const windows = new FilesWindows(db);
    assert.deepEqual(windows.keys(), []);
    const own = windows.create();
    windows.save(own, right);
    keys.set(id, own);
    db.raw.close();
  }

  for (const [id, own] of keys) {
    await provisionData(home, id);
    const db = await openFilesDb();
    const windows = new FilesWindows(db);
    assert.deepEqual(windows.keys(), [own]);
    assert.deepEqual(windows.get(own), id === shipped ? left : right);
    assert.deepEqual(windows.size(own), id === shipped ? size : undefined);
    db.raw.close();
  }
  assert.equal((await stat(file)).ino, inode);
});

test("missing, shared, mismatched and linked data folders never create a database", async () => {
  const home = join(dir, "no-data");
  const data = await provisionData(home);
  const shared = join(home, "config", "xdg", "data");
  await mkdir(shared, { recursive: true });
  const trial = "org.example.FilesTrial";
  const trialData = join(home, "apps", trial, "data");
  const before = (await readdir(home, { recursive: true })).sort();
  const refuses = () => assert.rejects(openFilesDb(), /requires its own data folder/);
  delete process.env.KIT_APP_ID;
  await refuses();
  process.env.KIT_APP_ID = trial;
  await refuses();
  delete process.env.XDG_DATA_HOME;
  await refuses();
  process.env.XDG_DATA_HOME = shared;
  await refuses();
  process.env.XDG_DATA_HOME = trialData;
  await refuses();
  assert.deepEqual((await readdir(home, { recursive: true })).sort(), before);

  await mkdir(join(home, "apps", trial));
  await symlink(data, trialData);
  await refuses();
  assert.deepEqual(await readdir(data), []);
});

test("a fresh launch never claims another key, including after quit or session end", async () => {
  const home = join(dir, "generated-home");
  const { kit } = JSON.parse(await readFile(new URL("../package.json", import.meta.url), "utf8"));
  assert.equal(kit.id, "com.rougeos.Files");
  const data = await provisionData(home);
  let db = await openFilesDb();
  assert.equal((await stat(data)).mode & 0o777, 0o700);
  const file = await realpath(join(data, "windows.sqlite"));
  assert.equal(await realpath(db.raw.get("PRAGMA database_list").file), file);
  const first = new FilesWindows(db).open();
  first.update(left);
  first.finish("quit");
  db.raw.close();

  db = await openFilesDb();
  const windows = new FilesWindows(db);
  const second = windows.open();
  assert.notEqual(first.key, second.key);
  assert.equal(second.get().path, "");
  second.update(right);
  second.finish("ended");
  assert.throws(() => windows.open("missing"), /Unknown/);
  assert.deepEqual(windows.keys(), [first.key, second.key]);
  db.raw.close();

  db = await openFilesDb();
  assert.equal(await realpath(db.raw.get("PRAGMA database_list").file), file);
  const restored = new FilesWindows(db);
  const b = restored.open(second.key);
  const a = restored.open(first.key);
  assert.deepEqual(restored.get(b.key), right);
  assert.deepEqual(restored.get(a.key), left);
  assert.deepEqual(b.get(), { ...right, selected: [] });
  assert.deepEqual(a.get(), { ...left, selected: [] });
  a.finish("closed");
  b.finish("quit");
  db.raw.close();

  db = await openFilesDb();
  assert.deepEqual(new FilesWindows(db).keys(), [second.key]);
  db.raw.close();
  assert.deepEqual(await readdir(join(home, "apps")), [kit.id]);
});

test("controller reads a stable live snapshot without SQL on render", async t => {
  globalThis.IS_REACT_ACT_ENVIRONMENT = true;
  t.after(() => { delete globalThis.IS_REACT_ACT_ENVIRONMENT; });
  await provisionData(join(dir, "controller-home"));
  const db = await openFilesDb();
  t.after(() => db.raw.close());
  const window = new FilesWindows(db).open();
  const reads = [t.mock.method(db.raw, "get"), t.mock.method(db.raw, "all")];
  let value;
  function Reader() {
    value = useWindowState();
    return null;
  }
  const element = () => createElement(FilesWindowContext.Provider, { value: window }, createElement(Reader));
  let root;
  await act(() => { root = create(element()); });
  await act(() => { root.update(element()); });
  assert.deepEqual(reads.map(read => read.mock.callCount()), [0, 0]);
  const snapshots = [];
  const stop = window.subscribe(() => snapshots.push(window.get()));
  await act(() => {
    value.update({ path: left.path, selected: left.selected });
    assert.deepEqual(snapshots[0].selected, left.selected);
    value.update({ direction: left.direction });
    assert.deepEqual(snapshots[1], left);
  });
  assert.equal(value.state, snapshots[1]);
  const calls = reads.map(read => read.mock.callCount());
  await act(() => { root.update(element()); });
  assert.deepEqual(reads.map(read => read.mock.callCount()), calls);
  stop();
  await act(() => { root.unmount(); });
  window.finish("quit");
});

test("the first notified window can read the other window's committed view", async t => {
  const db = await LiveDb.open(":memory:");
  t.after(() => db.raw.close());
  const windows = new FilesWindows(db);
  const a = windows.open();
  const b = windows.open();
  const seen = [];
  a.subscribe(() => seen.push(b.get()));
  db.transaction(() => {
    windows.save(a.key, left);
    windows.save(b.key, right);
  });
  assert.deepEqual(seen, [right]);
  a.finish("quit");
  assert.throws(() => a.update(right));
  b.finish("closed");
});

test("only a reader that already displayed this folder can retain rows during refresh", async t => {
  globalThis.IS_REACT_ACT_ENVIRONMENT = true;
  t.after(() => { delete globalThis.IS_REACT_ACT_ENVIRONMENT; });
  const home = { entries: [{ name: "Documents", kind: "directory" }] };
  const previous = { entries: [{ name: "old", kind: "file" }] };
  const current = { entries: [{ name: "new", kind: "file" }] };
  let listing = previous;
  let isRefreshing = false;
  let changed;
  const cache = {
    get: (path, isCurrentReader) => path === "" ? home : isRefreshing && !isCurrentReader ? undefined : listing,
    subscribe: (_, notify) => { changed = notify; return () => {}; },
  };
  const displayed = [];
  function Reader({ path }) {
    displayed.push(useFolder(path).snapshot);
    return null;
  }
  const element = path => createElement(FolderCacheContext.Provider, { value: cache }, createElement(Reader, { path }));
  let root;
  await act(() => { root = create(element("Documents")); });
  assert.equal(displayed.at(-1), previous);
  isRefreshing = true;
  await act(() => { root.update(element("Documents")); });
  assert.equal(displayed.at(-1), previous);
  await act(() => { root.update(element("")); });
  assert.equal(displayed.at(-1), home);
  displayed.length = 0;
  await act(() => { root.update(element("Documents")); });
  assert.ok(displayed.length > 0 && displayed.every(value => value === undefined));
  await act(() => {
    listing = current;
    isRefreshing = false;
    changed();
  });
  assert.equal(displayed.at(-1), current);
  await act(() => { root.unmount(); });
});

test("only the requesting window follows an edit, preserving its latest sort across a restart", async t => {
  const database = join(dir, "edit.db");
  let db = await LiveDb.open(database);
  t.after(() => db.raw.close());
  let windows = new FilesWindows(db);
  const source = "\0ff";
  const name = " Report.📚 ";
  let at = source;
  const observe = async ({ selected }) => ({
    parent: token(1), items: selected.map(key => key === at ? token(2) : undefined),
  });
  const first = windows.open(undefined, observe);
  const other = windows.open(undefined, observe);
  const original = { path: "work", selected: [source], direction: "ascending" };
  first.update(original);
  other.update(original);
  await settled();
  const rename = t.mock.fn(async next => { at = next; return "confirmed"; });
  const cache = { prepareRename: t.mock.fn(async () => rename) };
  const editor = first.beginRename(cache, {}, source);
  await editor.ready;
  const pending = editor.confirm(name);
  first.update({ direction: "descending" });
  assert.equal(await pending, "selected");
  assert.deepEqual(cache.prepareRename.mock.calls[0].arguments.slice(0, 2), ["work", source]);
  assert.deepEqual(rename.mock.calls[0].arguments, [name]);
  const expected = { path: "work", selected: [name], direction: "descending" };
  assert.deepEqual(first.get(), expected);
  assert.deepEqual(other.get(), original);
  assert.throws(() => first.beginRename(cache, {}, source), { code: "ESTALE" });
  await assert.rejects(editor.confirm(name), { code: "ESTALE" });
  assert.equal(rename.mock.callCount(), 1);
  await settled();
  assert.deepEqual(JSON.parse(proof(db, first.key)).names, [name]);
  assert.deepEqual(JSON.parse(proof(db, other.key)).names, [source]);
  first.finish("quit");
  other.finish("quit");
  db.raw.close();
  db = await LiveDb.open(database);
  windows = new FilesWindows(db);
  const restored = windows.open(first.key, observe);
  const untouched = windows.open(other.key, observe);
  await Promise.all([restored.restored, untouched.restored]);
  assert.deepEqual(restored.get(), expected);
  assert.deepEqual(windows.get(other.key), original);
  assert.deepEqual(untouched.get(), { ...original, selected: [] });
  restored.finish("quit");
  untouched.finish("quit");
});

// Let the edit reach the writer before testing how a late success is handled.
function submitFolder(view, name = "New") {
  const started = Promise.withResolvers();
  const editor = view.beginCreateFolder({
    prepareCreateFolder: async () => async () => {
      started.resolve();
      return "confirmed";
    },
  }, {});
  return { started: started.promise, result: editor.confirm(name) };
}

test("a superseded edit and its late evidence cannot replace a newer proven choice", async t => {
  const db = await LiveDb.open(":memory:");
  t.after(() => db.raw.close());
  const windows = new FilesWindows(db);
  const delayed = Promise.withResolvers();
  const calls = [];
  const observe = async ({ selected: [name] }, signal) => {
    calls.push({ name, signal });
    if (name === "New") return delayed.promise;
    return { parent: token(1), items: [token(2)] };
  };
  const view = windows.open(undefined, observe);
  assert.equal(await submitFolder(view).result, "selected");
  const late = submitFolder(view, "Older");
  await late.started;
  view.update({ selected: ["chosen"] });
  assert.equal(await late.result, "superseded");
  assert.equal(calls[0].signal.aborted, true);
  await settled();
  const kept = proof(db, view.key);
  assert.deepEqual(JSON.parse(kept).names, ["chosen"]);
  delayed.resolve({ parent: token(1), items: [token(9)] });
  await settled();
  assert.equal(proof(db, view.key), kept);
  assert.deepEqual(calls.map(call => call.name), ["New", "chosen"]);
  view.finish("quit");

  const restored = windows.open(view.key, observe);
  await restored.restored;
  assert.deepEqual(restored.get().selected, ["chosen"]);
  const stale = Object.assign(new Error(), { code: "ESTALE" });
  const editor = restored.beginRename({ prepareRename: async () => async () => { throw stale; } }, {}, "chosen");
  await assert.rejects(editor.confirm("lost"), { code: "ESTALE" });
  assert.equal(proof(db, view.key), kept);
  assert.deepEqual(restored.get().selected, ["chosen"]);
  restored.finish("quit");
});

test("a later selection or visit wins even after returning to the same folder and selection", async t => {
  const db = await LiveDb.open(":memory:");
  t.after(() => db.raw.close());
  const windows = new FilesWindows(db);
  const view = windows.open();
  const before = { path: "work", selected: ["first"], direction: "ascending" };
  view.update(before);
  const first = submitFolder(view);
  await first.started;
  view.update({ selected: ["second"] });
  assert.equal(await first.result, "superseded");
  assert.deepEqual(view.get().selected, ["second"]);
  view.update(before);
  const next = submitFolder(view);
  await next.started;
  view.update({ path: "", selected: [] });
  view.update(before);
  assert.equal(await next.result, "superseded");
  assert.deepEqual(view.get(), before);
  const external = submitFolder(view);
  await external.started;
  windows.save(view.key, { ...before, path: "elsewhere" });
  windows.save(view.key, before);
  assert.equal(await external.result, "superseded");
  assert.deepEqual(view.get(), before);
  const old = submitFolder(view);
  await old.started;
  const latest = submitFolder(view, "Later");
  assert.deepEqual(await Promise.all([old.result, latest.result]), ["superseded", "selected"]);
  assert.deepEqual(view.get().selected, ["Later"]);
  view.finish("closed");
});

// Hold back watcher callbacks so these changes arrive before the cache
// hears about them, including on a host that batches earlier notifications.
function delayWatches(t) {
  const watch = t.mock.method(native, "watch", () => { throw new Error("no watch"); });
  syncBuiltinESMExports();
  t.after(() => { watch.mock.restore(); syncBuiltinESMExports(); });
}

test("a new folder prompt cannot cross a visit, dismissal, superseding edit or close", async t => {
  const db = await LiveDb.open(":memory:");
  t.after(() => db.raw.close());
  const view = new FilesWindows(db).open();
  view.update(right);
  const write = t.mock.fn(assert.fail);
  const shown = {};
  const cache = {
    async prepareCreateFolder(path, listing) {
      assert.equal(path, right.path);
      assert.equal(listing, shown);
      return write;
    },
  };
  const start = () => view.beginCreateFolder(cache, shown);
  const stale = { code: "ESTALE" };
  const dismissed = start();
  dismissed.cancel();
  await assert.rejects(dismissed.confirm("late"), stale);
  for (const back of [false, true]) {
    const edit = start();
    await edit.ready;
    view.update({ path: "other" });
    if (back) view.update(right);
    await assert.rejects(edit.confirm("late"), stale);
    view.update(right);
  }
  const first = start();
  const last = start();
  await assert.rejects(first.confirm("late"), stale);
  view.finish("closed");
  await assert.rejects(last.confirm("late"), stale);
  assert.equal(write.mock.callCount(), 0);
});

test("a delayed rename belongs to one visit, including cancellation during preparation or the final check", async t => {
  delayWatches(t);
  const db = await LiveDb.open(":memory:");
  t.after(() => db.raw.close());
  const windows = new FilesWindows(db);
  const view = windows.open();
  view.update(right);
  const started = Promise.withResolvers();
  const resume = Promise.withResolvers();
  const pins = [];
  const home = await mkdtemp(join(dir, "visit-"));
  await mkdir(join(home, "work"));
  await writeFile(join(home, "work", "second"), "chosen");
  const identity = { kind: "identified", identity: token(1) };
  const identify = async (directory, names) => {
    pins.push(directory);
    if (!names.length) {
      started.resolve();
      await resume.promise;
    }
    return { directory: identity, entries: names.map(() => identity) };
  };
  const cache = new FolderCache(home, identify, undefined, () => assert.fail("stale move"));
  t.after(() => cache.close());
  await cache.preload("work");
  const begin = () => view.beginRename(cache, cache.get("work"), "second");
  const stale = { code: "ESTALE" };
  const early = begin();
  early.cancel();
  await assert.rejects(early.ready, stale);
  for (const change of [{ selected: ["other"] }, { ...right, path: "elsewhere" }]) {
    const editor = begin();
    await editor.ready;
    assert.ok(pins.every(pin => pin.fd === -1));
    view.update(change);
    view.update(right);
    await assert.rejects(editor.confirm("late"), stale);
  }
  const previous = begin();
  await previous.ready;
  const dismissed = begin();
  await dismissed.ready;
  previous.cancel();
  await assert.rejects(previous.confirm("late"), stale);
  const pending = dismissed.confirm("late");
  await started.promise;
  dismissed.cancel();
  resume.resolve();
  await assert.rejects(pending, stale);
  assert.ok(pins.every(pin => pin.fd === -1));
  const closing = begin();
  await closing.ready;
  view.finish("quit");
  await assert.rejects(closing.confirm("late"), stale);
  assert.deepEqual(windows.get(view.key), right);
});

test("an unconfirmed committed rename cannot be repeated or select a different file", async t => {
  delayWatches(t);
  const db = await LiveDb.open(":memory:");
  t.after(() => db.raw.close());
  const view = new FilesWindows(db).open();
  const home = await mkdtemp(join(dir, "committed-"));
  await writeFile(join(home, "old"), "chosen");
  view.update({ selected: ["old"] });
  const original = { kind: "identified", identity: token(1) };
  const other = { kind: "identified", identity: token(2) };
  for (const status of ["changed", "unverified"]) {
    const identify = async (_, names) => {
      if (names[0] === "new" && status === "unverified") throw new Error("destination unavailable");
      return { directory: original, entries: names.map(name => name === "new" ? other : original) };
    };
    const move = t.mock.fn(async () => ({ kind: "moved" }));
    const cache = new FolderCache(home, identify, undefined, move);
    await cache.preload("");
    const editor = view.beginRename(cache, cache.get(""), "old");
    const result = editor.confirm("new");
    await assert.rejects(editor.confirm("again"), { code: "ESTALE" });
    assert.equal(await result, status);
    await assert.rejects(editor.confirm("again"), { code: "ESTALE" });
    assert.deepEqual(view.get().selected, ["old"]);
    assert.equal(move.mock.callCount(), 1);
    cache.close();
  }
  view.finish("quit");
});

test("an unreadable visit supersedes a pending rename even after the original row returns", async t => {
  const path = join(dir, "unreadable-visit.db");
  const db = await LiveDb.open(path);
  const windows = new FilesWindows(db);
  const writer = await LiveDb.open(path);
  t.after(() => { writer.raw.close(); db.raw.close(); });
  const other = new FilesWindows(writer);
  const view = windows.open();
  view.update(right);
  const gate = Promise.withResolvers();
  const rename = t.mock.fn(() => gate.promise);
  const editor = view.beginRename({ prepareRename: async () => rename }, {}, "second");
  await editor.ready;
  const result = editor.confirm("renamed");
  await settled();
  const report = t.mock.method(console, "error", () => {});
  const told = t.mock.fn();
  view.subscribe(() => view.get());
  view.subscribe(told);
  const failure = new Error("window read failed");
  other.save(view.key, { ...right, path: "away" });
  t.mock.method(db.raw, "all", () => { throw failure; }, { times: 1 });
  // Starting the watch checks for an external commit synchronously.
  db.watchExternal(path)();
  assert.throws(() => view.get(), failure);
  assert.equal(other.get(view.key).path, "away");
  const first = told.mock.callCount();
  other.save(view.key, right);
  db.watchExternal(path)();
  assert.deepEqual(view.get(), right);
  gate.resolve("confirmed");
  const outcome = await result;
  assert.deepEqual({ first, outcome }, { first: 1, outcome: "superseded" });
  assert.equal(told.mock.callCount(), 2);
  assert.equal(rename.mock.callCount(), 1);
  assert.deepEqual(other.get(view.key), right);
  assert.ok(report.mock.calls.some(call => call.arguments.includes(failure)));
  view.finish("quit");
});

test("a saved selection survives an unreadable refresh after creating a folder", async t => {
  const db = await LiveDb.open(":memory:");
  t.after(() => db.raw.close());
  const windows = new FilesWindows(db);
  const key = windows.create();
  windows.save(key, right);
  const view = windows.open(key);
  const createFolder = t.mock.fn(async () => "confirmed");
  const failure = new Error("selection read failed");
  const operation = view.beginCreateFolder({ prepareCreateFolder: async () => createFolder }, {}).confirm("New");
  t.mock.method(db.raw, "all", () => { throw failure; }, { times: 1 });
  const result = await operation;
  assert.throws(() => view.get(), failure);
  assert.deepEqual(windows.get(key).selected, ["New"]);
  assert.equal(result, "selected");
  view.update({ direction: "descending" });
  assert.deepEqual(view.get().selected, ["New"]);
  assert.equal(createFolder.mock.callCount(), 1);
  view.finish("quit");
});

test("a local reveal propagates the errors that stop unbounded updates", async t => {
  const db = await LiveDb.open(":memory:");
  t.after(() => db.raw.close());
  const windows = new FilesWindows(db);
  const observe = async () => ({ parent: token(1), items: [token(2)] });
  const initial = windows.open(undefined, observe);
  initial.update(right);
  await settled();
  initial.finish("quit");
  const restore = windows.open(initial.key, observe);
  restore.subscribe(() => { throw new Error("Maximum update depth exceeded"); });
  await assert.rejects(restore.restored, /Maximum update depth exceeded/);
  restore.finish("quit");

  const view = windows.open(initial.key);
  view.subscribe(() => { throw new RangeError("Maximum call stack size exceeded"); });
  assert.throws(() => view.update(right), /Maximum call stack size exceeded/);
  view.finish("quit");
});

test("revealing the same saved name tells every reader without changing a completed edit", async t => {
  const db = await LiveDb.open(":memory:");
  t.after(() => db.raw.close());
  const windows = new FilesWindows(db);
  const key = windows.create();
  windows.save(key, right);
  const view = windows.open(key);
  assert.deepEqual(view.get().selected, []);
  const failure = new Error("reader broke");
  const report = t.mock.method(console, "error", () => {});
  const stop = view.subscribe(() => { throw failure; });
  const seen = [];
  view.subscribe(() => seen.push(view.get().selected));
  const createFolder = t.mock.fn(async () => "confirmed");
  assert.equal(await view.beginCreateFolder({ prepareCreateFolder: async () => createFolder }, {}).confirm("second"), "selected");
  assert.equal(createFolder.mock.callCount(), 1);
  assert.deepEqual(seen, [["second"]]);
  stop();
  view.update({ selected: ["next"] });
  assert.deepEqual(seen, [["second"], ["next"]]);
  assert.equal(report.mock.callCount(), 1);
  view.finish("quit");
  windows.save(key, right);
  assert.equal(seen.length, 2);
});

test("closing or ending a window during an edit cannot revive it or write to a reopened key", async t => {
  const db = await LiveDb.open(":memory:");
  t.after(() => db.raw.close());
  const windows = new FilesWindows(db);
  const first = windows.open();
  const closing = submitFolder(first);
  await closing.started;
  first.finish("closed");
  assert.equal(await closing.result, "superseded");
  assert.deepEqual(windows.keys(), []);
  assert.throws(() => submitFolder(first), /no longer open/);
  const quitting = windows.open();
  const ending = submitFolder(quitting);
  await ending.started;
  quitting.finish("ended");
  const restored = windows.open(quitting.key);
  restored.update(right);
  assert.equal(await ending.result, "superseded");
  assert.deepEqual(restored.get(), right);
  restored.finish("closed");
});

for (const action of ["Rename", "New Folder"]) {
  test(action + " keeps its work report after the last browser closes and finishes before Quit", async t => {
    const db = await LiveDb.open(":memory:");
    const work = [];
    const quit = t.mock.fn();
    const cache = new FolderCache(dir, undefined, undefined, undefined, {
      setUnfinishedWork(value) { work.push(value); return true; }, quit,
    });
    t.after(() => {
      cache.close();
      db.raw.close();
    });
    const windows = new FilesWindows(db);
    const view = windows.open(undefined, undefined, cache);
    view.update({ selected: ["private"] });
    const started = Promise.withResolvers();
    const pending = Promise.withResolvers();
    const prepare = async () => async () => {
      started.resolve(work.at(-1));
      return pending.promise;
    };
    const edit = action === "Rename"
      ? view.beginRename({ prepareRename: prepare }, {}, "private")
      : view.beginCreateFolder({ prepareCreateFolder: prepare }, {});
    await edit.ready;
    assert.deepEqual(work, []);
    const result = edit.confirm("new");
    const report = await started.promise;
    assert.equal(report.summary, "Saving 1 change");
    view.finish("closed");
    assert.equal(work.at(-1), report);
    report.onQuitRequest();
    report.onQuitRequest();
    assert.equal(cache.transfers.snapshot().quit.phase, "finish");
    assert.equal(quit.mock.callCount(), 0);
    pending.resolve("confirmed");
    assert.equal(await result, "superseded");
    assert.deepEqual(windows.keys(), []);
    assert.deepEqual(work, [report, undefined]);
    assert.equal(quit.mock.callCount(), 1);
  });
}

test("a new folder never retries an unproven creation or a failed check after creation", {
  skip: process.platform !== "linux",
}, async t => {
  delayWatches(t);
  const home = await mkdtemp(join(process.env.FILES_TEST_ROOT ?? dir, "folder-proof-"));
  const db = await LiveDb.open(":memory:");
  const view = new FilesWindows(db).open();
  const { cache, createFolder, opened } = folderWriter(t, new FolderCache(home), {
    replaced: { kind: "unproven" },
    unreadable: { kind: "unproven", errno: 13 },
    full: { kind: "noSpace" },
    volume: { kind: "unsupported" },
    refused: { kind: "failed", errno: 13 },
  });
  t.after(async () => {
    view.finish("quit");
    db.raw.close();
    cache.close();
    await rm(home, { recursive: true, force: true });
  });
  await cache.preload("");
  const start = () => view.beginCreateFolder(cache, cache.get(""));
  for (const [name, code] of [["full", "ENOSPC"], ["volume", "ENOTSUP"], ["refused", "EACCES"]]) {
    await assert.rejects(start().confirm(name), { code });
  }
  for (const name of ["replaced", "unreadable"]) {
    const edit = start();
    assert.equal(await edit.confirm(name), "unverified");
    assert.ok(cache.get("").entries.some(entry => entry.name === name));
    await assert.rejects(edit.confirm("again"), { code: "ESTALE" });
  }
  assert.equal(opened.length, 0);
  const identify = cache.identify;
  for (const failure of ["child", "entry", "cancel"]) {
    const edit = start();
    await edit.ready;
    cache.identify = async (handle, names) => {
      if (handle.fd === opened.at(-1)?.child.fd && failure === "child") throw new Error("unreadable handle");
      if (names.length) {
        assert.ok(opened.at(-1).child.fd >= 0);
        if (failure === "entry") throw new Error("unreadable entry");
        edit.cancel();
      }
      return identify(handle, names);
    };
    assert.equal(await edit.confirm(failure), failure === "cancel" ? "superseded" : "unverified");
    cache.identify = identify;
    assert.equal(opened.at(-1).child.fd, -1);
    await assert.rejects(edit.confirm("again"), { code: "ESTALE" });
  }
  assert.deepEqual(view.get().selected, []);
  assert.equal(createFolder.mock.callCount(), 8);
  assert.deepEqual((await readdir(home)).sort(), ["cancel", "child", "entry", "replaced", "unreadable"]);
});

test("a late new folder read accepts an unchanged listing but not a known replacement", {
  skip: process.platform !== "linux",
}, async t => {
  delayWatches(t);
  const home = await mkdtemp(join(process.env.FILES_TEST_ROOT ?? dir, "folder-read-"));
  const db = await LiveDb.open(":memory:");
  const view = new FilesWindows(db).open();
  const { cache } = folderWriter(t, new FolderCache(home));
  t.after(async () => {
    view.finish("quit");
    db.raw.close();
    cache.close();
    await rm(home, { recursive: true, force: true });
  });
  await cache.preload("");
  const identify = cache.identify;
  cache.identify = async (handle, names) => {
    const proof = await identify(handle, names);
    if (names[0] === "swap") {
      // Hold the final answer until the cache sees another folder under
      // that same name. A swap without any notification is unobservable.
      await rename(join(home, "swap"), join(home, "moved"));
      await mkdir(join(home, "swap"));
      await cache.prepareForOpen("");
    } else if (names[0] === "ordinary") {
      void cache.prepareForOpen("");
    }
    return proof;
  };
  const begin = () => view.beginCreateFolder(cache, cache.get(""));
  assert.equal(await begin().confirm("swap"), "unverified");
  assert.deepEqual(view.get().selected, []);
  assert.equal(await begin().confirm("ordinary"), "selected");
  assert.deepEqual(view.get().selected, ["ordinary"]);
});

test("a failed selection write after creating a folder is separate from a collision", {
  skip: process.platform !== "linux",
}, async t => {
  const db = await LiveDb.open(":memory:");
  t.after(() => db.raw.close());
  const windows = new FilesWindows(db);
  const view = windows.open();
  const home = await mkdtemp(join(process.env.FILES_TEST_ROOT ?? dir, "creation-"));
  await writeFile(join(home, "note"), "original");
  const { cache } = folderWriter(t, new FolderCache(home));
  t.after(async () => {
    cache.close();
    await rm(home, { recursive: true, force: true });
  });
  await cache.preload("");
  view.update({ selected: ["note"] });
  const before = view.get();
  const editor = view.beginCreateFolder(cache, cache.get(""));
  await assert.rejects(editor.confirm("note"), { code: "EEXIST" });
  assert.equal(view.get(), before);
  db.raw.exec("CREATE TEMP TRIGGER reject_selection BEFORE UPDATE ON open_windows BEGIN SELECT RAISE(ABORT, 'full'); END");
  assert.equal(await editor.confirm("Work"), "notSaved");
  await assert.rejects(editor.confirm("again"), { code: "ESTALE" });
  assert.ok((await stat(join(home, "Work"))).isDirectory());
  assert.equal(view.get(), before);
  db.raw.exec("DROP TRIGGER reject_selection");
  assert.equal(await view.beginCreateFolder(cache, cache.get("")).confirm("Newest"), "selected");
  view.finish("quit");
  assert.deepEqual(windows.get(view.key).selected, ["Newest"]);
  assert.deepEqual(windows.open(view.key).get().selected, []);
});

let nativeEdit = { skip: process.platform !== "linux" };
if (!nativeEdit.skip && !process.env.CI) {
  try {
    addonPath();
  } catch {
    nativeEdit = { skip: "needs the Kit native module" };
  }
}

// The app enables the writer on Linux. On macOS the same Kit calls can
// exercise delayed edits in disposable folders with an existing module.
let nativeMove = nativeEdit;
if (process.platform === "darwin") {
  try {
    addonPath();
    nativeMove = {};
  } catch { /* Source-only checkout. */ }
}

test("a new folder keeps the original byte path and parent through a corrected name", nativeEdit, async t => {
  delayWatches(t);
  const home = await mkdtemp(join(process.env.FILES_TEST_ROOT ?? dir, "new-folder-"));
  const work = Buffer.concat([Buffer.from(home + "/"), Buffer.of(255)]);
  await mkdir(work);
  const path = "\0ff";
  const name = "  Cafe\u0301. ";
  const cache = new FolderCache(home);
  const db = await LiveDb.open(":memory:");
  const view = new FilesWindows(db).open();
  t.after(async () => {
    view.finish("quit");
    db.raw.close();
    cache.close();
    await rm(home, { recursive: true, force: true });
  });
  view.update({ path });
  await cache.preload(path);
  const start = () => view.beginCreateFolder(cache, cache.get(path));
  const stale = { code: "ESTALE" };
  const original = start();
  await original.ready;
  await rename(work, join(home, "old"));
  await mkdir(work);
  await cache.prepareForOpen(path);
  await assert.rejects(original.confirm("late"), stale);
  assert.deepEqual(await readdir(work), []);
  assert.deepEqual(await readdir(join(home, "old")), []);

  const current = start();
  await current.ready;
  await mkdir(Buffer.concat([work, Buffer.from("/taken")]));
  await cache.prepareForOpen(path);
  await assert.rejects(current.confirm("taken"), { code: "EEXIST" });
  await writeFile(Buffer.concat([work, Buffer.from("/sibling")]), "other");
  await cache.prepareForOpen(path);
  view.update({ direction: "descending" });
  const creating = current.confirm(name);
  await assert.rejects(current.confirm("double"), stale);
  assert.equal(await creating, "selected");
  await assert.rejects(current.confirm("again"), stale);
  assert.deepEqual((await readdir(work)).sort(), [name, "sibling", "taken"]);
  assert.deepEqual(view.get(), { path, selected: [name], direction: "descending" });
});

test("a new folder checks dismissal before creating and selects no replacement directory", nativeEdit, async t => {
  delayWatches(t);
  const home = await mkdtemp(join(process.env.FILES_TEST_ROOT ?? dir, "pending-folder-"));
  const started = Promise.withResolvers();
  const resume = Promise.withResolvers();
  const db = await LiveDb.open(":memory:");
  const view = new FilesWindows(db).open();
  let reads = 0;
  const cache = new FolderCache(home, async (directory, names) => {
    const proof = await identifyEntries(directory, names);
    if (++reads === 2) {
      started.resolve();
      await resume.promise;
    }
    return proof;
  });
  t.after(async () => {
    view.finish("quit");
    db.raw.close();
    cache.close();
    await rm(home, { recursive: true, force: true });
  });
  await cache.preload("");
  const edit = view.beginCreateFolder(cache, cache.get(""));
  const pending = edit.confirm("canceled");
  await started.promise;
  edit.cancel();
  resume.resolve();
  await assert.rejects(pending, { code: "ESTALE" });
  assert.deepEqual(await readdir(home), []);

  const refresh = cache.refreshEdit.bind(cache);
  t.mock.method(cache, "refreshEdit", async (path, source, target, name) => {
    if (name === "created") throw new Error("read failed");
    await rename(join(home, name), join(home, "moved-" + name));
    if (name === "file") await writeFile(join(home, name), "replacement");
    if (name === "directory") await mkdir(join(home, name));
    await refresh(path, source, target, name);
  });
  for (const name of ["gone", "file", "directory", "created"]) {
    const after = view.beginCreateFolder(cache, cache.get(""));
    assert.equal(await after.confirm(name), name === "directory" ? "changed" : "unverified");
    await assert.rejects(after.confirm("again"), { code: "ESTALE" });
    assert.deepEqual(view.get().selected, []);
  }
  assert.deepEqual((await readdir(home)).sort(), ["created", "directory", "file", "moved-directory", "moved-file", "moved-gone"]);
});

test("a corrected rename still targets the original item and parent after a conflict", nativeMove, async t => {
  delayWatches(t);
  const home = await mkdtemp(join(process.env.FILES_TEST_ROOT ?? dir, "conflict-"));
  const work = join(home, "work");
  await mkdir(work);
  const source = join(work, "second");
  await writeFile(source, "chosen");
  const cache = new FolderCache(home, undefined, undefined, moveWithoutReplacing);
  const db = await LiveDb.open(":memory:");
  const view = new FilesWindows(db).open();
  t.after(async () => {
    view.finish("quit");
    db.raw.close();
    cache.close();
    await rm(home, { recursive: true, force: true });
  });
  view.update(right);
  const begin = async () => {
    await cache.prepareForOpen("work");
    const editor = view.beginRename(cache, cache.get("work"), "second");
    await editor.ready;
    return editor;
  };
  const editor = await begin();
  await writeFile(join(work, "taken"), "competitor", { flag: "wx" });
  await assert.rejects(editor.confirm("taken"), { code: "EEXIST" });
  await rename(source, join(work, "previous"));
  await writeFile(source, "replacement");
  await cache.prepareForOpen("work");
  await assert.rejects(editor.confirm("free"), { code: "ESTALE" });
  assert.equal(await readFile(join(work, "taken"), "utf8"), "competitor");
  assert.equal(await readFile(source, "utf8"), "replacement");
  assert.deepEqual(view.get(), right);

  const unseen = await begin();
  await rename(source, join(work, "displaced"));
  await writeFile(source, "unseen");
  await assert.rejects(unseen.confirm("free"), { code: "ESTALE" });
  assert.equal(await readFile(source, "utf8"), "unseen");

  const another = await begin();
  await rename(work, join(home, "old"));
  await mkdir(work);
  // A hard link in a different parent would pass the item check.
  await link(join(home, "old", "second"), source);
  await assert.rejects(another.confirm("free"), { code: "ESTALE" });
  assert.deepEqual(await readdir(work), ["second"]);
  const current = await begin();
  await writeFile(join(work, "claimed"), "competitor", { flag: "wx" });
  await assert.rejects(current.confirm("claimed"), { code: "EEXIST" });
  await rename(source, join(work, "temporary"));
  await rename(join(work, "temporary"), source);
  await writeFile(source, "edited in place");
  view.update({ direction: "descending" });
  assert.equal(await current.confirm("free"), "selected");
  assert.equal(await readFile(join(work, "free"), "utf8"), "edited in place");
  assert.deepEqual(view.get(), { ...right, selected: ["free"], direction: "descending" });
});

test("a native rename follows the byte key and preserves the literal escape beside it", nativeEdit, async t => {
  const home = await mkdtemp(join(process.env.FILES_TEST_ROOT ?? dir, "rename-"));
  const cache = new FolderCache(home);
  const db = await LiveDb.open(":memory:");
  t.after(async () => {
    db.raw.close();
    cache.close();
    await rm(home, { recursive: true, force: true });
  });
  const windows = new FilesWindows(db);
  const view = windows.open();
  const key = "\0ff";
  const literal = "\\xFF";
  await writeFile(Buffer.concat([Buffer.from(home + "/"), Buffer.of(255)]), "byte");
  await writeFile(join(home, literal), "literal");
  await cache.preload("");
  view.update({ selected: [key] });
  const editor = view.beginRename(cache, cache.get(""), key);
  await assert.rejects(editor.confirm(literal), { code: "EEXIST" });
  assert.deepEqual(view.get().selected, [key]);
  const name = "Report.txt";
  assert.equal(await editor.confirm(name), "selected");
  assert.equal(await readFile(join(home, name), "utf8"), "byte");
  assert.equal(await readFile(join(home, literal), "utf8"), "literal");
  view.finish("quit");
  assert.deepEqual(windows.get(view.key).selected, [name]);
  assert.deepEqual(windows.open(view.key).get().selected, []);
});

test("Linux byte names retain selection and open their own directory after restore", {
  skip: process.platform !== "linux",
}, async t => {
  // A Mac-backed Linux mount can transcode undecodable filenames.
  const home = await mkdtemp(join(process.env.FILES_TEST_ROOT ?? dir, "byte-home-"));
  t.after(() => rm(home, { recursive: true, force: true }));
  const bytes = tail => Buffer.concat([Buffer.from("Note-"), Buffer.from(tail)]);
  const filename = name => Buffer.concat([Buffer.from(home + "/"), name]);
  const createFolder = async (name, marker) => {
    await mkdir(filename(name));
    await writeFile(Buffer.concat([filename(name), Buffer.from("/" + marker)]), "");
  };
  const literal = bytes("\\xFF");
  await createFolder(bytes([255]), "ff");
  await createFolder(bytes([254]), "fe");
  await createFolder(bytes("�"), "replacement");
  await createFolder(bytes("É雪"), "ordinary");

  const cache = new FolderCache(home);
  t.after(() => cache.close());
  const listing = () => cache.get("")?.entries ?? [];
  const label = row => row.label ?? row.name;
  const find = text => listing().find(row => label(row) === text)?.name;
  const waitFor = async check => {
    for (let i = 0; i < 200 && !check(); i++) {
      await new Promise(resolve => setTimeout(resolve, 25));
    }
    assert.ok(check());
  };
  await cache.preload("");
  const ff = find("Note-\\xFF");
  assert.ok(ff);
  assert.equal(find("Note-É雪"), "Note-É雪");
  assert.equal(find("Note-�"), "Note-�");
  const database = join(dir, "bytes.sqlite");
  let db = await LiveDb.open(database);
  t.after(() => db.raw.close());
  let windows = new FilesWindows(db);
  const selection = windows.create();
  windows.save(selection, { ...left, path: "", selected: [ff] });
  await createFolder(literal, "literal");
  await waitFor(() => find("Note-\\xFF ⟨/FF⟩") === ff);
  assert.equal(find("Note-\\xFF"), "Note-\\xFF");
  const targets = new Map([
    [ff, "ff"], [find("Note-\\xFE"), "fe"], [find("Note-�"), "replacement"],
    [find("Note-\\xFF"), "literal"], [find("Note-É雪"), "ordinary"],
  ]);
  assert.equal(targets.size, 5);
  const saved = [];
  const observe = async ({ path, selected }) => ({
    parent: token([...targets.keys()].indexOf(path)),
    items: selected.map(name => name === targets.get(path) ? token(10) : undefined),
  });
  for (const [path, marker] of targets) {
    const pin = new AbortController();
    const request = await cache.prepareRequest([home + "/" + path], pin.signal);
    assert.equal(request, path.startsWith("\0") ? undefined : path);
    pin.abort();
    await cache.preload(path);
    assert.deepEqual(cache.get(path).entries.map(label), [marker]);
    const window = windows.open(undefined, observe);
    window.update({ ...left, path, selected: [marker] });
    await settled();
    window.finish("quit");
    saved.push({ key: window.key, path, marker });
  }
  db.raw.close();
  db = await LiveDb.open(database);
  windows = new FilesWindows(db);
  const chosen = () => visibleSelection(windows.get(selection), new Map(listing().map(row => [row.name, row])));
  assert.deepEqual(chosen(), [ff]);
  const fresh = new FolderCache(home);
  t.after(() => fresh.close());
  for (const { key, path, marker } of saved) {
    const window = windows.open(key, observe);
    await window.restored;
    const state = window.get();
    window.finish("ended");
    assert.equal(state.path, path);
    await fresh.preload(state.path);
    const entries = fresh.get(state.path).entries;
    assert.deepEqual(visibleSelection(state, new Map(entries.map(row => [row.name, row]))), [marker]);
  }
  await rm(filename(literal), { recursive: true });
  await waitFor(() => find("Note-\\xFF") === ff);
  assert.deepEqual(chosen(), [ff]);
});

test("Home hints only the first visible favorite directories after commit", async t => {
  globalThis.IS_REACT_ACT_ENVIRONMENT = true;
  t.after(() => { delete globalThis.IS_REACT_ACT_ENVIRONMENT; });
  const hints = [];
  let snapshot;
  let changed;
  const cache = {
    get: () => snapshot,
    subscribe: (_, notify) => { changed = notify; return () => {}; },
    preload: async path => { hints.push(path); },
  };
  function Sidebar() {
    useFolder("", ["Desktop", "Documents", "Downloads"]);
    return null;
  }
  let root;
  await act(() => {
    root = create(createElement(FolderCacheContext.Provider, { value: cache }, createElement(Sidebar)));
  });
  assert.deepEqual(hints, []);
  snapshot = { entries: [
    { name: "Desktop", kind: "symlink" },
    { name: "Documents", kind: "directory" },
    { name: "Projects", kind: "directory" },
  ] };
  await act(() => { changed(); });
  assert.deepEqual(hints, ["Documents"]);
  snapshot = { entries: [...snapshot.entries, { name: "Downloads", kind: "directory" }] };
  await act(() => { changed(); });
  assert.deepEqual(hints, ["Documents"]);
  await act(() => { root.unmount(); });
});

test("favorite hints run one at a time and stop when Home closes", async t => {
  globalThis.IS_REACT_ACT_ENVIRONMENT = true;
  t.after(() => { delete globalThis.IS_REACT_ACT_ENVIRONMENT; });
  const names = ["Desktop", "Documents", "Downloads"];
  let snapshot = { entries: names.map(name => ({ name, kind: "directory" })) };
  const hints = [];
  let finish;
  const cache = {
    get: () => snapshot,
    subscribe: () => () => {},
    preload: path => new Promise(resolve => { hints.push(path); finish = resolve; }),
  };
  function Sidebar() {
    useFolder("", names);
    return null;
  }
  let root;
  await act(() => {
    root = create(createElement(FolderCacheContext.Provider, { value: cache }, createElement(Sidebar)));
  });
  assert.deepEqual(hints, ["Desktop"]);
  await act(() => { finish(); });
  assert.deepEqual(hints, ["Desktop", "Documents"]);
  snapshot = undefined;
  await act(() => { finish(); });
  assert.deepEqual(hints, ["Desktop", "Documents"]);
  await act(() => { root.unmount(); });
});

test("a rolled-back view and retirement cannot replace a reopened window", async t => {
  const db = await LiveDb.open(":memory:");
  t.after(() => db.raw.close());
  const windows = new FilesWindows(db);
  const saved = windows.open();
  saved.update(left);
  saved.finish("quit");
  const current = windows.open();
  current.update(right);
  const seen = [];
  current.subscribe(() => seen.push(current.get()));
  assert.throws(() => db.transaction(() => {
    current.update(left);
    windows.retire(saved.key);
    throw new Error("cancel");
  }), /cancel/);
  assert.deepEqual(current.get(), right);
  assert.deepEqual(seen, []);
  assert.deepEqual(windows.get(saved.key), left);
  current.finish("closed");
  assert.deepEqual(windows.keys(), [saved.key]);
  assert.throws(() => current.update(left), /no longer open/);
  const restored = windows.open(saved.key);
  assert.deepEqual(windows.get(saved.key), left);
  assert.deepEqual(restored.get(), { ...left, selected: [] });
  restored.finish("ended");
  assert.deepEqual(windows.keys(), [saved.key]);
});

test("a requested folder is the first saved path even on immediate close or quit", async t => {
  const db = await LiveDb.open(":memory:");
  t.after(() => db.raw.close());
  const windows = new FilesWindows(db);
  const home = join(dir, "requested");
  await mkdir(join(home, "work/sub"), { recursive: true });
  const cache = new FolderCache(home);
  t.after(() => cache.close());
  const original = windows.open();
  original.update(left);
  const seen = [];
  original.subscribe(() => seen.push(original.get()));
  db.raw.exec(`
    CREATE TEMP TRIGGER reject_home BEFORE INSERT ON open_windows
    WHEN NEW.path = '' BEGIN SELECT RAISE(ABORT, 'intermediate Home'); END;
  `);
  for (const invalid of ["/absolute", "work/../other", "work/\0ff2f"]) {
    assert.throws(() => windows.create(invalid));
  }
  assert.deepEqual(windows.keys(), [original.key]);
  const refused = new AbortController();
  assert.equal(await cache.prepareRequest([join(home, "missing")], refused.signal), undefined);
  assert.deepEqual(windows.keys(), [original.key]);
  assert.deepEqual(original.get(), left);
  const pin = new AbortController();
  const path = await cache.prepareRequest([join(home, "work/sub")], pin.signal);
  assert.equal(path, "work/sub");
  const first = windows.open(windows.create(path));
  pin.abort();
  assert.deepEqual(first.get(), { path: "work/sub", selected: [], direction: "ascending" });
  first.finish("closed");
  const next = windows.open(windows.create("work/\0ff"));
  first.finish("ended");
  next.finish("quit");
  assert.deepEqual(windows.keys(), [original.key, next.key]);
  assert.equal(windows.get(next.key).path, "work/\0ff");
  assert.deepEqual(original.get(), left);
  assert.deepEqual(seen, []);
  original.finish("ended");
});

test("Open and Save leave the browser subscribed with its original selection and saved key", async t => {
  const db = await LiveDb.open(":memory:");
  t.after(() => db.raw.close());
  const windows = new FilesWindows(db);
  const browser = windows.open();
  browser.update({ selected: ["work"], direction: "descending" });
  const before = browser.get();
  const home = join(dir, "dialogs");
  await mkdir(join(home, "work"), { recursive: true });
  await writeFile(join(home, "photo"), "");
  const cache = new FolderCache(home);
  t.after(() => cache.close());
  let changes = 0;
  const stop = cache.subscribe("", () => { changes++; });
  const caller = new AbortController();
  const attach = dialogRequest(cache, { kind: "open" }, caller.signal);
  const save = dialogRequest(cache, { kind: "save", name: "copy" }, caller.signal);
  await cache.prepareForOpen("");
  assert.equal(attach.get().snapshot, cache.get(""));
  assert.equal(save.get().snapshot, cache.get(""));
  attach.update(attach.get(), { selected: ["photo"] });
  save.update(save.get(), { path: "work", name: "new" });
  await cache.prepareForOpen("work");
  assert.equal(save.get().snapshot, cache.get("work"));
  assert.deepEqual(attach.get().selected, ["photo"]);
  assert.equal(browser.get(), before);
  assert.deepEqual(windows.keys(), [browser.key]);
  save.cancel();
  await attach.confirm(attach.get());
  assert.deepEqual(await attach.result, { kind: "confirmed", target: "photo" });
  assert.deepEqual(await save.result, { kind: "cancelled" });
  const prior = changes;
  await writeFile(join(home, "new"), "");
  await cache.prepareForOpen("");
  assert.ok(changes > prior);
  assert.equal(browser.get(), before);
  assert.deepEqual(windows.keys(), [browser.key]);
  stop();
  browser.finish("closed");
});

const token = n => Uint8Array.of(1, n);
const proof = (db, key) => db.get("SELECT selection_proof FROM open_windows WHERE window_key = ?", [key]).selection_proof;
const settled = () => new Promise(resolve => setImmediate(resolve));

test("a v1 upgrade preserves names, other windows and unrelated tables but restores no unproven highlight", async t => {
  const db = await LiveDb.open(join(dir, "upgrade.db"));
  t.after(() => db.raw.close());
  db.raw.exec(`
    CREATE TABLE open_windows(window_key TEXT PRIMARY KEY, path TEXT NOT NULL, selected TEXT NOT NULL,
      direction TEXT NOT NULL CHECK(direction IN ('ascending', 'descending'))) STRICT;
    INSERT INTO open_windows VALUES ('a', 'office', '["draft"]', 'descending'), ('b', 'art', '["print"]', 'ascending');
    CREATE TABLE workspace(value TEXT);
    INSERT INTO workspace VALUES ('other work');
    PRAGMA user_version = 1;
  `);
  assert.throws(() => db.transaction(() => {
    new FilesWindows(db);
    throw new Error("interrupt");
  }), /interrupt/);
  assert.equal(db.get("PRAGMA user_version").user_version, 1);
  const windows = new FilesWindows(db);
  assert.equal(db.get("PRAGMA user_version").user_version, 8);
  assert.deepEqual(windows.keys(), ["a", "b"]);
  const observe = t.mock.fn();
  const window = windows.open("a", observe);
  await window.restored;
  assert.deepEqual(window.get(), { path: "office", direction: "descending", selected: [] });
  assert.deepEqual(windows.get("a").selected, ["draft"]);
  assert.deepEqual(windows.get("b"), { path: "art", direction: "ascending", selected: ["print"] });
  assert.equal(db.get("SELECT value FROM workspace").value, "other work");
  assert.equal(observe.mock.callCount(), 0);
  window.finish("quit");
});

test("window sizes migrate from v3, survive restart by key and leave navigation and the sidebar alone", async t => {
  const file = join(dir, "window-sizes.db");
  let db = await LiveDb.open(file);
  t.after(() => db.raw.close());
  db.raw.exec(`
    CREATE TABLE open_windows(window_key TEXT PRIMARY KEY, path TEXT NOT NULL, selected TEXT NOT NULL,
      direction TEXT NOT NULL, selection_proof TEXT, sidebar_width INTEGER NOT NULL, sidebar_hidden INTEGER NOT NULL) STRICT;
    INSERT INTO open_windows VALUES ('a', 'work', '["draft"]', 'ascending', 'proof', 260, 1);
    INSERT INTO open_windows VALUES ('b', 'print', '[]', 'descending', NULL, 230, 0);
    PRAGMA user_version = 3;
  `);
  assert.throws(() => db.transaction(() => {
    new FilesWindows(db);
    throw new Error("interrupt");
  }), /interrupt/);
  assert.equal(db.get("PRAGMA user_version").user_version, 3);
  let windows = new FilesWindows(db);
  assert.equal(db.get("PRAGMA user_version").user_version, 8);
  assert.equal(windows.size("a"), undefined);
  const view = windows.open("a");
  const state = view.get();
  const sidebar = view.sidebar.get();
  const notify = t.mock.fn();
  view.subscribe(notify);
  view.sidebar.subscribe(notify);
  const first = { width: 1521.5, height: 801.25 };
  const second = { width: 900, height: 590 };
  windows.resize("a", first);
  windows.resize("b", second);
  for (const side of [0, -1, Infinity, NaN]) {
    windows.resize("a", { width: 850, height: side });
    windows.resize("a", { width: side, height: 400 });
  }
  assert.equal(notify.mock.callCount(), 0);
  assert.equal(view.get(), state);
  assert.equal(view.sidebar.get(), sidebar);
  assert.equal(proof(db, "a"), "proof");
  view.finish("quit");
  db.raw.close();

  db = await LiveDb.open(file);
  windows = new FilesWindows(db);
  assert.deepEqual(windows.size("a"), first);
  assert.deepEqual(windows.size("b"), second);
  assert.deepEqual(windows.get("a"), { path: "work", selected: ["draft"], direction: "ascending" });
  const reopened = windows.open("a");
  assert.deepEqual(reopened.sidebar.get(), { width: 260, isCollapsed: true });
  reopened.sidebar.resize(300);
  reopened.update({ direction: "descending" });
  assert.deepEqual(windows.size("a"), first);
  reopened.finish("closed");
  windows.resize("a", second);
  assert.deepEqual(windows.keys(), ["b"]);
  assert.equal(windows.size("a"), undefined);
  assert.deepEqual(windows.size("b"), second);
  for (const invalid of ["NULL, 400", "900, 0", "-1, 400", "900, 1e999"]) {
    db.raw.exec(`UPDATE open_windows SET (window_width, window_height) = (${invalid})`);
    assert.equal(windows.size("b"), undefined);
  }
});

test("the v2 upgrade and a resize during restore preserve the exact pending selection", async t => {
  const db = await LiveDb.open(join(dir, "sidebar-upgrade.db"));
  t.after(() => db.raw.close());
  const selected = ["\0ff", "\\xFF"];
  const encoded = JSON.stringify({ version: 1, path: "work", names: selected,
    parent: "AQE=", items: ["AQI=", "AQM="] });
  db.raw.exec(`
    CREATE TABLE open_windows(window_key TEXT PRIMARY KEY, path TEXT NOT NULL, selected TEXT NOT NULL,
      direction TEXT NOT NULL, selection_proof TEXT) STRICT;
    PRAGMA user_version = 2;
  `);
  db.run("INSERT INTO open_windows VALUES ('a', 'work', ?, 'descending', ?)",
    [JSON.stringify(selected), encoded], ["open_windows"]);
  assert.throws(() => db.transaction(() => {
    new FilesWindows(db);
    throw new Error("interrupt");
  }), /interrupt/);
  assert.equal(db.get("PRAGMA user_version").user_version, 2);
  const windows = new FilesWindows(db);
  const gate = Promise.withResolvers();
  const window = windows.open("a", () => gate.promise);
  assert.deepEqual(window.sidebar.get(), { width: 200, isCollapsed: false });
  window.sidebar.resize(260);
  windows.resize("a", { width: 1000, height: 640 });
  window.sidebar.setCollapsed(true);
  assert.deepEqual(window.get().selected, []);
  gate.resolve({ parent: token(1), items: [token(2), token(3)] });
  await window.restored;
  assert.deepEqual(window.get(), { path: "work", selected, direction: "descending" });
  assert.equal(proof(db, "a"), encoded);
  assert.deepEqual(window.sidebar.get(), { width: 260, isCollapsed: true });
  window.finish("quit");
});

test("restart checks the exact parent and each opaque identity independently, including byte keys", async () => {
  const database = join(dir, "selection.db");
  const selected = [".draft", "\0ff", "\\xFF", "gone", "unknown"];
  const initial = { ...left, selected };
  const ids = { parent: token(1), items: [token(2), token(3), token(4), token(5), undefined] };
  let db = await LiveDb.open(database);
  const first = new FilesWindows(db).open(undefined, async () => ids);
  first.update(initial);
  await settled();
  const encoded = proof(db, first.key);
  assert.ok(encoded);
  first.update({ direction: "ascending" });
  assert.equal(proof(db, first.key), encoded);
  first.finish("ended");
  db.raw.close();

  const child = spawnSync(process.execPath, ["--input-type=module"], {
    input: `
      import assert from "node:assert/strict";
      import { LiveDb, FilesWindows } from ${JSON.stringify(liveUrl)};
      const db = await LiveDb.open(${JSON.stringify(database)});
      const token = n => Uint8Array.of(1, n);
      const window = new FilesWindows(db).open(${JSON.stringify(first.key)}, async () => ({
        parent: token(1), items: [token(2), token(3), token(9), undefined, token(5)]
      }));
      await window.restored;
      assert.deepEqual(window.get().selected, ${JSON.stringify(selected.slice(0, 2))});
      window.finish("quit");
      db.raw.close();
    `,
    encoding: "utf8",
    timeout: 5000,
  });
  assert.equal(child.status, 0, child.stderr);

  db = await LiveDb.open(database);
  try {
    const windows = new FilesWindows(db);
    for (const [actual, expected] of [
      [undefined, []], // Temporarily unavailable.
      [{ ...ids, parent: token(9) }, []], // A different folder with the same hard-linked items.
      [{ parent: token(1), items: [token(2), token(3), token(9), undefined, token(5)] }, [".draft", "\0ff"]],
      [{ ...ids, items: ids.items.slice(1) }, []],
      [ids, selected.slice(0, 4)], // The original folder returns. In-place edits keep their tokens.
    ]) {
      const window = windows.open(first.key, async state => {
        assert.deepEqual(state.selected, selected);
        return actual;
      });
      assert.deepEqual(window.get().selected, []);
      await window.restored;
      assert.deepEqual(window.get(), { ...initial, selected: expected, direction: "ascending" });
      assert.equal(window.get(), window.get());
      window.finish("ended");
      assert.equal(proof(db, first.key), encoded);
    }
    const data = JSON.parse(encoded);
    for (const invalid of ["{", null, { version: 2 }, { path: "other" }, { names: [...selected].reverse() },
      { names: selected.slice(1) }, { items: [] }, { parent: null }]) {
      const value = invalid && typeof invalid === "object" ? JSON.stringify({ ...data, ...invalid }) : invalid;
      db.run("UPDATE open_windows SET selection_proof = ? WHERE window_key = ?", [value, first.key], ["open_windows"]);
      const window = windows.open(first.key, async () => ids);
      await window.restored;
      assert.deepEqual(window.get().selected, []);
      window.finish("quit");
    }
  } finally {
    db.raw.close();
  }
});

test("changing the sort before and after confirmation keeps only the matching items selected", async t => {
  const db = await LiveDb.open(":memory:");
  t.after(() => db.raw.close());
  const windows = new FilesWindows(db);
  const ids = { parent: token(1), items: [token(2), token(3)] };
  const first = windows.open(undefined, async () => ids);
  first.update(left);
  await settled();
  first.finish("quit");
  const encoded = proof(db, first.key);

  const delayed = Promise.withResolvers();
  const view = windows.open(first.key, () => delayed.promise);
  view.update({ direction: "ascending" });
  assert.deepEqual(view.get(), { ...left, selected: [], direction: "ascending" });
  delayed.resolve({ ...ids, items: [token(2), token(4)] });
  await view.restored;
  assert.deepEqual(view.get(), { ...left, selected: [".draft"], direction: "ascending" });
  view.update({ direction: "descending" });
  assert.deepEqual(view.get(), { ...left, selected: [".draft"] });
  assert.equal(proof(db, first.key), encoded);
  view.finish("quit");
});

test("late selection observations cannot survive A to B to A, a new choice, or a close", async t => {
  const db = await LiveDb.open(":memory:");
  t.after(() => db.raw.close());
  const pending = [];
  const observe = (state, signal) => new Promise(resolve => pending.push({ signal, resolve }));
  const ids = { parent: token(1), items: [token(2)] };
  const windows = new FilesWindows(db);
  const a = windows.open(undefined, observe);
  a.update(right);
  a.update({ selected: ["elsewhere"] });
  a.update(right);
  assert.deepEqual(pending.map(call => call.signal.aborted), [true, true, false]);
  const marker = proof(db, a.key);
  pending[0].resolve(ids);
  pending[1].resolve(ids);
  await settled();
  assert.equal(proof(db, a.key), marker);
  pending[2].resolve(ids);
  await settled();
  assert.ok(proof(db, a.key));
  a.finish("quit");

  const b = windows.open(a.key, observe);
  assert.deepEqual(b.get().selected, []);
  b.update({ selected: ["new"] });
  const closedMarker = proof(db, a.key);
  pending[3].resolve(ids);
  await b.restored;
  assert.deepEqual(b.get().selected, ["new"]);
  b.finish("ended");
  pending[4].resolve(ids);
  await settled();
  assert.equal(proof(db, a.key), closedMarker);

  const c = windows.open(a.key, observe);
  c.update(right);
  c.finish("closed");
  pending[5].resolve(ids);
  await settled();
  assert.equal(windows.get(a.key), undefined);
});

test("a legacy connection cannot carry proof through A to B to A or attach a late capture", async t => {
  const file = join(dir, "legacy.db");
  const old = await LiveDb.open(file);
  t.after(() => old.raw.close());
  old.raw.exec(`
    CREATE TABLE open_windows(window_key TEXT PRIMARY KEY, path TEXT NOT NULL, selected TEXT NOT NULL,
      direction TEXT NOT NULL CHECK(direction IN ('ascending', 'descending'))) STRICT;
    INSERT INTO open_windows VALUES ('a', 'work', '["second"]', 'ascending');
    PRAGMA user_version = 1;
  `);
  const db = await LiveDb.open(file);
  t.after(() => db.raw.close());
  const windows = new FilesWindows(db);
  const legacy = (selected, direction = "ascending") => old.run(
    "UPDATE open_windows SET path = ?, selected = ?, direction = ? WHERE window_key = ?",
    ["work", JSON.stringify(selected), direction, "a"], ["open_windows"]);
  const ids = { parent: token(1), items: [token(2)] };
  const pending = [];
  const view = windows.open("a", async () => new Promise(resolve => pending.push(resolve)));
  view.update(right);
  pending.shift()(ids);
  await settled();
  const encoded = proof(db, "a");
  assert.equal(JSON.parse(encoded).version, 1);
  legacy(["second"], "descending");
  assert.equal(proof(db, "a"), encoded);
  legacy(["gone"]);
  legacy(["second"]);
  assert.equal(proof(db, "a"), null);
  view.update(right);
  legacy(["gone"]);
  legacy(["second"]);
  pending.shift()(ids);
  await settled();
  assert.equal(proof(db, "a"), null);
  assert.throws(() => old.raw.exec("INSERT INTO open_windows VALUES ('b', '', '[]', 'ascending')"));
  view.update(right);
  const before = proof(db, "a");
  old.raw.exec("PRAGMA user_version = 9");
  pending.shift()(ids);
  await settled();
  assert.equal(proof(db, "a"), before);
  assert.throws(() => view.update(left), newer);
  assert.throws(() => view.update({ direction: "ascending" }), newer);
  assert.throws(() => view.activate(), newer);
  assert.throws(() => view.view.set("columns"), newer);
  assert.throws(() => view.sidebar.resize(245), newer);
  assert.throws(() => view.sidebar.setCollapsed(true), newer);
  assert.throws(() => windows.resize("a", { width: 950, height: 600 }), newer);
  assert.throws(() => windows.create(), newer);
  assert.throws(() => windows.retire("a"), newer);
  assert.deepEqual(windows.get("a"), right);
  view.finish("ended");
});
