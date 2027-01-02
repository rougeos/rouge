import assert from "node:assert/strict";
import { getEventListeners, once } from "node:events";
import native from "node:fs";
import fs, { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { syncBuiltinESMExports } from "node:module";
import { join } from "node:path";
import { after, test } from "node:test";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";
import { serveFileRequests } from "@rouge-kit/apps";
import { identifyEntries } from "@rouge-kit/fs";
import { addonPath } from "@rouge-kit/react/addon";
import { writeRecord } from "@rouge-kit/react/runs-record";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { build } from "esbuild";
import { Children, createElement, useLayoutEffect } from "react";
import { act, create } from "react-test-renderer";
import { provisionData } from "./appData.mjs";
import { chooserWindows, fileRequests, fileRequestServer } from "./chooserInput.mjs";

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
      export { startFiles } from "./src/startFiles.tsx";
      export { useTransferWindow } from "./src/useTransferWindow.ts";
      export { openFilesDb } from "./src/openFilesDb.ts";
      export { FilesWindows } from "./src/windowState.ts";
      export { LiveDb } from "@rouge-kit/live-query";
      export { crashedRun } from "@rouge-kit/react";
      export { host } from "test-host";
    `,
    resolveDir: app,
  },
  outfile: bundle,
  platform: "node",
  format: "esm",
  jsx: "automatic",
  bundle: true,
  external: ["react", "react/*", "bun:*", "@rouge-kit/react/platform"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  plugins: [styleCompilerEsbuild(), {
    name: "files-launch",
    setup(b) {
      b.onResolve({ filter: /^(node:os|@rouge-kit\/apps)$/ }, ({ importer }) =>
        importer.endsWith("/main.tsx") ? { path: "host", namespace: "test" } : undefined);
      b.onResolve({ filter: /^@rouge-kit\/components$/ }, ({ importer }) =>
        importer.endsWith("/windowStorageDialog.tsx") ? { path: "host", namespace: "test" } : undefined);
      b.onResolve({ filter: /^(test-host|@rouge-kit\/react|\.\/(?:files|fileDialogs|transfers)\.tsx)$/ }, ({ path, importer }) =>
        path === "test-host" || /\/(?:startFiles|filesWindow)\.tsx$/.test(importer) ? { path: "host", namespace: "test" } : undefined);
      b.onLoad({ filter: /.*/, namespace: "test" }, () => ({
        resolveDir: app,
        contents: `
          import { createContext, createElement, useContext, useEffect, useLayoutEffect, useRef } from "react";
          import { useFolder } from "./src/useFolder.ts";
          import { useNavigation } from "./src/useNavigation.ts";
          import { FilesWindowContext, useWindowState } from "./src/useWindowState.ts";
          import { FilesWindowDialog } from "./src/filesWindow.tsx";
          import { TrashRequestContext } from "./src/trashRequest.ts";
          export { currentRun, crashedRun, forgetCrashedWindow } from "@rouge-kit/react";
          const Surface = createContext(undefined);
          export const host = {
            windows: new Map(), launchMain: () => import("./src/main.tsx"), setUnfinishedWork: () => true, quit: () => {},
          };
          export const setUnfinishedWork = work => host.setUnfinishedWork(work);
          export const quit = () => host.quit();
          export const serveShowRequests = () => () => {};
          export const serveFileRequests = server => {
            host.chooser = server;
            return () => { delete host.chooser; };
          };
          export const homedir = () => host.home;
          export const onLaunch = fn => { host.launch = fn; return () => {}; };
          export const onClosing = fn => { host.finish = fn; return () => {}; };
          export const FileDialogs = () => null;
          // The session tests below mount their own transfer reader to
          // observe window reasons. transferWindow.test.mjs uses Kit's host.
          export const Transfers = ({ children }) => children;
          export const isWindowlessStart = () => host.windowless ?? false;
          export const render = element => host.render(element);
          export const log = message => host.log?.(message);
          export const useViewSize = () => host.shownSize;
          // The ids as Files raises them: the last one is in front.
          export const bringForward = id => { (host.raised ??= []).push(id); return true; };
          export const Window = ({ id, children, isRestorable = true, initialSize, onShown, onResizeEnd, onClose, isShown = true }) => {
            const surface = useRef({}).current;
            useEffect(() => {
              if (!children || surface.isOnScreen) return;
              surface.isOnScreen = true;
              onShown?.();
            });
            useLayoutEffect(() => {
              if (!isShown) return;
              host.windows.set(id, surface);
              return () => { host.windows.delete(id); };
            }, [id, isShown]);
            useLayoutEffect(() => {
              const close = (reason = "closed") => onClose(reason);
              const controls = { isRestorable, initialSize, resize: onResizeEnd, close };
              Object.assign(surface, controls, { id });
              Object.assign(host, controls, { isShown, window: surface, browserId: id });
            });
            return createElement(Surface.Provider, { value: surface }, children);
          };
          export function Dialog(props) {
            const surface = useContext(Surface);
            useLayoutEffect(() => {
              surface.dialog = props;
              return () => { delete surface.dialog; };
            });
            return null;
          }
          export function Files({ onVisit, onSearch, onNewWindow }) {
            const surface = useContext(Surface);
            const view = useWindowState();
            const navigation = useNavigation(view, onVisit, onSearch);
            const window = useContext(FilesWindowContext);
            const trash = useContext(TrashRequestContext);
            const { snapshot } = useFolder(view.state.path === "/trash" ? "" : view.state.path);
            useLayoutEffect(() => {
              surface.trash = trash;
              if (trash) trash.isShown = view.state.path === "/trash";
              Object.assign(surface, { window, navigation, onNewWindow, snapshot });
              host.onNavigation?.(navigation, onVisit, snapshot);
            });
            useLayoutEffect(() => { host.onMount?.(window, navigation); }, []);
            // The browser draws the window's question.
            return useContext(FilesWindowDialog) ?? null;
          }
        `,
      }));
    },
  }],
});
const { host, startFiles, openFilesDb, FilesWindows, useTransferWindow, LiveDb, crashedRun } =
  await import(pathToFileURL(bundle).href);
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

// The test's reader or competing writer joins an already open database. Only a
// Files start needs the native module to check a log left by an earlier start.
const openPeer = db => LiveDb.open(db.raw.get("PRAGMA database_list").file);

const frames = root => Children.toArray(root?.props.children);
const browsers = root => frames(root).filter(frame => frame.props.children);

// A launch can wait for the subscription that act flushes after the draw.
function nextDraw(count = 1, accept = () => true) {
  const ready = Promise.withResolvers();
  const render = host.render;
  host.render = element => {
    render(element);
    if (browsers(element).length === count && accept(element)) {
      host.render = render;
      ready.resolve();
    }
  };
  return ready.promise;
}

async function newWindow(from) {
  const before = host.windows.size;
  await act(() => from.onNewWindow());
  assert.equal(host.windows.size, before + 1);
  return [...host.windows.values()].at(-1);
}

const activate = { kind: "activate" };
const identified = value => ({ kind: "identified", identity: Uint8Array.of(value) });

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
    const user = join(home, "files");
    await mkdir(join(user, "Work"), { recursive: true });
    await provisionData(home);
    const db = await openFilesDb();
    const windows = new FilesWindows(db);
    const key = name.startsWith("restore") ? windows.create("Work") : undefined;
    let renderer;
    let ended = false;
    await act(async () => {
      renderer = create(null);
      host.render = element => renderer.update(element);
      await startFiles(user, db, key);
    });
    // The first launch shows the window, which a close needs.
    for (const event of launches) {
      await act(async () => {
        if (event === "close") host.close();
        else if (event === "ended" || event === "quit") {
          host.finish(event);
          ended = true;
        } else if (event === activate) host.launch(event);
        else host.launch({ kind: "open", paths: [event === "outside" ? home : join(user, event)] });
      });
    }
    if (!ended && expected !== undefined) {
      await act(async () => {
        for (let i = 0; !windows.keys().length && i < 100; i++) {
          await new Promise(resolve => setTimeout(resolve, 10));
        }
      });
    }
    await act(() => renderer.unmount());
    if (!ended) host.finish("ended");
    const reopened = await openFilesDb();
    try {
      const saved = new FilesWindows(reopened);
      assert.deepEqual(saved.keys().map(id => saved.get(id).path), expected === undefined ? [] : [expected]);
      if (key && ended) assert.deepEqual(saved.keys(), [key]);
    } finally {
      reopened.raw.close();
    }
  });
}

async function sizeSession(t, { restore = false, windowless = false, retired = false } = {}) {
  const home = await mkdtemp(join(dir, "size-"));
  const user = join(home, "files");
  await mkdir(join(user, "Work"), { recursive: true });
  await provisionData(home);
  const db = await openFilesDb();
  const windows = new FilesWindows(db);
  const key = windows.create();
  const saved = { width: 2700.5, height: 1520.25 };
  windows.resize(key, saved);
  if (retired) windows.retire(key);
  let renderer;
  let session;
  host.windowless = windowless;
  delete host.browserId;
  delete host.initialSize;
  delete host.resize;
  t.after(async () => {
    delete host.windowless;
    await act(() => renderer.unmount());
    host.finish("quit");
  });
  await act(async () => {
    renderer = create(null);
    host.render = element => renderer.update(element);
    session = await startFiles(user, db, restore ? key : undefined);
  });
  const shown = Promise.withResolvers();
  // A visit on the screen, or the window taken down. Not the empty window of a first launch.
  host.render = element => {
    renderer.update(element);
    if (!element || browsers(element).length) shown.resolve();
  };
  return { db, windows, key, saved, session, user, shown: shown.promise };
}

// Keep a first frame under test until its size, placement or close has
// been delivered. A fast local folder must not win that race by accident.
function holdRead(t, session, method) {
  const gate = Promise.withResolvers();
  const read = session.cache[method].bind(session.cache);
  const pending = t.mock.method(session.cache, method, async (...args) => {
    const result = await read(...args);
    await gate.promise;
    return result;
  }, { times: 1 });
  t.after(gate.resolve);
  return () => {
    gate.resolve();
    return pending.mock.calls[0].result;
  };
}

test("a visible restore has its size from the first frame and keeps a resize while its folder loads", async t => {
  const { db, windows, key, saved, session, shown } = await sizeSession(t, { restore: true });
  const other = windows.create();
  const release = holdRead(t, session, "prepareForOpen");
  // No window before the first launch, which says which one it is.
  assert.equal(host.browserId, undefined);
  await act(async () => { host.launch(activate); });
  assert.equal(host.browserId, key);
  // Kit alone fits this preference to the display.
  assert.deepEqual(host.initialSize, saved);
  const released = { width: 874.75, height: 516.5 };
  await act(async () => {
    host.resize(released);
    assert.deepEqual(windows.size(key), released);
    release();
    await shown;
  });
  assert.deepEqual(host.initialSize, released);
  assert.equal(host.browserId, key);
  assert.equal(windows.size(other), undefined);
  db.raw.exec(`CREATE TRIGGER fail_size BEFORE UPDATE OF window_width ON open_windows
    BEGIN SELECT RAISE(ABORT, 'no room'); END;`);
  assert.doesNotThrow(() => host.resize(saved));
  assert.deepEqual(windows.size(key), released);
  db.raw.exec("DROP TRIGGER fail_size");

  const staleResize = host.resize;
  const staleClose = host.close;
  await act(() => host.close());
  assert.deepEqual(windows.keys(), [other]);
  await act(() => session.open());
  const fresh = windows.keys().at(-1);
  assert.notEqual(fresh, other);
  assert.notEqual(fresh, key);
  assert.equal(host.browserId, key); // The other row has no mounted browser.
  assert.equal(windows.placement(other), other);
  assert.equal(host.initialSize, undefined);
  staleResize(saved);
  staleClose();
  assert.deepEqual(windows.keys(), [other, fresh]);
  assert.equal(windows.size(fresh), undefined);
  host.resize(released);
  assert.deepEqual(windows.size(fresh), released);
});

test("a fresh launch keeps a resize before its first folder without borrowing another window's size", async t => {
  const { windows, key, saved, session, shown } = await sizeSession(t);
  const release = holdRead(t, session, "prepareForOpen");
  await act(async () => { host.launch(activate); });
  const first = host.browserId;
  assert.ok(first && first !== key);
  assert.equal(host.initialSize, undefined);
  const released = { width: 916, height: 670 };
  host.resize(released);
  assert.deepEqual(windows.keys(), [key]);
  await act(async () => { release(); await shown; });
  assert.equal(host.browserId, first);
  assert.deepEqual(windows.keys(), [key, first]);
  assert.deepEqual(windows.size(key), saved);
  assert.deepEqual(windows.size(first), released);
});

test("a windowless restore gives the first visible window its saved size", async t => {
  const { windows, key, saved, shown } = await sizeSession(t, { restore: true, windowless: true });
  assert.equal(host.browserId, undefined);
  assert.equal(host.resize, undefined);
  await act(async () => { host.launch(activate); await shown; });
  assert.equal(host.browserId, key);
  assert.deepEqual(host.initialSize, saved);
  assert.deepEqual(windows.keys(), [key]);
});

for (const windowless of [false, true]) {
  test(`an external folder instead of activation creates an independent size, windowless ${windowless}`, async t => {
    const { windows, key, saved, user, shown } = await sizeSession(t, { restore: true, windowless });
    const early = { width: 823, height: 520 };
    let answer;
    await act(async () => { answer = host.launch({ kind: "open", paths: [join(user, "Work")] }); });
    const first = host.window;
    const resize = host.resize;
    const close = host.close;
    await act(async () => {
      if (!windowless) resize(early);
      await shown;
    });
    const fresh = windows.keys()[1];
    assert.notEqual(fresh, key);
    assert.equal(await answer, fresh);
    assert.equal(host.browserId, fresh);
    assert.equal(windows.get(fresh).path, "Work");
    if (!windowless) {
      assert.notEqual(host.window, first);
      resize(saved);
      close();
      assert.deepEqual(windows.keys(), [key, fresh]);
    }
    assert.equal(host.initialSize, undefined);
    assert.equal(windows.size(fresh), undefined);
    const released = { width: 1040, height: 800 };
    host.resize(released);
    assert.deepEqual(windows.size(fresh), released);
    assert.deepEqual(windows.size(key), windowless ? saved : early);
  });
}

for (const retired of [false, true]) {
  test("the cold Open answer names the visible window through refusal and restart, last closed " + retired,
    { timeout: 5000 }, async t => {
      const { windows, key, user, session, shown } = await sizeSession(t, { retired });
      const release = holdRead(t, session, "prepareRequest");
      const open = name => host.launch({ kind: "open", paths: [join(user, name)] });
      let answer;
      await act(() => { answer = open("Work"); });
      const initial = host.window;
      const first = host.browserId;
      assert.ok(first);
      assert.equal(first === key, retired);
      assert.equal(host.initialSize, undefined);
      assert.deepEqual(windows.keys(), retired ? [] : [key]);
      const released = { width: 905, height: 592 };
      host.resize(released);
      await act(async () => { release(); await shown; });
      const fresh = windows.keys().find(id => id !== key);
      assert.ok(fresh);
      assert.equal(first, retired ? key : fresh);
      assert.equal(await answer, first);
      assert.equal(host.browserId, first);
      assert.equal(host.window, initial);
      assert.equal(await open("Work"), first);
      assert.equal(await open("missing"), false);
      assert.equal(windows.get(fresh).path, "Work");
      assert.deepEqual(windows.size(fresh), released);

      await act(() => host.render(null));
      host.finish("ended");
      const db = await openFilesDb();
      await act(() => startFiles(user, db));
      const ready = nextDraw();
      let restoredAnswer;
      await act(() => { restoredAnswer = host.launch({ kind: "restore", windows: [first] }); });
      assert.equal(host.browserId, first);
      assert.deepEqual(host.initialSize, released);
      const restored = host.window;
      await act(() => ready);
      assert.equal(await restoredAnswer, first);
      const restarted = new FilesWindows(db);
      assert.equal(restarted.get(fresh).path, "Work");
      assert.equal(host.browserId, first);
      assert.equal(host.window, restored);
      assert.equal(await open("Work"), first);
      assert.deepEqual(restarted.keys(), retired ? [fresh] : [key, fresh]);
    });
}

// The desktop offers placements in front-to-back order. Include only the
// matching rows, all in the first render, even when the reads finish apart.
for (const windowless of [false, true]) {
  for (const workFirst of [false, true]) {
    test(`restore follows placement order, Work first ${workFirst}, windowless ${windowless}`, { timeout: 5000 }, async t => {
      const { windows, db, key, saved, session, user } = await sizeSession(t, { windowless });
      // An older Home row has only its original key.
      db.raw.exec("UPDATE open_windows SET placement_id = NULL");
      const closed = windows.open();
      closed.finish("closed");
      const work = windows.create("Work");
      const other = windows.create();
      const size = { width: 825, height: 565 };
      windows.resize(work, size);
      assert.notEqual(work, closed.id);
      assert.equal(windows.placement(work), closed.id);
      const front = workFirst ? closed.id : key;
      const behind = workFirst ? key : closed.id;
      const release = holdRead(t, session, "prepareForOpen");
      const render = t.mock.method(host, "render");
      const ready = nextDraw(2);
      let answer, next;
      await act(() => {
        // The new key alone is not a desktop ID. Repeats cannot create another window.
        answer = host.launch({ kind: "restore", windows: ["gone", work, front, front, behind] });
        host.launch(activate);
        next = host.launch({ kind: "open", paths: [workFirst ? join(user, "Work") : user] });
      });
      assert.deepEqual(frames(render.mock.calls[0]?.arguments[0]).map(({ props }) => [props.id, props.initialSize]),
        [[front, workFirst ? size : saved], [behind, workFirst ? saved : size]]);
      const first = host.windows.get(front);
      const second = host.windows.get(behind);
      first.resize({ width: 800, height: 520 });
      assert.deepEqual(windows.size(workFirst ? work : key), { width: 800, height: 520 });
      await act(async () => { release(); await ready; });
      assert.equal(await answer, front);
      assert.equal(await next, front);
      assert.deepEqual([...host.windows.keys()], [front, behind]);
      assert.equal(host.windows.get(front), first);
      assert.equal(host.windows.get(behind), second);
      assert.equal(first.window.key, workFirst ? work : key);
      assert.equal(second.window.key, workFirst ? key : work);
      assert.deepEqual(windows.size(workFirst ? key : work), workFirst ? saved : size);
      assert.throws(() => closed.update({ path: "Work" }), /no longer open/);
      assert.equal(host.launch({ kind: "restore", windows: [behind] }), undefined);
      assert.deepEqual(windows.keys(), [key, work, other]);
      assert.equal(windows.get(work).path, "Work");
      assert.equal(windows.get(key).path, "");
    });
  }

  test(`an empty or unknown restore leaves Files available for another launch, windowless ${windowless}`, async t => {
    const { windows, key, user } = await sizeSession(t, { windowless });
    delete host.isShown;
    await act(() => { host.launch({ kind: "restore", windows: [] }); });
    assert.equal(host.isShown, windowless ? undefined : false);
    await act(() => { host.launch({ kind: "restore", windows: ["gone"] }); });
    assert.equal(host.browserId, undefined);
    assert.deepEqual(windows.keys(), [key]);
    await act(async () => {
      assert.equal(await host.launch({ kind: "open", paths: [join(user, "missing")] }), false);
    });
    assert.deepEqual(windows.keys(), [key]);
    const ready = Promise.withResolvers();
    const render = host.render;
    host.render = element => { render(element); ready.resolve(); };
    await act(async () => { host.launch(activate); await ready.promise; });
    assert.equal(windows.keys().length, 2);
    assert.equal(windows.get(windows.keys()[1]).path, "");
    assert.notEqual(host.browserId, key);
  });
}

test("closing a slow restore leaves its already usable neighbor open", { timeout: 5000 }, async t => {
  const { windows, key, session, shown } = await sizeSession(t);
  const work = windows.create("Work");
  const release = holdRead(t, session, "prepareForOpen");
  let answer;
  await act(async () => {
    answer = host.launch({ kind: "restore", windows: [key, work] });
    await shown;
  });
  const first = host.windows.get(key);
  const second = host.windows.get(work);
  assert.equal(first.window, undefined);
  assert.equal(second.window.get().path, "Work");
  await act(() => second.navigation.go(""));
  await act(() => first.close());
  assert.equal(await answer, work);
  await act(release);
  assert.deepEqual([...host.windows.keys()], [work]);
  assert.deepEqual(windows.keys(), [work]);
  assert.equal(second.window.get().path, "");
});

// The test process has no app unit. Supply its identity as Kit's runs tests
// do, then use the real record reader and single-window operation.
async function crashSession(t) {
  const folder = await mkdtemp(join(dir, "runs-"));
  const before = globalThis.__kitRun;
  globalThis.__kitRun = { is: { folder, run: "current", written: "[]", isClosing: false } };
  t.after(() => { globalThis.__kitRun = before; });
  const state = await sizeSession(t, { retired: true });
  const prior = new FilesWindows(state.db, "prior");
  const work = prior.create("Work");
  const home = prior.create();
  const id = prior.placement(work);
  assert.equal(id, state.key);
  assert.notEqual(id, work);
  assert.ok(writeRecord(folder, "crash.json", "prior", [id, home]));
  return { ...state, folder, work, home, id, restore: { kind: "restore", windows: [id] } };
}

test("a restored browser changes owner before its first frame and leaves the crash record alone", async t => {
  const { windows, work, home, id, restore, session, shown, folder } = await crashSession(t);
  // Any attempted rewrite would drop the entire offer, including Home.
  await mkdir(join(folder, "crash.json.new"));
  const release = holdRead(t, session, "prepareForOpen");
  const draw = host.render;
  const render = t.mock.method(host, "render", root => {
    if (frames(root).length) {
      assert.deepEqual(windows.restoreKeys([id]), [{ id, key: work, run: "current" }]);
    }
    draw(root);
  });
  let answer;
  await act(() => { answer = host.launch(restore); });
  assert.equal(render.mock.callCount(), 1);
  assert.equal(host.windows.get(id).window, undefined);
  const crash = crashedRun();
  assert.deepEqual(crash, { run: "prior", windows: [id, home] });
  assert.deepEqual(windows.restoreKeys(crash.windows).filter(row => row.run === crash.run),
    [{ id: home, key: home, run: "prior" }]);
  await act(async () => { release(); await shown; });
  assert.equal(await answer, id);
  assert.equal(host.windows.get(id).window.get().path, "Work");
  render.mock.restore();
  await act(() => host.close());
  await act(() => session.open());
  const fresh = host.windows.get(id).window;
  assert.notEqual(fresh.key, work);
  assert.equal(fresh.get().path, "");
  assert.deepEqual(windows.restoreKeys([id]), [{ id, key: fresh.key, run: "current" }]);
  assert.deepEqual(crashedRun(), crash);
});

for (const isLoading of [false, true]) {
  test("refused ownership and Close writes leave only Home in the crash, loading " + isLoading, async t => {
    const { db, windows, work, home, id, restore, session, shown } = await crashSession(t);
    const release = holdRead(t, session, "prepareForOpen");
    const draw = host.render;
    host.render = root => {
      if (frames(root).length) {
        assert.deepEqual(crashedRun(), { run: "prior", windows: [home] });
      }
      draw(root);
    };
    db.raw.exec("PRAGMA query_only = 1");
    let answer;
    await act(() => { answer = host.launch(restore); });
    assert.ok(host.windows.has(id));
    if (!isLoading) {
      await act(async () => { release(); await shown; });
      assert.equal(await answer, id);
    }
    await act(() => host.close());
    if (isLoading) { await act(release); }
    assert.equal(await answer, isLoading ? false : id);
    db.raw.exec("PRAGMA query_only = 0");
    assert.equal(host.launch(restore), undefined);
    assert.equal(host.windows.size, 0);
    assert.deepEqual(windows.restoreKeys([id]), [{ id, key: work, run: "prior" }]);
    assert.equal(windows.get(work).path, "Work");
    assert.deepEqual(crashedRun(), { run: "prior", windows: [home] });
    assert.deepEqual(windows.restoreKeys(crashedRun().windows), [{ id: home, key: home, run: "prior" }]);
  });
}

for (const outcome of ["newer", "unreadable", "missing", "legacy", "closed", "unsupported"]) {
  test("a refused owner write needs the exact crash before showing a window, " + outcome, async t => {
    const { db, windows, work, home, id, restore, session, folder } = await crashSession(t);
    if (outcome === "legacy") {
      db.raw.exec("UPDATE open_windows SET run_id = NULL WHERE path = 'Work'");
    }
    if (outcome === "closed") { writeRecord(folder, "crash.json", "prior", [home]); }
    if (outcome === "missing") { writeRecord(folder, "crash.json", "prior", []); }
    if (outcome === "unsupported") { db.raw.exec("PRAGMA user_version = 9"); }
    db.raw.exec(`CREATE TEMP TRIGGER refuse_owner BEFORE UPDATE OF run_id ON open_windows
      BEGIN SELECT RAISE(ABORT, 'refused'); END`);
    const run = db.run.bind(db);
    t.mock.method(db, "run", (...args) => {
      if (outcome === "newer") { writeRecord(folder, "crash.json", "next", [id, home]); }
      if (outcome === "unreadable") {
        native.writeFileSync(join(folder, "crash.json"), "{");
      }
      return run(...args);
    });
    const before = db.raw.all("SELECT * FROM open_windows");
    const prepare = t.mock.method(session.cache, "prepareForOpen");
    let answer;
    await act(() => { answer = host.launch(restore); });
    assert.equal(host.windows.size, 0);
    assert.equal(host.isShown, false);
    assert.equal(prepare.mock.callCount(), 0);
    assert.equal(await answer, false);
    assert.deepEqual(db.raw.all("SELECT * FROM open_windows"), before);
    assert.deepEqual(windows.keys(), [work, home]);
    if (outcome === "unreadable") {
      assert.equal(native.readFileSync(join(folder, "crash.json"), "utf8"), "{");
    } else if (outcome === "missing") {
      assert.equal(crashedRun(), undefined);
    } else {
      assert.deepEqual(crashedRun(), {
        run: outcome === "newer" ? "next" : "prior", windows: outcome === "closed" ? [home] : [id, home],
      });
    }
  });
}

test("a desktop restore without a run can only use an unowned legacy row", async t => {
  const { db, windows, key, shown } = await sizeSession(t);
  const work = new FilesWindows(db, "prior").create("Work");
  let answer;
  await act(async () => {
    answer = host.launch({ kind: "restore", windows: [work, key] });
    await shown;
  });
  assert.equal(await answer, key);
  assert.deepEqual([...host.windows.keys()], [key]);
  assert.deepEqual(windows.restoreKeys([work, key]), [
    { key: work, id: work, run: "prior" }, { key, id: key, run: null },
  ]);
});

test("the owner can change while a restored folder is loading", async t => {
  const { db, windows, work, id, restore, session } = await crashSession(t);
  const release = holdRead(t, session, "prepareForOpen");
  let answer;
  await act(() => { answer = host.launch(restore); });
  assert.ok(host.windows.has(id));
  db.raw.exec("UPDATE open_windows SET run_id = 'next' WHERE path = 'Work'");
  await act(release);
  assert.equal(await answer, false);
  assert.equal(host.windows.size, 0);
  assert.deepEqual(windows.restoreKeys([id]), [{ id, key: work, run: "next" }]);
});

test("a refused deletion can still record Close for the next process", async t => {
  const { db, windows, work, home, id, restore, shown, session } = await crashSession(t);
  await act(async () => { host.launch(restore); await shown; });
  db.raw.exec("CREATE TEMP TRIGGER refuse_close BEFORE DELETE ON open_windows BEGIN SELECT RAISE(ABORT, 'refused'); END");
  await act(() => host.close());
  assert.deepEqual(windows.keys(), [work, home]);
  const peer = await openPeer(db);
  t.after(() => peer.raw.close());
  const next = new FilesWindows(peer, "next");
  assert.deepEqual(next.restoreKeys([id, home]), [{ id: home, key: home, run: "prior" }]);
  assert.throws(() => next.open(work), /Unknown Files window/);
  await act(() => session.open(work));
  assert.equal(host.windows.size, 0);
  assert.equal(next.get(work).path, "Work");
});

for (const isLoading of [false, true]) {
  test("a late Close cannot delete a row taken by another run, loading " + isLoading, async t => {
    const { db, windows, work, id, restore, shown, session } = await crashSession(t);
    const release = holdRead(t, session, "prepareForOpen");
    await act(() => { host.launch(restore); });
    if (!isLoading) { await act(async () => { release(); await shown; }); }
    const peer = await openPeer(db);
    t.after(() => peer.raw.close());
    const next = new FilesWindows(peer, "next");
    const [saved] = next.restoreKeys([id]);
    const transaction = db.transaction.bind(db);
    t.mock.method(db, "transaction", change => {
      // The handover completes just before Close gets the writer lock.
      assert.equal(next.claim(saved).run, "next");
      return transaction(change);
    }, { times: 1 });
    await act(() => host.close());
    if (isLoading) { await act(release); }
    assert.equal(host.windows.size, 0);
    assert.deepEqual(windows.restoreKeys([id]), [{ id, key: work, run: "next" }]);
  });
}

test("a saved-key shortcut cannot open a row marked closed by another process", async t => {
  const { db, windows, work, id, session } = await crashSession(t);
  const [saved] = windows.restoreKeys([id]);
  windows.rememberClose(saved);
  const refresh = t.mock.method(session.cache, "prepareForOpen");
  await act(() => session.open(work));
  assert.equal(refresh.mock.callCount(), 0);
  assert.equal(host.windows.size, 0);
  assert.equal(db.get("SELECT run_id FROM open_windows WHERE window_key = ?", [work]).run_id, "prior");
});

test("a deferred desktop request cannot take a key now owned by another run", async t => {
  const { windows, db, work, id, restore, user, session } = await crashSession(t);
  const release = holdRead(t, session, "prepareRequest");
  let open, answer;
  await act(() => {
    open = host.launch({ kind: "open", paths: [join(user, "missing")] });
    answer = host.launch(restore);
  });
  db.raw.exec("UPDATE open_windows SET run_id = 'next' WHERE path = 'Work'");
  await act(async () => { release(); await open; });
  assert.equal(await answer, false);
  assert.equal(host.windows.size, 0);
  assert.deepEqual(windows.restoreKeys([id]), [{ id, key: work, run: "next" }]);
});

// An offer from another desktop request can arrive before Open has answered.
for (const first of ["Work", "missing"]) {
  test("late restore while opening " + first, { timeout: 5000 }, async t => {
    const { windows, key, user, session, shown } = await sizeSession(t, { windowless: true, retired: true });
    await mkdir(join(user, "Saved"));
    const saved = windows.create("Saved");
    const home = windows.create();
    assert.notEqual(saved, key);
    assert.equal(windows.placement(saved), key);
    const release = holdRead(t, session, "prepareRequest");
    const open = host.launch({ kind: "open", paths: [join(user, first)] });
    const ready = nextDraw(first === "Work" ? 3 : 2);
    const offer = { kind: "restore", windows: ["gone", key, key] };
    const restore = host.launch(offer);
    assert.equal(host.launch(offer), undefined);
    const later = host.launch({ kind: "restore", windows: [key, home] });
    assert.notEqual(later, undefined);
    assert.equal(host.browserId, undefined);
    await act(async () => {
      release();
      await (first === "Work" ? shown : Promise.race([shown, restore]));
    });
    const replies = Promise.all([restore, later]);
    await act(() => Promise.race([ready, replies]));
    assert.deepEqual(await replies, [key, home]);
    assert.equal(host.windows.get(key).window.key, saved);
    assert.equal(host.windows.get(home).window.get().path, "");
    if (first === "missing") {
      assert.equal(await open, false);
      assert.equal(host.windows.size, 2);
      assert.deepEqual(windows.keys(), [saved, home]);
    } else {
      const fresh = windows.keys()[2];
      assert.ok(fresh);
      assert.equal(await open, fresh);
      assert.deepEqual(windows.keys(), [saved, home, fresh]);
      assert.equal(host.windows.size, 3);
      assert.equal(host.windows.keys().next().value, fresh);
      assert.equal(host.windows.get(fresh).window.get().path, "Work");
      assert.equal(windows.get(fresh).path, "Work");
    }
    assert.equal(windows.get(saved).path, "Saved");
  });
}

for (const stop of ["close", "quit", "reuse"]) {
  test("late restore cannot claim a retired window on " + stop, { timeout: 5000 }, async t => {
    const { db: original, windows, key, user, session } = await sizeSession(t);
    const release = holdRead(t, session, "prepareRequest");
    let open, restore;
    await act(() => {
      open = host.launch({ kind: "open", paths: [join(user, "missing")] });
      restore = host.launch({ kind: "restore", windows: [key] });
    });
    assert.notEqual(host.browserId, key);
    let remaining = key;
    if (stop === "reuse") {
      windows.retire(key);
      remaining = windows.create("Work");
      assert.equal(windows.placement(remaining), key);
    }
    await act(async () => {
      if (stop === "close") host.close();
      if (stop === "quit") host.finish("quit");
      release();
      assert.deepEqual(await Promise.all([open, restore]), [false, false]);
    });
    const db = stop === "quit" ? await openFilesDb() : await openPeer(original);
    try {
      assert.deepEqual(new FilesWindows(db).keys(), [remaining]);
    } finally {
      db.raw.close();
    }
  });
}

test("a provisional Close during a late restore leaves the offered visit intact", { timeout: 5000 }, async t => {
  const { windows, key, user, session } = await sizeSession(t);
  const reading = Promise.withResolvers();
  const release = Promise.withResolvers();
  t.after(release.resolve);
  const read = session.cache.prepareForOpen.bind(session.cache);
  t.mock.method(session.cache, "prepareForOpen", async path => {
    await read(path);
    if (path === "") {
      reading.resolve();
      await release.promise;
    }
  });
  let open, restore;
  await act(() => {
    open = host.launch({ kind: "open", paths: [join(user, "missing")] });
    restore = host.launch({ kind: "restore", windows: [key] });
  });
  assert.equal(await open, false);
  await reading.promise;
  assert.notEqual(host.browserId, key);
  await act(() => host.close());
  release.resolve();
  assert.equal(await restore, false);
  assert.deepEqual(windows.keys(), [key]);
});

test("a busy Open waits for Retry, keeps the requested folder and takes the last place", { timeout: 5000 }, async t => {
  const { db, windows, key, user, shown } = await sizeSession(t, { retired: true });
  const peer = await openPeer(db);
  t.after(() => peer.raw.close());
  db.raw.exec("PRAGMA busy_timeout = 0");
  peer.raw.exec("BEGIN IMMEDIATE");
  let answer;
  await act(async () => {
    answer = host.launch({ kind: "open", paths: [join(user, "Work")] });
    await shown;
  });
  const question = host.window;
  assert.equal(question.isRestorable, false);
  assert.notEqual(question.id, key);
  assert.match(String(question.dialog.description), /busy.+Work/);
  assert.deepEqual(windows.keys(), []);
  peer.raw.exec("ROLLBACK");
  const ready = nextDraw(1, root => frames(root)[0].props.id === key);
  await act(async () => { question.dialog.onConfirm(); await ready; });
  assert.equal(await answer, key);
  assert.equal(host.window.isRestorable, true);
  assert.equal(host.window.window.get().path, "Work");
  assert.deepEqual(windows.keys(), [host.window.window.key]);
  assert.equal(host.window.dialog, undefined);
});

test("a full Open can retry, then browse privately while a later Open saves normally", { timeout: 5000 }, async t => {
  const { db, windows, key, user, shown } = await sizeSession(t, { retired: true });
  // Give only the new row a space cost. Let SQLite itself refuse the write.
  db.raw.exec(`CREATE TABLE extra (data BLOB);
    CREATE TRIGGER full AFTER INSERT ON open_windows BEGIN INSERT INTO extra VALUES (zeroblob(131072)); END;
    PRAGMA max_page_count = ${db.raw.get("PRAGMA page_count").page_count};`);
  let answer;
  await act(async () => {
    answer = host.launch({ kind: "open", paths: [join(user, "Work")] });
    await shown;
  });
  const first = host.window.dialog;
  assert.match(String(first.description), /no space.+Work/);
  const retry = nextDraw(1, root => frames(root)[0].props.children.props.retry === "failed");
  await act(async () => { first.onConfirm(); await retry; });
  assert.match(String(host.window.dialog.title), /Still/);
  const ready = nextDraw();
  await act(async () => { host.window.dialog.alternate.onPress(); await ready; });
  const temporary = host.window;
  assert.equal(await answer, temporary.id);
  assert.equal(temporary.isRestorable, false);
  assert.notEqual(temporary.id, key);
  assert.equal(temporary.window.get().path, "Work");
  assert.equal(temporary.dialog, undefined);
  await act(() => {
    temporary.window.activate();
    temporary.window.sidebar.resize(244);
    temporary.window.view.set("icons");
    temporary.resize({ width: 800, height: 500 });
    temporary.navigation.go("");
    first.onConfirm();
  });
  assert.deepEqual(windows.keys(), []);
  assert.equal(windows.nextPlacement(), key);
  db.raw.exec("DROP TRIGGER full");
  const saved = nextDraw(2);
  await act(async () => {
    answer = host.launch({ kind: "open", paths: [join(user, "Work")] });
    await saved;
  });
  const durable = host.windows.get(await answer);
  assert.equal(durable.isRestorable, true);
  assert.equal(durable.window.get().path, "Work");
  assert.equal(durable.window.view.get(), "list");
  assert.equal(durable.window.sidebar.get().width, 200);
  assert.equal(durable.initialSize, undefined);
  assert.equal(temporary.window.get().path, "");
  await act(() => temporary.close());
  assert.equal(temporary.window.isOpen, false);
  assert.deepEqual(windows.keys(), [durable.window.key]);
  assert.equal(windows.nextPlacement(), key);
});

test("a canceled temporary open closes even a late memory connection", { timeout: 5000 }, async t => {
  const { db, windows, key, user, shown } = await sizeSession(t);
  const peer = await openPeer(db);
  t.after(() => peer.raw.close());
  db.raw.exec("PRAGMA busy_timeout = 0");
  peer.raw.exec("BEGIN IMMEDIATE");
  let answer;
  await act(async () => {
    answer = host.launch({ kind: "open", paths: [user] });
    await shown;
  });
  const opened = Promise.withResolvers();
  const give = Promise.withResolvers();
  const open = LiveDb.open;
  t.mock.method(LiveDb, "open", async path => {
    assert.equal(path, ":memory:");
    const memory = await open(path);
    opened.resolve(memory);
    await give.promise;
    return memory;
  });
  await act(async () => { host.window.dialog.alternate.onPress(); await opened.promise; });
  await act(async () => { host.window.dialog.onCancel(); give.resolve(); await answer; });
  assert.equal(await answer, false);
  const memory = await opened.promise;
  assert.throws(() => memory.raw.get("SELECT 1"));
  assert.deepEqual(windows.keys(), [key]);
  assert.equal(host.windows.size, 0);
});

test("a database upgrade while a temporary window opens keeps the newer store intact", { timeout: 5000 }, async t => {
  const { db, windows, key, user, shown } = await sizeSession(t);
  const peer = await openPeer(db);
  t.after(() => peer.raw.close());
  db.raw.exec("PRAGMA busy_timeout = 0");
  peer.raw.exec("BEGIN IMMEDIATE");
  let answer;
  await act(async () => {
    answer = host.launch({ kind: "open", paths: [user] });
    await shown;
  });
  const open = LiveDb.open;
  let memory;
  t.mock.method(LiveDb, "open", async path => {
    assert.equal(path, ":memory:");
    memory = await open(path);
    peer.raw.exec("PRAGMA user_version = 9; COMMIT");
    return memory;
  });
  await act(async () => {
    host.window.dialog.alternate.onPress();
    assert.equal(await answer, false);
  });
  assert.equal(host.windows.size, 0);
  assert.equal(peer.raw.get("PRAGMA user_version").user_version, 9);
  assert.deepEqual(windows.keys(), [key]);
  assert.ok(memory);
  assert.throws(() => memory.raw.get("SELECT 1"));
});

test("each temporary browser closes its own connection and lets Restore through", { timeout: 5000 }, async t => {
  const { db, windows, key, user, shown } = await sizeSession(t);
  const peer = await openPeer(db);
  t.after(() => peer.raw.close());
  const opened = t.mock.method(LiveDb, "open");
  db.raw.exec("PRAGMA busy_timeout = 0");
  peer.raw.exec("BEGIN IMMEDIATE");
  let first, restore;
  await act(async () => {
    first = host.launch({ kind: "open", paths: [join(user, "Work")] });
    await shown;
    restore = host.launch({ kind: "restore", windows: [key] });
  });
  const ready = nextDraw(1, root => frames(root)[0].props.shownSize);
  await act(async () => { host.window.dialog.alternate.onPress(); await ready; });
  const browser = host.windows.get(await first);
  if (!host.windows.has(key)) await act(() => nextDraw(2));
  assert.equal(await restore, key);
  assert.equal(host.windows.get(key).window.get().path, "");
  const question = nextDraw(3);
  let second;
  await act(async () => {
    second = host.launch({ kind: "open", paths: [user], isInNewWindow: true });
    await question;
  });
  const both = nextDraw(3);
  await act(async () => { host.window.dialog.alternate.onPress(); await both; });
  const neighbor = host.windows.get(await second);
  assert.equal(neighbor.isRestorable, false);
  assert.notEqual(neighbor.id, browser.id);
  const stores = await Promise.all(opened.mock.calls.map(({ arguments: args, result }) => {
    assert.deepEqual(args, [":memory:"]);
    return result;
  }));
  assert.equal(stores.length, 2);
  assert.equal(stores[0].raw.get("SELECT path FROM open_windows").path, "Work");
  assert.equal(stores[1].raw.get("SELECT path FROM open_windows").path, "");
  assert.deepEqual(windows.keys(), [key]);
  await act(() => browser.close());
  assert.throws(() => stores[0].raw.get("SELECT 1"));
  assert.equal(neighbor.window.get().path, "");
  await act(() => host.finish("ended"));
  assert.throws(() => stores[1].raw.get("SELECT 1"));
});

for (const choice of ["cancel", "unavailable", "end"]) {
  test("a refused window preserves its queued Restore on " + choice, { timeout: 5000 }, async t => {
    const { db, windows, key, user, shown } = await sizeSession(t);
    const peer = await openPeer(db);
    t.after(() => peer.raw.close());
    db.raw.exec("PRAGMA busy_timeout = 0");
    peer.raw.exec("BEGIN IMMEDIATE");
    let open, restore;
    await act(async () => {
      open = host.launch({ kind: "open", paths: [join(user, "Work")] });
      await shown;
      restore = host.launch({ kind: "restore", windows: [key] });
    });
    const question = host.window.dialog;
    peer.raw.exec("ROLLBACK");
    if (choice === "unavailable") await fs.rename(join(user, "Work"), join(user, "Away"));
    if (choice === "end") {
      await act(() => host.finish("ended"));
      assert.deepEqual(await Promise.all([open, restore]), [false, false]);
      assert.equal(peer.raw.get("SELECT window_key FROM open_windows").window_key, key);
    } else {
      const ready = nextDraw();
      await act(async () => {
        if (choice === "cancel") question.onCancel();
        else question.alternate.onPress();
        await ready;
      });
      assert.deepEqual(await Promise.all([open, restore]), [false, key]);
      assert.deepEqual(windows.keys(), [key]);
      assert.equal(host.window.window.get().path, "");
    }
    await act(() => question.onConfirm());
  });
}

test("a refused first Open leaves the last place available and its callbacks expire", async t => {
  const { windows, key, session, user } = await sizeSession(t, { retired: true });
  let answer;
  await act(() => { answer = host.launch({ kind: "open", paths: [join(user, "missing")] }); });
  assert.equal(host.browserId, key);
  const resize = host.resize;
  const close = host.close;
  await act(async () => { assert.equal(await answer, false); });
  assert.deepEqual(windows.keys(), []);
  await act(() => session.open());
  assert.equal(host.browserId, key);
  const [next] = windows.keys();
  assert.notEqual(next, key);
  resize({ width: 900, height: 600 });
  close();
  assert.deepEqual(windows.keys(), [next]);
  assert.equal(windows.size(next), undefined);
  await act(() => host.close());
  assert.deepEqual(windows.keys(), []);
  await act(() => session.open());
  assert.equal(host.browserId, key);
  assert.notEqual(windows.keys()[0], next);
});

test("a close during the first folder read leaves no row or pending Open", async t => {
  const { windows, key, session, user } = await sizeSession(t, { retired: true });
  const request = { kind: "open", paths: [join(user, "Work")] };
  const replies = [];
  const release = holdRead(t, session, "prepareRequest");
  await act(() => { replies.push(host.launch(request), host.launch(request)); });
  await act(() => host.close());
  release();
  assert.deepEqual(await Promise.all(replies), [false, false]);
  assert.deepEqual(windows.keys(), []);
  await act(() => session.open());
  assert.equal(host.browserId, key);
  assert.equal(windows.get(windows.keys()[0]).path, "");
});

test("an unshown window is discarded without recording a closed place", async t => {
  const { session, windows, key } = await sizeSession(t);
  const draw = host.render;
  host.render = element => {
    if (!browsers(element).length) return draw(element);
    assert.equal(windows.keys().length, 2);
    throw new Error("first render refused");
  };
  let refused;
  await act(() => { refused = assert.rejects(session.open(), /first render refused/); });
  await act(() => refused);
  assert.deepEqual(windows.keys(), [key]);
  assert.equal(windows.nextPlacement(), undefined);
});

test("a pending first frame cannot take a place claimed during the read", async t => {
  const { windows, key, shown, user, session } = await sizeSession(t, { retired: true });
  const release = holdRead(t, session, "prepareRequest");
  const request = { kind: "open", paths: [join(user, "Work")] };
  let reply;
  await act(() => { reply = host.launch(request); });
  const initial = host.window;
  const close = host.close;
  const resize = host.resize;
  assert.equal(host.browserId, key);
  let peer;
  await act(async () => {
    resize({ width: 720, height: 600 });
    peer = windows.create();
    release();
    await shown;
  });
  const fresh = windows.keys()[1];
  assert.notEqual(host.window, initial);
  assert.equal(windows.placement(peer), key);
  assert.notEqual(fresh, key);
  assert.equal(host.browserId, fresh);
  assert.equal(await reply, host.browserId);
  close();
  resize({ width: 810, height: 515 });
  assert.deepEqual(windows.keys(), [peer, fresh]);
  assert.equal(windows.size(fresh), undefined);
  assert.equal(windows.size(peer), undefined);
});

test("a retired key never names a new window on Activate", async t => {
  const { windows, key, shown } = await sizeSession(t, { restore: true, retired: true });
  await act(async () => { host.launch(activate); });
  assert.ok(host.browserId && host.browserId !== key);
  await act(() => shown);
  assert.deepEqual(windows.keys(), []);
});

test("a refused first Open leaves no row and retires the provisional window", async t => {
  const { windows, key, user, session } = await sizeSession(t);
  let answer;
  await act(() => { answer = host.launch({ kind: "open", paths: [join(user, "missing")] }); });
  const first = host.browserId;
  const resize = host.resize;
  const close = host.close;
  assert.ok(first && first !== key);
  await act(async () => { assert.equal(await answer, false); });
  assert.deepEqual(windows.keys(), [key]);
  await act(() => session.open());
  const next = host.browserId;
  assert.notEqual(next, first);
  resize({ width: 800, height: 600 });
  close();
  assert.deepEqual(windows.keys(), [key, next]);
  assert.equal(windows.size(next), undefined);
});

for (const windowless of [false, true]) {
  test("dock Open Folder leaves a separate visit even for the same folder, windowless " + windowless,
    { timeout: 5000 }, async t => {
      const { windows, user, shown } = await sizeSession(t, { windowless, retired: true });
      const request = { kind: "open", paths: [user], isInNewWindow: true };
      let reply;
      await act(async () => { reply = host.launch(request); await shown; });
      const first = host.windows.get(await reply);
      assert.ok(first);
      assert.deepEqual([...host.windows.keys()], [first.id]);
      first.window.activate();
      await act(() => first.navigation.setSearch("Wo"));
      await act(() => first.navigation.select(["Work"]));
      assert.equal(await host.launch({ kind: "open", paths: [user] }), first.id);
      assert.equal(await host.launch({ ...request, paths: [join(user, "missing")] }), false);
      assert.deepEqual(windows.keys(), [first.window.key]);

      const ready = nextDraw(2);
      await act(async () => { reply = host.launch(request); await Promise.race([ready, reply]); });
      const second = host.windows.get(await reply);
      assert.ok(second);
      assert.notEqual(second, first);
      await act(() => { host.launch(activate); });
      assert.deepEqual([...host.windows.keys()], [first.id, second.id]);
      assert.deepEqual(windows.keys(), [first.window.key, second.window.key]);
      assert.deepEqual(first.window.get().selected, ["Work"]);
      assert.equal(first.navigation.search, "Wo");
      assert.equal(second.window.get().path, "");
      assert.deepEqual(second.window.get().selected, []);
      assert.equal(second.navigation.search, "");
    });
}

test("dock Open Folder cannot take a first window's place while it loads", { timeout: 5000 }, async t => {
  const { user, session, key } = await sizeSession(t, { retired: true });
  const release = holdRead(t, session, "prepareRequest");
  let first, second;
  await act(() => { first = host.launch({ kind: "open", paths: [user] }); });
  assert.equal(host.browserId, key);
  const ready = nextDraw();
  await act(async () => {
    second = host.launch({ kind: "open", paths: [join(user, "Work")], isInNewWindow: true });
    await ready;
  });
  const id = await second;
  assert.notEqual(id, key);
  assert.equal(host.windows.get(id).window.get().path, "Work");
  const both = nextDraw(2);
  await act(async () => { release(); await both; });
  assert.equal(await first, key);
  assert.deepEqual([...host.windows.keys()], [key, id]);
});

for (const retired of [false, true]) {
  test("New Window matches a desktop-fitted size without saving it over the original, retired " + retired, async t => {
    const { session, windows, key, saved } = await sizeSession(t, { retired });
    const fitted = { width: 1100, height: 665 };
    host.shownSize = fitted;
    t.after(() => { delete host.shownSize; });
    await act(() => session.open(retired ? undefined : key));
    const first = host.windows.get(key);
    assert.deepEqual(first.initialSize, retired ? undefined : saved);
    delete host.shownSize;
    const second = await newWindow(first);
    assert.deepEqual(second.initialSize, fitted);
    assert.deepEqual(windows.size(second.window.key), fitted);
    assert.deepEqual(windows.size(first.window.key), retired ? undefined : saved);
  });
}

test("New Window copies the focused browser's size once and keeps a separate placement", { timeout: 5000 }, async t => {
  const { session, windows, key, user } = await sizeSession(t);
  await act(() => session.open(key));
  const first = host.windows.get(key);
  const wide = { width: 1160.5, height: 640 };
  const tall = { width: 780, height: 810.25 };
  first.window.activate();
  first.resize(wide);
  const second = await newWindow(first);
  assert.notEqual(second.id, first.id);
  assert.deepEqual(second.initialSize, wide);
  second.window.activate();
  second.resize(tall);
  const third = await newWindow(second);
  assert.deepEqual(third.initialSize, tall);
  first.window.activate();
  const fourth = await newWindow(first);
  assert.deepEqual(fourth.initialSize, wide);
  fourth.resize({ width: 705, height: 500 });
  assert.deepEqual(windows.size(key), wide);
  assert.deepEqual(windows.size(second.window.key), tall);

  second.window.activate();
  const ready = nextDraw(5);
  const reply = host.launch({ kind: "open", paths: [user], isInNewWindow: true });
  await act(async () => { await Promise.race([ready, reply]); });
  assert.deepEqual(host.windows.get(await reply).initialSize, tall);
});

test("dock Open Folder keeps the size at dispatch after the focused window closes", { timeout: 5000 }, async t => {
  const { user, session, windows, key } = await sizeSession(t);
  await act(() => session.open(key));
  const first = host.windows.get(key);
  const size = { width: 840, height: 550 };
  first.resize(size);
  const release = holdRead(t, session, "prepareRequest");
  const reply = host.launch({ kind: "open", paths: [Buffer.from(join(user, "Work"))], isInNewWindow: true });
  first.resize({ width: 900, height: 640 });
  await act(() => first.close());
  const ready = nextDraw();
  await act(async () => { release(); await Promise.race([ready, reply]); });
  const second = host.windows.get(await reply);
  assert.ok(second);
  assert.notEqual(second, first);
  assert.deepEqual(second.initialSize, size);
  assert.deepEqual(windows.keys(), [second.window.key]);
  assert.equal(second.window.get().path, "Work");
});

for (const shouldClose of [false, true]) {
  test("each Open stays with the window focused at dispatch, close target " + shouldClose, { timeout: 5000 }, async t => {
    const { session, user, windows, key } = await sizeSession(t);
    await mkdir(join(user, "Other"));
    await act(() => session.open(key));
    const first = host.windows.get(key);
    const second = await newWindow(first);
    const open = name => host.launch({ kind: "open", paths: [join(user, name)] });
    second.window.activate();
    const release = holdRead(t, session, "prepareRequest");
    const held = open("Work");
    const queued = open("Work");
    first.window.activate();
    let next;
    const ready = nextDraw(2);
    await act(async () => { next = open("Other"); await ready; });
    assert.equal(await next, first.id);
    assert.equal(second.window.get().path, "");
    if (shouldClose) {
      await act(() => second.close());
      assert.deepEqual(await Promise.all([held, queued]), [false, false]);
      await act(release);
      assert.deepEqual(windows.keys(), [key]);
    } else {
      const shown = nextDraw(2);
      await act(async () => { release(); await shown; });
      assert.deepEqual(await Promise.all([held, queued]), [second.id, second.id]);
      assert.equal(second.window.get().path, "Work");
      assert.deepEqual(windows.keys(), [key, second.window.key]);
    }
    assert.equal(first.window.get().path, "Other");
  });
}

for (const stop of ["close", "navigate", "ended"]) {
  test("Open answers refuse both the held and queued request on " + stop, { timeout: 5000 }, async t => {
    const { session, user, windows, key } = await sizeSession(t, { restore: true });
    await mkdir(join(user, "Other"));
    let navigation;
    host.onNavigation = current => { navigation = current; };
    t.after(() => { delete host.onNavigation; });
    await act(() => session.open(key));
    const first = host.browserId;
    const checked = Promise.withResolvers();
    const release = Promise.withResolvers();
    const prepare = session.cache.prepareRequest.bind(session.cache);
    const read = t.mock.method(session.cache, "prepareRequest", async (paths, signal) => {
      const result = await prepare(paths, signal);
      checked.resolve();
      await release.promise;
      return result;
    }, { times: 1 });
    const open = name => host.launch({ kind: "open", paths: [join(user, name)] });
    const answers = [];
    const held = open("Work");
    const queued = open("");
    for (const reply of [held, queued]) void reply.then(value => answers.push(value));
    await checked.promise;
    assert.deepEqual(answers, []);
    await act(() => {
      if (stop === "close") host.close();
      else if (stop === "navigate") navigation.go("Other");
      else host.finish("ended");
    });
    assert.deepEqual(await Promise.all([held, queued]), [false, false]);
    assert.equal(read.mock.calls[0].arguments[1].aborted, true);
    if (stop === "close") {
      const shown = Promise.withResolvers();
      const render = host.render;
      host.render = element => { render(element); shown.resolve(); };
      let next;
      await act(async () => { next = open("Work"); await shown.promise; });
      assert.equal(await next, host.browserId);
      assert.equal(host.browserId, first);
      assert.equal(windows.keys().length, 1);
      assert.notEqual(windows.keys()[0], key);
    }
    await act(async () => { release.resolve(); await read.mock.calls[0].result; });
    if (stop !== "ended") {
      assert.deepEqual(windows.keys().map(id => windows.get(id).path), [stop === "close" ? "Work" : "Other"]);
    }
  });
}

test("session ends after opening a folder but before React subscribes", async () => {
  const home = await mkdtemp(join(dir, "home-"));
  const user = join(home, "files");
  const work = join(user, "Work");
  await mkdir(work, { recursive: true });
  await provisionData(home);
  const db = await openFilesDb();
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
  const reopened = await openFilesDb();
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
    const user = join(home, "files");
    await mkdir(user);
    await writeFile(join(user, "one"), "edited");
    await writeFile(join(user, "two"), "replacement");
    await provisionData(home);
    const db = await openFilesDb();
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
    const user = join(home, "files");
    await mkdir(user);
    for (const name of ["saved", "new"]) await writeFile(join(user, name), "");
    await provisionData(home);
    const db = await openFilesDb();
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

// Start a fresh session and drive Kit's launch callback. main.tsx supplies
// no key. A test can supply one at the existing startFiles boundary.
async function visit(home, { main, key, identify, paths }, run) {
  await provisionData(home);
  const db = await openFilesDb();
  let renderer;
  let window;
  host.home = home;
  host.onMount = active => { window = active; };
  try {
    await act(async () => {
      renderer = create(null);
      host.render = element => renderer.update(element);
      if (main) await host.launchMain();
      else await startFiles(join(home, "files"), db, key, identify);
      const shown = nextDraw();
      host.launch(paths ? { kind: "open", paths } : activate);
      await shown;
    });
    await run(window, db);
  } finally {
    delete host.onMount;
    delete host.home;
    await act(() => renderer.unmount());
    host.finish("quit");
    // main.tsx owns its connection. The test reads through a separate one.
    if (main) db.raw.close();
  }
}

let skip = process.platform !== "linux" && "Files runs on Linux";
if (!skip && !process.env.CI && !process.env.KIT_IN_BOX) {
  try {
    addonPath();
  } catch {
    skip = "needs the Kit native module";
  }
}

async function nativeHome(t) {
  // A hosted checkout can be on an overlay that supplies no stable identity.
  const roots = [dir];
  if (process.env.KIT_IN_BOX || process.env.GITHUB_ACTIONS === "true") roots.push("/dev/shm");
  for (const root of roots) {
    const home = await mkdtemp(join(root, "files-proof-"));
    t.after(() => rm(home, { recursive: true, force: true }));
    const user = join(home, "files");
    await mkdir(user);
    const handle = await fs.open(user);
    try {
      const { directory } = await identifyEntries(handle, []);
      if (directory.kind === "identified") {
        t.diagnostic(root === dir ? "checkout volume" : "temporary memory volume");
        return home;
      }
      assert.equal(directory.kind, "unavailable");
    } finally {
      await handle.close();
    }
  }
  assert.fail("UNJUDGED: no generated Home volume supplied identities");
}

test("Linux main saves native proof, and a window back after Quit or by its key selects only what it proves", { skip, timeout: 10000 }, async t => {
  const home = await nativeHome(t);
  const user = join(home, "files");
  const names = ["same", "replaced", "gone"];
  for (const name of names) await writeFile(join(user, name), name);
  await provisionData(home);
  const seed = await openFilesDb();
  const older = new FilesWindows(seed).create();
  seed.raw.close();
  let key;
  await visit(home, { main: true }, async (window, db) => {
    assert.deepEqual(host.chooser.serves, ["openFiles", "openSeveralFiles", "openFolders", "openSeveralFolders", "save", "filters", "access"]);
    key = window.key;
    assert.notEqual(key, older);
    await act(() => window.update({ selected: names, direction: "descending" }));
    assert.deepEqual(window.get().selected, names);
    // A pending marker also contains text. Wait for the real identity bytes.
    const proof = () => db.get(
      "SELECT selection_proof FROM open_windows WHERE window_key = ?", [key],
    ).selection_proof;
    for (let i = 0; i < 200 && !proof()?.startsWith("{"); i++) await delay(10);
    assert.ok(proof()?.startsWith("{"), "Linux startup saved no selection proof");
    const captured = JSON.parse(proof());
    const handle = await fs.open(user);
    try {
      const { directory, entries } = await identifyEntries(handle, names);
      assert.equal(directory.kind, "identified");
      assert.ok(entries.every(entry => entry.kind === "identified"));
      assert.equal(captured.parent, Buffer.from(directory.identity).toString("base64"));
      assert.deepEqual(captured.items, entries.map(item => Buffer.from(item.identity).toString("base64")));
    } finally {
      await handle.close();
    }
  });
  assert.equal(host.chooser, undefined);

  await writeFile(join(user, "same"), "edited in place");
  await fs.rename(join(user, "replaced"), join(home, "original"));
  await writeFile(join(user, "replaced"), "replaced");
  await fs.unlink(join(user, "gone"));
  // Each visit ends with Quit, which keeps its window for the next (T3033).
  await visit(home, {}, async window => {
    assert.equal(window.key, key);
    await act(() => window.restored);
    assert.deepEqual(window.get(), { path: "", direction: "descending", selected: ["same"] });
  });
  await visit(home, { key }, async window => {
    await act(() => window.restored);
    assert.deepEqual(window.get(), { path: "", direction: "descending", selected: ["same"] });
  });
});

function isolateSelectionReads(t) {
  // macOS can deliver fixture creation events after selection. Keep the
  // controlled identity reads independent of them. Linux keeps its watches.
  if (process.platform === "darwin") {
    t.mock.method(native, "watch", () => { throw new Error("watch unavailable"); });
    syncBuiltinESMExports();
    t.after(() => {
      t.mock.restoreAll();
      syncBuiltinESMExports();
    });
  }
}

for (const end of ["unsupported", "navigate", "quit"]) {
  test(`a pending selection stays unproven after ${end}`, { timeout: 5000 }, async t => {
    isolateSelectionReads(t);
    const home = await mkdtemp(join(dir, "pending-"));
    await mkdir(join(home, "files", "Work"), { recursive: true });
    await writeFile(join(home, "files", "note"), "generated");
    const started = Promise.withResolvers();
    const release = Promise.withResolvers();
    const item = { kind: "identified", identity: Uint8Array.of(1) };
    let closed;
    const identify = async handle => {
      closed = once(handle, "close");
      started.resolve();
      await release.promise;
      if (end === "unsupported") {
        const none = { kind: "unavailable", reason: "fileSystem" };
        return { directory: none, entries: [none] };
      }
      return { directory: item, entries: [item] };
    };
    let key;
    await visit(home, { identify }, async (window, db) => {
      key = window.key;
      await act(() => window.update({ selected: ["note"] }));
      await started.promise;
      assert.deepEqual(window.get().selected, ["note"]);
      if (end === "navigate") {
        await act(() => window.update({ path: "Work" }));
        release.resolve();
        await closed;
        assert.equal(db.get("SELECT selection_proof FROM open_windows").selection_proof, null);
      }
      if (end === "unsupported") {
        const query = db.entry("SELECT selection_proof FROM open_windows", [], ["open_windows"]);
        const done = Promise.withResolvers();
        const stop = db.subscribe(query, () => done.resolve());
        release.resolve();
        await done.promise;
        stop();
        assert.equal(db.current(query)[0].selection_proof, null);
      }
    });
    release.resolve();
    await closed;
    await visit(home, { key, identify }, async window => {
      await act(() => window.restored);
      assert.equal(window.get().path, end === "navigate" ? "Work" : "");
      assert.deepEqual(window.get().selected, []);
    });
  });
}

// Opt in on Linux with FILES_PROOF_TIMING=1. These are headless samples,
// not frame timings or a speed threshold. Include the real Kit roundtrip.
if (process.env.FILES_PROOF_TIMING === "1") {
  test("measure selection capture on a large generated listing", { timeout: 60000 }, async t => {
    assert.equal(process.platform, "linux");
    const home = await nativeHome(t);
    const user = join(home, "files");
    await mkdir(join(user, "Work"));
    const names = Array.from({ length: 12000 }, (_, i) => `item-${i}`);
    for (const name of names) native.writeFileSync(join(user, name), "", { flag: "wx" });
    const now = () => performance.now();
    const ms = elapsed => elapsed.toFixed(2);
    let sample;
    const identify = async (handle, batch) => {
      const current = sample;
      assert.equal(batch.length, current.count);
      current.closed = once(handle, "close");
      const start = now();
      const answer = identifyEntries(handle, batch);
      current.dispatch = now() - start;
      current.started.resolve();
      const result = await answer;
      current.reply = now();
      current.kit = current.reply - start;
      if (current.release) await current.release.promise;
      return result;
    };
    let key;
    await visit(home, { identify }, async (window, db) => {
      key = window.key;
      const query = db.entry("SELECT selection_proof LIKE '{%' AS ready FROM open_windows", [], ["open_windows"]);
      for (const count of [1, 100, names.length]) {
        const selected = names.slice(0, count);
        const samples = [];
        for (let pass = 0; pass < 6; pass++) {
          await act(() => window.update({ selected: [] }));
          const done = Promise.withResolvers();
          const stop = db.subscribe(query, () => {
            if (db.current(query)[0].ready) done.resolve(now());
          });
          sample = { count, started: Promise.withResolvers() };
          await act(async () => {
            const start = now();
            window.update({ selected });
            sample.update = now() - start;
            const committed = await done.promise;
            sample.total = committed - start;
            sample.after = committed - sample.reply;
          });
          stop();
          assert.deepEqual(window.get().selected, selected);
          if (pass) samples.push(sample);
        }
        const median = field => ms(samples.map(s => s[field]).sort((a, b) => a - b)[2]);
        const size = db.get("SELECT length(selection_proof) AS bytes FROM open_windows").bytes;
        t.diagnostic(`${count} selected, ${size} ASCII bytes, median of 5 ms: update ${median("update")}, `
          + `Kit dispatch ${median("dispatch")}, Kit including dispatch ${median("kit")}, after Kit ${median("after")}, total ${median("total")}`);
      }
    });
    await visit(home, { key }, async window => {
      await act(() => window.restored);
      assert.deepEqual(window.get().selected, names);
    });
    for (const end of ["navigate", "quit"]) {
      await visit(home, { identify }, async window => {
        key = window.key;
        sample = { count: names.length, started: Promise.withResolvers(), release: Promise.withResolvers() };
        await act(async () => {
          window.update({ selected: names });
          await sample.started.promise;
          const start = now();
          if (end === "navigate") window.update({ path: "Work" });
          else host.finish("quit");
          t.diagnostic(`${end} with 12000 pending, synchronous ms: ${ms(now() - start)}`);
          sample.release.resolve();
          await sample.closed;
          assert.ok(sample.kit > 0);
        });
      });
      await visit(home, { key }, async window => {
        await act(() => window.restored);
        assert.equal(window.get().path, end === "navigate" ? "Work" : "");
        assert.deepEqual(window.get().selected, []);
      });
    }
  });
}

async function windowlessSession(t, identify, serve) {
  if (identify) isolateSelectionReads(t);
  const home = await mkdtemp(join(dir, "dialog-"));
  const user = join(home, "files");
  await mkdir(join(user, "Work"), { recursive: true });
  await writeFile(join(user, "note"), "original");
  await provisionData(home);
  const db = await openFilesDb();
  const windows = new FilesWindows(db);
  let renderer;
  let session;
  host.windowless = true;
  await act(async () => {
    renderer = create(null);
    host.render = element => renderer.update(element);
    session = await startFiles(user, db, undefined, identify, serve);
  });
  t.after(async () => {
    delete host.windowless;
    await act(() => renderer.unmount());
    host.finish("ended");
  });
  return { db, session, windows, user };
}

test("a restart restores both folders and verified selections in the offered order", { timeout: 5000 }, async t => {
  const identify = async (_, names) => ({
    directory: identified(1), entries: names.map(name => identified(name === "note" ? 2 : 3)),
  });
  const { session, user } = await windowlessSession(t, identify);
  await writeFile(join(user, "Work", "draft"), "");
  await act(() => session.open());
  const [first] = host.windows.values();
  const second = await newWindow(first);
  await act(() => session.cache.prepareForOpen("Work"));
  await act(() => second.navigation.go("Work"));
  const reads = t.mock.method(session.cache, "observeSelection");
  await act(async () => {
    first.navigation.select(["note"]);
    second.navigation.select(["draft"]);
    await Promise.all(reads.mock.calls.map(call => call.result));
  });
  await act(() => host.render(null));
  host.finish("ended");
  assert.equal(first.window.isOpen, false);
  assert.equal(second.window.isOpen, false);

  const db = await openFilesDb();
  await act(() => startFiles(user, db, undefined, identify));
  const ready = nextDraw(2);
  let answer;
  await act(async () => {
    answer = host.launch({ kind: "restore", windows: [second.id, "missing", first.id, second.id] });
    await ready;
  });
  assert.equal(await answer, second.id);
  const restored = [...host.windows.values()].map(surface => surface.window);
  await act(() => Promise.all(restored.map(window => window.restored)));
  assert.deepEqual(restored.map(window => [window.key, window.get().path, window.get().selected]), [
    [second.window.key, "Work", ["draft"]], [first.window.key, "", ["note"]],
  ]);
});

for (const outcome of ["original", "replacement", "search", "navigate", "close", "new selection", "Open", "refused Open"]) {
  test(`saved selection after a folder returns: ${outcome}`, { timeout: 5000 }, async t => {
    const started = Promise.withResolvers(), answer = Promise.withResolvers();
    const reads = [];
    const { session, windows, user } = await windowlessSession(t, async (_, names) => {
      reads.push(names);
      if (names[0] === "saved" && outcome === "new selection") {
        started.resolve();
        await answer.promise;
      }
      const same = names[0] === "saved" && outcome !== "replacement";
      return { directory: identified(1), entries: [identified(same ? 2 : 3)] };
    });
    const path = "Work/Day", folder = join(user, path), away = join(user, "Work", "away");
    await mkdir(folder);
    for (const name of ["saved", "new"]) await writeFile(join(folder, name), "");
    const first = windows.open(undefined, async () => ({ parent: Uint8Array.of(1), items: [Uint8Array.of(2)] }));
    const saved = { path, selected: ["saved"], direction: "descending" };
    first.update(saved);
    await new Promise(resolve => setImmediate(resolve));
    first.finish("ended");
    await fs.rename(folder, away);

    let window, navigation, launch;
    host.onMount = active => { window = active; };
    host.onNavigation = current => { navigation = current; };
    t.after(() => { delete host.onMount; delete host.onNavigation; });
    let ready = Promise.withResolvers();
    const render = host.render;
    host.render = element => { render(element); ready.resolve(); };
    await act(async () => {
      launch = host.launch({ kind: "restore", windows: [first.id] });
      await ready.promise;
    });
    assert.equal(await launch, first.id);
    await window.restored;
    const refresh = () => act(() => session.cache.prepareForOpen(path));
    await refresh();
    assert.equal(session.cache.get(path).error, "ENOENT");
    assert.deepEqual(windows.get(first.key), saved);
    assert.deepEqual(window.get().selected, []);
    assert.deepEqual(reads, []);

    // The launch has finished. Track the real asynchronous checks on the next listing.
    const checks = t.mock.method(session.cache, "observeSelection");
    if (outcome === "search") await act(() => navigation.setSearch("saved"));
    if (outcome === "navigate") await act(() => navigation.go(""));
    if (outcome === "close") await act(() => host.close());
    if (outcome === "replacement") await fs.rename(join(away, "new"), join(away, "saved"));
    let open, pending;
    if (outcome === "Open" || outcome === "refused Open") {
      const prepare = session.cache.prepareRequest.bind(session.cache);
      t.mock.method(session.cache, "prepareRequest", async (paths, signal) => {
        pending = signal;
        await answer.promise;
        return prepare(paths, signal);
      });
      open = host.launch({ kind: "open", paths: [join(user, outcome === "Open" ? "Work" : "missing")] });
      assert.ok(open);
    }
    await fs.rename(away, folder);
    await refresh();
    assert.ok(session.cache.get(path).entries.some(entry => entry.name === "saved"));
    if (outcome === "new selection") {
      assert.equal(checks.mock.callCount(), 1);
      await started.promise;
      assert.deepEqual(reads, [["saved"]]);
      await act(() => navigation.select(["new"]));
      answer.resolve();
    }
    await act(async () => { await Promise.all(checks.mock.calls.map(call => call.result)); });
    if (open) {
      // Both destinations must reach the actual folder check after the highlight returns.
      assert.deepEqual(window.get(), saved);
      assert.deepEqual(reads, [["saved"]]);
      assert.equal(pending.aborted, false);
      ready = Promise.withResolvers();
      await act(async () => { answer.resolve(); await Promise.race([ready.promise, open]); });
      assert.equal(await open, outcome === "Open" ? first.id : false);
      assert.deepEqual(window.get(), outcome === "Open" ? { ...saved, path: "Work", selected: [] } : saved);
      return;
    }
    if (outcome === "new selection") return assert.deepEqual(window.get().selected, ["new"]);
    const checked = outcome === "original" || outcome === "replacement";
    if (outcome === "close") {
      assert.deepEqual(reads, []);
      return assert.deepEqual(windows.keys(), []);
    }
    assert.equal(window.get().path, outcome === "navigate" ? "" : path);
    assert.deepEqual(window.get().selected, outcome === "original" ? ["saved"] : []);
    assert.deepEqual(reads, checked ? [["saved"]] : []);
  });
}

async function heldShow(t) {
  const started = Promise.withResolvers(), held = Promise.withResolvers();
  const identify = t.mock.fn(async () => {
    started.resolve();
    return held.promise;
  });
  let show;
  const { session, windows } = await windowlessSession(t, identify, handler => {
    show = handler;
    return () => {};
  });
  const pin = new AbortController();
  const comeForward = t.mock.fn(() => true);
  const entry = { kind: "identified", identity: Buffer.of(4) };
  return {
    session, windows, identify, comeForward, pin, started: started.promise,
    send: () => show({ folder: "", name: "note", was: { folder: entry, item: entry } },
      { signal: pin.signal, comeForward }),
    finish: () => held.resolve({ directory: entry, entries: [entry] }),
  };
}

for (const shouldClose of [false, true]) {
  test("Show keeps its original target during a sibling search, close target " + shouldClose, { timeout: 5000 }, async t => {
    const { session, send, started, finish, comeForward } = await heldShow(t);
    await act(() => session.open());
    const [first] = host.windows.values();
    const second = await newWindow(first);
    second.window.activate();
    let reply;
    await act(async () => { reply = send(); await started; });
    first.window.activate();
    await act(() => first.navigation.setSearch("Work"));
    if (shouldClose) await act(() => second.close());
    await act(async () => {
      finish();
      if (!shouldClose) await Promise.race([nextDraw(2), reply]);
    });
    // The test renderer cannot acknowledge a native frame.
    assert.deepEqual(await reply, { kind: "unconfirmed", reason: "noAnswer" });
    assert.deepEqual(comeForward.mock.calls.map(call => call.arguments), shouldClose ? [] : [[second.id]]);
    if (!shouldClose) assert.deepEqual(second.window.get().selected, ["note"]);
    assert.equal(first.navigation.search, "Work");
    assert.deepEqual(first.window.get().selected, []);
  });
}

test("a windowless Show expires during identification without opening or retrying", { timeout: 5000 }, async t => {
  const { session, windows, identify, comeForward, pin, started, send, finish } = await heldShow(t);
  const release = t.mock.fn();
  const subscribe = session.cache.subscribe.bind(session.cache);
  t.mock.method(session.cache, "subscribe", (path, listener) => {
    const end = subscribe(path, listener);
    return () => { end(); release(); };
  });
  const work = send();
  await started;
  pin.abort();
  assert.deepEqual(await work, { kind: "unconfirmed", reason: "noAnswer" });
  assert.equal(release.mock.callCount(), 1);
  finish();
  await act(async () => { await session.cache.prepareForOpen(""); });
  assert.deepEqual(windows.keys(), []);
  assert.equal(identify.mock.callCount(), 1);
  assert.equal(comeForward.mock.callCount(), 0);
});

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

// Stand in for the future group window. Keep its controller above the browser
// tree, including both a windowless launch and a dismissed or refused window.
async function transferSession(t, windowless = true) {
  const home = await mkdtemp(join(dir, "transfers-"));
  const user = join(home, "files");
  await mkdir(join(user, "Work"), { recursive: true });
  await writeFile(join(user, "note"), "original");
  await provisionData(home);
  const db = await openFilesDb();
  const windows = new FilesWindows(db);
  const key = windows.create();
  let tree;
  let root;
  host.windowless = windowless;
  host.render = element => { root = element; };
  const session = await startFiles(user, db, key);
  const queue = session.cache.transfers;
  const calls = [];
  t.mock.method(queue, "produce", (request, { signal, onProgress }) => {
    const { promise, resolve } = Promise.withResolvers();
    calls.push({ request, signal, onProgress, finish: resolve });
    return promise;
  });
  const start = name => queue.enqueue({ operation: "copy", source: "", destination: "Work", name }, {
    sourceParent: Uint8Array.of(1), destinationParent: Uint8Array.of(2), item: Uint8Array.of(3),
  });
  const listen = queue.subscribe.bind(queue);
  const subscribe = t.mock.method(queue, "subscribe", notify => t.mock.fn(listen(notify)));
  const clock = t.mock.method(globalThis, "setInterval");
  const commits = [];
  function Session({ browser, separate }) {
    // The initial Window can still be waiting for its Files content.
    const { reason } = useTransferWindow(queue, browsers(browser).length > 0, separate);
    useLayoutEffect(() => { commits.push(reason); });
    return browser;
  }
  let separate = new Set();
  host.render = element => {
    root = element;
    const view = createElement(Session, { browser: root, separate });
    if (tree) tree.update(view);
    else tree = create(view);
  };
  t.after(async () => {
    delete host.windowless;
    await act(() => tree?.unmount());
    host.finish("ended");
    assert.equal(subscribe.mock.callCount(), 1);
    assert.equal(subscribe.mock.calls[0].result.mock.callCount(), 1);
    assert.equal(clock.mock.callCount(), 0);
  });
  const show = (...ids) => act(() => { separate = new Set(ids); host.render(root); });
  const flush = render => tree.unstable_flushSync(render);
  return { db, session, queue, windows, key, calls, commits, start, show, user, flush };
}

test("temporary New Window keeps the caller and requires the durable journal", { timeout: 5000 }, async t => {
  const { db, session, windows, key, start, show, calls } = await transferSession(t);
  await show();
  await act(() => session.open(key));
  const original = host.windows.get(key);
  original.window.activate();
  await act(() => original.navigation.setSearch("not"));
  await act(() => original.navigation.select(["note"]));
  const size = { width: 800, height: 550 };
  original.resize(size);
  const peer = await openPeer(db);
  t.after(() => peer.raw.close());
  db.raw.exec("PRAGMA busy_timeout = 0");
  peer.raw.exec("BEGIN IMMEDIATE");
  await act(() => original.onNewWindow());
  assert.match(String(original.dialog.description), /Files/);
  assert.equal(host.windows.size, 1);
  const ready = nextDraw(2);
  await act(async () => { original.dialog.alternate.onPress(); await ready; });
  const temporary = host.window;
  assert.equal(temporary.isRestorable, false);
  assert.deepEqual(temporary.initialSize, size);
  assert.equal(original.dialog, undefined);
  assert.deepEqual(original.window.get().selected, ["note"]);
  assert.equal(original.navigation.search, "not");
  assert.deepEqual(temporary.window.get().selected, []);
  assert.equal(temporary.navigation.search, "");
  assert.throws(() => start("refused"), { errcode: 5 });
  peer.raw.exec("ROLLBACK");
  assert.equal(calls.length, 0);
  assert.deepEqual(windows.keys(), [key]);
  await act(() => { start("note"); });
  assert.equal(calls.length, 1);
  assert.equal(db.raw.get("SELECT state FROM transfer_requests").state, "claimed");
  await act(() => temporary.close());
  assert.equal(calls[0].signal.aborted, false);
  await act(async () => calls[0].finish({ kind: "copied", isShared: false, completedBytes: 8 }));
  assert.equal(db.raw.get("SELECT state FROM transfer_requests").state, "answered");
  assert.equal(calls.length, 1);
  assert.deepEqual(windows.keys(), [key]);
});

for (const close of ["caller", "cancel"]) {
  test("a pending New Window retry ends on " + close, { timeout: 5000 }, async t => {
    const { db, windows, session } = await sizeSession(t);
    await act(() => session.open());
    const original = host.window;
    const peer = await openPeer(db);
    t.after(() => peer.raw.close());
    db.raw.exec("PRAGMA busy_timeout = 0");
    peer.raw.exec("BEGIN IMMEDIATE");
    await act(() => original.onNewWindow());
    peer.raw.exec("ROLLBACK");
    const release = holdRead(t, session, "prepareForOpen");
    const question = original.dialog;
    await act(() => question.onConfirm());
    assert.equal(original.dialog.isConfirmDisabled, true);
    await act(() => close === "caller" ? original.close() : original.dialog.onCancel());
    const kept = windows.keys();
    await act(async () => { question.alternate.onPress(); await release(); });
    assert.deepEqual(windows.keys(), kept);
    assert.equal(host.windows.size, close === "caller" ? 0 : 1);
    assert.equal(original.dialog, undefined);
  });
}

test("Cancel after windowless startup removes the question without creating a browser", { timeout: 5000 }, async t => {
  const { db, windows, key, shown } = await sizeSession(t, { windowless: true });
  const peer = await openPeer(db);
  t.after(() => peer.raw.close());
  db.raw.exec("PRAGMA busy_timeout = 0");
  peer.raw.exec("BEGIN IMMEDIATE");
  await act(async () => { host.launch(activate); await shown; });
  await act(() => host.window.dialog.onCancel());
  assert.deepEqual(windows.keys(), [key]);
  assert.equal(host.windows.size, 0);
});

for (const closesOriginal of [false, true]) {
  test("New Window keeps independent visits and transfers, closing " + (closesOriginal ? "original" : "new") + " first",
    { timeout: 5000 }, async t => {
      const { session, windows, key, show, start, calls, commits, user } = await transferSession(t);
      await writeFile(join(user, "Work", "draft"), "");
      await show();
      await act(() => session.open(key));
      const first = host.windows.get(key);
      first.window.activate();
      first.window.view.set("columns");
      first.window.sidebar.resize(260);
      await act(() => session.cache.prepareForOpen("Work"));
      await act(() => first.navigation.go("Work"));
      await act(() => first.navigation.setSearch("dra"));
      await act(() => first.navigation.select(["draft"]));
      await act(() => { start("note"); });
      const second = await newWindow(first);
      assert.notEqual(second.id, first.id);
      assert.deepEqual(windows.keys(), [key, second.window.key]);
      assert.equal(second.window.view.get(), "columns");
      assert.equal(second.window.sidebar.get().width, 260);
      assert.equal(second.window.get().path, "Work");
      assert.deepEqual(second.window.get().selected, []);
      assert.equal(second.navigation.search, "");
      assert.equal(second.navigation.canGoBack, false);
      // A late watch event can leave the new reader waiting for fresh rows.
      await act(() => session.cache.preload("Work"));
      assert.ok(second.snapshot?.entries.some(entry => entry.name === "draft"));
      assert.equal(second.snapshot, first.snapshot);
      await act(() => second.navigation.go(""));
      await act(() => { host.launch(activate); });
      assert.deepEqual([...host.windows.keys()], [first.id, second.id]);
      assert.equal(first.window.get().path, "Work");
      assert.deepEqual(first.window.get().selected, ["draft"]);
      assert.equal(first.navigation.search, "dra");
      assert.equal(first.navigation.canGoBack, true);
      assert.equal(second.window.get().path, "");
      const [closed, survivor] = closesOriginal ? [first, second] : [second, first];
      await act(() => closed.close());
      assert.equal(host.windows.get(survivor.id), survivor);
      assert.deepEqual(windows.keys(), [survivor.window.key]);
      assert.equal(calls[0].signal.aborted, false);
      assert.equal(commits.at(-1), undefined);
      const third = await newWindow(survivor);
      assert.notEqual(third.id, closed.id);
      assert.equal(third.window.get().path, survivor.window.get().path);
      await act(() => third.close());
      await act(() => survivor.close());
      assert.equal(commits.at(-1), "work");
      assert.equal(calls[0].signal.aborted, false);
      assert.deepEqual(windows.keys(), []);

      const ready = nextDraw();
      await act(async () => { host.launch(activate); await ready; });
      const replacement = host.windows.get(survivor.id);
      assert.notEqual(replacement.window.key, survivor.window.key);
      await act(() => { survivor.onNewWindow(); survivor.close(); });
      assert.throws(() => survivor.window.update({ path: "Work" }), /no longer open/);
      assert.deepEqual(windows.keys(), [replacement.window.key]);
      assert.equal(replacement.window.get().path, "");
      await act(async () => calls[0].finish({ kind: "copied", isShared: false, completedBytes: 8 }));
    });
}

for (const pending of [false, true]) {
  test("a busy database cannot keep a closed window alive during " + (pending ? "restore" : "browsing"),
    { timeout: 5000 }, async t => {
      const { db, session, windows, key, calls, start, show } = await transferSession(t, false);
      await show();
      const release = pending && holdRead(t, session, "prepareForOpen");
      await act(async () => {
        if (pending) host.launch({ kind: "restore", windows: [key] });
        else await session.open(key);
      });
      const close = host.close;
      const save = session.requestDialog({ kind: "save", name: "Draft.txt" }, new AbortController().signal);
      await listed(save);
      await act(() => { start("note"); });

      const peer = await openPeer(db);
      const logs = [];
      host.log = message => logs.push(message);
      t.after(() => { delete host.log; peer.raw.close(); });
      const retire = t.mock.method(FilesWindows.prototype, "retire");
      const render = t.mock.method(host, "render");
      peer.raw.exec("BEGIN IMMEDIATE");
      try {
        await act(() => close());
        if (pending) release();
      } finally {
        peer.raw.exec("ROLLBACK");
      }
      assert.equal(retire.mock.calls[0].error.errcode, 5); // SQLITE_BUSY
      assert.deepEqual(logs, ["[Files] Unable to remove the saved window"]);
      assert.deepEqual(render.mock.calls.map(call => frames(call.arguments[0])), [[]]);
      assert.deepEqual(windows.keys(), [key]);
      assert.equal(calls[0].signal.aborted, false);
      assert.equal(save.get().name, "Draft.txt");

      const next = Promise.withResolvers();
      const draw = host.render;
      host.render = element => { draw(element); next.resolve(); };
      await act(async () => { host.launch(activate); await next.promise; });
      const fresh = windows.keys().find(id => id !== key);
      assert.ok(fresh);
      await act(() => close());
      assert.deepEqual(new Set(windows.keys()), new Set([key, fresh]));
      await act(() => host.close());
      assert.deepEqual(windows.keys(), [key]);
      assert.deepEqual(retire.mock.calls.map(call => call.arguments[0]), [key, fresh]);
      await act(async () => calls[0].finish({ kind: "copied", isShared: false, completedBytes: 8 }));
      await save.confirm(save.get());
      assert.deepEqual(await save.result, { kind: "confirmed", target: "Draft.txt" });

      await act(() => session.open());
      const live = windows.keys();
      assert.equal(live.length, 2);
      await act(() => host.finish("ended"));
      assert.equal(retire.mock.callCount(), 2);
      assert.deepEqual(new FilesWindows(peer).keys(), live);
    });
}

for (const sync of [false, true]) {
  test("a failed external visit keeps the browser and queued work alive, synchronous render " + sync,
    { timeout: 5000 }, async t => {
      const { db, session, windows, key, calls, start, show, user, flush } = await transferSession(t);
      const peer = await openPeer(db);
      const logs = [];
      let nav;
      let visit;
      let listing;
      host.onNavigation = (current, callback, snapshot) => {
        nav = current;
        visit = callback;
        listing = snapshot;
      };
      // Back restores the path immediately. The highlight can wait for a
      // refresh of Home to reach the browser, even with synchronous rendering.
      const waitForHome = async () => {
        assert.equal(windows.get(key).path, "");
        const current = () => listing && session.cache.get("") === listing;
        for (let i = 0; i < 100 && !current(); i++) await act(() => delay(10));
        assert.ok(current(), "Home listing did not reach the browser");
        assert.equal(listing.error, undefined);
      };
      host.log = message => logs.push(message);
      t.after(() => { delete host.log; delete host.onNavigation; peer.raw.close(); });
      await mkdir(join(user, "Later"));
      await show();
      await act(() => session.open(key));
      await act(() => nav.setSearch("not"));
      await waitForHome();
      await act(() => nav.select(["note"]));
      await act(() => nav.go("Work"));
      await act(() => nav.step(-1));
      await waitForHome();
      const before = windows.get(key);
      assert.deepEqual(before.selected, ["note"]);
      const save = session.requestDialog({ kind: "save", name: "Draft.txt" }, new AbortController().signal);
      await listed(save);
      await act(() => { start("note"); });

      let shown = Promise.withResolvers();
      const render = host.render;
      host.render = element => {
        if (sync) flush(() => render(element));
        else render(element);
        shown.resolve();
      };
      const later = Promise.withResolvers();
      const ready = Promise.withResolvers();
      const prepare = session.cache.prepareRequest.bind(session.cache);
      const reads = t.mock.method(session.cache, "prepareRequest", async (paths, signal) => {
        if (paths[0] === join(user, "Later")) {
          ready.resolve();
          await later.promise;
        }
        return prepare(paths, signal);
      });
      const browser = host.browserId;
      let refused;
      let accepted;
      const saved = () => peer.raw.all("SELECT * FROM open_windows");
      peer.raw.exec("BEGIN IMMEDIATE");
      const row = saved();
      try {
        await act(async () => {
          refused = host.launch({ kind: "open", paths: [join(user, "Work")] });
          accepted = host.launch({ kind: "open", paths: [join(user, "Later")] });
          await shown.promise;
        });
        assert.equal(await refused, false);
        assert.deepEqual(logs, ["[Files] Unable to save a folder visit"]);
        assert.deepEqual(saved(), row);
        assert.deepEqual(windows.get(key), before);
        assert.equal(nav.search, "not");
        assert.equal(nav.canGoBack, false);
        assert.equal(nav.canGoForward, true);
        assert.equal(save.get().name, "Draft.txt");
        assert.equal(calls[0].signal.aborted, false);
      } finally {
        peer.raw.exec("ROLLBACK");
      }
      await ready.promise;
      assert.equal(reads.mock.calls[0].arguments[1].aborted, true);
      const stale = visit;
      const unexpected = () => assert.fail("stale visit");
      stale(unexpected);
      assert.equal(reads.mock.calls[1].arguments[1].aborted, false);
      shown = Promise.withResolvers();
      await act(async () => { later.resolve(); await shown.promise; });
      assert.equal(await accepted, browser);
      assert.equal(windows.get(key).path, "Later");
      assert.equal(reads.mock.callCount(), 2);
      assert.equal(reads.mock.calls[1].arguments[1].aborted, true);
      await act(() => nav.step(-1));
      await waitForHome();
      assert.deepEqual(windows.get(key), before);
      assert.equal(nav.search, "not");
      await act(() => host.close());
      stale(unexpected);
      assert.deepEqual(windows.keys(), []);
      await act(async () => calls[0].finish({ kind: "copied", isShared: false, completedBytes: 8 }));
      await save.confirm(save.get());
      assert.deepEqual(await save.result, { kind: "confirmed", target: "Draft.txt" });
      await act(() => host.finish("ended"));
      stale(unexpected);
    });
}

test("a busy database during window cleanup preserves the original Open error", async t => {
  const { db, session, windows } = await sizeSession(t);
  const peer = await openPeer(db);
  t.after(() => peer.raw.close());
  const failure = new Error("first render failed");
  // At the visit's own render, past the empty window that shows first.
  const draw = host.render;
  host.render = element => {
    if (!browsers(element).length) return draw(element);
    host.render = draw;
    peer.raw.exec("BEGIN IMMEDIATE");
    throw failure;
  };
  // In two acts: a refusal waits for the first window to have mounted.
  let refused;
  await act(async () => { refused = assert.rejects(session.open(), error => error === failure); });
  await act(() => refused);
  peer.raw.exec("ROLLBACK");
  const retained = windows.keys();
  assert.equal(retained.length, 2);
  await act(() => session.open());
  assert.equal(windows.keys().length, 3);
  await act(() => host.close());
  assert.deepEqual(windows.keys(), retained);
});

for (const choice of ["finish", "stop"]) {
  test("session transfers keep Quit answerable after browser close and Cancel, then " + choice, async t => {
    const work = [];
    t.mock.method(host, "setUnfinishedWork", value => { work.push(value); return true; });
    const quit = t.mock.method(host, "quit");
    const { session, queue, calls, start, show } = await transferSession(t);
    await show();
    await act(() => session.open());
    const caller = new AbortController();
    const chooser = session.requestDialog({ kind: "open" }, caller.signal);
    await listed(chooser);
    assert.deepEqual(work, []);
    await act(() => { start("private"); });
    await act(() => host.close());
    caller.abort();
    assert.equal((await chooser.result).kind, "cancelled");
    assert.deepEqual(work.map(entry => entry?.summary), ["Copying 1 item"]);
    await act(() => work[0].onQuitRequest());
    const first = queue.snapshot().quit;
    assert.equal(first.phase, "question");
    await act(() => work[0].onQuitRequest());
    assert.equal(queue.snapshot().quit, first);
    await act(() => queue.answerQuit(first, "cancel"));
    await act(() => { start("another"); });
    assert.equal(work.at(-1).summary, "Copying 2 items");
    await act(() => work.at(-1).onQuitRequest());
    const second = queue.snapshot().quit;
    assert.equal(second.phase, "question");
    assert.notEqual(second, first);
    await act(() => queue.answerQuit(first, "stop"));
    assert.equal(queue.snapshot().quit, second);
    await act(() => queue.answerQuit(second, choice));
    assert.deepEqual(calls.map(call => call.signal.aborted), [choice === "stop", choice === "stop"]);
    // A committed copy still counts even if Stop raced its reply.
    await act(async () => calls[0].finish({ kind: "copied", isShared: false, completedBytes: 8 }));
    assert.equal(work.at(-1).summary, "Copying 1 item");
    assert.equal(quit.mock.callCount(), 0);
    const last = choice === "stop" ? { kind: "canceled" } : { kind: "copied", isShared: false, completedBytes: 8 };
    await act(async () => calls[1].finish(last));
    assert.deepEqual(queue.snapshot().transfers.map(row => row.result.kind), ["copied", last.kind]);
    assert.equal(work.at(-1), undefined);
    assert.equal(quit.mock.callCount(), 1);
  });
}

test("one session reader follows live browsers and separate transfers through a refused Open", async t => {
  const { session, queue, windows, key, calls, commits, start, show } = await transferSession(t, false);
  const first = start("note");
  await show();
  assert.deepEqual(commits, ["work"]);
  let refused;
  await act(async () => { refused = session.open(undefined, ["outside"]); });
  await act(() => refused);
  assert.deepEqual(windows.keys(), [key]);
  assert.equal(commits.at(-1), "work");
  await show(first);
  assert.equal(commits.at(-1), undefined);
  let second;
  await act(() => { second = start("other"); });
  assert.equal(commits.at(-1), "work");
  await show(first, second);
  assert.equal(commits.at(-1), undefined);
  await act(() => { start("waiting"); });
  assert.equal(commits.at(-1), "work");
  const waiting = queue.snapshot().transfers[2];
  assert.equal(waiting.isQueued, true);
  await act(() => queue.cancel(waiting));
  assert.equal(commits.at(-1), undefined);
  await act(() => session.open());
  const close = host.close;
  await show(first);
  assert.equal(commits.at(-1), undefined);
  const count = commits.length;
  const snapshot = t.mock.method(queue, "snapshot");
  for (let completedBytes = 0; completedBytes < 8; completedBytes++) {
    await act(() => calls[1].onProgress({ phase: "copying", completedBytes, totalBytes: 8 }));
  }
  assert.equal(commits.length, count);
  assert.equal(snapshot.mock.callCount(), 0);
  await act(() => close());
  assert.deepEqual(commits.slice(count), ["work"]);
  await act(() => session.open());
  await act(() => close());
  assert.equal(commits.at(-1), undefined);
  await act(() => host.close());
  assert.equal(commits.at(-1), "work");
  const beforeFinalization = commits.length;
  await act(() => calls[1].onProgress({ phase: "finalizing", completedBytes: 8, totalBytes: 8 }));
  assert.equal(commits.length, beforeFinalization);
  assert.equal(snapshot.mock.callCount(), 0);
  await act(() => queue.cancel(queue.snapshot().transfers[1]));
  assert.equal(commits.at(-1), "work");
  await act(async () => calls[1].finish({ kind: "copied", isShared: false, completedBytes: 8 }));
  assert.equal(commits.at(-1), undefined);
  await show();
  assert.equal(commits.at(-1), "work");
  await act(async () => calls[0].finish({ kind: "exists" }));
  assert.equal(commits.at(-1), "work");
  await act(() => queue.cancel(queue.snapshot().transfers[0]));
  assert.equal(commits.at(-1), undefined);
  assert.deepEqual(calls.map(call => call.request.id), [first, second]);
});

test("a rapid failure stays reachable across browser and separate views until a successful retry", async t => {
  const { session, queue, calls, commits, start, show } = await transferSession(t);
  await show();
  let id;
  await act(async () => {
    id = start("note");
    calls[0].finish({ kind: "noSpace", side: "to" });
  });
  assert.equal(commits.at(-1), "result");
  await show(id);
  assert.equal(commits.at(-1), undefined);
  await show();
  assert.equal(commits.at(-1), "result");
  await act(() => session.open());
  assert.equal(commits.at(-1), undefined);
  await act(() => host.close());
  assert.equal(commits.at(-1), "result");
  assert.equal(calls.length, 1);

  const failed = queue.snapshot().transfers[0];
  await act(() => queue.retry(failed));
  assert.equal(commits.at(-1), "work");
  assert.equal(calls[1].request.id, id);
  await act(async () => { calls[1].finish({ kind: "copied", isShared: false, completedBytes: 8 }); });
  assert.equal(commits.at(-1), undefined);
  assert.equal(calls.length, 2);
});

for (const [operation, result] of [
  ["copy", "queued"], ["copy", "canceled"], ["copy", "staleListing"], ["copy", "refused by Kit"], ["move", "refused by Kit"],
]) {
  test(`a ${operation} finishing preparation after browser close is ${result}`, {
    skip: process.platform !== "linux", timeout: 5000,
  }, async t => {
    const { session, queue, windows, key, calls, commits, show } = await transferSession(t);
    await show();
    const chooser = session.requestDialog({ kind: "open" }, new AbortController().signal);
    const shown = await listed(chooser);
    await act(() => session.open());
    const { cache } = session;
    await cache.preload("Work");
    const listing = cache.get("");
    const entries = listing.entries.filter(entry => entry.name === "note");
    const began = Promise.withResolvers();
    const release = Promise.withResolvers();
    const previous = globalThis.__kitHost;
    t.after(() => { globalThis.__kitHost = previous; });
    globalThis.__kitHost = {
      async identifyEntries(_, names) {
        if (!names.length) return { kinds: [0], values: [1], identities: Uint8Array.of(2) };
        began.resolve();
        await release.promise;
        return { kinds: [0, result === "staleListing" ? 1 : 0], values: [1, 1], identities: Uint8Array.of(1, 3) };
      },
    };
    const caller = new AbortController();
    const pending = cache[operation === "copy" ? "startCopies" : "startMoves"](
      { path: "", listing, entries }, { path: "Work", listing: cache.get("Work") }, caller.signal,
    );
    await began.promise;
    await act(() => host.close());
    assert.deepEqual(windows.keys(), [key]);
    assert.equal(chooser.get(), shown);
    assert.ok(commits.every(reason => reason === undefined));
    assert.equal(calls.length, 0);
    if (result === "canceled") caller.abort();
    // Quit can already be accepted before Kit delivers the closing notice.
    const refused = result === "refused by Kit";
    if (refused) t.mock.method(host, "setUnfinishedWork", () => false);
    await act(async () => {
      release.resolve();
      assert.equal((await pending).kind, refused ? "canceled" : result);
    });
    assert.equal(calls.length, result === "queued" ? 1 : 0);
    assert.equal(commits.at(-1), result === "queued" ? "work" : undefined);
    if (refused) {
      assert.equal(queue.snapshot().quit.phase, "ended");
      assert.deepEqual(queue.snapshot().transfers.map(row => row.result.kind), ["canceled"]);
    } else {
      assert.equal(queue.snapshot().transfers.length, calls.length);
    }
    await act(() => host.finish("ended"));
    assert.equal(commits.at(-1), undefined);
    if (calls.length) {
      assert.equal(calls[0].signal.aborted, true);
      await act(async () => calls[0].finish({ kind: "exists" }));
      assert.equal(commits.at(-1), undefined);
    }
  });
}

test("only ending the Files session stops transfers and closes admission before teardown", async t => {
  const { session, windows } = await windowlessSession(t);
  const queue = session.cache.transfers;
  const events = [];
  const calls = [];
  // Keep the session's own queue. Hold its producer at the publication boundary.
  t.mock.method(queue, "produce", ({ name }, { signal }) => {
    const { promise, resolve } = Promise.withResolvers();
    signal.addEventListener("abort", () => events.push(name));
    calls.push(resolve);
    return promise;
  });
  const add = name => queue.enqueue({ operation: "copy", source: "", destination: "Work", name }, {
    sourceParent: Uint8Array.of(1), destinationParent: Uint8Array.of(2), item: Uint8Array.of(3),
  });
  const rows = () => queue.snapshot().transfers;
  await act(() => session.open());
  assert.equal(windows.keys().length, 1);
  for (const name of ["conflict", "published", "copying", "queued"]) add(name);
  calls[0]({ kind: "exists" });
  await Promise.resolve();
  await act(() => host.close());
  assert.deepEqual(windows.keys(), []);
  assert.deepEqual(events, []);
  assert.equal(queue.snapshot().quit, undefined);
  assert.equal(rows()[0].phase, "conflict");
  assert.equal(rows()[3].isQueued, true);
  assert.equal(calls.length, 3);
  // The last browser retired only its own row. All four transfers
  // still belong to the same live Files database and session.
  assert.deepEqual(queue.requests.read().map(row => [row.request.name, row.state]), [
    ["conflict", "answered"], ["published", "claimed"], ["copying", "claimed"], ["queued", "pending"],
  ]);

  const dialog = session.requestDialog({ kind: "open" }, new AbortController().signal);
  dialog.subscribe(() => {
    if (!dialog.get()) events.push(add("during disposal") ?? "closed to work");
  });
  const close = session.cache.close.bind(session.cache);
  t.mock.method(session.cache, "close", () => { events.push("cache"); close(); });
  const pending = Promise.resolve().then(() => add("late admission"));
  host.finish("ended");
  host.finish("quit");
  assert.deepEqual(events, ["published", "copying", "closed to work", "cache"]);
  assert.equal(await pending, undefined);
  assert.equal(queue.snapshot().quit.phase, "ended");
  assert.deepEqual(rows().map(row => row.isCanceling), [false, true, true, false]);

  calls[1]({ kind: "copied", isShared: false, completedBytes: 40 });
  calls[2]({ kind: "exists" });
  await Promise.resolve();
  assert.deepEqual(rows().map(row => row.phase), ["canceled", "completed", "canceled", "canceled"]);
  assert.equal(rows()[1].completedBytes, 40);
  assert.equal(calls.length, 3);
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

test("unsupported chooser requests never prepare Home or become a single-file Open", async t => {
  const { session } = await windowlessSession(t);
  const service = fileRequests(session);
  const prepare = t.mock.method(session.cache, "prepareForOpen");
  const caller = new AbortController();
  for (const request of [
    { kind: "saveSeveral", names: ["one", "two"] },
    { kind: "open", picks: "folders", allowsSeveral: true },
    { kind: "open", picks: "files" },
    { kind: "open", allowsSeveral: true },
    { kind: "open", picks: "either", allowsSeveral: false },
    { kind: "open", filters: [{ patterns: ["*.jpg"] }] },
    { kind: "open", folder: "Work" },
    { kind: "save", name: "Work/note" },
    { kind: "save", name: "draft", file: "note" },
  ]) {
    const result = service.choose({ id: "unsupported", ...request }, caller.signal);
    assert.deepEqual(service.active(), []);
    assert.deepEqual(await result, { kind: "unsupported" });
  }
  assert.equal(prepare.mock.callCount(), 0);
  assert.equal(getEventListeners(caller.signal, "abort").length, 0);
});

for (const stop of ["cancel", "caller loss", "loss before reply"]) {
  test(stop + " with several files withholds all targets and preserves a Save draft", async t => {
    const { session, windows, user } = await windowlessSession(t);
    await writeFile(join(user, "second"), "");
    const service = fileRequests(session);
    const caller = new AbortController();
    const a = service.choose({ id: "files", kind: "open", picks: "files", allowsSeveral: true }, caller.signal);
    const b = service.choose({ id: "save", kind: "save", name: "first" }, new AbortController().signal);
    const files = service.dialog("files");
    const save = service.dialog("save");
    files.update(await listed(files), { selected: ["second", "note"] });
    save.update(await listed(save), { path: "Work", name: "draft" });
    const draft = await listed(save);
    const gate = Promise.withResolvers();
    const prepare = t.mock.method(session.cache, "prepareForOpen", () => gate.promise);
    const pending = files.confirm(files.get());
    assert.equal(prepare.mock.callCount(), 1);
    prepare.mock.restore();
    if (stop === "cancel") files.cancel();
    else if (stop === "caller loss") caller.abort();
    else files.subscribe(() => { if (!files.get()) caller.abort(); });
    gate.resolve();
    await pending;
    assert.deepEqual(await a, { kind: "cancelled" });
    assert.deepEqual(service.active(), ["save"]);
    assert.equal(save.get(), draft);
    await save.confirm(draft);
    assert.deepEqual(await b, { kind: "confirmed", target: "Work/draft" });
    assert.deepEqual(windows.keys(), []);
  });
}

const several = { id: "files", kind: "open", picks: "files", allowsSeveral: true };

test("Open checks only the selected names, in order, with all Kit answers while still open", async t => {
  const reads = [];
  const identities = {
    directory: { kind: "unavailable", reason: "fileSystem" },
    entries: [{ kind: "missing" }, { kind: "failed", code: "EACCES" }, { kind: "unavailable", reason: "otherMount" }],
  };
  const ready = Promise.withResolvers();
  const { session, user } = await windowlessSession(t, async (handle, names) => {
    reads.push({ handle, names });
    ready.resolve();
    return identities;
  });
  for (const name of ["two", "three", "unrelated"]) await writeFile(join(user, name), "");
  const service = fileRequests(session);
  const check = t.mock.fn(async () => false);
  const answer = service.choose(several, new AbortController().signal, check);
  const dialog = service.dialog("files");
  const first = await listed(dialog);
  dialog.update(first, { selected: ["note", "Work"] });
  await dialog.confirm(dialog.get());
  assert.deepEqual(reads, []);
  const names = ["three", "note", "two"];
  dialog.update(dialog.get(), { selected: [...names] });
  await ready.promise;
  if (reads[0].handle.fd !== -1) await once(reads[0].handle, "close");
  assert.equal(reads[0].handle.fd, -1);
  dialog.update(dialog.get(), { direction: "descending" });
  const shown = dialog.get();
  await dialog.confirm(shown);
  assert.equal(check.mock.callCount(), 1);
  assert.deepEqual(check.mock.calls[0].arguments[0], { path: "", names, identities });
  assert.deepEqual(reads[0].names, names);
  assert.equal(service.dialog("files").get(), shown);
  await dialog.confirm(shown);
  assert.equal(reads.length, 1);
  assert.equal(check.mock.callCount(), 2);
  dialog.cancel();
  assert.deepEqual(await answer, { kind: "cancelled" });
});

test("an old Open read cannot replace a newer selection or another caller's check", async t => {
  const reads = [];
  const { session, user } = await windowlessSession(t, (handle, names) => {
    const gate = Promise.withResolvers();
    reads.push({ handle, names, finish: gate.resolve });
    return gate.promise;
  });
  await writeFile(join(user, "second"), "");
  const service = fileRequests(session);
  const checks = [];
  const caller = new AbortController();
  const first = service.choose(several, caller.signal, async (choice, signal) => {
    checks.push({ choice, signal });
    return true;
  });
  const other = service.choose({ id: "other", kind: "open" }, new AbortController().signal, assert.fail);
  const a = service.dialog("files");
  const b = service.dialog("other");
  const [left, right] = await Promise.all([listed(a), listed(b)]);
  const waitRead = async index => {
    for (let i = 0; i < 200 && !reads[index]; i++) await delay(5);
    assert.ok(reads[index]);
  };
  a.update(left, { selected: ["note"] });
  await waitRead(0);
  const old = a.confirm(a.get());
  b.update(right, { selected: ["note"] });
  await waitRead(1);
  const lost = b.confirm(b.get());
  b.cancel();
  assert.deepEqual(await other, { kind: "cancelled" });
  a.update(a.get(), { selected: ["second"] });
  await waitRead(2);
  const current = a.confirm(a.get());
  const identities = { directory: identified(1), entries: [identified(3)] };
  reads[2].finish(identities);
  await current;
  assert.deepEqual(await first, { kind: "confirmed", targets: ["second"] });
  for (const read of reads.slice(0, 2)) read.finish({ directory: identified(1), entries: [identified(2)] });
  await Promise.all([old, lost]);
  assert.equal(checks.length, 1);
  assert.deepEqual(checks[0].choice, { path: "", names: ["second"], identities });
  assert.equal(checks[0].signal.aborted, false);
  assert.ok(reads.every(read => read.handle.fd === -1));
  assert.deepEqual(service.active(), []);
});

test("a listing change drops the pending read and never takes a replacement's identity automatically", async t => {
  const began = Promise.withResolvers();
  const gate = Promise.withResolvers();
  let count = 0;
  const { session, user } = await windowlessSession(t, async handle => {
    count++;
    if (count === 1) {
      began.resolve(handle);
      await gate.promise;
    }
    return { directory: identified(1), entries: [identified(count)] };
  });
  await fs.utimes(user, 1, 1);
  const service = fileRequests(session);
  const check = t.mock.fn(async () => true);
  const result = service.choose(several, new AbortController().signal, check);
  const dialog = service.dialog("files");
  dialog.update(await listed(dialog), { selected: ["note"] });
  const shown = dialog.get();
  const borrowed = await began.promise;
  const pending = dialog.confirm(shown);
  await fs.rename(join(user, "note"), join(user, "Work", "old"));
  await writeFile(join(user, "note"), "new");
  await session.cache.prepareForOpen("");
  gate.resolve();
  await pending;
  assert.notEqual(dialog.get()?.snapshot, shown.snapshot);
  assert.equal(borrowed.fd, -1);
  await dialog.confirm(dialog.get());
  assert.equal(count, 1);
  assert.equal(check.mock.callCount(), 0);
  dialog.update(dialog.get(), { selected: ["note"] });
  await dialog.confirm(dialog.get());
  assert.equal(count, 2);
  assert.deepEqual(check.mock.calls[0].arguments[0].identities.entries, [identified(2)]);
  assert.deepEqual(await result, { kind: "confirmed", targets: ["note"] });
});

test("a delayed approval cannot finish a superseded check or a lost caller's request", async t => {
  const { session } = await windowlessSession(t, async () => ({
    directory: identified(1), entries: [identified(2)],
  }));
  const service = fileRequests(session);
  const caller = new AbortController();
  const gates = [Promise.withResolvers(), Promise.withResolvers()];
  let count = 0;
  const result = service.choose(several, caller.signal, async (_, signal) => {
    const index = count++;
    gates[index].resolve(signal);
    await once(signal, "abort");
    return true;
  });
  const dialog = service.dialog("files");
  dialog.update(await listed(dialog), { selected: ["note"] });
  const shown = dialog.get();
  const old = dialog.confirm(shown);
  const first = await gates[0].promise;
  const current = dialog.confirm(shown);
  const second = await gates[1].promise;
  await old;
  assert.equal(first.aborted, true);
  assert.equal(second.aborted, false);
  assert.equal(dialog.get(), shown);
  caller.abort();
  await current;
  assert.equal(second.aborted, true);
  assert.deepEqual(await result, { kind: "cancelled" });
});

test("a check started from the previous abort sees only the new selection's evidence", async t => {
  const { session, user } = await windowlessSession(t, async (_, [name]) => ({
    directory: identified(1), entries: [identified(name === "note" ? 2 : 3)],
  }));
  await writeFile(join(user, "second"), "");
  const service = fileRequests(session);
  let current;
  const check = t.mock.fn(async ({ names }, signal) => {
    if (names[0] === "second") return true;
    signal.addEventListener("abort", () => { current = dialog.confirm(dialog.get()); });
    return false;
  });
  const result = service.choose(several, new AbortController().signal, check);
  const dialog = service.dialog("files");
  dialog.update(await listed(dialog), { selected: ["note"] });
  await dialog.confirm(dialog.get());
  dialog.update(dialog.get(), { selected: ["second"] });
  await current;
  assert.equal(check.mock.callCount(), 2);
  assert.deepEqual(check.mock.calls[1].arguments[0].identities.entries, [identified(3)]);
  assert.deepEqual(await result, { kind: "confirmed", targets: ["second"] });
});

test("Linux Open keeps byte and literal selections distinct in the real Kit batch", { skip }, async t => {
  const { session, user } = await windowlessSession(t);
  await writeFile(Buffer.concat([Buffer.from(user + "/"), Buffer.of(255)]), "");
  await writeFile(join(user, "\\xFF"), "");
  const handle = await fs.open(user);
  const identities = await identifyEntries(handle, [Buffer.of(255), "\\xFF"]).finally(() => handle.close());
  const service = fileRequests(session);
  const check = t.mock.fn(async () => true);
  const result = service.choose(several, new AbortController().signal, check);
  const dialog = service.dialog("files");
  const names = ["\0ff", "\\xFF"];
  dialog.update(await listed(dialog), { selected: names });
  await dialog.confirm(dialog.get());
  assert.deepEqual(check.mock.calls[0].arguments[0], { path: "", names, identities });
  assert.deepEqual(await result, { kind: "confirmed", targets: names });
});

test("late Save checks cannot finish an edited draft or lost caller alongside Open", async t => {
  const gate = Promise.withResolvers();
  const began = Promise.withResolvers();
  const { session } = await windowlessSession(t, async (_, [name]) => ({
    directory: identified(1), entries: [name === "note" ? identified(2) : { kind: "missing" }],
  }));
  const service = fileRequests(session);
  const caller = new AbortController();
  const saving = service.choose({ id: "save", kind: "save", name: "new" }, caller.signal, async (_, signal) => {
    began.resolve(signal);
    await gate.promise;
    return true;
  });
  const opening = service.choose({ id: "open", kind: "open" }, new AbortController().signal, async () => true);
  const save = service.dialog("save");
  const open = service.dialog("open");
  const [draft, files] = await Promise.all([listed(save), listed(open)]);
  const pending = save.confirm(draft);
  const signal = await began.promise;
  save.update(draft, { name: "other" });
  save.update(save.get(), { name: "new" });
  assert.ok(signal.aborted);
  open.update(files, { selected: ["note"] });
  await open.confirm(open.get());
  assert.deepEqual(await opening, { kind: "confirmed", target: "note" });
  assert.deepEqual(service.active(), ["save"]);
  caller.abort();
  assert.deepEqual(await saving, { kind: "cancelled" });
  gate.resolve();
  await pending;
  assert.deepEqual(service.active(), []);
});

test("Linux Save checks the exact byte parent and one absent name through Kit", { skip }, async t => {
  const { session, user } = await windowlessSession(t);
  const folder = Buffer.concat([Buffer.from(user + "/"), Buffer.of(255)]);
  await mkdir(folder);
  const item = "draft";
  const parent = await fs.open(folder);
  const identities = await identifyEntries(parent, [item]).finally(() => parent.close());
  assert.equal(identities.entries[0].kind, "missing");
  const service = fileRequests(session);
  const check = t.mock.fn(async () => true);
  const result = service.choose({ id: "save", kind: "save", folder, name: item }, new AbortController().signal, check);
  const request = service.dialog("save");
  await request.confirm(await listed(request));
  assert.deepEqual(check.mock.calls[0].arguments[0], { path: "\0ff", names: [item], identities });
  assert.deepEqual(await result, { kind: "confirmed", target: "\0ff/draft" });
  assert.deepEqual(await fs.readdir(folder), []);
});

test("a Linux folder launched by its bytes reopens at the same key", { skip: process.platform !== "linux", timeout: 5000 }, async () => {
  const home = await mkdtemp(join(dir, "restore-"));
  const user = join(home, "files");
  await mkdir(user);
  const folder = Buffer.concat([Buffer.from(user + "/"), Buffer.of(255)]);
  await mkdir(folder);
  await mkdir(join(user, "�"));
  await mkdir(join(user, "\\xFF"));
  let key;
  await visit(home, { paths: [new Uint8Array(folder)] }, async window => {
    assert.equal(window.get().path, "\0ff");
    key = window.key;
  });
  await visit(home, { key }, async window => {
    assert.equal(window.key, key);
    assert.equal(window.get().path, "\0ff");
  });
});

test("Kit routes two choosers independently through matching, Replace and delivery", { skip, timeout: 5000 }, async t => {
  const { session, user } = await windowlessSession(t);
  const folder = Buffer.concat([Buffer.from(user + "/"), Buffer.of(255)]);
  const names = [Buffer.of(255), Buffer.from("\\xFF")];
  await mkdir(folder);
  for (const name of names) await writeFile(Buffer.concat([folder, Buffer.from("/"), name]), "");
  const parent = await fs.open(folder);
  const proof = await identifyEntries(parent, names).finally(() => parent.close());

  // Run Kit's real request reader and opaque-choice handoff. Only the host
  // connection, matching and pin answers are controlled here.
  const previous = globalThis.__kitHost;
  let matching = Promise.withResolvers();
  const pins = [];
  const replies = [];
  const settled = new Map();
  let deliver, offered, activity, capabilities;
  globalThis.__kitHost = {
    identifyEntries: previous.identifyEntries,
    serveFileRequests(serves, dispatch) { capabilities = serves; deliver = dispatch; return 1; },
    stopFileRequests() {},
    takeFileRequest() { return JSON.stringify(offered); },
    listFileRequests(_, question, ids, waiting) { activity = ids.map((id, i) => [id, waiting[i]]); },
    settleFileRequest(...args) { replies.push(args); settled.get(args[0]).resolve(); },
    MatchCancel: class { cancel() {} },
    matchFilters: () => matching.promise,
    async pinChoice(id, picked) {
      pins.push({ id, picked });
      return { kind: "pinned", attempt: pins.length };
    },
  };
  const service = fileRequestServer(session);
  const stop = serveFileRequests(service.server);
  t.after(() => { stop(); globalThis.__kitHost = previous; });
  const changes = [];
  const unsubscribe = service.subscribe(() => changes.push(service.get().map(view => view.id)));
  function ask(request) {
    offered = {
      appId: "org.example.Editor", appName: "Editor", parent: "example", title: "Attach", acceptLabel: "Add",
      isModal: true, folder: null, file: null, name: null, filters: [], filter: null, ...request,
    };
    settled.set(request.id, Promise.withResolvers());
    deliver(JSON.stringify({ event: "request", id: request.id }));
  }
  function active() {
    deliver(JSON.stringify({ event: "alive", question: 1 }));
    return activity;
  }
  assert.deepEqual(capabilities, ["openFiles", "openSeveralFiles", "openFolders", "openSeveralFolders", "save", "filters", "access"]);
  ask({ id: "a", kind: "open", folder: [...folder], allowsSeveral: true, access: "read",
    filters: [{ name: "All", kinds: [], patterns: ["*"] }], filter: 0 });
  ask({ id: "b", kind: "save", name: "note", parent: null, isModal: false });
  const [a, b] = service.get();
  assert.equal(a.parent.handle, "example");
  assert.equal(a.app.name, "Editor");
  assert.equal(a.title, "Attach");
  assert.equal(a.acceptLabel, "Add");
  assert.ok(a.isModal && a.allowsSeveral);
  assert.equal(b.parent, undefined);
  assert.equal(b.isModal, false);
  assert.deepEqual(active(), [["a", false], ["b", false]]);
  const [open, save] = await chooserWindows(a, b);
  open.shown();
  const [files, draft] = await Promise.all([listed(a.dialog), listed(b.dialog)]);
  assert.equal(files.isMatching, true);
  assert.deepEqual(active(), [["a", true], ["b", false]]);
  save.shown();
  assert.equal(await save.confirm(draft), "askReplace");
  assert.equal(pins.length, 0);
  const handoff = [];
  b.dialog.subscribe(() => { if (!b.dialog.get()) handoff.push(active()); });
  await save.confirm(draft, "replace");
  await settled.get("b").promise;
  assert.deepEqual(handoff, [[["a", true], ["b", false]]]);
  assert.deepEqual(active(), [["a", true]]);
  assert.equal(pins[0].picked.mayBeNew, true);
  assert.equal(pins[0].picked.names[0].toString(), "note");
  assert.ok(pins[0].picked.shown[0].identity.length);
  matching.resolve(Uint8Array.of(2, 2));
  const ready = Promise.withResolvers();
  a.dialog.subscribe(() => { if (!a.dialog.get()?.isMatching) ready.resolve(); });
  await ready.promise;
  a.dialog.update(a.dialog.get(), { selected: ["\0ff", "\\xFF"] });
  assert.equal(a.dialog.get().access, "read");
  a.dialog.setAccess(a.dialog.get(), "save");
  await open.confirm(a.dialog.get());
  await settled.get("a").promise;
  assert.deepEqual(replies, [["b", "chosen", 1, undefined, undefined], ["a", "chosen", 2, 0, "save"]]);
  assert.deepEqual(Buffer.from(pins[1].picked.folder), folder);
  assert.deepEqual(pins[1].picked.names, names);
  assert.deepEqual(pins[1].picked.folderShown.identity, proof.directory.identity);
  assert.deepEqual(pins[1].picked.shown.map(item => item.identity), proof.entries.map(item => item.identity));
  assert.deepEqual(active(), []);
  assert.deepEqual(changes, [["a"], ["a", "b"], ["a", "b"], ["a"], ["a"], []]);
  unsubscribe();

  matching = Promise.withResolvers();
  ask({ id: "c", kind: "open", allowsSeveral: false, filters: [{ name: "All", kinds: [], patterns: ["*"] }] });
  const [c] = service.get();
  c.presented();
  assert.ok((await listed(c.dialog)).isMatching);
  assert.deepEqual(active(), [["c", true]]);
  c.dialog.cancel();
  await settled.get("c").promise;
  matching.resolve(undefined);
  assert.deepEqual(replies.at(-1), ["c", "canceled"]);
  assert.equal(pins.length, 2);
  assert.deepEqual(service.get(), []);
});

function chooserTurn() {
  const caller = new AbortController();
  const pins = [];
  const released = [];
  let next = Promise.withResolvers();
  const turn = {
    signal: caller.signal,
    pinChoice(picked) {
      const pin = Promise.withResolvers();
      pins.push(picked);
      next.resolve(pin.resolve);
      next = Promise.withResolvers();
      return pin.promise;
    },
    releaseChoice() { released.push(pins.length); },
  };
  return { caller, pins, released, turn, next: () => next.promise };
}

test("folder requests keep refusals open and release a current folder pin on caller loss", { timeout: 5000 }, async t => {
  const identify = async (_, names) => ({ directory: identified(1), entries: names.map(() => identified(2)) });
  const { session, user } = await windowlessSession(t, identify);
  await fs.symlink("Work", join(user, "Link"));
  const { server, get } = fileRequestServer(session);
  const { caller, pins, released, turn, next } = chooserTurn();
  const answer = server.choose({ id: "one", kind: "open", picks: "folders", allowsSeveral: true, filters: [], access: "read" }, turn);
  const [view] = get();
  const { dialog } = view;
  const [input] = await chooserWindows(view);
  input.shown();
  await input.confirm(await listed(dialog));
  for (const selected of [["note"], ["Link"], ["Work", "Link"], ["Work", "note"], ["Work", "Work"]]) {
    await input.confirm(dialog.update(dialog.get(), { selected }));
  }
  assert.deepEqual(pins, [], "Home, files, links and repeated rows never reach pinChoice");
  const first = next();
  const checking = input.confirm(dialog.update(dialog.get(), { selected: ["Work"] }));
  const refused = { kind: "notAllowed", items: [0] };
  (await first)(refused);
  await checking;
  assert.equal(get()[0].check, refused);
  assert.equal(dialog.get().access, "read");
  dialog.update(dialog.get(), { path: "Work" });
  const second = next();
  const pending = input.confirm(await listed(dialog));
  const finish = await second;
  assert.equal(Buffer.from(pins[1].folder).toString(), join(user, "Work"));
  assert.deepEqual(pins[1].items, [{ name: Buffer.alloc(0), identity: pins[1].folderIdentity }]);
  caller.abort();
  finish({ kind: "pinned", choice: {} });
  await pending;
  assert.deepEqual(await answer, { kind: "canceled" });
  assert.deepEqual(released, [2]);
  assert.deepEqual(get(), []);
});

test("an unreadable item holds the entire Open selection until a fresh confirmation", { timeout: 5000 }, async t => {
  const identify = async (_, names) => ({ directory: identified(1), entries: names.map(() => identified(2)) });
  const { session, user } = await windowlessSession(t, identify);
  await writeFile(join(user, "second"), "");
  const { server, get } = fileRequestServer(session);
  const { pins, released, turn, next } = chooserTurn();
  const result = server.choose({ ...several, filters: [], access: "read" }, turn);
  const { dialog } = get()[0];
  const [input] = await chooserWindows(get()[0]);
  input.shown();
  const first = next();
  const old = input.confirm(dialog.update(await listed(dialog), { selected: ["note"] }));
  const late = await first;
  const selected = dialog.update(dialog.get(), { selected: ["second", "note"] });
  const second = next();
  const pending = input.confirm(selected);
  const answer = await second;
  late({ kind: "notReadable", items: [0] });
  await old;
  assert.deepEqual(get()[0].check, { kind: "checking" });
  answer({ kind: "notReadable", items: [1] });
  await pending;
  assert.deepEqual(get()[0].check, { kind: "notReadable", items: [1] });
  assert.equal(dialog.get(), selected);
  assert.equal(dialog.get().access, "read");
  assert.deepEqual(server.active(), [{ id: "files", isWaitingForPerson: true }]);
  assert.deepEqual(pins[1].items.map(item => item.name.toString()), ["second", "note"]);
  await input.input(() => dialog.confirm(selected), "keydown", "repeat");
  assert.equal(pins.length, 2);
  const retry = next();
  const confirmed = input.confirm(selected);
  const finish = await retry;
  assert.deepEqual(get()[0].check, { kind: "checking" });
  assert.deepEqual(pins[2], pins[1]);
  const choice = {};
  finish({ kind: "pinned", choice });
  await confirmed;
  assert.deepEqual(await result, { kind: "chosen", choice, filter: undefined, access: "read" });
  assert.deepEqual(released, [1]);
});

test("desktop confirmation needs its own shown chooser, a fresh input and the original state", { timeout: 5000 }, async t => {
  const { session } = await windowlessSession(t, async () => ({ directory: identified(1), entries: [identified(2)] }));
  const { server, get } = fileRequestServer(session);
  const a = chooserTurn();
  const b = chooserTurn();
  const opening = server.choose({ kind: "open", picks: "files", allowsSeveral: false, id: "a", filters: [] }, a.turn);
  const saving = server.choose({ kind: "save", name: "note", id: "b", filters: [] }, b.turn);
  const [open, save] = get();
  const [first, second] = await chooserWindows(open, save);
  const shown = await listed(open.dialog);
  const selected = open.dialog.update(shown, { selected: ["note"] });
  const draft = await listed(save.dialog);
  first.shown();
  assert.deepEqual(server.active().map(r => r.isWaitingForPerson), [true, false]);
  assert.equal(await second.confirm(draft), undefined);
  second.shown();
  assert.equal(await save.dialog.confirm(draft), undefined);
  const submit = () => save.dialog.confirm(draft);
  for (const [event, early] of [["press", "pointer"], ["dpress", "shown"], ["submit", "focus"],
    ["keydown", "repeat"], ["action", "shown"]]) {
    assert.equal(await second.input(submit, event, early), undefined);
  }
  assert.equal(await second.input(() => Promise.resolve().then(submit)), undefined);
  assert.equal(await second.input(submit, "submit"), "askReplace");
  const replace = () => save.dialog.confirm(draft, "replace");
  await second.input(replace, "keydown", "repeat");
  save.dialog.update(draft, { name: "other" });
  const same = save.dialog.update(save.dialog.get(), { name: "note" });
  await second.input(replace);
  await second.confirm(same, "replace");
  assert.equal(b.pins.length, 0);
  assert.equal(await second.confirm(same), "askReplace");

  const pin = a.next();
  const pending = first.input(() => open.dialog.confirm(selected), "dpress");
  const finish = await pin;
  await first.input(() => open.dialog.confirm(selected), "keydown", "repeat");
  assert.equal(a.pins.length, 1);
  assert.equal(b.pins.length, 0);
  second.escape();
  assert.equal(save.dialog.get(), undefined);
  assert.equal((await saving).kind, "canceled");
  assert.equal(open.dialog.get(), selected);
  finish({ kind: "pinned", choice: {} });
  await pending;
  assert.equal((await opening).kind, "chosen");
});

test("desktop confirmation rejects a previous window's frame after immediate id reuse", { timeout: 5000 }, async t => {
  const { session } = await windowlessSession(t, async () => ({ directory: identified(1), entries: [identified(2)] }));
  const { server, get } = fileRequestServer(session);
  const request = { kind: "save", name: "note", id: "same", filters: [] };
  const a = chooserTurn();
  const first = server.choose(request, a.turn);
  const [old] = get();
  const [before] = await chooserWindows(old);
  const prior = await listed(old.dialog);
  a.caller.abort();
  const b = chooserTurn();
  const second = server.choose(request, b.turn);
  const [next] = get();
  const [after] = await chooserWindows(next);
  assert.notEqual(next.windowKey, old.windowKey);
  assert.notEqual(before.root, after.root);
  before.shown();
  assert.equal(server.active()[0].isWaitingForPerson, false);
  const draft = await listed(next.dialog);
  assert.equal(await after.confirm(draft), undefined);
  after.shown();
  assert.equal(await after.confirm(prior), undefined);
  assert.equal(await after.input(() => next.dialog.confirm(draft), "action"), "askReplace");
  after.input(next.dialog.cancel, "press", "shown");
  assert.equal(next.dialog.get(), undefined);
  assert.deepEqual(await Promise.all([first, second]), [{ kind: "canceled" }, { kind: "canceled" }]);
  assert.deepEqual([a.pins.length, b.pins.length], [0, 0]);
});

test("only the current pin of a draft can win, and a slow check keeps Cancel available", { timeout: 5000 }, async t => {
  const { session } = await windowlessSession(t, async () => ({ directory: identified(1), entries: [{ kind: "missing" }] }));
  const { server, get } = fileRequestServer(session);
  const { pins, released, turn, next } = chooserTurn();
  const result = server.choose({ kind: "save", name: "draft", id: "a", filters: [] }, turn);
  const [view] = get();
  const { dialog } = view;
  const [input] = await chooserWindows(view);
  input.shown();
  const draft = await listed(dialog);
  const old = next();
  const checking = input.confirm(draft);
  const finishOld = await old;
  assert.deepEqual(server.active(), [{ id: "a", isWaitingForPerson: true }]);
  dialog.update(draft, { name: "another" });
  dialog.update(dialog.get(), { name: "draft" });
  assert.deepEqual(released, [1]);
  const retry = next();
  const second = input.confirm(dialog.get());
  (await retry)({ kind: "noAnswer" });
  await second;
  const failed = get()[0];
  assert.equal(failed.dialog, view.dialog);
  assert.equal(failed.presented, view.presented);
  assert.equal(failed.windowKey, view.windowKey);
  assert.deepEqual(failed.check, { kind: "noAnswer" });
  assert.equal(view.check, undefined);
  const winner = next();
  const confirmed = input.confirm(dialog.get());
  const finish = await winner;
  const waiting = get();
  assert.equal(waiting[0].check.kind, "checking");
  finishOld({ kind: "changed", items: [0] });
  await checking;
  assert.equal(get(), waiting);
  assert.deepEqual(failed.check, { kind: "noAnswer" });
  assert.deepEqual(server.active(), [{ id: "a", isWaitingForPerson: true }]);
  const choice = {};
  finish({ kind: "pinned", choice });
  await confirmed;
  const response = await result;
  assert.equal(response.kind, "chosen");
  assert.equal(response.choice, choice);
  assert.equal(pins.length, 3);
  assert.deepEqual(pins[2].items, [{ name: Buffer.from("draft"), identity: { kind: "missing" } }]);
  assert.deepEqual(released, [1]);
});

for (const refusal of [{ kind: "noAnswer" }, { kind: "noRoom", items: [0] }, { kind: "roomUnknown", items: [0] }]) {
  test("Save keeps the original evidence but needs a fresh Replace after " + refusal.kind, { timeout: 5000 }, async t => {
    const identify = t.mock.fn(async () => ({ directory: identified(1), entries: [identified(2)] }));
    const { session } = await windowlessSession(t, identify);
    const { server, get } = fileRequestServer(session);
    const { pins, released, turn, next } = chooserTurn();
    const result = server.choose({ kind: "save", name: "note", id: "a", filters: [] }, turn);
    const { dialog } = get()[0];
    const [input] = await chooserWindows(get()[0]);
    input.shown();
    const shown = await listed(dialog);
    assert.equal(await input.confirm(shown), "askReplace");
    const started = next();
    const pending = input.confirm(shown, "replace");
    const answer = await started;
    // A repeated press must neither cancel a pending check nor start another.
    await input.confirm(shown, "replace");
    assert.equal(pins.length, 1);
    assert.deepEqual(released, []);
    answer(refusal);
    await pending;
    await input.confirm(shown, "replace");
    assert.deepEqual(get()[0].check, refusal);
    assert.equal(dialog.get(), shown);
    assert.equal(dialog.reviewFor(shown), undefined);
    assert.equal(await input.confirm(shown), "askReplace");
    assert.equal(pins.length, 1);
    const second = next();
    const retry = input.confirm(shown, "replace");
    (await second)({ kind: "pinned", choice: {} });
    await retry;
    assert.equal((await result).kind, "chosen");
    assert.equal(identify.mock.callCount(), 1);
    assert.equal(pins[1].items[0].identity, pins[0].items[0].identity);
  });
}

test("a changed Save retires Replace before reload and respects an edit or caller loss", { timeout: 5000 }, async t => {
  const { session } = await windowlessSession(t, async () => ({ directory: identified(1), entries: [identified(2)] }));
  const { server, get } = fileRequestServer(session);
  for (const id of ["edit", "cancel"]) {
    const { caller, turn, next, pins, released } = chooserTurn();
    const result = server.choose({ id, kind: "save", name: "note", filters: [] }, turn);
    const { dialog } = get()[0];
    const [input] = await chooserWindows(get()[0]);
    input.shown();
    const shown = await listed(dialog);
    assert.equal(await input.confirm(shown), "askReplace");
    const started = next();
    const pending = input.confirm(shown, "replace");
    const pin = await started;
    const entered = Promise.withResolvers();
    const gate = Promise.withResolvers();
    const refresh = t.mock.method(session.cache, "prepareForOpen", () => { entered.resolve(); return gate.promise; });
    pin({ kind: "changed", items: [0] });
    await entered.promise;
    refresh.mock.restore();
    await input.confirm(shown, "replace");
    assert.equal(pins.length, 1);
    if (id === "edit") dialog.update(dialog.get(), { name: "other" });
    else caller.abort();
    const current = dialog.get();
    gate.resolve();
    await pending;
    assert.equal(dialog.get(), current);
    assert.equal(get()[0]?.check, undefined);
    if (id === "edit") {
      assert.equal(current.name, "other");
      assert.equal(dialog.reviewFor(current), undefined);
      dialog.cancel();
    }
    assert.deepEqual(await result, { kind: "canceled" });
    assert.deepEqual(released, []);
  }
});

test("caller loss, local Cancel and shutdown retire pins without confusing the next request", { timeout: 5000 }, async t => {
  const { session } = await windowlessSession(t, async () => ({ directory: identified(1), entries: [identified(2)] }));
  const { server, get } = fileRequestServer(session);
  const request = { id: "a", kind: "open", picks: "files", allowsSeveral: false, filters: [] };
  await assert.rejects(server.choose({ ...request, picks: "either" }, chooserTurn().turn));
  await assert.rejects(server.choose({ ...request, picks: "folders", access: "other" }, chooserTurn().turn));
  await assert.rejects(server.choose({ ...request, access: "other" }, chooserTurn().turn));
  await assert.rejects(server.choose({ ...request, kind: "save", access: "save" }, chooserTurn().turn));
  await assert.rejects(server.choose({ ...request, kind: "saveSeveral" }, chooserTurn().turn));
  let previous;
  for (const reason of ["lost", "cancel", "shutdown"]) {
    const { caller, turn, next, released } = chooserTurn();
    const result = server.choose(request, turn);
    const [view] = get();
    previous?.presented();
    assert.deepEqual(server.active(), [{ id: "a", isWaitingForPerson: false }]);
    const [input] = await chooserWindows(view);
    input.shown();
    previous = view;
    const { dialog } = view;
    dialog.update(await listed(dialog), { selected: ["note"] });
    const started = next();
    const checking = input.confirm(dialog.get());
    const finish = await started;
    if (reason === "lost") caller.abort();
    else if (reason === "cancel") dialog.cancel();
    else host.finish("quit");
    assert.deepEqual(get(), []);
    assert.deepEqual(server.active(), reason === "lost" ? [] : [{ id: "a", isWaitingForPerson: false }]);
    if (reason === "shutdown") await assert.rejects(result, /did not finish/);
    else assert.deepEqual(await result, { kind: "canceled" });
    finish({ kind: "pinned", choice: {} });
    await checking;
    assert.deepEqual(released, [1]);
    assert.deepEqual(server.active(), []);
  }
});

test("a held Open choice is released once on Cancel during refresh or caller loss at close", { timeout: 5000 }, async t => {
  const { session } = await windowlessSession(t, async () => ({ directory: identified(1), entries: [identified(2)] }));
  const { server, get } = fileRequestServer(session);
  for (const id of ["refresh", "close"]) {
    const { caller, turn, next, released } = chooserTurn();
    const result = server.choose({ id, kind: "open", picks: "files", allowsSeveral: false, filters: [] }, turn);
    const [view] = get();
    const { dialog } = view;
    const [input] = await chooserWindows(view);
    input.shown();
    dialog.update(await listed(dialog), { selected: ["note"] });
    const started = next();
    const checking = input.confirm(dialog.get());
    const pin = await started;
    const entered = Promise.withResolvers();
    const gate = Promise.withResolvers();
    const refresh = t.mock.method(session.cache, "prepareForOpen", () => { entered.resolve(); return gate.promise; });
    pin({ kind: "pinned", choice: {} });
    await entered.promise;
    refresh.mock.restore();
    assert.deepEqual(server.active(), [{ id, isWaitingForPerson: true }]);
    if (id === "refresh") dialog.cancel();
    else dialog.subscribe(() => { if (!dialog.get()) caller.abort(); });
    gate.resolve();
    await checking;
    assert.deepEqual(await result, { kind: "canceled" });
    assert.deepEqual(released, [1]);
    assert.deepEqual(get(), []);
    assert.deepEqual(server.active(), []);
  }
});

test("a broken subscriber cannot lose a new turn that reuses a just-ended id", { timeout: 5000 }, async t => {
  const { session } = await windowlessSession(t, async () => ({ directory: identified(1), entries: [identified(2)] }));
  const { server, get, subscribe } = fileRequestServer(session);
  const observed = [];
  subscribe(() => { throw new Error("broken subscriber"); });
  subscribe(() => observed.push(get()[0]));
  const request = { id: "one", kind: "open", picks: "files", allowsSeveral: false, filters: [] };
  const first = chooserTurn();
  const old = server.choose(request, first.turn);
  const [a] = get();
  a.presented();
  first.caller.abort();
  const next = chooserTurn();
  const current = server.choose(request, next.turn);
  const [b] = get();
  assert.deepEqual(await old, { kind: "canceled" });
  a.presented();
  assert.deepEqual(server.active(), [{ id: "one", isWaitingForPerson: false }]);
  b.presented();
  assert.deepEqual(server.active(), [{ id: "one", isWaitingForPerson: true }]);
  b.dialog.cancel();
  assert.deepEqual(await current, { kind: "canceled" });
  assert.deepEqual(observed, [a, undefined, b, undefined]);
  assert.deepEqual(server.active(), []);
});

test("a changed draft retires the exact failed check and superseded replies stay silent", { timeout: 5000 }, async t => {
  const { session } = await windowlessSession(t, async () => ({ directory: identified(1), entries: [{ kind: "missing" }] }));
  const { server, get } = fileRequestServer(session);
  const { turn, next, released } = chooserTurn();
  const result = server.choose({ kind: "save", name: "draft", id: "a", filters: [] }, turn);
  const { dialog } = get()[0];
  const [input] = await chooserWindows(get()[0]);
  input.shown();
  await listed(dialog);
  for (const reply of [{ kind: "changed", items: [0] }, { kind: "notAllowed", items: [0] },
    { kind: "folderUnavailable" }, { kind: "superseded" }]) {
    const started = next();
    const pending = input.confirm(dialog.get());
    (await started)(reply);
    await pending;
    assert.deepEqual(get()[0].check, reply.kind === "superseded" ? undefined : reply);
    dialog.update(dialog.get(), { name: dialog.get().name + "2" });
    assert.equal(get()[0].check, undefined);
  }
  dialog.cancel();
  assert.deepEqual(await result, { kind: "canceled" });
  assert.deepEqual(released, []);
});

// Kit says why a window closes. "quit" is not the person closing that window.
async function quitSession(t, options = { windowless: true }) {
  const session = await sizeSession(t, { retired: true, ...options });
  const { user, shown } = session;
  await mkdir(join(user, "Other"), { recursive: true });
  await act(async () => { host.launch(activate); await shown; });
  const first = [...host.windows.values()][0];
  const second = await newWindow(first);
  await act(() => second.window.update({ path: "Work" }));
  await act(() => second.window.view.set("icons"));
  await act(() => second.resize({ width: 759, height: 509 }));
  await act(() => first.resize({ width: 819, height: 549 }));
  // Work is in front, Home behind it.
  await act(() => { first.window.activate(); second.window.activate(); });
  return { ...session, first, second };
}

// As the desktop does it: one window at a time, the next one taking the focus.
async function quitAll(...surfaces) {
  for (const [index, surface] of surfaces.entries()) {
    await act(() => surface.close("quit"));
    await act(() => { surfaces[index + 1]?.window?.activate(); });
  }
}

// A request beside kept windows takes a few turns, each flushed by act.
async function settle(count) {
  const isThere = () => host.windows.size === count
    && [...host.windows.values()].every(surface => surface.window);
  for (let i = 0; !isThere() && i < 200; i++) {
    await act(() => delay(5));
  }
  assert.ok(isThere(), `${host.windows.size} windows instead of ${count}`);
}

// An opening that brings windows back, and the answer the desktop raises.
async function reopen(launch, count) {
  let reply;
  await act(() => { reply = host.launch(launch); });
  await settle(count);
  return reply;
}

const state = surface => [surface.id, surface.window.get().path, surface.window.view.get(), surface.initialSize];
const expected = ({ first, second }) => [
  [second.id, "Work", "icons", { width: 759, height: 509 }],
  [first.id, "", "list", { width: 819, height: 549 }],
];

for (const frontFirst of [true, false]) {
  test(`Quit keeps every open window for the next opening, and no closed one, front closed first ${frontFirst}`,
    { timeout: 5000 }, async t => {
      const session = await quitSession(t);
      const { windows, first, second } = session;
      const third = await newWindow(second);
      await act(() => third.close("closed"));
      await act(() => second.window.activate());
      const want = expected(session);
      await quitAll(...frontFirst ? [second, first] : [first, second]);
      assert.equal(host.windows.size, 0);
      assert.equal(windows.keys().length, 2);

      host.raised = [];
      assert.equal(await reopen(activate, 2), second.id);
      assert.deepEqual([...host.windows.values()].map(state), want);
      assert.deepEqual(host.raised.slice(-2), [first.id, second.id]);

      // Nothing is left over for a later opening, and a close is a close again.
      const [front, behind] = [...host.windows.values()];
      await act(() => front.close("closed"));
      await act(() => behind.close("closed"));
      assert.deepEqual(windows.keys(), []);
      await reopen(activate, 1);
      assert.deepEqual([...host.windows.values()].map(surface => surface.window.get().path), [""]);
    });
}

test("a second Quit keeps the windows again", { timeout: 5000 }, async t => {
  const session = await quitSession(t);
  const want = expected(session);
  await quitAll(session.second, session.first);
  await reopen(activate, 2);
  await quitAll(...host.windows.values());
  await reopen(activate, 2);
  assert.deepEqual([...host.windows.values()].map(state), want);
});

for (const end of ["closed by Quit", "the app's own quit"]) {
  test("kept windows come back to a new process after " + end, { timeout: 5000 }, async t => {
    const session = await quitSession(t);
    const { db, user, first, second } = session;
    const want = expected(session);
    if (end === "closed by Quit") {
      await quitAll(second, first);
    } else {
      await act(() => host.finish("quit"));
    }
    // A sign-out in between. The desktop forgot the windows at the Quit.
    await act(() => host.render(null));
    host.finish("ended");
    assert.equal(db.raw.isOpen ?? false, false);
    const again = await openFilesDb();
    await act(() => startFiles(user, again));
    await reopen(activate, 2);
    assert.deepEqual([...host.windows.values()].map(state), want);
  });
}

for (const isInNewWindow of [true, false]) {
  test(`a folder asked for after Quit comes first, with the kept windows beside it, new window ${isInNewWindow}`,
    { timeout: 5000 }, async t => {
      const session = await quitSession(t);
      const { windows, user, first, second } = session;
      await quitAll(second, first);
      host.raised = [];
      const reply = reopen({ kind: "open", paths: [join(user, "Other")], isInNewWindow }, 3);
      await reply;
      const [asked, ...kept] = [...host.windows.values()];
      assert.equal(await reply, asked.id);
      assert.equal(asked.window.get().path, "Other");
      assert.deepEqual(kept.map(state), expected(session));
      assert.equal(windows.keys().length, 3);
      assert.deepEqual(host.raised.slice(-3), [first.id, second.id, asked.id]);
    });
}

test("a missing folder asked for after Quit still brings the kept windows back", { timeout: 5000 }, async t => {
  const session = await quitSession(t);
  await quitAll(session.second, session.first);
  await reopen({ kind: "open", paths: [join(session.user, "missing")] }, 2);
  assert.deepEqual([...host.windows.values()].map(state), expected(session));
});

test("another app's file dialog after Quit opens alone, and the next opening brings the windows back",
  { timeout: 5000 }, async t => {
    const session = await quitSession(t);
    await quitAll(session.second, session.first);
    const caller = new AbortController();
    const chooser = session.session.requestDialog({ kind: "open" }, caller.signal);
    await act(() => listed(chooser));
    assert.equal(host.windows.size, 0);
    caller.abort();
    await reopen(activate, 2);
    assert.deepEqual([...host.windows.values()].map(state), expected(session));
  });

test("Show in Files after Quit shows the item first, with the kept windows beside it", { timeout: 5000 }, async t => {
  let show;
  const identify = async (_, names) => ({
    directory: identified(1), entries: names.map(name => identified(name === "note" ? 2 : 3)),
  });
  const session = await windowlessSession(t, identify, serve => { show = serve; return () => {}; });
  const { user } = session;
  await act(() => session.session.open());
  const first = [...host.windows.values()][0];
  const second = await newWindow(first);
  await act(() => second.window.update({ path: "Work" }));
  await act(() => { second.window.activate(); });
  await quitAll(second, first);
  let reply;
  await act(() => {
    const entry = { kind: "identified", identity: Uint8Array.of(1) };
    const item = { kind: "identified", identity: Uint8Array.of(2) };
    reply = show({ folder: "", name: "note", was: { folder: entry, item } },
      { signal: new AbortController().signal, comeForward: () => true });
  });
  // The test renderer cannot acknowledge a native frame.
  assert.deepEqual(await reply, { kind: "unconfirmed", reason: "noAnswer" });
  await settle(3);
  const [asked, ...kept] = [...host.windows.values()];
  assert.deepEqual(asked.window.get().selected, ["note"]);
  assert.deepEqual(kept.map(surface => surface.id), [second.id, first.id]);
  assert.deepEqual(host.raised.slice(-3), [first.id, second.id, asked.id]);
});

test("Quit while a kept window is still loading keeps it", { timeout: 5000 }, async t => {
  const session = await quitSession(t);
  const { windows, first, second } = session;
  await quitAll(second, first);
  const release = holdRead(t, session.session, "prepareForOpen");
  await act(async () => { host.launch(activate); });
  const loading = [...host.windows.values()];
  assert.deepEqual(loading.map(surface => surface.id), [second.id, first.id]);
  for (const surface of loading) {
    await act(() => surface.close("quit"));
  }
  await act(async () => { release(); });
  assert.equal(host.windows.size, 0);
  assert.equal(windows.keys().length, 2);
  await reopen(activate, 2);
  assert.deepEqual([...host.windows.values()].map(state), expected(session));
});

test("a Quit drops a temporary window", { timeout: 5000 }, async t => {
  const { db, session, windows, key, show } = await transferSession(t);
  await show();
  await act(() => session.open(key));
  const original = host.windows.get(key);
  original.window.activate();
  const peer = await openPeer(db);
  t.after(() => peer.raw.close());
  db.raw.exec("PRAGMA busy_timeout = 0");
  peer.raw.exec("BEGIN IMMEDIATE");
  await act(() => original.onNewWindow());
  const ready = nextDraw(2);
  await act(async () => { original.dialog.alternate.onPress(); await ready; });
  const temporary = host.window;
  assert.equal(temporary.isRestorable, false);
  peer.raw.exec("ROLLBACK");
  await quitAll(temporary, original);
  assert.equal(host.windows.size, 0);
  await reopen(activate, 1);
  assert.deepEqual([...host.windows.keys()], [key]);
  assert.deepEqual(windows.keys(), [key]);
});

test("kept windows come back though the run that kept them crashed later", { timeout: 5000 }, async t => {
  const folder = await mkdtemp(join(dir, "runs-"));
  const before = globalThis.__kitRun;
  globalThis.__kitRun = { is: { folder, run: "current", written: "[]", isClosing: false } };
  t.after(() => { globalThis.__kitRun = before; });
  assert.ok(writeRecord(folder, "crash.json", "prior", ["another"]));
  const { db, windows } = await sizeSession(t, { windowless: true, retired: true });
  const prior = new FilesWindows(db, "prior");
  const work = prior.create("Work");
  prior.keepForQuit(work, 0);
  await reopen(activate, 1);
  assert.deepEqual([...host.windows.values()].map(surface => surface.window.get().path), ["Work"]);
  assert.deepEqual(windows.keys(), [work]);
});

test("a Quit canceled for an unfinished copy loses no window, and a later close is a close", { timeout: 5000 }, async t => {
  const work = [];
  t.mock.method(host, "setUnfinishedWork", value => { work.push(value); return true; });
  const { session, windows, queue, start, show } = await transferSession(t);
  await show();
  await act(() => session.open());
  await act(() => { start("private"); });
  await act(() => work.at(-1).onQuitRequest());
  await act(() => queue.answerQuit(queue.snapshot().quit, "cancel"));
  const before = windows.keys();
  assert.equal(before.length, 2);
  assert.equal(host.windows.size, 1);
  await act(() => host.close("closed"));
  assert.equal(windows.keys().length, 1);
});

// The launch actions open-trash and empty-trash (T3208). The view is a stand-in: what it does
// with a request is checked in trashView.test.mjs.
const trashAction = name => ({ kind: "action", name });

// An opening window is drawn between two flushes, so its answer is not awaited inside one.
async function settled(answer) {
  let isDone = false;
  let value;
  void Promise.resolve(answer).then(result => { isDone = true; value = result; });
  for (let i = 0; !isDone && i < 400; i++) await act(() => new Promise(resolve => setTimeout(resolve, 5)));
  assert.ok(isDone, "no answer to the launch");
  return value;
}

async function ask(name) {
  let answer;
  await act(async () => { answer = host.launch(trashAction(name)); });
  return settled(answer);
}

const shownWindows = () => [...host.windows].map(([id, surface]) => ({
  id, path: surface.window?.get().path, isWanted: surface.trash?.isEmptyWanted(),
}));

for (const name of ["open-trash", "empty-trash"]) {
  test("with no window, " + name + " opens one on Trash", { timeout: 5000 }, async t => {
    const { windows, session } = await windowlessSession(t);
    assert.equal(typeof session.trashState.follow, "function");
    const id = await ask(name);
    assert.deepEqual(shownWindows(), [{ id, path: "/trash", isWanted: name === "empty-trash" }]);
    assert.deepEqual(windows.keys().map(key => windows.get(key).path), ["/trash"]);
  });
}

test("a Trash action leaves the other windows alone, and brings forward the one on Trash", { timeout: 5000 }, async t => {
  const { session, windows } = await windowlessSession(t);
  await act(() => session.open());
  const [folder] = host.windows.values();
  await act(() => folder.navigation.go("Work"));
  const id = await ask("open-trash");
  const both = [{ id: folder.id, path: "Work", isWanted: false }, { id, path: "/trash", isWanted: false }];
  assert.deepEqual(shownWindows(), both);
  assert.equal(await ask("open-trash"), id);
  assert.equal(await ask("empty-trash"), id);
  assert.deepEqual(shownWindows(), [both[0], { ...both[1], isWanted: true }]);
  // Asking or emptying, that window comes forward and is asked nothing more.
  const trash = host.windows.get(id).trash;
  await act(() => { trash.forget(); trash.isBusy = true; });
  assert.equal(await ask("empty-trash"), id);
  assert.equal(await ask("open-trash"), id);
  assert.deepEqual(shownWindows(), both);
  assert.equal(windows.keys().length, 2);

  // A window that has left Trash is not one that shows it.
  trash.isBusy = false;
  await act(() => host.windows.get(id).navigation.go(""));
  const next = await ask("open-trash");
  assert.notEqual(next, id);
  assert.equal(host.windows.size, 3);
});

test("further Trash actions before the window has drawn bring the same one forward", { timeout: 5000 }, async t => {
  const { session, windows } = await windowlessSession(t);
  const release = holdRead(t, session, "prepareForOpen");
  let first, second;
  await act(async () => { first = host.launch(trashAction("empty-trash")); });
  await act(async () => { second = host.launch(trashAction("empty-trash")); });
  await act(async () => { release(); });
  const id = await settled(first);
  assert.equal(await settled(second), id);
  assert.deepEqual(shownWindows(), [{ id, path: "/trash", isWanted: true }]);
  assert.equal(windows.keys().length, 1);
});

test("a request ends with its window: the next one starts with none", { timeout: 5000 }, async t => {
  const { windows } = await windowlessSession(t);
  // The stand-in view never reads Trash, as a window that is still reading it.
  await ask("empty-trash");
  await act(() => host.close());
  assert.equal(host.windows.size, 0);
  assert.deepEqual(windows.keys(), []);
  const id = await ask("open-trash");
  assert.deepEqual(shownWindows(), [{ id, path: "/trash", isWanted: false }]);
});

for (const kept of [["Work", "/trash"], ["/trash", "Work"], ["Work"]]) {
  for (const name of ["open-trash", "empty-trash"]) {
    test(name + " after a Quit brings back the kept windows, Trash in front: " + kept, { timeout: 5000 }, async t => {
      const { windows } = await windowlessSession(t);
      const keys = kept.map(path => windows.create(path));
      keys.forEach((key, position) => windows.keepForQuit(key, position));
      delete host.raised;
      const id = await ask(name);
      await act(() => new Promise(resolve => setTimeout(resolve, 50)));
      const shown = shownWindows();
      assert.deepEqual(shown.map(window => window.path).sort(), [...new Set([...kept, "/trash"])].sort());
      const trash = shown.find(window => window.path === "/trash");
      assert.equal(id, trash.id);
      assert.deepEqual(shown.filter(window => window.isWanted), name === "empty-trash" ? [trash] : []);
      assert.equal(host.raised.at(-1), id);
      // No second window on Trash, and the kept one keeps its row.
      assert.equal(windows.keys().length, new Set([...kept, "/trash"]).size);
      for (const key of keys) assert.ok(windows.keys().includes(key));
    });
  }
}
