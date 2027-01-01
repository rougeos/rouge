// Keep the window, selection, search and history real. Supply only the
// folder readings and the responses at the boundary of the filesystem.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, stat } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";
import { build } from "esbuild";
import { createElement, useLayoutEffect } from "react";
import { act, create } from "react-test-renderer";
import { folderWriter } from "./folderWriter.mjs";

const app = fileURLToPath(new URL("..", import.meta.url));
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "files-edits-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "edits.mjs");
await build({
  stdin: {
    contents: `
      export { LiveDb } from "@rouge-kit/live-query";
      export { FilesWindows } from "./src/windowState.ts";
      export { FilesWindowContext, useWindowState } from "./src/useWindowState.ts";
      export { FolderCacheContext, useFolder } from "./src/useFolder.ts";
      export { useNavigation } from "./src/useNavigation.ts";
      export { useFileEdits } from "./src/useFileEdits.ts";
      export { folderRows } from "./src/folderRows.ts";
      export { startFiles } from "./src/startFiles.tsx";
      export { host } from "edit-host";
    `,
    resolveDir: app,
  },
  outfile: bundle,
  platform: "node",
  format: "esm",
  bundle: true,
  jsx: "automatic",
  external: ["react", "react/*", "bun:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  plugins: [{
    name: "edit-host",
    setup(b) {
      b.onResolve({ filter: /^(edit-host|@rouge-kit\/react|\.\/(?:files|fileDialogs)\.tsx)$/ }, ({ path, importer }) =>
        path === "edit-host" || /\/(?:startFiles|filesWindow)\.tsx$/.test(importer) ? { path: "host", namespace: "test" } : undefined);
      b.onLoad({ filter: /.*/, namespace: "test" }, () => ({
        resolveDir: app,
        contents: `
          export { crashedRun, currentRun, forgetCrashedWindow, quit, setUnfinishedWork } from "@rouge-kit/react";
          export const host = {};
          export const onLaunch = () => () => {};
          export const onClosing = fn => { host.finish = fn; return () => {}; };
          export const render = element => host.render(element);
          export const log = () => {};
          export const isWindowlessStart = () => false;
          export const bringForward = () => true;
          export const Window = ({ children }) => children;
          export const useViewSize = () => undefined;
          export const FileDialogs = () => null;
          export const Files = () => host.probe();
        `,
      }));
    },
  }],
});
const {
  LiveDb, FilesWindows, FilesWindowContext, useWindowState, FolderCacheContext, useFolder, useNavigation,
  useFileEdits, folderRows, startFiles, host,
} = await import(pathToFileURL(bundle).href);
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

function useProbe(frame) {
  const view = useWindowState();
  const navigation = useNavigation(view);
  const { snapshot } = useFolder(view.state.path);
  const { byName } = folderRows(snapshot, view.state.direction, navigation.search);
  const edits = useFileEdits(view.state, snapshot, navigation, byName);
  useLayoutEffect(() => { Object.assign(frame, { view, edits, navigation, snapshot, byName }); });
  return null;
}

const note = { name: "Note.txt", kind: "file" };
const folder = { name: "Album", kind: "directory" };
const refuse = code => { throw Object.assign(new Error(), { code }); };

async function fixture(t, selected = [note.name], entries = [note, folder]) {
  const db = await LiveDb.open(":memory:");
  const window = new FilesWindows(db).open();
  window.update({ selected });
  const home = { entries };
  const listings = new Map([["", home]]);
  const listeners = new Set();
  const apply = t.mock.fn(async () => "confirmed");
  const prepare = t.mock.fn(async () => apply);
  const source = {
    get: path => listings.get(path),
    subscribe: (_, notify) => { listeners.add(notify); return () => listeners.delete(notify); },
    edits: { prepareRename: prepare, prepareCreateFolder: prepare },
  };
  const frame = {
    db, window, listings, home, source, apply, prepare,
    publish(items) {
      listings.set("", { entries: items });
      for (const notify of listeners) notify();
    },
  };
  const Probe = () => useProbe(frame);
  let tree;
  await act(() => {
    tree = create(createElement(FilesWindowContext.Provider, { value: window },
      createElement(FolderCacheContext.Provider, { value: source }, createElement(Probe))));
  });
  t.after(async () => {
    await act(() => tree.unmount());
    if (window.isOpen) window.finish("closed");
    db.raw.close();
  });
  return frame;
}

