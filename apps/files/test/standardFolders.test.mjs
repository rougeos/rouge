// Real folder observation and real Files readers, confined to generated accounts.
import assert from "node:assert/strict";
import fs, { mkdir, mkdtemp, readlink, readdir, rename, rm, symlink, writeFile } from "node:fs/promises";
import { syncBuiltinESMExports } from "node:module";
import { homedir } from "node:os";
import { join } from "node:path";
import { after, test } from "node:test";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";
import { build } from "esbuild";
import { createElement } from "react";
import { act, create } from "react-test-renderer";
import { FolderCache } from "../src/folderCache.ts";

const app = fileURLToPath(new URL("..", import.meta.url));
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "files-folders-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "folders.mjs");
await build({
  stdin: {
    contents: `
      export { current, folders } from "@rouge-kit/system";
      export { useStandardFolders } from "./src/useStandardFolders.ts";
      export { FolderCacheContext, useFolder } from "./src/useFolder.ts";
    `,
    resolveDir: app,
  },
  outfile: bundle,
  platform: "node",
  format: "esm",
  bundle: true,
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
});
const { current, folders, useStandardFolders, FolderCacheContext, useFolder } = await import(pathToFileURL(bundle).href);
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

async function until(ready) {
  for (let i = 0; i < 300; i++) {
    if (ready()) return;
    await act(async () => { await delay(10); });
  }
  assert.fail("The expected destinations or hints did not arrive");
}

async function account(t) {
  const base = await mkdtemp(join(dir, "account-"));
  const home = join(base, "files");
  const config = join(base, "config/xdg/config");
  await mkdir(config, { recursive: true });
  await mkdir(home);
  process.env.HOME = base;
  process.env.XDG_CONFIG_HOME = config;
  assert.equal(homedir(), base);
  const configure = async text => {
    await writeFile(join(config, "new"), text);
    await rename(join(config, "new"), join(config, "user-dirs.dirs"));
  };
  const cache = new FolderCache(home);
  const seen = [];
  const viewers = [];
  const stops = [];
  function Read({ index }) {
    const value = useStandardFolders();
    useFolder("", value.hints);
    viewers[index] = value;
    seen.push(value);
    return null;
  }
  const mount = async () => {
    const index = viewers.length;
    let tree;
    await act(() => {
      tree = create(createElement(FolderCacheContext.Provider, { value: cache }, createElement(Read, { index })));
    });
    const stop = async () => {
      if (tree) await act(() => tree.unmount());
      tree = undefined;
    };
    stops.push(stop);
    return stop;
  };
  t.after(async () => {
    for (const stop of stops) await stop();
    assert.equal(current(folders.standard).kind, "unknown");
    cache.close();
    t.mock.restoreAll();
    syncBuiltinESMExports();
  });
  return { base, home, cache, configure, mount, viewers, seen };
}

test("a new root cannot inherit Home’s current reader or its favorites", async t => {
  const snapshot = { entries: [{ name: "Documents", kind: "directory" }] };
  const home = { get: () => snapshot, subscribe: () => () => {} };
  const disk = {
    volumeOpening: 1,
    subscribe: () => () => {},
    get: (_, isCurrent) => isCurrent || !refreshing ? snapshot : undefined,
    preload: t.mock.fn(),
  };
  let refreshing = true;
  let displayed;
  function Read({ hints }) {
    displayed = useFolder("", hints).snapshot;
    return null;
  }
  const view = (source, hints) => createElement(FolderCacheContext.Provider, { value: source }, createElement(Read, { hints }));
  let tree;
  await act(() => { tree = create(view(home)); });
  t.after(() => act(() => tree.unmount()));
  assert.equal(displayed, snapshot);
  await act(() => tree.update(view(disk, ["Documents"])));
  assert.equal(displayed, undefined);
  refreshing = false;
  await act(() => tree.update(view(disk, ["Documents"])));
  assert.equal(displayed, snapshot);
  assert.equal(disk.preload.mock.callCount(), 0);
});

test("a fresh account supplies all three exact destinations after the initial unknown state", async t => {
  const { home, configure, mount, seen, viewers, cache } = await account(t);
  const names = ["Documents", "Downloads", "Projects"];
  for (const name of names) await mkdir(join(home, name));
  await configure('XDG_DOCUMENTS_DIR="$HOME/files/Documents"\nXDG_DOWNLOAD_DIR="$HOME/files/Downloads"\nXDG_PROJECTS_DIR="$HOME/files/Projects"\n');
  await mount();
  assert.equal(seen[0].isPending, true);
  assert.equal(seen[0].hints, undefined);
  await until(() => names.every(path => cache.get(path)));
  assert.deepEqual(viewers[0].hints, names);
  assert.deepEqual(viewers[0].destinations.map(item => item.kind), ["documents", "downloads", "projects"]);
});

test("an ordinary Projects or Desktop is preserved with no inferred settings", async t => {
  const { home, configure, mount, viewers, cache } = await account(t);
  for (const name of ["Desktop", "Documents", "Projects"]) await mkdir(join(home, name));
  await configure('XDG_DOCUMENTS_DIR="$HOME/files/Documents"\nXDG_DOWNLOAD_DIR="$HOME/files"\n');
  await mount();
  await until(() => cache.get("Documents"));
  assert.deepEqual(viewers[0].hints, ["Documents"]);
  assert.equal(cache.get("Projects"), undefined);
  assert.deepEqual((await readdir(home)).sort(), ["Desktop", "Documents", "Projects"]);
});

