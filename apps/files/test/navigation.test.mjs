// Keep the desktop callback, SQLite window, two live dialog requests and
// folder cache. Replace the rendered controls and launcher with a probe.
import assert from "node:assert/strict";
import native from "node:fs";
import fs, { mkdir, mkdtemp, rename, rm } from "node:fs/promises";
import { syncBuiltinESMExports } from "node:module";
import { join } from "node:path";
import { after, test } from "node:test";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";
import { build } from "esbuild";
import { createElement, useLayoutEffect, useRef, useSyncExternalStore } from "react";
import { act, create } from "react-test-renderer";

const app = fileURLToPath(new URL("..", import.meta.url));
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "files-navigation-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "navigation.mjs");
await build({
  stdin: {
    contents: `
      export { LiveDb } from "@rouge-kit/live-query";
      export { startFiles } from "./src/startFiles.tsx";
      export { FilesWindows } from "./src/windowState.ts";
      export { dialogRequest } from "./src/dialogRequest.ts";
      export { folderRows } from "./src/folderRows.ts";
      export { FolderCacheContext } from "./src/useFolder.ts";
      export { useFolderColumn } from "./src/useFolderColumn.ts";
      export { useDialogLinks } from "./src/useDialogLinks.ts";
      export { useNavigation } from "./src/useNavigation.ts";
      export { host } from "navigation-host";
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
    name: "navigation",
    setup(b) {
      b.onResolve({ filter: /^(navigation-host|@rouge-kit\/react|\.\/(?:files|fileDialogs)\.tsx)$/ }, ({ path, importer }) =>
        path === "navigation-host" || /\/(?:startFiles|filesWindow)\.tsx$/.test(importer) ? { path: "host", namespace: "test" } : undefined);
      b.onLoad({ filter: /.*/, namespace: "test" }, () => ({
        resolveDir: app,
        contents: `
          import { useFolder } from "./src/useFolder.ts";
          import { useNavigation } from "./src/useNavigation.ts";
          import { useSidebar } from "./src/useSidebar.ts";
          import { useWindowState } from "./src/useWindowState.ts";
          export { quit, setUnfinishedWork } from "@rouge-kit/react";
          export const host = {};
          export const onLaunch = fn => { host.launch = fn; return () => {}; };
          export const onClosing = fn => { host.finish = fn; return () => {}; };
          export const FileDialogs = () => null;
          export const isWindowlessStart = () => false;
          export const render = element => host.render(element);
          export const log = () => {};
          export const Window = ({ children }) => children;
          export const useViewSize = () => undefined;
          export function Files({ onVisit }) {
            const view = useWindowState();
            const navigation = useNavigation(view, onVisit);
            const sidebar = useSidebar();
            const { snapshot } = useFolder(view.state.path);
            host.browser = { ...view, ...navigation, sidebar, snapshot,
              openFolder: key => navigation.openFolder(key, snapshot) };
            return null;
          }
        `,
      }));
    },
  }],
});
const {
  host, startFiles, LiveDb, FilesWindows, dialogRequest, useNavigation, useDialogLinks, useFolderColumn, FolderCacheContext, folderRows,
} = await import(pathToFileURL(bundle).href);
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

async function until(ready) {
  for (let i = 0; i < 300; i++) {
    if (ready()) return;
    await act(async () => { await delay(10); });
  }
  assert.fail("Expected folder visit did not settle");
}

// History moves immediately. A watch can leave the highlight waiting
// for the returning folder's current rows to reach the browser.
async function waitForListing(session, path) {
  assert.equal(host.browser.state.path, path);
  await until(() => host.browser.snapshot && session.cache.get(path) === host.browser.snapshot);
  assert.equal(host.browser.snapshot.error, undefined);
}

async function fixture(t, identify) {
  const home = await mkdtemp(join(dir, "home-"));
  await mkdir(join(home, "Work/Notes"), { recursive: true });
  await mkdir(join(home, "Photos"));
  const db = await LiveDb.open(":memory:");
  const windows = new FilesWindows(db);
  const dialogs = [];
  let tree, session;
  await act(async () => {
    tree = create(null);
    host.render = element => tree.update(element);
    session = await startFiles(home, db, undefined, identify);
    await session.open();
  });
  t.after(async () => {
    await act(() => {
      for (const { request, dialog } of dialogs) {
        request.cancel();
        dialog.unmount();
      }
      tree.unmount();
    });
    host.finish("ended");
  });
  // A watch can invalidate the preload before the browser's first render.
  // Start row actions only once their actual Home listing is current.
  await waitForListing(session, "");
  const chooser = async (kind, lookup, Child) => {
    const caller = new AbortController();
    const request = dialogRequest(session.cache, kind, caller.signal);
    const out = { request, caller };
    function View({ state }) {
      const update = change => request.update(state, change);
      const navigation = useNavigation({ state, get: request.get, update });
      const links = useDialogLinks(request, state, navigation, session.cache, lookup);
      out.current = { state, update, ...navigation, links };
      return Child && createElement(Child, { state, report: links.show });
    }
    function Mounted() {
      const state = useSyncExternalStore(request.subscribe, request.get);
      return state && createElement(View, { state });
    }
    await act(() => { out.dialog = create(createElement(Mounted)); });
    dialogs.push(out);
    await until(() => out.current?.state.snapshot);
    return out;
  };
  return { home, windows, session, chooser, tree, db };
}

test("a browser and two dialogs can share rows while changing independent choices", async t => {
  const { chooser } = await fixture(t);
  const open = await chooser({ kind: "open" });
  const save = await chooser({ kind: "save", name: "Draft" });
  const listing = view => folderRows(view.state.snapshot, view.state.direction, view.search);
  const home = folderRows(host.browser.snapshot, host.browser.state.direction, host.browser.search);
  assert.equal(listing(open.current), home);
  assert.equal(listing(save.current), home);
  await act(() => open.current.setSearch("work"));
  assert.deepEqual(listing(open.current).rows, [home.byName.get("Work")]);
  assert.equal(listing(save.current), home);
  await act(() => save.current.update({ direction: "descending", selected: ["Work"] }));
  assert.equal(listing(save.current).rows[0].name, "Work");
  await act(() => open.caller.abort());
  assert.equal(save.current.state.name, "Draft");
  assert.deepEqual(save.current.state.selected, ["Work"]);
  assert.deepEqual(host.browser.state.selected, []);
  assert.equal(host.browser.state.direction, "ascending");
  assert.equal(home.rows[0].name, "Photos");
});

test("one browser and two dialogs keep separate history, search, selections and Save draft", async t => {
  const { windows, chooser, session } = await fixture(t);
  const [key] = windows.keys();
  const open = await chooser({ kind: "open" });
  const save = await chooser({ kind: "save", name: "Draft" });
  await act(() => host.browser.update({ selected: ["Photos"] }));
  await act(() => host.browser.setSearch("work"));
  assert.deepEqual(windows.get(key).selected, []);
  await act(() => host.browser.update({ selected: ["Work"] }));
  await act(() => host.browser.go("Work"));
  await act(() => open.current.go("Photos"));
  await act(() => save.current.go("Work/Notes"));
  await until(() => open.current.state.snapshot && save.current.state.snapshot);
  await act(() => save.current.update({ name: "Edited.txt" }));
  await act(() => save.current.setSearch("here"));
  await act(() => save.current.parent());
  await until(() => save.current.state.snapshot);
  assert.equal(save.current.state.path, "Work");
  assert.deepEqual(save.current.state.selected, ["Notes"]);
  assert.equal(save.current.search, "");
  await act(() => save.current.step(-1));
  await until(() => save.current.state.snapshot);
  assert.equal(save.current.search, "here");
  assert.equal(save.current.state.name, "Edited.txt");
  await act(() => save.current.step(1));
  assert.deepEqual(save.current.state.selected, ["Notes"]);
  assert.equal(save.current.state.name, "Edited.txt");
  await act(() => open.current.step(-1));
  assert.equal(open.current.canGoForward, true);
  await act(() => open.current.go("Work"));
  assert.equal(open.current.canGoForward, false);
  assert.deepEqual(windows.keys(), [key]);
  assert.equal(windows.get(key).path, "Work");
  await act(() => host.browser.step(-1));
  assert.equal(host.browser.search, "work");
  await waitForListing(session, "");
  assert.deepEqual(windows.get(key).selected, ["Work"]);
  await act(() => host.browser.step(1));
  assert.equal(host.browser.state.path, "Work");
  assert.equal(open.current.search, "");
  assert.equal(save.current.state.name, "Edited.txt");
});

test("a callback from a previous selection cannot change history or clear the next selection", async t => {
  const { windows, chooser } = await fixture(t);
  const [key] = windows.keys();
  const save = await chooser({ kind: "save", name: "Draft" });
  await act(() => host.browser.go("Work"));
  await act(() => host.browser.update({ selected: ["Notes"] }));
  const old = host.browser;
  await act(() => host.browser.update({ selected: ["other"] }));
  const latest = windows.get(key);
  await act(() => { old.setSearch("stale"); old.step(-1); });
  assert.equal(windows.get(key), latest);
  assert.equal(host.browser.search, "");
  assert.equal(host.browser.canGoForward, false);
  const shown = save.current;
  await act(() => save.current.update({ name: "New draft" }));
  await act(() => shown.go("Photos"));
  assert.equal(save.current.canGoBack, false);
  assert.equal(save.current.state.path, "");
  assert.equal(save.current.state.name, "New draft");
});

test("only the matching row Open may follow its own selection before the next render", async t => {
  await staticFixture(t);
  const before = host.browser;
  await act(() => {
    before.select(["Work"]);
    before.go("Photos");
    before.openFolder("Photos");
  });
  assert.equal(host.browser.state.path, "");
  assert.deepEqual(host.browser.state.selected, ["Work"]);
  assert.equal(host.browser.canGoBack, false);
  await act(() => {
    before.openFolder("Work");
    before.select(["Photos"]);
  });
  assert.equal(host.browser.state.path, "");
  assert.deepEqual(host.browser.state.selected, ["Work"]);

  const selected = host.browser;
  await act(() => {
    selected.select(["Photos"]);
    selected.update({ selected: ["Work"] });
    selected.openFolder("Photos");
  });
  assert.equal(host.browser.state.path, "");
  assert.equal(host.browser.canGoBack, false);
  const home = host.browser;
  await act(() => home.openFolder("Work"));
  await act(() => {
    home.select(["Photos"]);
    home.openFolder("Photos");
  });
  assert.equal(host.browser.state.path, "Work");
  assert.deepEqual(host.browser.state.selected, []);
  await act(() => host.browser.step(-1));
  assert.equal(host.browser.canGoBack, false);
  assert.deepEqual(host.browser.state.selected, ["Work"]);
});

test("refresh prunes changed kinds before Open and keeps the saved identities of the survivors", async t => {
  let generation = 2;
  const identified = id => ({ kind: "identified", identity: Uint8Array.of(id) });
  const identify = async (_, names) => ({
    directory: identified(1),
    entries: names.map(name => identified(name === "Work" ? 5 : name === "Photos" ? generation + 10 : generation)),
  });
  const { home, windows, session, db } = await staticFixture(t, identify);
  const [key] = windows.keys();
  const proof = () => db.get("SELECT selection_proof FROM open_windows WHERE window_key = ?", [key]).selection_proof;
  const refresh = () => act(() => session.cache.invalidate(session.cache.folders.get("")));
  const reopen = async () => {
    const restored = windows.open(key, (state, signal) => session.cache.observeSelection(state, signal, identify));
    await restored.restored;
    const selected = restored.get().selected;
    restored.finish("ended");
    return selected;
  };

  await fs.writeFile(join(home, "Report"), "first");
  await refresh();
  await act(() => host.browser.select(["Report", "Photos", "Work"]));
  await until(() => proof()?.startsWith("{"));
  const original = proof();
  await rename(join(home, "Photos"), join(home, "Elsewhere"));
  await fs.writeFile(join(home, "Photos"), "changed kind");
  await fs.writeFile(join(home, "new"), "saved");
  await rename(join(home, "new"), join(home, "Report"));
  generation++;
  await refresh();
  assert.deepEqual(host.browser.state.selected, ["Report", "Work"]);
  await act(() => host.browser.update({ direction: "descending" }));
  assert.deepEqual(host.browser.get().selected, ["Report", "Work"]);
  assert.equal(proof(), original);
  assert.deepEqual(await reopen(), ["Work"]);

  // Back saves the identities of a new visit. A replacement before that
  // visit can be restored, one after it cannot.
  await act(() => host.browser.go("Work"));
  await act(() => host.browser.step(-1));
  await until(() => proof()?.startsWith("{"));
  assert.deepEqual(await reopen(), ["Report", "Work"]);
  await fs.writeFile(join(home, "new"), "saved again");
  await rename(join(home, "new"), join(home, "Report"));
  generation++;
  await refresh();
  assert.deepEqual(host.browser.state.selected, ["Report", "Work"]);
  assert.deepEqual(await reopen(), ["Work"]);
  await act(() => host.browser.select(["Report"]));
  await until(() => proof()?.startsWith("{"));
  const old = host.browser;
  await rename(join(home, "Report"), join(home, "away"));
  await mkdir(join(home, "Report"));
  generation++;
  await refresh();
  assert.deepEqual(host.browser.get().selected, []);
  await act(() => old.openFolder("Report"));
  assert.equal(host.browser.state.path, "");
  assert.deepEqual(await reopen(), []);
  await rm(join(home, "Report"), { recursive: true });
  await rename(join(home, "away"), join(home, "Report"));
  await refresh();
  assert.deepEqual(host.browser.state.selected, []);
});

test("Back and Forward follow exact kinds across a large selection and abandon a superseded read", async t => {
  const db = await LiveDb.open(":memory:");
  const window = new FilesWindows(db).open();
  const names = ["\0ff", "\\xFF", "�", ...Array.from({ length: 12_000 }, (_, i) => "item" + i)];
  const rows = names.map(name => ({ name, kind: "file" }));
  const home = { entries: rows };
  const work = { entries: [{ name: "Notes", kind: "directory" }] };
  const listings = new Map([["", home], ["Work", work]]);
  let view, tree;
  function Read() {
    const state = useSyncExternalStore(window.subscribe, window.get);
    const navigation = useNavigation({ ...window, state });
    view = { ...navigation, state };
    return null;
  }
  const cache = { get: path => listings.get(path) };
  const render = () => createElement(FolderCacheContext.Provider, { value: cache }, createElement(Read));
  await act(() => { tree = create(render()); });
  t.after(async () => {
    await act(() => tree.unmount());
    window.finish("ended");
    db.raw.close();
  });
  await act(() => view.select(names));
  await act(() => view.go("Work"));
  await act(() => view.select(["Notes"]));
  const changed = { entries: [
    { name: "\0ff", kind: "file" }, { name: "\\xFF", kind: "directory" },
    { name: "�", kind: "other" }, ...rows.slice(4),
  ] };
  listings.set("", changed);
  await act(() => view.step(-1));
  assert.deepEqual(view.state.selected, ["\0ff", ...names.slice(4)]);
  listings.set("Work", { entries: [{ name: "Notes", kind: "file" }] });
  await act(() => view.step(1));
  assert.deepEqual(view.state.selected, []);

  // A cold path is usable immediately. Sorting doesn't withdraw the
  // requested highlight, even when the same listing comes back.
  listings.delete("");
  await act(() => view.step(-1));
  assert.equal(view.state.path, "");
  assert.deepEqual(view.state.selected, []);
  await act(() => window.update({ direction: "descending" }));
  listings.set("", changed);
  await act(() => tree.update(render()));
  assert.deepEqual(view.state.selected, ["\0ff", ...names.slice(4)]);
  assert.equal(view.state.direction, "descending");

  for (const action of ["leave", "search"]) {
    await act(() => view.step(1));
    listings.delete("");
    await act(() => view.step(-1));
    assert.deepEqual(view.state.selected, []);
    await act(() => action === "leave" ? view.step(1) : view.setSearch("item"));
    listings.set("", changed);
    await act(() => tree.update(render()));
    assert.deepEqual(view.state.selected, []);
    assert.equal(view.state.path, action === "leave" ? "Work" : "");
    if (action === "leave") await act(() => view.step(-1));
  }
  assert.equal(view.search, "item");

  // Back can see a warm listing and still render a newer one.
  await act(() => view.select(["item1"]));
  await act(() => view.go("Work"));
  await act(() => {
    view.step(-1);
    listings.set("", { entries: [{ name: "item1", kind: "directory" }] });
  });
  assert.deepEqual(view.state.selected, []);
});

test("a refused delayed highlight leaves Back usable and is never retried", async t => {
  const { windows, session, db } = await staticFixture(t);
  const [key] = windows.keys();
  await act(() => host.browser.select(["Work"]));
  await act(() => host.browser.go("Work"));
  await waitForListing(session, "Work");

  const gate = Promise.withResolvers();
  const cache = session.cache;
  const refresh = cache.refresh.bind(cache);
  t.mock.method(cache, "refresh", async (path, folder) => {
    if (path === "") await gate.promise;
    await refresh(path, folder);
  });
  const read = cache.invalidate(cache.folders.get(""));
  await act(() => host.browser.step(-1));
  assert.equal(host.browser.snapshot, undefined);
  const arrived = windows.get(key);
  assert.equal(arrived.path, "");
  assert.deepEqual(arrived.selected, []);

  db.raw.exec(`CREATE TRIGGER refuse_highlight BEFORE UPDATE OF selected ON open_windows
    BEGIN SELECT RAISE(ABORT, 'no room for selection'); END;`);
  const writes = t.mock.method(db, "run");
  await act(async () => { gate.resolve(); await read; });
  assert.equal(writes.mock.callCount(), 1);
  assert.match(writes.mock.calls[0].error.message, /no room for selection/);
  db.raw.exec("DROP TRIGGER refuse_highlight");
  await act(() => cache.invalidate(cache.folders.get("")));
  assert.equal(writes.mock.callCount(), 1);
  assert.deepEqual(host.browser.get(), arrived);
  assert.deepEqual(windows.get(key), arrived);
  assert.equal(host.browser.snapshot, cache.get(""));
  await act(() => host.browser.step(1));
  assert.equal(host.browser.state.path, "Work");
});

test("a same-turn Save edit cannot leave a rejected visit in history", async t => {
  const { chooser } = await fixture(t);
  const save = await chooser({ kind: "save", name: "Draft" });
  await act(() => save.current.setSearch("work"));
  const shown = save.current;
  await act(() => {
    shown.update({ name: "Revised" });
    shown.go("Photos");
  });
  assert.equal(save.current.state.name, "Revised");
  assert.equal(save.current.state.path, "");
  assert.equal(save.current.canGoBack, false);
  assert.equal(save.current.search, "work");
});

test("a same-turn browser selection wins over a held Back action", async t => {
  await fixture(t);
  await act(() => host.browser.go("Work"));
  await act(() => host.browser.setSearch("notes"));
  const shown = host.browser;
  await act(() => {
    shown.update({ selected: ["Notes"] });
    shown.step(-1);
  });
  assert.equal(host.browser.state.path, "Work");
  assert.deepEqual(host.browser.state.selected, ["Notes"]);
  assert.equal(host.browser.canGoForward, false);
  assert.equal(host.browser.search, "notes");
});

test("cancelling a held Open visit leaves the browser and Save request alone", async t => {
  const { windows, chooser, session } = await fixture(t);
  const open = await chooser({ kind: "open" });
  const save = await chooser({ kind: "save", name: "Draft" });
  const [key] = windows.keys();
  const before = windows.get(key);
  const draft = save.current.state;
  const held = Promise.withResolvers();
  const prepare = session.cache.prepareForOpen.bind(session.cache);
  t.mock.method(session.cache, "prepareForOpen", path => path === "Photos" ? held.promise : prepare(path));
  await act(() => open.current.go("Photos"));
  assert.equal(open.current.state.snapshot, undefined);
  await act(() => open.caller.abort());
  assert.deepEqual(await open.request.result, { kind: "cancelled" });
  await act(() => { held.resolve(); });
  assert.equal(open.request.get(), undefined);
  assert.equal(save.request.get(), draft);
  assert.equal(windows.get(key), before);
  await act(() => save.current.go("Work"));
  await until(() => save.current.state.snapshot);
  assert.equal(save.current.state.name, "Draft");
  assert.deepEqual(windows.keys(), [key]);
});

test("resizing and hiding the sidebar do not cancel a pending desktop visit", async t => {
  const { home, session } = await fixture(t);
  await act(() => host.browser.update({ selected: ["Work"] }));
  const before = host.browser.state;
  const gate = Promise.withResolvers();
  const prepare = session.cache.prepareRequest.bind(session.cache);
  t.mock.method(session.cache, "prepareRequest", async (paths, signal) => {
    await gate.promise;
    assert.equal(signal.aborted, false);
    return prepare(paths, signal);
  });
  const opening = session.open(undefined, [join(home, "Work")]);
  await act(() => host.browser.sidebar.resize(275));
  await act(() => host.browser.sidebar.setCollapsed(true));
  assert.equal(host.browser.state, before);
  assert.equal(host.browser.sidebar.width, 275);
  assert.equal(host.browser.sidebar.isCollapsed, true);
  await act(async () => {
    gate.resolve();
    await opening;
  });
  assert.equal(host.browser.state.path, "Work");
  await act(() => host.browser.step(-1));
  assert.equal(host.browser.canGoBack, false);
  await waitForListing(session, "");
  assert.deepEqual(host.browser.state.selected, ["Work"]);
  assert.equal(host.browser.sidebar.width, 275);
  assert.equal(host.browser.sidebar.isCollapsed, true);
});

test("a desktop request records one visit and loses to a newer local choice before commit", async t => {
  const { home, tree, session } = await fixture(t);
  await act(() => host.browser.update({ selected: ["Photos"] }));
  let answer;
  await act(() => { answer = host.launch({ kind: "open", paths: [join(home, "Photos")] }); });
  await until(() => host.browser.state.path === "Photos");
  assert.equal(typeof await answer, "string");
  await act(() => host.browser.step(-1));
  assert.equal(host.browser.canGoBack, false);
  await waitForListing(session, "");
  assert.deepEqual(host.browser.state.selected, ["Photos"]);
  let held;
  host.render = element => { held = element; };
  await act(async () => { await session.open(undefined, [join(home, "Work")]); });
  assert.ok(held);
  await act(() => host.browser.update({ selected: ["Work"] }));
  await act(() => tree.update(held));
  assert.equal(host.browser.state.path, "");
  assert.deepEqual(host.browser.state.selected, ["Work"]);
  assert.equal(host.browser.canGoBack, false);
  assert.equal(host.browser.canGoForward, true);
});

test("a desktop callback applies once and expires when search changes", async t => {
  const { windows } = await fixture(t);
  const view = windows.open();
  const calls = [];
  const issue = () => go => calls.push(go);
  let command = issue();
  let current, tree;
  function Read() {
    const state = useSyncExternalStore(view.subscribe, view.get);
    current = useNavigation({ state, get: view.get, update: view.update }, command);
    return null;
  }
  await act(() => { tree = create(createElement(Read)); });
  await act(() => { calls[0]("Work"); calls[0]("Photos"); });
  assert.equal(view.get().path, "Work");
  assert.equal(calls.length, 1);
  command = issue();
  await act(() => tree.update(createElement(Read)));
  await act(() => current.setSearch("Notes"));
  await act(() => calls[1]("Photos"));
  assert.equal(view.get().path, "Work");
  assert.equal(current.search, "Notes");
  assert.equal(calls.length, 2);
  await act(() => tree.unmount());
  view.finish("closed");
});

test("enclosing folder and Back keep the exact byte key beside a literal escape", {
  skip: process.platform !== "linux",
}, async t => {
  const { home, chooser, session } = await fixture(t);
  await mkdir(Buffer.concat([Buffer.from(home + "/Work/"), Buffer.of(255)]));
  await mkdir(join(home, "Work", "\\xFF"));
  const open = await chooser({ kind: "open" });
  const show = await columns(t, session);
  const shown = await show(["Work"], open.current);
  await until(() => shown.get("Work").snapshot);
  const raw = shown.get("Work").rows.find(row => row.name === "\0ff");
  assert.notEqual(raw.label, "\\xFF");
  await act(() => shown.get("Work").select([raw.label]));
  assert.equal(open.current.state.path, "");
  await act(() => shown.get("Work").select(["\0ff", "\\xFF"]));
  await until(() => open.current.state.snapshot);
  assert.deepEqual(open.current.state.selected, ["\0ff", "\\xFF"]);
  await act(() => open.current.go("Work/\0ff"));
  await until(() => open.current.state.snapshot);
  assert.deepEqual(open.current.state.snapshot.entries, []);
  await act(() => open.current.parent());
  await until(() => open.current.state.snapshot);
  assert.deepEqual(open.current.state.selected, ["\0ff"]);
  await act(() => open.current.step(-1));
  assert.equal(open.current.state.path, "Work/\0ff");
  await act(() => open.current.step(1));
  assert.deepEqual(open.current.state.selected, ["\0ff"]);
});

// The active listing stays with the shell. Mount only the neighboring
// columns, attached to a browser or a chooser's current visit.
async function columns(t, session) {
  const visible = new Map();
  function Column({ path, view }) {
    visible.set(path, useFolderColumn(path, view.state.direction, view.go));
    return null;
  }
  let tree;
  await act(() => { tree = create(null); });
  t.after(() => act(() => tree.unmount()));
  return async (paths, view = host.browser) => {
    visible.clear();
    await act(() => tree.update(createElement(FolderCacheContext.Provider, { value: session.cache },
      paths.map(path => createElement(Column, { key: path, path, view })))));
    return visible;
  };
}

test("neighbor visits publish exact keys once, preserving each browser and dialog visit", async t => {
  const { home, windows, chooser, session } = await fixture(t);
  const [key] = windows.keys();
  await mkdir(join(home, "Work/Notes1"));
  await mkdir(join(home, "Work/Notes01"));
  const save = await chooser({ kind: "save", name: "Draft" });
  const show = await columns(t, session);
  await act(() => host.browser.setSearch("work"));
  await act(() => host.browser.update({ selected: ["Work"] }));
  const before = host.browser.state;
  const shown = await show(["Work"]);
  await until(() => shown.get("Work").snapshot);
  await act(() => shown.get("Work").select(["Notes01", "missing"]));
  assert.equal(host.browser.state, before);
  await until(() => session.cache.get("Work") === shown.get("Work").snapshot);
  const child = shown.get("Work");
  assert.equal(child.rows, folderRows(child.snapshot, "ascending", "").rows);
  const changes = [];
  const stop = windows.subscribe(key, () => changes.push(windows.get(key)));
  await act(() => child.select(["Notes01"]));
  stop();
  assert.deepEqual(changes, [{ path: "Work", selected: ["Notes01"], direction: "ascending" }]);
  assert.equal(host.browser.search, "");
  assert.equal(host.browser.snapshot, child.snapshot);
  await show([""]);
  await until(() => shown.get("").snapshot && session.cache.get("") === shown.get("").snapshot);
  const ancestor = shown.get("");
  await act(() => ancestor.select(["Photos"]));
  assert.equal(host.browser.state.path, "");
  assert.deepEqual(host.browser.state.selected, ["Photos"]);
  await act(() => host.browser.step(-1));
  await waitForListing(session, "Work");
  assert.deepEqual(host.browser.state, changes[0]);
  await act(() => host.browser.step(-1));
  assert.equal(host.browser.search, "work");
  await waitForListing(session, "");
  assert.deepEqual(host.browser.state, before);
  await act(() => child.select(["Notes1"]));
  assert.deepEqual(host.browser.state, before);
  assert.equal(host.browser.canGoForward, true);
  await show(["Work"], save.current);
  await until(() => shown.get("Work").snapshot && session.cache.get("Work") === shown.get("Work").snapshot);
  const chooserColumn = shown.get("Work");
  assert.equal(chooserColumn.rows, child.rows);
  await act(() => chooserColumn.select(["Notes1"]));
  await until(() => save.current.state.snapshot);
  assert.equal(save.current.state.path, "Work");
  assert.deepEqual(save.current.state.selected, ["Notes1"]);
  assert.equal(save.current.state.name, "Draft");
  await show([]);
  assert.equal(host.browser.search, "work");
  await act(() => host.browser.step(1));
  await waitForListing(session, "Work");
  assert.deepEqual(host.browser.state, changes[0]);
});

test("a retired column or a changed ancestor cannot publish its old selection", async t => {
  const { home, session } = await fixture(t);
  await act(() => host.browser.go("Work/Notes"));
  await until(() => host.browser.snapshot);
  const show = await columns(t, session);
  const shown = await show(["Work"]);
  await until(() => shown.get("Work").snapshot);
  const retired = shown.get("Work");
  await show([]);
  await act(() => retired.select(["Notes"]));
  assert.equal(host.browser.state.path, "Work/Notes");
  await show(["Work"]);
  const previous = shown.get("Work");
  await rename(join(home, "Work"), join(home, "Moved"));
  await act(() => session.cache.prepareForOpen("Work"));
  await until(() => shown.get("Work").snapshot?.error);
  await act(() => previous.select(["Notes"]));
  assert.equal(host.browser.state.path, "Work/Notes");
  await mkdir(join(home, "Work/Notes"), { recursive: true });
  await act(() => session.cache.prepareForOpen("Work"));
  await until(() => shown.get("Work").rows.some(row => row.name === "Notes"));
  await act(() => previous.select(["Notes"]));
  assert.equal(host.browser.state.path, "Work/Notes");
  // A watch may have started another pass after prepareForOpen.
  await until(() => session.cache.get("Work") === shown.get("Work").snapshot);
  await act(() => shown.get("Work").select(["Notes"]));
  assert.equal(host.browser.state.path, "Work");
  assert.deepEqual(host.browser.state.selected, ["Notes"]);
});

test("a slow neighboring folder shares its one read and cannot delay the active listing", async t => {
  const { session } = await fixture(t);
  const show = await columns(t, session);
  const held = Promise.withResolvers();
  const read = fs.readdir;
  let reads = 0;
  t.mock.method(fs, "readdir", async (...args) => {
    const entries = await read(...args);
    if (entries.some(row => row.name === "Notes")) {
      reads++;
      await held.promise;
    }
    return entries;
  });
  syncBuiltinESMExports();
  t.after(() => {
    held.resolve();
    t.mock.restoreAll();
    syncBuiltinESMExports();
  });

  const shown = await show(["Work"]);
  const hint = session.cache.preload("Work");
  await until(() => reads > 0);
  await act(() => host.browser.go("Photos"));
  await until(() => host.browser.snapshot);
  assert.equal(host.browser.state.path, "Photos");
  assert.equal(shown.get("Work").snapshot, undefined);
  // The hint joins the outstanding read. Watch events may require a
  // fresh pass once that read is released.
  assert.equal(reads, 1);
  await act(async () => { held.resolve(); await hint; });
  await until(() => shown.get("Work").snapshot && session.cache.get("Work") === shown.get("Work").snapshot);
  await act(() => shown.get("Work").select(["Notes"]));
  assert.equal(host.browser.state.path, "Photos");
});

test("Linux desktop visits keep a byte folder distinct from both lookalikes", {
  skip: process.platform !== "linux",
}, async t => {
  const { home, session } = await fixture(t);
  const raw = Buffer.concat([Buffer.from(home + "/Work/"), Buffer.of(255)]);
  for (const [folder, path, marker] of [
    [raw, "Work/\0ff", "bytes"],
    [join(home, "Work", "�"), "Work/�", "replacement"],
    [join(home, "Work", "\\xFF"), "Work/\\xFF", "literal"],
  ]) {
    await mkdir(folder);
    await mkdir(Buffer.concat([Buffer.from(folder), Buffer.from("/" + marker)]));
    let answer;
    await act(() => { answer = host.launch({ kind: "open", paths: [folder] }); });
    await until(() => host.browser.state.path === path && host.browser.snapshot);
    assert.equal(typeof await answer, "string");
    assert.deepEqual(host.browser.snapshot.entries.map(entry => entry.name), [marker]);
  }
  await act(() => host.browser.step(-1));
  assert.equal(host.browser.state.path, "Work/�");
  await act(() => host.browser.step(-1));
  assert.equal(host.browser.state.path, "Work/\0ff");

  // A local visit cancels a delayed request before it can add a history entry.
  await act(() => host.browser.parent());
  assert.deepEqual(host.browser.state.selected, ["\0ff"]);
  const gate = Promise.withResolvers();
  let held;
  const prepare = session.cache.prepareRequest.bind(session.cache);
  t.mock.method(session.cache, "prepareRequest", async (paths, signal) => {
    const path = await prepare(paths, signal);
    held = { path, signal };
    await gate.promise;
    return path;
  });
  const pending = session.open(undefined, [raw]);
  try {
    await until(() => held);
    assert.equal(held.path, "Work/\0ff");
    assert.equal(held.signal.aborted, false);
    await act(() => host.browser.go("Photos"));
    assert.equal(held.signal.aborted, true);
  } finally {
    gate.resolve();
    await pending;
  }
  assert.equal(host.browser.state.path, "Photos");
  await act(() => host.browser.step(-1));
  assert.equal(host.browser.state.path, "Work");
});

// Use Kit-shaped answers in place of a native resolver. Only the Files
// directory handles, listing, selection and navigation are real here.
const folder = (...parts) => ({ kind: "folder", path: parts.map(part => Buffer.from(part)) });

test("a destination chooser navigates folders and links but confirms only a selected directory", async t => {
  const { chooser, home } = await fixture(t);
  await fs.symlink("../Photos", join(home, "Work", "places"));
  await fs.writeFile(join(home, "Work", "note"), "");
  const d = await chooser({ kind: "open", picks: "folders", allowsSeveral: false }, async () => [folder("Photos")]);
  await act(() => {
    d.current.links.select(["Work"]);
    d.current.links.open(["Work"]);
  });
  await until(() => d.current.state.path === "Work" && d.current.state.snapshot);
  assert.ok(d.current.links.isDisabled("note"));
  await act(() => d.current.links.show(["places"]));
  await until(() => d.current.links.isOpenable("places"));
  await act(() => d.current.links.select(["places"]));
  assert.equal(d.current.links.openChoice, undefined);
  await act(() => d.current.links.confirm());
  await until(() => d.current.state.path === "Photos" && d.current.state.snapshot);
  await act(() => d.current.step(-1));
  await until(() => d.current.state.path === "Work" && d.current.state.snapshot);
  await act(() => {
    d.current.links.select(["Notes"]);
    return d.current.links.confirm();
  });
  assert.equal(d.request.get().path, "Work");
  assert.equal(d.current.links.openChoice.kind, "eligible");
  await act(() => d.current.links.confirm());
  assert.deepEqual(await d.request.result, { kind: "confirmed", target: "Work/Notes" });
});

test("Select All in Attach skips navigation rows but still lets a person enter a folder link", async t => {
  const { chooser, home } = await fixture(t);
  await fs.symlink("../Photos", join(home, "Work", "places"));
  await fs.symlink("missing", join(home, "Work", "broken"));
  const files = ["image2.jpg", "image10.jpg", "note.txt"];
  for (const name of files) await fs.writeFile(join(home, "Work", name), "");
  const d = await chooser({ kind: "open", picks: "files", allowsSeveral: true }, async (_, names) =>
    names.map(name => name.toString() === "places" ? folder("Photos") : { kind: "unknown" }));
  await act(() => d.current.go("Work"));
  await until(() => d.current.state.snapshot);
  await act(() => d.current.links.show(["places", "broken"]));
  await until(() => d.current.links.isOpenable("places"));
  assert(d.current.links.isDisabled("broken"));
  await act(() => d.current.links.selectAll());
  assert.deepEqual(d.current.state.selected, files);

  await act(() => d.current.links.select(["Notes", "image2.jpg"]));
  await act(() => d.current.links.confirm());
  assert.equal(d.request.get().path, "Work");
  assert.deepEqual(d.current.state.selected, ["Notes", "image2.jpg"]);
  await act(() => d.current.links.select(["places"]));
  await act(() => d.current.links.confirm());
  await until(() => d.current.state.path === "Photos");
  await act(() => d.current.step(-1));
  await until(() => d.current.state.snapshot && d.current.links.isOpenable("places"));
  await act(() => d.current.update({ direction: "descending", selected: [] }));
  const stale = d.current.links;
  await act(() => d.current.setSearch("image"));
  await act(() => stale.selectAll());
  assert.deepEqual(d.current.state.selected, []);
  await act(() => d.current.links.selectAll());
  assert.deepEqual(d.current.state.selected, ["image10.jpg", "image2.jpg"]);
  await act(() => d.current.links.confirm());
  assert.equal(d.request.get(), undefined);
  assert.deepEqual(await d.request.result, { kind: "confirmed", targets: ["Work/image10.jpg", "Work/image2.jpg"] });
});

test("Select All does not narrow a single-file Open to the only file in a mixed listing", async t => {
  const { chooser, home } = await fixture(t);
  await fs.writeFile(join(home, "Work", "note"), "");
  const d = await chooser({ kind: "open", picks: "files", allowsSeveral: false });
  await act(() => d.current.go("Work"));
  await until(() => d.current.state.snapshot);
  await act(() => d.current.links.selectAll());
  await act(() => d.current.links.confirm());
  assert.deepEqual(d.request.get().selected, ["Notes", "note"]);
  await act(() => d.current.links.select(["note"]));
  await act(() => d.current.links.confirm());
  assert.deepEqual(await d.request.result, { kind: "confirmed", target: "Work/note" });
});

test("folder links wait for a visible lookup and navigate without becoming a Save choice", async t => {
  const { chooser, home } = await fixture(t);
  await fs.symlink("../Photos", join(home, "Work", "places"));
  await fs.symlink("no-file", join(home, "Work", "broken"));
  await fs.writeFile(join(home, "Work", "photo"), "");
  await fs.symlink("photo", join(home, "Work", "file"));
  const calls = [];
  const lookup = async (directory, names, { within }) => {
    calls.push(names.map(n => n.toString()));
    assert.equal((await directory.stat()).ino, (await fs.stat(join(home, "Work"))).ino);
    assert.equal((await within.stat()).ino, (await fs.stat(home)).ino);
    return names.map(name => name.toString() === "places" ? folder("Photos") : { kind: "other" });
  };
  const d = await chooser({ kind: "save", name: "Draft" }, lookup);
  await act(() => d.current.go("Work"));
  await until(() => d.current.state.snapshot);
  assert.equal(d.current.links.isDisabled("places"), true);
  assert.equal(calls.length, 0);
  const keys = ["broken", "places", "file", "photo"];
  await act(() => d.current.links.show(keys));
  await until(() => !d.current.links.isDisabled("places"));
  assert.deepEqual(calls, [["broken", "places", "file"]]);
  await act(() => d.current.links.select(["file"]));
  assert.deepEqual(d.current.state.selected, []);
  await act(() => d.current.links.selectAll());
  assert.deepEqual([...d.current.state.selected].sort(), ["Notes", "photo", "places"]);
  await act(() => d.current.links.confirm());
  await act(() => d.request.confirm(d.current.state));
  assert.equal(d.current.state.path, "Work");
  assert.ok(d.request.get());
  await act(() => d.current.links.select(["places"]));
  assert.deepEqual(d.current.state.selected, ["places"]);
  assert.equal(calls.length, 1);
  await act(() => d.current.links.confirm());
  await until(() => d.current.state.path === "Photos");
  assert.equal(d.current.state.name, "Draft");
  assert.deepEqual(calls.at(-1), ["places"]);
  await act(() => d.current.step(-1));
  await until(() => d.current.state.path === "Work" && !d.current.links.isDisabled("places"));
  assert.deepEqual(d.current.state.selected, ["places"]);
  await act(() => d.current.step(1));
  await until(() => d.current.state.path === "Photos" && d.current.state.snapshot);
  await act(() => d.current.links.confirm());
  assert.deepEqual(await d.request.result, { kind: "confirmed", target: "Photos/Draft" });
});

test("an explicit second Open can retry a transient listing and enter Home", async t => {
  const { chooser, home, session } = await fixture(t);
  await fs.symlink("..", join(home, "Work", "up"));
  const d = await chooser({ kind: "open" }, async () => [folder()]);
  await act(() => d.current.go("Work"));
  await until(() => d.current.state.snapshot);
  await act(() => d.current.links.show(["up"]));
  await until(() => !d.current.links.isDisabled("up"));
  const real = session.cache.prepareForOpen.bind(session.cache);
  let attempts = 0;
  t.mock.method(session.cache, "prepareForOpen", async path => {
    if (++attempts === 1) throw Error("unavailable");
    await real(path);
  });
  await act(() => {
    d.current.links.select(["up"]);
    d.current.links.open(["up"]);
  });
  await until(() => attempts === 1);
  assert.equal(d.current.state.path, "Work");
  assert.deepEqual(d.current.state.selected, ["up"]);
  await act(() => d.current.links.confirm());
  await until(() => d.current.state.path === "");
  assert.ok(d.request.get());
});

test("a link that changes destination invalidates the choice and its old callbacks", async t => {
  const { chooser, home, session } = await fixture(t);
  await fs.symlink("Photos", join(home, "places"));
  await fs.writeFile(join(home, "picture"), "");
  let answer = folder("Photos");
  const calls = [];
  const d = await chooser({ kind: "open", picks: "files", allowsSeveral: true }, async (_, names) => {
    calls.push(names);
    return [answer];
  });
  await act(() => d.current.links.show(["places"]));
  await until(() => !d.current.links.isDisabled("places"));
  const stale = d.current.links;
  await act(() => d.current.links.select(["places", "picture"]));
  await act(() => d.current.links.confirm());
  assert.equal(calls.length, 1);
  const prepare = t.mock.method(session.cache, "prepareForOpen");
  answer = folder("Work");
  await act(() => {
    d.current.links.select(["places"]);
    d.current.links.open(["places"]);
  });
  await until(() => d.current.links.isDisabled("places"));
  assert.deepEqual(d.current.state.selected, []);
  assert.equal(d.current.state.path, "");
  assert.equal(prepare.mock.callCount(), 0);
  await act(() => d.current.links.show(["places"]));
  await until(() => !d.current.links.isDisabled("places"));
  await act(() => { stale.select(["places"]); stale.open(["places"]); });
  assert.deepEqual(d.current.state.selected, []);
  assert.equal(calls.length, 3);
  await act(() => d.current.links.select(["picture", "places"]));
  await act(async () => {
    await fs.unlink(join(home, "places"));
    await fs.writeFile(join(home, "places"), "");
  });
  await until(() => !d.current.state.selected.length);
  await act(() => d.current.links.confirm());
  assert.ok(d.request.get());
});

test("a held visible batch or recheck loses to a new visit, selection or close", async t => {
  const { chooser, home } = await fixture(t);
  await fs.symlink("Photos", join(home, "places"));
  const jobs = [];
  const d = await chooser({ kind: "open" }, (_, names, { signal }) => {
    const gate = Promise.withResolvers();
    jobs.push({ ...gate, signal });
    return gate.promise;
  });
  await act(() => d.current.links.show(["places"]));
  await until(() => jobs.length === 1);
  await act(() => d.current.go("Work"));
  assert.ok(jobs[0].signal.aborted);
  await act(() => jobs[0].resolve([folder("Photos")]));
  await act(() => d.current.step(-1));
  await until(() => jobs.length === 2);
  assert.ok(d.current.links.isDisabled("places"));
  await act(() => jobs[1].resolve([folder("Photos")]));
  await until(() => !d.current.links.isDisabled("places"));
  await act(() => d.current.links.select(["places"]));
  for (const change of [() => d.current.links.select([]), () => d.caller.abort()]) {
    const start = jobs.length;
    await act(() => {
      d.current.links.select(["places"]);
      d.current.links.open(["places"]);
    });
    await until(() => jobs.length === start + 1);
    await act(change);
    assert.ok(jobs.at(-1).signal.aborted);
    await act(() => jobs.at(-1).resolve([folder("Photos")]));
    assert.equal(d.current.state.path, "");
  }
  assert.deepEqual(await d.request.result, { kind: "cancelled" });
});

test("a new source listing retires a held batch with unchanged visible keys", async t => {
  const { chooser, home } = await fixture(t);
  await fs.symlink("Photos", join(home, "places"));
  const held = Promise.withResolvers();
  let first;
  let count = 0;
  const d = await chooser({ kind: "open" }, async (_, names, { signal }) => {
    if (++count > 1) return [{ kind: "other" }];
    first = signal;
    return held.promise;
  });
  await act(() => d.current.links.show(["places"]));
  await until(() => first);
  await act(() => fs.writeFile(join(home, "added"), ""));
  await until(() => count > 1);
  assert.ok(first.aborted);
  await act(() => held.resolve([folder("Photos")]));
  assert.ok(d.current.links.isDisabled("places"));
});

test("visible links are checked in order in batches of 256 with exact byte keys", { skip: process.platform !== "linux" }, async t => {
  const { chooser, home } = await fixture(t);
  const keys = Array.from({ length: 255 }, (_, n) => "entry" + n);
  const bytes = Buffer.concat([Buffer.from(home + "/"), Buffer.of(255)]);
  const target = Buffer.concat([Buffer.from(home + "/"), Buffer.of(254)]);
  await mkdir(target);
  await fs.symlink(target, bytes);
  await fs.symlink("Photos", join(home, "\\xFF"));
  for (const key of keys) await fs.symlink("Photos", join(home, key));
  const calls = [];
  const d = await chooser({ kind: "open" }, async (_, names) => {
    calls.push(names);
    return names.map(n => n[0] === 255 ? folder([254]) : n.toString() === "\\xFF" ? folder("..") : { kind: "missing" });
  });
  await act(() => d.current.links.show([...keys, "\\xFF", "\0ff"]));
  await until(() => !d.current.links.isDisabled("\0ff"));
  assert.deepEqual(calls.map(batch => batch.length), [256, 1]);
  assert.equal(calls[0][255].toString(), "\\xFF");
  assert.deepEqual(calls[1][0], Buffer.of(255));
  assert.ok(d.current.links.isDisabled("\\xFF"));
  await act(() => {
    d.current.links.select(["\0ff"]);
    d.current.links.open(["\0ff"]);
  });
  await until(() => d.current.state.path === "\0fe");
  assert.deepEqual(calls.at(-1)[0], Buffer.of(255));
});

test("an unknown link retries on showing and earlier callbacks cannot select a reclassified row", async t => {
  const { chooser, home } = await fixture(t);
  await fs.symlink("Photos", join(home, "places"));
  let attempts = 0;
  const d = await chooser({ kind: "open" }, async () => {
    attempts++;
    return [attempts === 2 ? { kind: "unknown" } : folder("Photos")];
  });
  const show = () => act(() => d.current.links.show(["places"]));
  await show();
  await until(() => !d.current.links.isDisabled("places"));
  const old = d.current.links;
  await show();
  await until(() => d.current.links.isDisabled("places"));
  assert.equal(attempts, 2);
  await show();
  await until(() => !d.current.links.isDisabled("places"));
  await act(() => { old.select(["places"]); old.open(["places"]); });
  assert.deepEqual(d.current.state.selected, []);
  assert.equal(attempts, 3);
});

test("child layout reports a sorted range once and equal keys carry across visits", async t => {
  const { chooser, home } = await fixture(t);
  await mkdir(join(home, "Photos", "Notes"));
  for (const dir of ["Work", "Photos"]) {
    await fs.symlink("..", join(home, dir, "a"));
    await fs.symlink(dir === "Work" ? "../Photos" : "../Work", join(home, dir, "b"));
  }
  const reports = [];
  function Range({ state, report }) {
    const last = useRef();
    useLayoutEffect(() => {
      // Keep the mounted range while the next listing loads. Table reports
      // a changed order in child layout and skips identical visible keys.
      if (!state.snapshot || !state.path) return;
      const key = folderRows(state.snapshot, state.direction, "").rows[1].name;
      if (last.current === key) return;
      last.current = key;
      reports.push(key);
      report(["Notes", key]);
    }, [state.snapshot, state.direction]);
    return null;
  }
  const work = (await fs.stat(join(home, "Work"))).ino;
  const calls = [];
  const d = await chooser({ kind: "open" }, async (dir, names) => {
    const atWork = (await dir.stat()).ino === work;
    const key = names[0].toString();
    calls.push([atWork, key]);
    return [key === "a" ? folder() : folder(atWork ? "Photos" : "Work")];
  }, Range);
  await act(() => d.current.go("Work"));
  await until(() => !d.current.links.isDisabled("a"));
  await act(() => d.current.update({ direction: "descending" }));
  await until(() => !d.current.links.isDisabled("b"));
  const stale = d.current.links;
  await act(() => d.current.go("Photos"));
  await until(() => d.current.state.snapshot && !d.current.links.isDisabled("b"));
  assert.deepEqual(reports, ["a", "b"]);
  assert.deepEqual(calls, [[true, "a"], [true, "b"], [false, "b"]]);
  await act(() => { stale.select(["b"]); stale.open(["b"]); });
  assert.deepEqual(d.current.state.selected, []);
  await act(() => { d.current.links.select(["b"]); d.current.links.open(["b"]); });
  await until(() => d.current.state.path === "Work");
});

test("an unchanged watch refresh cannot lose the only visible range report", async t => {
  const { chooser, home, session } = await fixture(t);
  await fs.symlink("Photos", join(home, "places"));
  const d = await chooser({ kind: "open" }, async () => [folder("Photos")]);
  const shown = d.current.state.snapshot;
  const cache = session.cache;
  await act(() => {
    void cache.invalidate(cache.folders.get(""));
    d.current.links.show(["places"]);
  });
  await until(() => !d.current.links.isDisabled("places"));
  assert.equal(d.current.state.snapshot, shown);
});

test("a second unchanged refresh during a link check needs no second range report", async t => {
  const { chooser, home, session } = await fixture(t);
  await fs.symlink("Photos", join(home, "places"));
  const lookup = t.mock.fn(async () => [folder("Photos")]);
  const d = await chooser({ kind: "open" }, lookup);
  const shown = d.current.state.snapshot;
  const cache = session.cache;
  const listing = cache.folders.get("");
  // Keep both real reads. Start one just before the check and another
  // after the directory stamp comes back, before the answer is used.
  const linked = cache.linkedFolders.bind(cache);
  const checks = t.mock.method(cache, "linkedFolders", (...args) => {
    void cache.invalidate(listing);
    return linked(...args);
  });
  const stamp = cache.currentStamp.bind(cache);
  const late = t.mock.method(cache, "currentStamp", async (...args) => {
    const result = await stamp(...args);
    void cache.invalidate(listing, "places");
    return result;
  }, { times: 1 });
  await act(() => d.current.links.show(["places"]));
  assert.equal(checks.mock.callCount(), 1);
  await act(async () => { await checks.mock.calls[0].result; });
  assert.equal(late.mock.callCount(), 1);
  assert.equal(lookup.mock.callCount(), 1);
  assert.equal(d.current.state.snapshot, shown);
  assert.equal(d.current.links.isDisabled("places"), false);
});

// Here only explicit refreshes should reach the view. A late macOS event
// for creating Work or Notes could otherwise invalidate a current listing.
function staticFixture(t, identify) {
  const watch = native.watch;
  const quiet = t.mock.method(native, "watch", (path, options) => watch(path, options, () => {}));
  syncBuiltinESMExports();
  t.after(() => {
    quiet.mock.restore();
    syncBuiltinESMExports();
  });
  return fixture(t, identify);
}

test("folder activation and the default action enter the selected folder before Open or Save", async t => {
  const { chooser } = await staticFixture(t);
  for (const kind of [{ kind: "open" }, { kind: "save", name: "Draft" }]) {
    const d = await chooser(kind);
    await act(() => d.current.links.select(["Work"]));
    await act(() => d.current.links.confirm());
    await until(() => d.current.state.path === "Work" && d.current.state.snapshot);
    // Table selects first, then requests Open in the same turn.
    await act(() => {
      d.current.links.select(["Notes"]);
      d.current.links.open(["Notes"]);
    });
    await until(() => d.current.state.path === "Work/Notes" && d.current.state.snapshot);
    assert.deepEqual(d.current.state.selected, []);
    assert.equal(d.current.state.name, kind.name);
    await act(() => d.current.step(-1));
    await until(() => d.current.state.path === "Work" && d.current.state.snapshot);
    assert.deepEqual(d.current.state.selected, ["Notes"]);
    assert.equal(d.current.state.name, kind.name);
    if (kind.kind === "save") {
      await act(() => d.current.links.focusName());
      assert.deepEqual(d.current.state.selected, []);
      await act(() => d.current.links.confirm());
      assert.deepEqual(await d.request.result, { kind: "confirmed", target: "Work/Draft" });
    } else {
      await act(() => d.request.cancel());
      assert.deepEqual(await d.request.result, { kind: "cancelled" });
    }
  }
});

test("returning to the Save name cancels a selected link even without a text change", async t => {
  const { chooser, home } = await fixture(t);
  await fs.symlink("Photos", join(home, "places"));
  await fs.writeFile(join(home, "file"), "");
  const d = await chooser({ kind: "save", name: "Draft" }, async () => [folder("Photos")]);
  await act(() => d.current.links.show(["places"]));
  await until(() => !d.current.links.isDisabled("places"));
  assert.ok(d.current.links.isOpenable("places"));
  assert.ok(d.current.links.isOpenable("Photos"));
  assert.equal(d.current.links.isOpenable("file"), false);
  for (const key of ["places", "Work"]) {
    await act(() => d.current.links.select([key]));
    const old = d.current.links;
    await act(() => d.current.update({ name: "Draft" }));
    assert.deepEqual(d.current.state.selected, []);
    await act(() => { old.open([key]); return old.confirm(); });
    await act(() => d.current.links.select([key]));
    await act(() => d.current.links.focusName());
    assert.deepEqual(d.current.state.selected, []);
    assert.equal(d.current.state.path, "");
  }
  await act(() => d.current.links.confirm());
  assert.deepEqual(await d.request.result, { kind: "confirmed", target: "Draft" });
});

test("a file selection cannot defer confirmation until the next render", async t => {
  const { chooser, home } = await fixture(t);
  await fs.writeFile(join(home, "Work", "file"), "");
  for (const kind of [{ kind: "open" }, { kind: "save", name: "Draft" }]) {
    const d = await chooser(kind);
    await act(() => d.current.go("Work"));
    await until(() => d.current.state.snapshot);
    await act(() => {
      d.current.links.select(["file"]);
      return d.current.links.confirm();
    });
    assert.deepEqual(d.request.get().selected, ["file"]);
    await act(() => d.current.links.confirm());
    assert.deepEqual(await d.request.result, { kind: "confirmed", target: "Work/" + (kind.name ?? "file") });
  }
});

test("ordinary folders never submit mixed selections or reuse a changed selection", async t => {
  const { chooser, session } = await fixture(t);
  const d = await chooser({ kind: "save", name: "Draft" });
  const prepare = t.mock.method(session.cache, "prepareForOpen");
  await act(() => d.current.links.select(["Photos", "Work"]));
  await act(() => d.current.links.confirm());
  await act(() => d.request.confirm(d.current.state));
  assert.ok(d.request.get());
  await act(() => {
    d.current.links.select(["Work"]);
    d.current.links.open(["Photos"]);
    d.current.links.open(["Work", "Photos"]);
    return d.current.links.confirm("replace");
  });
  const unsubscribe = d.request.subscribe(() => {
    unsubscribe();
    d.request.update(d.request.get(), { direction: "descending" });
  });
  await act(() => {
    d.current.links.select(["Work"]);
    d.current.links.open(["Work"]);
  });
  assert.equal(d.current.state.direction, "descending");
  assert.equal(prepare.mock.callCount(), 0);
  assert.equal(d.current.state.path, "");
  assert.equal(d.current.canGoBack, false);
});

test("a held folder visit loses to a Save edit or cancellation", async t => {
  const { chooser, session } = await staticFixture(t);
  const d = await chooser({ kind: "save", name: "Draft" });
  const prepare = session.cache.prepareForOpen.bind(session.cache);
  const held = [];
  t.mock.method(session.cache, "prepareForOpen", async path => {
    await prepare(path);
    const job = Promise.withResolvers();
    held.push(job);
    await job.promise;
  });
  for (const change of [() => d.current.update({ name: "Typed" }), () => d.caller.abort()]) {
    const before = held.length;
    await act(() => {
      d.current.links.select(["Work"]);
      return d.current.links.confirm();
    });
    await until(() => held.length > before);
    await act(change);
    await act(async () => { held.at(-1).resolve(); await delay(0); });
    assert.equal(d.current.state.path, "");
    assert.equal(d.current.state.name, "Typed");
    assert.equal(d.current.canGoBack, false);
  }
  assert.deepEqual(await d.request.result, { kind: "cancelled" });
});
