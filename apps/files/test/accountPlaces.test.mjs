// Home, Apps and Config beside the Files folder (T2985, D577): what is listed there, that nothing is
// written there, and that what earlier versions saved reopens where it was.
import assert from "node:assert/strict";
import { chmod, mkdir, mkdtemp, readdir, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";
import { build } from "esbuild";

const app = fileURLToPath(new URL("..", import.meta.url));
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "files-places-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "places.mjs");
await build({
  stdin: {
    contents: `export { FolderCache } from "./src/folderCache.ts";
      export { FilesWindows, TRASH_MARKER } from "./src/windowState.ts";
      export { dialogRequest } from "./src/dialogRequest.ts";
      export { accountPath, childPath, columnPaths, isLookOnly, parentPlace } from "./src/accountPlaces.ts";
      export { folderSigns, fileIcon } from "./src/fileIcon.ts";
      export { drawnIcons, trashIcons } from "@rouge-kit/components";
      export { LiveDb } from "@rouge-kit/live-query";`,
    resolveDir: app,
  },
  outfile: bundle,
  platform: "node",
  format: "esm",
  jsx: "automatic",
  jsxImportSource: "@rouge-kit/react",
  bundle: true,
  external: ["react", "react/*", "bun:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
});
const {
  FolderCache, FilesWindows, TRASH_MARKER, dialogRequest, accountPath, childPath, columnPaths, isLookOnly, parentPlace,
  folderSigns, fileIcon, drawnIcons, trashIcons, LiveDb,
} = await import(pathToFileURL(bundle).href);

// An account folder as the system makes it: nothing can be added or removed at its top.
async function account(t) {
  const home = await mkdtemp(join(dir, "home-"));
  for (const path of [
    "files/Documents", "files/config", "apps/com.example.Notes/data", "config/desktop", "trash/files", "trash/info", ".cache",
  ]) {
    await mkdir(join(home, path), { recursive: true });
  }
  await writeFile(join(home, "config/desktop/appearance.toml"), "dark");
  await writeFile(join(home, "apps/com.example.Notes/data/notes.db"), "notes");
  await writeFile(join(home, "files/Keep.txt"), "keep");
  await chmod(home, 0o555);
  const files = join(home, "files");
  const cache = new FolderCache(files);
  t.after(async () => {
    cache.close();
    await chmod(home, 0o755);
  });
  const read = async path => {
    const release = cache.subscribe(path, () => {});
    t.after(release);
    await cache.prepareForOpen(path);
    return cache.get(path);
  };
  return { home, files, cache, read };
}

async function tree(home) {
  return (await readdir(home, { recursive: true })).sort();
}

const names = listing => listing.entries.map(entry => entry.name);

test("Home lists the four places under their shown names, and Trash says when it holds something", async t => {
  const { home, read, cache } = await account(t);
  const listing = await read("/home");
  assert.deepEqual(names(listing).sort(), ["apps", "config", "files", "trash"]);
  assert.deepEqual(listing.entries.map(entry => entry.label).sort(), ["Apps", "Config", "Files", "Trash"]);
  assert.equal(listing.entries.find(entry => entry.name === "trash").isFull, undefined);
  await cache.prepareForOpen("/home");
  assert.equal(cache.get("/home"), listing, "read again, it is the same listing");
  await writeFile(join(home, "trash/files/old"), "x");
  await cache.prepareForOpen("/home");
  assert.equal(cache.get("/home").entries.find(entry => entry.name === "trash").isFull, true);
  assert.deepEqual(names(await read("/config/desktop")), ["appearance.toml"]);
  assert.deepEqual(names(await read("/apps/com.example.Notes/data")), ["notes.db"]);
});

test("a path that is no place is refused, as before", async t => {
  const { cache } = await account(t);
  for (const path of ["/x", "/trash", "/files", "/apps/..", "/home/apps", "/", "//config"]) {
    assert.throws(() => cache.subscribe(path, () => {}), TypeError, path);
  }
});

test("nothing is written into Home, Apps or Config, by any way the cache writes", async t => {
  const { home, cache, read } = await account(t);
  const before = await tree(home);
  const places = ["/home", "/apps", "/config", "/apps/com.example.Notes", "/config/desktop"];
  const files = await read("");
  for (const path of places) {
    const listing = await read(path);
    const signal = new AbortController().signal;
    const [first] = listing.entries;
    await assert.rejects(cache.createFolder(path, "New"), { code: "EROFS" }, path);
    await assert.rejects(cache.prepareCreateFolder(path, listing, signal), { code: "EROFS" }, path);
    await assert.rejects(cache.prepareRename(path, first.name, listing, signal), { code: "EROFS" }, path);
    assert.equal(await cache.takesFiles(path), false, path);
    assert.deepEqual(await cache.paste(["Keep.txt"], path), { kind: "failed", code: "EROFS" }, path);
    assert.deepEqual(await cache.moveToTrash({}, path, listing, first.name), { kind: "failed", code: "EROFS" }, path);
    assert.deepEqual(await cache.identifyForTrash({}, path, listing, [first.name]), [{ kind: "failed", code: "EROFS" }], path);
    if (process.platform === "linux") {
      assert.deepEqual(await cache.move(path, first.name, ""), { kind: "failed", code: "EROFS" }, path);
      assert.deepEqual(await cache.move("", "Keep.txt", path), { kind: "failed", code: "EROFS" }, path);
      const source = { path: "", listing: files, entries: files.entries.filter(entry => entry.name === "Keep.txt") };
      assert.deepEqual(await cache.startCopies(source, { path, listing }, signal), { kind: "failed", code: "EROFS" }, path);
      const leaving = { path, listing, entries: [first] };
      assert.deepEqual(await cache.startMoves(leaving, { path: "", listing: files }, signal), { kind: "failed", code: "EROFS" }, path);
    }
  }
  assert.deepEqual(await tree(home), before);
});

test("no app's request starts outside the Files folder", async t => {
  const { home, cache } = await account(t);
  const signal = new AbortController().signal;
  for (const path of [home, join(home, "apps"), join(home, "config"), join(home, "apps/com.example.Notes")]) {
    assert.equal(await cache.prepareRequest([path], signal), undefined, path);
    assert.equal(await cache.prepareFolderHint(path, signal), undefined, path);
    for (const kind of ["open", "save"]) {
      const ending = new AbortController();
      const request = dialogRequest(cache, kind === "open"
        ? { kind, folder: path, picks: "files", allowsSeveral: false } : { kind, folder: path, name: "a.txt" }, ending.signal);
      for (let i = 0; i < 200 && !request.get(); i++) await new Promise(done => setTimeout(done, 5));
      assert.equal(request.get().path, "", `${kind} for ${path} starts in Files`);
      ending.abort();
      request.dispose();
    }
  }
  // The dock's Trash keeps its way in.
  assert.equal(await cache.prepareRequest([join(home, "trash")], signal), "/trash");
});

test("windows saved before reopen where they were, and a place is saved beside an empty path", async t => {
  const db = await LiveDb.open(":memory:");
  t.after(() => db.raw.close());
  const windows = new FilesWindows(db);
  // As the present version writes them: a path inside Files, the top, and Trash.
  const old = [
    ["a", "Documents/config", ["x"]], ["b", "", []], ["c", "", [TRASH_MARKER, "Report.pdf"]], ["d", "apps", []],
  ];
  for (const [key, path, selected] of old) {
    db.run("INSERT INTO open_windows (window_key, path, selected, direction, placement_id) VALUES (?, ?, ?, 'ascending', ?)",
      [key, path, JSON.stringify(selected), key], ["open_windows"]);
  }
  const opened = key => windows.open(key).get();
  assert.equal(opened("a").path, "Documents/config");
  assert.equal(opened("b").path, "");
  assert.deepEqual([opened("c").path, opened("c").selected], ["/trash", ["Report.pdf"]]);
  assert.equal(opened("d").path, "apps", "a folder of Files called apps is still that folder");
  for (const path of ["/home", "/apps", "/config/desktop", "/apps/com.example.Notes", "/config/\0ff"]) {
    const key = windows.create(path);
    const window = windows.open(key);
    assert.equal(window.get().path, path);
    window.update({ selected: ["one"] });
    assert.deepEqual([window.get().path, window.get().selected], [path, ["one"]]);
    const row = db.get("SELECT path, selected FROM open_windows WHERE window_key = ?", [key]);
    assert.equal(row.path, "", "an earlier Files opens it at the top of Files");
    assert.ok(JSON.parse(row.selected)[0].length >= 256, "no file has this name");
    assert.equal(new FilesWindows(db).open(key).get().path, path);
  }
  for (const path of ["/x", "/files", "/home/apps", "//apps", "/trash/x"]) {
    assert.throws(() => windows.create(path), path);
  }
});

test("the places lead to one another, and only they are for looking", () => {
  assert.equal(childPath("/home", "files"), "");
  assert.equal(childPath("/home", "trash"), "/trash");
  assert.equal(childPath("/home", "config"), "/config");
  assert.equal(childPath("", "trash"), "trash");
  assert.deepEqual(parentPlace("", true), { path: "/home", name: "files" });
  assert.equal(parentPlace("", false), undefined, "a dialog and a disk have no Home");
  assert.equal(parentPlace("/home", true), undefined);
  assert.deepEqual(parentPlace("/trash", true), { path: "/home", name: "trash" });
  assert.deepEqual(parentPlace("/apps/a/data", true), { path: "/apps/a", name: "data" });
  assert.deepEqual(columnPaths("a/b"), ["", "a", "a/b"]);
  assert.deepEqual(columnPaths("/apps/a"), ["/home", "/apps", "/apps/a"]);
  assert.deepEqual(["/home", "/apps", "/config/x", "/trash", "", "config"].map(isLookOnly), [true, true, true, false, false, false]);
  assert.equal(accountPath("/h/files", "/config/x"), "/h/config/x");
  assert.equal(accountPath("/h/files", "a"), "/h/files/a");
  assert.equal(accountPath("/h/files", "/home"), "/h");
});

test("a sign goes with the place, not with a folder's name", () => {
  const signs = folderSigns([{ kind: "documents", path: "Documents" }, { kind: "projects", path: "Work/Projects" }]);
  const folder = (name, more) => ({ name, kind: "directory", ...more });
  const plain = drawnIcons.folder;
  assert.equal(fileIcon(folder("files"), signs, "/home"), drawnIcons.files);
  assert.equal(fileIcon(folder("apps"), signs, "/home"), drawnIcons.apps);
  assert.equal(fileIcon(folder("config"), signs, "/home"), drawnIcons.config);
  assert.equal(fileIcon(folder("trash"), signs, "/home"), trashIcons.empty);
  assert.equal(fileIcon(folder("trash", { isFull: true }), signs, "/home"), trashIcons.full);
  assert.equal(fileIcon(folder("Documents"), signs, ""), drawnIcons.documents);
  assert.equal(fileIcon(folder("Projects"), signs, "Work"), drawnIcons.projects);
  for (const [name, parent] of [["files", ""], ["apps", ""], ["config", ""], ["trash", ""], ["Documents", "Work"], ["config", "/apps"]]) {
    assert.equal(fileIcon(folder(name), signs, parent), plain, `${parent}/${name}`);
  }
  assert.equal(fileIcon(folder("Documents"), undefined, ""), plain, "a disk has no signs");
});