test("a browser offers edits only for a fresh listing and a single supported visible target", async t => {
  const f = await fixture(t, [note.name], [note, folder, { name: "Link", kind: "symlink" }]);
  assert.ok(f.edits.canCreate && f.edits.canRename);
  const held = f.edits;
  f.listings.set("", { entries: [] });
  assert.equal(held.beginRename(), false);
  assert.equal(held.beginCreate(), false);
  f.listings.set("", f.home);
  for (const keys of [[], [note.name, folder.name], ["gone"], ["Link"]]) {
    await act(() => f.navigation.select(keys));
    assert.equal(f.edits.canRename, false);
    assert.equal(f.edits.beginRename(), false);
  }
  await act(() => f.navigation.setSearch("album"));
  await act(() => f.navigation.select([note.name]));
  assert.equal(f.edits.canRename, false);
  assert.equal(held.beginRename(), false);

  f.source.volumeOpening = 1;
  await act(() => f.navigation.setSearch(""));
  assert.equal(f.edits.canCreate, false);
  delete f.source.volumeOpening;
  delete f.source.edits;
  await act(() => f.navigation.select([note.name]));
  assert.equal(f.edits.canRename, false);
  assert.equal(f.edits.canCreate, false);
  assert.equal(f.prepare.mock.callCount(), 0);
});

test("late conflicts retain the capture and only the refreshed selection clears a hiding search", async t => {
  const f = await fixture(t);
  await act(() => f.navigation.setSearch("note"));
  await act(() => f.navigation.select([note.name]));
  await act(() => f.navigation.go("Album"));
  await act(() => f.navigation.go("", [note.name]));
  await act(() => f.navigation.setSearch("note"));
  await act(() => f.navigation.select([note.name]));
  await act(() => {
    assert.ok(f.edits.beginRename());
    assert.equal(f.edits.beginCreate(), false);
  });
  const [path, key, snapshot, signal] = f.prepare.mock.calls[0].arguments;
  assert.equal(path, "");
  assert.equal(key, note.name);
  assert.equal(snapshot, f.home);
  const answer = Promise.withResolvers();
  f.apply.mock.mockImplementation(async name => {
    if (name === "taken") refuse("EEXIST");
    if (name === "long") refuse("ENAMETOOLONG");
    if (name === "invalid") refuse("EINVAL");
    f.publish([{ name, kind: "file" }, folder]);
    return answer.promise;
  });
  for (const [name, code] of [["taken", "exists"], ["long", "tooLong"], ["invalid", "invalid"]]) {
    await act(() => f.edits.confirm(name));
    assert.equal(f.edits.editing, note);
    assert.equal(f.edits.problem, code);
    assert.equal(f.edits.isSaving, false);
    assert.equal(signal.aborted, false);
    assert.equal(f.navigation.search, "note");
    await act(() => f.edits.clearProblem());
    assert.equal(f.edits.problem, undefined);
  }
  const stale = f.edits;
  let pending;
  await act(async () => {
    pending = stale.confirm("Morning.md");
    stale.cancel();
    stale.confirm("duplicate");
  });
  assert.equal(f.edits.isSaving, true);
  assert.deepEqual(f.view.state.selected, []);
  assert.equal(f.apply.mock.callCount(), 4);
  await act(async () => { answer.resolve("confirmed"); await pending; });
  assert.equal(f.prepare.mock.callCount(), 1);
  assert.equal(signal.aborted, true);
  assert.equal(f.edits.editing, undefined);
  assert.equal(f.navigation.search, "");
  assert.deepEqual(f.view.state.selected, ["Morning.md"]);
  assert.equal(f.byName.has("Morning.md"), true);
  await act(() => f.navigation.step(-1));
  await act(() => f.navigation.step(-1));
  assert.equal(f.navigation.search, "");
  assert.deepEqual(f.view.state.selected, ["Morning.md"]);
});