test("an absent settings file finishes without choosing a destination", async t => {
  const { home, mount, viewers } = await account(t);
  await mkdir(join(home, "Downloads"));
  await mount();
  await until(() => !viewers[0].isPending);
  assert.deepEqual(viewers[0].hints, []);
  assert.deepEqual(viewers[0].destinations, []);
});

test("two readers follow a nested redirect through one observer and one listing, then follow a change", {
  skip: process.platform !== "linux",
}, async t => {
  const { base, home, configure, mount, viewers, cache } = await account(t);
  await mkdir(join(home, "Archive/Incoming"), { recursive: true });
  await mkdir(join(home, "Archive/Next"));
  await mkdir(join(base, "outside"));
  await symlink("../outside", join(home, "Outside"));
  await symlink("Archive/Incoming", join(home, "Alias"));
  await configure('XDG_DOCUMENTS_DIR="$HOME/files/Alias"\nXDG_DOWNLOAD_DIR="$HOME/files/Archive/Incoming"\nXDG_PROJECTS_DIR="$HOME/files/Outside"\n');
  const observe = t.mock.method(folders.standard, "observe");
  const read = fs.readdir;
  const paths = [];
  t.mock.method(fs, "readdir", async (...args) => {
    paths.push(await readlink(args[0]));
    return read(...args);
  });
  syncBuiltinESMExports();
  const stop = await mount();
  await mount();
  await until(() => viewers.every(view => !view.isPending));
  assert.equal(observe.mock.callCount(), 1);
  assert.deepEqual(viewers[0], viewers[1]);
  assert.deepEqual(viewers[0].hints, ["Archive/Incoming"]);
  assert.equal(viewers[0].destinations.length, 1);
  await until(() => cache.get("Archive/Incoming"));
  assert.deepEqual(paths, [home, join(home, "Archive/Incoming")]);
  await configure('XDG_DOWNLOAD_DIR="$HOME/files/Archive/Next"\nXDG_PROJECTS_DIR="$HOME/files/Archive/Missing"\n');
  await until(() => cache.get("Archive/Next"));
  assert.deepEqual(viewers[0], viewers[1]);
  assert.deepEqual(viewers[0].hints, ["Archive/Next"]);
  assert.deepEqual(paths, [home, join(home, "Archive/Incoming"), join(home, "Archive/Next")]);
  await stop();
  await configure('XDG_DOWNLOAD_DIR="$HOME/files/Outside"\n');
  await until(() => viewers[1].hints.length === 0);
  assert.equal(observe.mock.callCount(), 1);
  assert.equal(paths.length, 3);
});

test("the exact byte key opens the nested configured folder beside a literal lookalike", {
  skip: process.platform !== "linux",
}, async t => {
  const { home, configure, mount, viewers, cache } = await account(t);
  const raw = Buffer.concat([Buffer.from(home + "/Work/"), Buffer.of(255)]);
  await mkdir(raw, { recursive: true });
  await mkdir(join(home, "Work", "\\xFF"));
  await writeFile(Buffer.concat([raw, Buffer.from("/exact")]), "");
  await configure(Buffer.concat([Buffer.from('XDG_PROJECTS_DIR="$HOME/files/Work/'), Buffer.of(255), Buffer.from('"\n')]));
  await mount();
  await until(() => cache.get("Work/\0ff"));
  assert.deepEqual(viewers[0].destinations, [{ kind: "projects", path: "Work/\0ff", displayPath: "Work/\\xFF" }]);
  assert.equal(cache.get("Work/\0ff").entries[0].name, "exact");
  assert.equal(cache.get("Work/\\xFF"), undefined);
});

const PLACES = ["Documents", "Downloads", "Projects"];

test("a Files folder that is only being read again does not end the reading ahead", async t => {
  const snapshot = { entries: PLACES.map(name => ({ name, kind: "directory" })) };
  let isReading = false;
  const asked = [];
  // As the cache answers: nothing to a new question about a listing that is being read again.
  const cache = {
    get: (_, isCurrent) => isReading && !isCurrent ? undefined : snapshot,
    subscribe: () => () => {},
    preload: async path => { asked.push(path); isReading = true; },
  };
  function Read() {
    useFolder("", PLACES);
    return null;
  }
  let tree;
  await act(() => { tree = create(createElement(FolderCacheContext.Provider, { value: cache }, createElement(Read))); });
  t.after(() => act(() => tree.unmount()));
  await until(() => asked.length === PLACES.length);
  assert.deepEqual(asked, PLACES);
});

test("something arriving in Files while the first place is read leaves none of them unread", async t => {
  const { home, configure, mount, cache } = await account(t);
  for (const name of PLACES) await mkdir(join(home, name));
  await configure('XDG_DOCUMENTS_DIR="$HOME/files/Documents"\nXDG_DOWNLOAD_DIR="$HOME/files/Downloads"\nXDG_PROJECTS_DIR="$HOME/files/Projects"\n');
  const preload = cache.preload.bind(cache);
  const asked = [];
  let hasArrived = false;
  const isListed = () => !!cache.get("", true)?.entries.some(entry => entry.name === "Arrived.txt");
  t.mock.method(cache, "preload", async path => {
    asked.push(path);
    await preload(path);
    if (asked.length === 1) {
      await writeFile(join(home, "Arrived.txt"), "");
      // Until the window has the new listing.
      for (let i = 0; i < 300 && !isListed(); i++) await delay(10);
      hasArrived = isListed();
    }
  });
  await mount();
  // The stand-in's own wait too: nothing of it may outlast the test.
  await until(() => hasArrived && PLACES.every(path => cache.get(path)));
  // The one already read is not read again.
  assert.deepEqual(asked, PLACES);
});
