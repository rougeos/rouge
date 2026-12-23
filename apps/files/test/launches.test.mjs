import assert from "node:assert/strict";
import { getEventListeners } from "node:events";
import native from "node:fs";
import fs, { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { syncBuiltinESMExports } from "node:module";
import { join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";
import { build } from "esbuild";
import { act, create } from "react-test-renderer";

// Replace only the launch boundary and the view. Use the real Files startup,
// controller subscriptions, directory reads and SQLite writes.
const app = fileURLToPath(new URL("..", import.meta.url));
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "files-launch-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "launch.mjs");
await build({
  stdin: {
    contents: `
      export { fileRequests } from "./src/fileRequests.ts";
      export { startFiles } from "./src/startFiles.tsx";
      export { openFilesDb } from "./src/openFilesDb.ts";
      export { FilesWindows } from "./src/windowState.ts";
      export { host } from "test-host";
    `,
    resolveDir: app,
  },
  outfile: bundle,
  platform: "node",
  format: "esm",
  jsx: "automatic",
  bundle: true,
  external: ["react", "react/*", "bun:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  plugins: [{
    name: "files-launch",
    setup(b) {
      b.onResolve({ filter: /^(test-host|@rouge-kit\/react|\.\/files\.tsx)$/ }, ({ path, importer }) =>
        path === "test-host" || importer.endsWith("/startFiles.tsx") ? { path: "host", namespace: "test" } : undefined);
      b.onLoad({ filter: /.*/, namespace: "test" }, () => ({
        resolveDir: app,
        contents: `
          import { useContext, useLayoutEffect } from "react";
          import { useFolder } from "./src/useFolder.ts";
          import { useNavigation } from "./src/useNavigation.ts";
          import { FilesWindowContext, useWindowState } from "./src/useWindowState.ts";
          export const host = {};
          export const onLaunch = fn => { host.launch = fn; return () => {}; };
          export const onClosing = fn => { host.finish = fn; return () => {}; };
          export const isWindowlessStart = () => host.windowless ?? false;
          export const render = element => host.render(element);
          export const log = () => {};
          export const Window = ({ children, onClose }) => { host.close = onClose; return children; };
          export function Files() {
            const view = useWindowState();
            const navigation = useNavigation(view);
            const window = useContext(FilesWindowContext);
            useFolder(view.state.path);
            useLayoutEffect(() => { host.onMount?.(window, navigation); }, []);
            return null;
          }
        `,
      }));
    },
  }],
});
const { fileRequests, host, startFiles, openFilesDb, FilesWindows } = await import(pathToFileURL(bundle).href);
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const activate = { kind: "activate" };
for (const [name, launches, expected] of [
  ["outside then activate", ["outside", activate], ""],
  ["missing then activate", ["missing", activate], ""],
  ["activate then outside", [activate, "outside"], ""],
  ["folder then outside", ["Work", "outside"], "Work"],
  ["restore interrupted by close", [activate, "close"], undefined],
  ["restore interrupted by session end", [activate, "ended"], "Work"],
  ["restore interrupted by quit", [activate, "quit"], "Work"],
]) {
  test(name, async () => {
    const home = await mkdtemp(join(dir, "home-"));
    const user = join(home, "user");
    await mkdir(join(user, "Work"), { recursive: true });
    const db = await openFilesDb(home);
    const windows = new FilesWindows(db);
    const key = name.startsWith("restore") ? windows.create("Work") : undefined;
    let renderer;
    let ended = false;
    await act(async () => {
      renderer = create(null);
      host.render = element => renderer.update(element);
      await startFiles(user, db, key);
    });
    await act(async () => {
      for (const event of launches) {
        if (event === "close") host.close();
        else if (event === "ended" || event === "quit") {
          host.finish(event);
          ended = true;
        } else if (event === activate) host.launch(event);
        else host.launch({ kind: "open", paths: [event === "outside" ? home : join(user, event)] });
      }
    });
    if (!ended && expected !== undefined) {
      await act(async () => {
        for (let i = 0; !windows.keys().length && i < 100; i++) {
          await new Promise(resolve => setTimeout(resolve, 10));
        }
      });
    }
    await act(() => renderer.unmount());
    if (!ended) host.finish("ended");
    const reopened = await openFilesDb(home);
    try {
      const saved = new FilesWindows(reopened);
      assert.deepEqual(saved.keys().map(id => saved.get(id).path), expected === undefined ? [] : [expected]);
      if (key && ended) assert.deepEqual(saved.keys(), [key]);
    } finally {
      reopened.raw.close();
    }
  });
}

test("session ends after opening a folder but before React subscribes", async () => {
  const home = await mkdtemp(join(dir, "home-"));
  const user = join(home, "user");
  const work = join(user, "Work");
  await mkdir(work, { recursive: true });
  const db = await openFilesDb(home);
  let renderer;
  let key;
  await act(async () => {
    renderer = create(null);
    host.render = element => renderer.update(element);
    host.onMount = () => {
      [key] = new FilesWindows(db).keys();
      host.finish("ended");
    };
    const session = await startFiles(user, db);
    await session.open(undefined, [work]);
  });
  delete host.onMount;
  await act(() => renderer.unmount());
  const reopened = await openFilesDb(home);
  try {
    const saved = new FilesWindows(reopened);
    assert.deepEqual(saved.keys(), [key]);
    assert.equal(saved.get(key).path, "Work");
  } finally {
    reopened.raw.close();
  }
});

for (const search of ["", "one"]) {
  test(`a supplied key checks the listing without overriding a newer search "${search}"`, async t => {
    const home = await mkdtemp(join(dir, "restore-"));
    const user = join(home, "user");
    await mkdir(user);
    await writeFile(join(user, "one"), "edited");
    await writeFile(join(user, "two"), "replacement");
    const db = await openFilesDb(home);
    const parent = Uint8Array.of(1);
    const same = Uint8Array.of(0, 255, 2);
    const first = new FilesWindows(db).open(undefined, async () => ({ parent, items: [same, same, same] }));
    first.update({ selected: ["one", "gone", "two"], direction: "descending" });
    await new Promise(resolve => setImmediate(resolve));
    first.finish("ended");

    let renderer;
    let window;
    let navigation;
    const batch = Promise.withResolvers();
    host.onMount = (active, controller) => {
      window = active;
      navigation = controller;
    };
    t.after(async () => {
      delete host.onMount;
      await act(() => renderer.unmount());
      host.finish("ended");
    });
    const started = Promise.withResolvers();
    const identify = t.mock.fn(() => {
      started.resolve();
      return batch.promise;
    });
    await act(async () => {
      renderer = create(null);
      host.render = element => renderer.update(element);
      const session = await startFiles(user, db, first.key, identify);
      await session.open(first.key);
    });
    await started.promise;
    if (search) await act(() => navigation.setSearch(search));
    assert.deepEqual(window.get(), { path: "", selected: [], direction: "descending" });
    await act(async () => {
      batch.resolve({
        directory: { kind: "identified", identity: parent },
        entries: [
          { kind: "identified", identity: same.slice() },
          { kind: "identified", identity: Uint8Array.of(0, 255, 3) },
        ],
      });
      await window.restored;
    });
    assert.equal(identify.mock.callCount(), 1);
    assert.deepEqual(identify.mock.calls[0].arguments[1], ["one", "two"]);
    assert.deepEqual(window.get().selected, search ? [] : ["one"]);
  });
}

for (const choose of [false, true]) {
  test(`an unwatched mount shares its refresh for the ${choose ? "new" : "saved"} choice`, { timeout: 5000 }, async t => {
    const home = await mkdtemp(join(dir, "refresh-"));
    const user = join(home, "user");
    await mkdir(user);
    for (const name of ["saved", "new"]) await writeFile(join(user, name), "");
    const db = await openFilesDb(home);
    const parent = Uint8Array.of(1);
    const first = new FilesWindows(db).open(undefined, async () => ({ parent, items: [Uint8Array.of(2)] }));
    first.update({ selected: ["saved"] });
    await new Promise(resolve => setImmediate(resolve));
    first.finish("ended");

    const started = Promise.withResolvers();
    const finish = Promise.withResolvers();
    const read = fs.readdir;
    let reads = 0;
    t.mock.method(native, "watch", () => { throw new Error("no watch"); });
    t.mock.method(fs, "readdir", async (...args) => {
      const entries = await read(...args);
      if (++reads === 2) {
        started.resolve();
        await finish.promise;
      }
      return entries;
    });
    syncBuiltinESMExports();
    let renderer;
    let window;
    host.onMount = active => { window = active; };
    t.after(async () => {
      finish.resolve();
      t.mock.restoreAll();
      syncBuiltinESMExports();
      delete host.onMount;
      await act(() => renderer.unmount());
      host.finish("ended");
    });
    const expected = choose ? "new" : "saved";
    const identify = t.mock.fn(async (_, [name]) => ({
      directory: { kind: "identified", identity: parent },
      entries: [{ kind: "identified", identity: Uint8Array.of(name === "saved" ? 2 : 3) }],
    }));
    await act(async () => {
      renderer = create(null);
      host.render = element => renderer.update(element);
      const session = await startFiles(user, db, first.key, identify);
      await session.open(first.key);
    });
    await started.promise;
    assert.deepEqual(window.get().selected, []);
    await act(async () => {
      if (choose) window.update({ selected: [expected] });
      const query = db.entry("SELECT selection_proof FROM open_windows", [], ["open_windows"]);
      const committed = Promise.withResolvers();
      const stop = db.subscribe(query, () => committed.resolve());
      try {
        finish.resolve();
        await window.restored;
        if (choose) await committed.promise;
        const proof = db.current(query)[0].selection_proof;
        assert.deepEqual(JSON.parse(proof).names, [expected]);
      } finally {
        stop();
      }
    });
    assert.deepEqual(window.get().selected, [expected]);
    assert.deepEqual(identify.mock.calls.map(call => call.arguments[1]), [[expected]]);
    assert.equal(reads, 2);
  });
}

async function windowlessSession(t) {
  const home = await mkdtemp(join(dir, "dialog-"));
  const user = join(home, "user");
  await mkdir(join(user, "Work"), { recursive: true });
  await writeFile(join(user, "note"), "original");
  const db = await openFilesDb(home);
  const windows = new FilesWindows(db);
  let renderer;
  let session;
  host.windowless = true;
  await act(async () => {
    renderer = create(null);
    host.render = element => renderer.update(element);
    session = await startFiles(user, db);
  });
  t.after(async () => {
    delete host.windowless;
    await act(() => renderer.unmount());
    host.finish("ended");
  });
  return { session, windows };
}

async function listed(request) {
  const { promise, resolve } = Promise.withResolvers();
  const ready = () => {
    if (request.get()?.snapshot) resolve(request.get());
  };
  const stop = request.subscribe(ready);
  ready();
  return promise.finally(stop);
}

test("dialog-only requests share Home without claiming the next activation or closing with the browser", async t => {
  const { session, windows } = await windowlessSession(t);
  const lost = new AbortController();
  const kept = new AbortController();
  const open = session.requestDialog({ kind: "open" }, lost.signal);
  const save = session.requestDialog({ kind: "save", name: "first" }, kept.signal);
  const [a, b] = await Promise.all([listed(open), listed(save)]);
  assert.equal(a.snapshot, b.snapshot);
  assert.equal(a.snapshot, session.cache.get(""));
  save.update(b, { path: "Work", name: "Draft.txt" });
  const draft = await listed(save);
  assert.deepEqual(windows.keys(), []);

  await act(async () => {
    host.launch(activate);
    for (let i = 0; !windows.keys().length && i < 100; i++) {
      await new Promise(resolve => setTimeout(resolve, 10));
    }
  });
  assert.equal(windows.keys().length, 1);
  assert.equal(windows.get(windows.keys()[0]).path, "");
  await act(() => host.close());
  assert.deepEqual(windows.keys(), []);
  assert.equal(open.get(), a);
  lost.abort();
  assert.deepEqual(await open.result, { kind: "cancelled" });
  assert.equal(save.get(), draft);
  await save.confirm(draft);
  assert.deepEqual(await save.result, { kind: "confirmed", target: "Work/Draft.txt" });
  assert.deepEqual(windows.keys(), []);
});

test("ending the session fails a pending read and confirmation once and keeps settled results", async t => {
  const { session, windows } = await windowlessSession(t);
  const caller = new AbortController();
  const add = () => session.requestDialog({ kind: "open" }, caller.signal);
  const active = new Set();
  const subscribe = session.cache.subscribe.bind(session.cache);
  t.mock.method(session.cache, "subscribe", (path, notify) => {
    const stop = subscribe(path, notify);
    active.add(stop);
    return () => { assert.ok(active.delete(stop)); stop(); };
  });
  const cancelled = add();
  cancelled.cancel();
  const confirmed = add();
  confirmed.update(await listed(confirmed), { selected: ["note"] });
  await confirmed.confirm(confirmed.get());
  const open = add();
  open.update(await listed(open), { selected: ["note"] });
  const shown = open.get();
  const gate = Promise.withResolvers();
  const prepare = t.mock.method(session.cache, "prepareForOpen", () => gate.promise);
  const pending = open.confirm(shown);
  const save = session.requestDialog({ kind: "save", name: "draft" }, caller.signal);
  assert.equal(prepare.mock.callCount(), 2);
  assert.equal(save.get().snapshot, undefined);
  assert.equal(active.size, 2);
  assert.deepEqual(windows.keys(), []);
  const ended = [];
  open.subscribe(() => {
    ended.push(open.get());
    throw new Error("a failed listener cannot strand the other request");
  });
  save.subscribe(() => ended.push(save.get()));
  host.finish("quit");
  assert.equal(active.size, 0);
  assert.equal(getEventListeners(caller.signal, "abort").length, 0);
  assert.deepEqual(ended, [undefined, undefined]);
  assert.throws(add, /Files session ended/);
  gate.resolve();
  await pending;
  caller.abort();
  host.finish("ended");
  await open.confirm(shown);
  assert.deepEqual(await open.result, { kind: "failed" });
  assert.deepEqual(await save.result, { kind: "failed" });
  assert.deepEqual(await cancelled.result, { kind: "cancelled" });
  assert.deepEqual(await confirmed.result, { kind: "confirmed", target: "note" });
  assert.deepEqual(ended, [undefined, undefined]);
});

test("Close before delivery or before display leaves no view or target", async t => {
  const { session } = await windowlessSession(t);
  const service = fileRequests(session);
  const early = new AbortController();
  early.abort();
  const begin = t.mock.method(session, "requestDialog");
  assert.deepEqual(await service.choose({ id: "job-1", kind: "open" }, early.signal), { kind: "cancelled" });
  assert.equal(begin.mock.callCount(), 0);

  const gate = Promise.withResolvers();
  let starting;
  t.mock.method(session.cache, "prepareForOpen", () => {
    starting = service.active();
    return gate.promise;
  });
  const waiting = new AbortController();
  const pending = service.choose({ id: "job-2", kind: "save", name: "one" }, waiting.signal);
  assert.deepEqual(starting, ["job-2"]);
  assert.deepEqual(service.active(), ["job-2"]);
  waiting.abort();
  assert.equal(service.dialog("job-2"), undefined);
  assert.deepEqual(service.active(), []);
  gate.resolve();
  assert.deepEqual(await pending, { kind: "cancelled" });
  assert.equal(service.dialog("job-2"), undefined);
});

test("two callers keep separate drafts for as long as they are choosing", async t => {
  const { session, windows } = await windowlessSession(t);
  const service = fileRequests(session);
  const first = new AbortController();
  const second = new AbortController();
  const a = service.choose({ id: "job-1", kind: "save", name: "one" }, first.signal);
  const b = service.choose({ id: "job-2", kind: "save", name: "two" }, second.signal);
  const one = service.dialog("job-1");
  const two = service.dialog("job-2");
  one.update(await listed(one), { name: "first draft" });
  two.update(await listed(two), { path: "Work", name: "other draft" });
  const draft = await listed(two);
  assert.equal(one.get().name, "first draft");
  assert.equal(draft.name, "other draft");
  assert.deepEqual(await service.choose({ id: "job-2", kind: "open" }, first.signal), { kind: "failed" });
  for (let i = 0; i < 1000; i++) assert.deepEqual(service.active(), ["job-1", "job-2"]);

  first.abort();
  assert.deepEqual(service.active(), ["job-2"]);
  assert.deepEqual(await a, { kind: "cancelled" });
  assert.equal(two.get(), draft);
  await two.confirm(draft);
  assert.deepEqual(await b, { kind: "confirmed", target: "Work/other draft" });
  assert.deepEqual(service.active(), []);
  assert.deepEqual(windows.keys(), []);
});

test("service loss aborts only its callers, even if the restart reuses a number", async t => {
  const { session } = await windowlessSession(t);
  const service = fileRequests(session);
  const caller = new AbortController();
  const other = new AbortController();
  const lost = service.choose({ id: "old/7", kind: "open" }, caller.signal);
  const open = service.dialog("old/7");
  open.update(await listed(open), { selected: ["note"] });
  const shown = open.get();
  const gate = Promise.withResolvers();
  const prepare = t.mock.method(session.cache, "prepareForOpen", () => gate.promise);
  const pending = open.confirm(shown);
  const preparing = service.choose({ id: "old/8", kind: "save", name: "old" }, other.signal);
  prepare.mock.restore();

  const fresh = new AbortController();
  const current = service.choose({ id: "new/7", kind: "save", name: "new" }, fresh.signal);
  const save = service.dialog("new/7");
  const draft = await listed(save);
  assert.deepEqual(service.active(), ["old/7", "old/8", "new/7"]);
  caller.abort();
  other.abort();
  assert.deepEqual(service.active(), ["new/7"]);
  assert.equal(getEventListeners(caller.signal, "abort").length, 0);
  assert.equal(getEventListeners(other.signal, "abort").length, 0);
  gate.resolve();
  await pending;
  await open.confirm(shown);
  assert.deepEqual(await lost, { kind: "cancelled" });
  assert.deepEqual(await preparing, { kind: "cancelled" });
  assert.equal(save.get(), draft);
  await save.confirm(draft);
  assert.deepEqual(await current, { kind: "confirmed", target: "new" });
  assert.equal(getEventListeners(fresh.signal, "abort").length, 0);
});

test("Close after local confirmation but before reply withholds the target", async t => {
  const { session } = await windowlessSession(t);
  const service = fileRequests(session);
  const caller = new AbortController();
  const pending = service.choose({ id: "job-1", kind: "save", name: "draft" }, caller.signal);
  const request = service.dialog("job-1");
  const shown = await listed(request);
  request.subscribe(() => { if (!request.get()) caller.abort(); });
  await request.confirm(shown);
  assert.equal(caller.signal.aborted, true);
  assert.deepEqual(await pending, { kind: "cancelled" });
  assert.deepEqual(service.active(), []);
});

test("a Files shutdown fails active calls and leaves the service with no late view", async t => {
  const { session } = await windowlessSession(t);
  const service = fileRequests(session);
  const caller = new AbortController();
  const first = service.choose({ id: "job-1", kind: "open" }, caller.signal);
  await listed(service.dialog("job-1"));
  const second = service.choose({ id: "job-2", kind: "save", name: "draft" }, new AbortController().signal);
  host.finish("quit");
  assert.deepEqual(service.active(), []);
  assert.equal(service.dialog("job-2"), undefined);
  assert.deepEqual(await first, { kind: "failed" });
  assert.deepEqual(await second, { kind: "failed" });
  assert.deepEqual(await service.choose({ id: "job-3", kind: "open" }, caller.signal), { kind: "failed" });
  assert.deepEqual(service.active(), []);
});