test("Back keeps one selection when a former sibling had the new name", async t => {
  const sibling = { name: "Morning.md", kind: "file" };
  const f = await fixture(t, [note.name, sibling.name], [note, sibling, folder]);
  await act(() => f.navigation.go("Album"));
  await act(() => f.publish([note, folder]));
  await act(() => f.navigation.go("", [note.name]));
  await act(() => f.edits.beginRename());
  f.apply.mock.mockImplementation(async () => {
    f.publish([sibling, folder]);
    return "confirmed";
  });
  await act(() => f.edits.confirm(sibling.name));
  await act(() => f.navigation.step(-1));
  await act(() => f.navigation.step(-1));
  assert.deepEqual(f.view.state.selected, [sibling.name]);
});

test("a renamed directory carries nested history and matching Unicode searches", async t => {
  const f = await fixture(t, [folder.name]);
  await act(() => f.navigation.go("Album/Child"));
  await act(() => f.navigation.step(-1));
  await act(() => f.navigation.setSearch("AL"));
  await act(() => f.navigation.select([folder.name]));
  await act(() => f.edits.beginRename());
  f.apply.mock.mockImplementation(async name => {
    f.publish([{ name, kind: "directory" }, note]);
    return "confirmed";
  });
  await act(() => f.edits.confirm("Albu\u0301m"));
  assert.equal(f.navigation.search, "AL");
  assert.deepEqual(f.view.state.selected, ["Albu\u0301m"]);
  await act(() => f.navigation.step(1));
  assert.equal(f.view.state.path, "Albu\u0301m/Child");
});

test("Escape cancels a pending read and a late blur cannot submit the next new folder", async t => {
  const f = await fixture(t);
  const delayed = Promise.withResolvers();
  f.prepare.mock.mockImplementationOnce(() => delayed.promise);
  await act(() => f.edits.beginCreate());
  const [path, snapshot, signal] = f.prepare.mock.calls[0].arguments;
  assert.equal(path, "");
  assert.equal(snapshot, f.home);
  const cancelled = f.edits;
  await act(() => {
    cancelled.cancel();
    cancelled.confirm("Late");
  });
  assert.ok(signal.aborted);
  await act(() => f.edits.beginCreate());
  await act(async () => {
    delayed.reject(Object.assign(new Error(), { code: "ESTALE" }));
    cancelled.confirm("Another late blur");
  });
  assert.equal(f.edits.editing, "newFolder");
  assert.equal(f.edits.problem, undefined);
  assert.equal(f.apply.mock.callCount(), 0);
  f.apply.mock.mockImplementation(async name => {
    f.publish([...f.home.entries, { name, kind: "directory" }]);
    return "confirmed";
  });
  await act(() => f.edits.confirm(".Draft"));
  assert.deepEqual(f.view.state.selected, [".Draft"]);
  assert.deepEqual(f.apply.mock.calls[0].arguments, [".Draft"]);
});

test("an editor cannot follow a visit, changed origin or closed window", async t => {
  const f = await fixture(t);
  await act(() => f.edits.beginRename());
  const first = f.edits;
  await act(() => {
    f.navigation.go("Album");
    first.confirm("Too late");
  });
  assert.ok(f.prepare.mock.calls[0].arguments[3].aborted);
  assert.equal(f.apply.mock.callCount(), 0);
  assert.equal(f.edits.editing, undefined);
  await act(() => f.navigation.step(-1));
  await act(() => f.edits.beginRename());
  await act(() => f.publish([{ ...note }, folder]));
  f.apply.mock.mockImplementation(() => refuse("ESTALE"));
  await act(() => f.edits.confirm("Ridge"));
  assert.equal(f.edits.problem, "stale");
  assert.equal(f.edits.editing, undefined);
  assert.equal(f.prepare.mock.callCount(), 2);
  assert.deepEqual(f.view.state.selected, [note.name]);
  await act(() => f.edits.clearProblem());
  await act(() => f.edits.beginCreate());
  f.window.finish("quit");
  await act(() => f.edits.confirm("Late"));
  assert.equal(f.apply.mock.callCount(), 1);
  assert.ok(f.prepare.mock.calls[2].arguments[2].aborted);
});

