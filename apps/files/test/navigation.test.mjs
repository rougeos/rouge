// Keep the desktop callback, SQLite window, two live dialog requests and
// folder cache. Replace the rendered controls and launcher with a probe.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";
import { build } from "esbuild";
import { createElement, useSyncExternalStore } from "react";
import { act, create } from "react-test-renderer";
import { folderRows } from "../src/folderRows.ts";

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
      b.onResolve({ filter: /^(navigation-host|@rouge-kit\/react|\.\/files\.tsx)$/ }, ({ path, importer }) =>
        path === "navigation-host" || importer.endsWith("/startFiles.tsx") ? { path: "host", namespace: "test" } : undefined);
      b.onLoad({ filter: /.*/, namespace: "test" }, () => ({
        resolveDir: app,
        contents: `
          import { useFolder } from "./src/useFolder.ts";
          import { useNavigation } from "./src/useNavigation.ts";
          import { useWindowState } from "./src/useWindowState.ts";
          export const host = {};
          export const onLaunch = fn => { host.launch = fn; return () => {}; };
          export const onClosing = fn => { host.finish = fn; return () => {}; };
          export const isWindowlessStart = () => false;
          export const render = element => host.render(element);
          export const log = () => {};
          export const Window = ({ children }) => children;
          export function Files({ onVisit }) {
            const view = useWindowState();
            const navigation = useNavigation(view, onVisit);
            host.browser = { ...view, ...navigation, snapshot: useFolder(view.state.path).snapshot };
            return null;
          }
        `,
      }));
    },
  }],
});
const { host, startFiles, LiveDb, FilesWindows, dialogRequest, useNavigation } = await import(pathToFileURL(bundle).href);
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

async function until(ready) {
  for (let i = 0; i < 300; i++) {
    if (ready()) return;
    await act(async () => { await delay(10); });
  }
  assert.fail("Expected folder visit did not settle");
}

async function fixture(t) {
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
    session = await startFiles(home, db);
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
  const chooser = async kind => {
    const caller = new AbortController();
    const request = dialogRequest(session.cache, kind, caller.signal);
    const out = { request, caller };
    function View({ state }) {
      const update = change => request.update(state, change);
      out.current = { state, update, ...useNavigation({ state, get: request.get, update }) };
      return null;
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
  return { home, windows, session, chooser, tree };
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
  const { windows, chooser } = await fixture(t);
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

test("a desktop request records one visit and loses to a newer local choice before commit", async t => {
  const { home, tree, session } = await fixture(t);
  await act(() => host.browser.update({ selected: ["Photos"] }));
  await act(() => host.launch({ kind: "open", paths: [join(home, "Photos")] }));
  await until(() => host.browser.state.path === "Photos");
  await act(() => host.browser.step(-1));
  assert.equal(host.browser.canGoBack, false);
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
  const { home, chooser } = await fixture(t);
  await mkdir(Buffer.concat([Buffer.from(home + "/Work/"), Buffer.of(255)]));
  await mkdir(join(home, "Work", "\\xFF"));
  const open = await chooser({ kind: "open" });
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
