import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";
import { build } from "esbuild";
import { FolderCache } from "../src/folderCache.ts";
import { FilesWindows, visibleSelection } from "../src/windowState.ts";

// Kit uses TypeScript parameter properties, which Node cannot strip directly.
const root = fileURLToPath(new URL("../../../build/", import.meta.url));
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "files-state-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "live.mjs");
await build({
  entryPoints: ["@rouge-kit/live-query"],
  absWorkingDir: fileURLToPath(new URL("..", import.meta.url)),
  outfile: bundle,
  platform: "node",
  format: "esm",
  bundle: true,
  external: ["react", "bun:*"],
});
const liveUrl = pathToFileURL(bundle).href;
const { LiveDb } = await import(liveUrl);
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
  const lookup = path => cache.get(path);
  assert.deepEqual(visibleSelection(restored.get(a), lookup), []);
  await Promise.all(restored.keys().map(key => cache.preload(restored.get(key).path)));
  assert.deepEqual(visibleSelection(restored.get(a), lookup), [".draft"]);
  assert.equal(cache.get("missing").error, "ENOENT");
  assert.deepEqual(visibleSelection(restored.get(b), lookup), []);
  assert.deepEqual(restored.get(b), missing);
  assert.deepEqual(restored.get(a), left);
  for (const invalid of ["/", "..", "ok/../away", "foo//bar", "foo\0bar"]) {
    assert.throws(() => restored.save(a, { ...left, path: invalid }));
    assert.throws(() => restored.save(a, { ...left, selected: [invalid] }));
  }
  reopened.run("UPDATE open_windows SET path = '..' WHERE window_key = ?", [b], ["open_windows"]);
  assert.throws(() => restored.get(b));
  assert.deepEqual(restored.get(a), left);
});

test("an interrupted migration rolls back and a newer version is left intact", async t => {
  const db = await LiveDb.open(join(dir, "versions.db"));
  t.after(() => db.raw.close());
  assert.throws(() => db.transaction(() => {
    new FilesWindows(db);
    throw new Error("interrupt");
  }), /interrupt/);
  assert.equal(db.get("PRAGMA user_version").user_version, 0);
  const windows = new FilesWindows(db);
  const key = windows.create();
  windows.save(key, left);
  db.raw.exec("PRAGMA user_version = 2");
  assert.throws(() => new FilesWindows(db), /Unsupported/);
  assert.equal(db.get("PRAGMA user_version").user_version, 2);
  assert.equal(db.get("SELECT path FROM open_windows").path, left.path);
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
        import { LiveDb } from ${JSON.stringify(liveUrl)};
        import { FilesWindows } from ${JSON.stringify(new URL("../src/windowState.ts", import.meta.url).href)};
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