test("exact byte keys survive collisions and only an explicit new text name is written", async t => {
  const byte = { name: "\0ff", label: "\\xFF ⟨/FF⟩", kind: "file" };
  const literal = { name: "\\xFF", kind: "file" };
  const f = await fixture(t, [byte.name], [byte, literal]);
  await act(() => f.edits.beginRename());
  await act(() => f.edits.confirm(byte.label));
  assert.equal(f.edits.editing, undefined);
  assert.equal(f.apply.mock.callCount(), 0);
  await act(() => f.edits.beginRename());
  assert.equal(f.prepare.mock.calls[1].arguments[1], byte.name);
  for (const partial of ["copy \\xFF", "new ⟨/FF⟩", "new ⟨FF⟩", "\0ff", ".", "..", "sub/file"]) {
    await act(() => f.edits.confirm(partial));
    assert.equal(f.edits.problem, "invalid");
    assert.equal(f.edits.editing, byte);
  }
  const next = " Report.📚 ";
  f.apply.mock.mockImplementation(async name => {
    f.publish([literal, { name, kind: "file" }]);
    return "confirmed";
  });
  await act(() => f.edits.confirm(next));
  assert.equal(f.apply.mock.callCount(), 1);
  assert.deepEqual(f.apply.mock.calls[0].arguments, [next]);
  assert.deepEqual(f.view.state.selected, [next]);
  assert.equal(f.byName.get(literal.name), literal);
});

test("refused preparation and completed changes never leave a retryable editor", async t => {
  const f = await fixture(t);
  f.prepare.mock.mockImplementationOnce(async () => refuse("EACCES"));
  await act(() => f.edits.beginRename());
  assert.equal(f.edits.problem, "denied");
  assert.equal(f.edits.editing, undefined);
  assert.equal(f.apply.mock.callCount(), 0);

  for (const status of ["changed", "unverified", "notSaved"]) {
    await act(() => f.edits.clearProblem());
    await act(() => f.edits.beginCreate());
    const submitting = f.edits;
    if (status === "notSaved") {
      f.db.raw.exec("CREATE TEMP TRIGGER fail BEFORE UPDATE ON open_windows BEGIN SELECT RAISE(ABORT, 'full'); END");
    } else {
      f.apply.mock.mockImplementationOnce(async () => status);
    }
    await act(() => submitting.confirm("Created"));
    assert.equal(f.edits.editing, undefined);
    assert.equal(f.edits.problem, status);
    assert.deepEqual(f.view.state.selected, [note.name]);
    await act(() => submitting.confirm("Retry"));
  }
  assert.equal(f.apply.mock.callCount(), 3);
});

test("the real browser supplies Home edits on Linux only", async t => {
  const home = await mkdtemp(join(process.env.FILES_TEST_ROOT ?? dir, "browser-"));
  const db = await LiveDb.open(":memory:");
  const frame = {};
  let tree, session;
  await act(async () => {
    tree = create(null);
    host.render = element => tree.update(element);
    host.probe = () => useProbe(frame);
    session = await startFiles(home, db);
    await session.open();
  });
  t.after(async () => {
    await act(() => tree.unmount());
    host.finish("ended");
    await rm(home, { recursive: true, force: true });
  });
  await act(() => session.cache.preload(""));
  assert.equal(frame.edits.canCreate, process.platform === "linux");
  if (process.platform !== "linux") return;
  folderWriter(t, session.cache);
  const reports = [];
  globalThis.__kitHost.request = text => {
    const request = JSON.parse(text);
    if (request.op === "unfinished") {
      reports.push(request.summary);
    }
    return "true";
  };
  await act(() => { assert.ok(frame.edits.beginCreate()); });
  assert.deepEqual(reports, []);
  await act(() => frame.edits.confirm("Album"));
  assert.deepEqual(reports, ["Saving 1 change", null]);
  assert.equal(frame.edits.problem, undefined);
  assert.ok((await stat(join(home, "Album"))).isDirectory());
  assert.equal(frame.byName.get("Album").kind, "directory");
  assert.deepEqual(frame.view.state.selected, ["Album"]);
});
