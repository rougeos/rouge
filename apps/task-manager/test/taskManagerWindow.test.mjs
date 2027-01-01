import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { pathToFileURL } from "node:url";
import { build } from "esbuild";
import { createElement } from "react";
import { act, create } from "react-test-renderer";

const scratch = join(import.meta.dirname, "../../../build");
await mkdir(scratch, { recursive: true });
const folder = await mkdtemp(join(scratch, "task-manager-window-"));
after(() => rm(folder, { recursive: true, force: true }));
const bundle = join(folder, "window.mjs");
await build({
  stdin: {
    contents: `export { LiveDb } from "@rouge-kit/live-query";
      export { openWindowState, useTaskManagerWindow } from "./useTaskManagerWindow.ts";`,
    resolveDir: join(import.meta.dirname, "../src"),
  },
  outfile: bundle,
  platform: "node",
  format: "esm",
  bundle: true,
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
});
const { LiveDb, openWindowState, useTaskManagerWindow } = await import(pathToFileURL(bundle).href);
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

async function mount(t, saved) {
  let root, view;
  function Probe() {
    view = useTaskManagerWindow(saved);
    return null;
  }
  await act(() => { root = create(createElement(Probe)); });
  t.after(() => act(() => root.unmount()));
  return {
    get view() { return view; },
    redraw: () => act(() => root.update(createElement(Probe))),
  };
}

test("only changes to search, sort and final size write the window, and all three reopen together", async t => {
  // Use a scratch database without the native extension for reserved disk space.
  t.mock.method(LiveDb, "openState", async (name, options) => {
    const db = await LiveDb.open(join(folder, name), options);
    return "reason" in db ? db : { db };
  });
  const first = await openWindowState();
  const writes = t.mock.method(first.db, "run");
  const window = await mount(t, first);
  assert.equal(window.view.search, "");
  assert.deepEqual(window.view.sort, { column: "cpu", direction: "descending" });
  assert.equal(window.view.size, undefined);
  await window.redraw();
  assert.equal(writes.mock.callCount(), 0);

  const sort = { column: "memory", direction: "ascending" };
  const size = { width: 735, height: 500 };
  const search = " Splice ’ 管理 ";
  await act(() => {
    window.view.setSearch(search);
    window.view.setSort(sort);
    window.view.keep(size);
  });
  await window.redraw();
  await act(() => {
    window.view.setSearch(search);
    window.view.setSort({ ...sort });
    window.view.keep({ ...size });
  });
  assert.equal(writes.mock.callCount(), 3);
  assert.deepEqual({ ...first.db.get("SELECT * FROM windows") }, {
    id: 1, search, sort_column: sort.column, direction: sort.direction, ...size,
  });
  first.db.raw.close();
  const saved = await openWindowState();
  const reopened = await mount(t, saved);
  assert.equal(reopened.view.search, search);
  assert.deepEqual(reopened.view.sort, sort);
  assert.deepEqual(reopened.view.size, size);

  saved.db.raw.exec("UPDATE windows SET width = -1, sort_column = 'gone'");
  saved.db.raw.close();
  const fallback = await openWindowState();
  assert.deepEqual(fallback.view, { search, sort: { column: "cpu", direction: "descending" }, size: undefined });
  fallback.db.raw.exec("PRAGMA user_version = 2");
  fallback.db.raw.close();
  assert.equal(await openWindowState(), undefined);
});

test("saving search, sort and size keeps a window detail added by a newer Task Manager", async t => {
  const db = await LiveDb.open(":memory:");
  t.after(() => db.raw.close());
  t.mock.method(LiveDb, "openState", async () => ({ db }));
  const saved = await openWindowState();
  db.raw.exec("ALTER TABLE windows ADD COLUMN name_width INTEGER NOT NULL DEFAULT 200");
  const window = await mount(t, saved);
  await act(() => window.view.setSearch("Mail"));
  assert.equal(db.get("SELECT name_width FROM windows WHERE id = 1").name_width, 200);
  db.raw.exec("UPDATE windows SET name_width = 260 WHERE id = 1");
  await act(() => {
    window.view.setSearch("Notes");
    window.view.setSort({ column: "name", direction: "ascending" });
    window.view.keep({ width: 735, height: 500 });
  });
  assert.deepEqual({ ...db.get("SELECT * FROM windows") }, {
    id: 1, search: "Notes", sort_column: "name", direction: "ascending", width: 735, height: 500, name_width: 260,
  });
  assert.equal(db.get("PRAGMA user_version").user_version, 1);
});

test("the canvas and a window without a state folder work in memory", async t => {
  const open = t.mock.method(LiveDb, "openState", async () => ({ reason: "noFolder" }));
  const window = await mount(t, undefined);
  await act(() => window.view.setSearch("Notes"));
  assert.equal(window.view.search, "Notes");
  assert.equal(open.mock.callCount(), 0);
  assert.equal(await openWindowState(), undefined);
  assert.equal(open.mock.callCount(), 1);
});

test("a failed save keeps the edit for the next change", async t => {
  const db = { run: t.mock.fn() };
  db.run.mock.mockImplementationOnce(() => { throw new Error("full"); });
  const window = await mount(t, { db });
  await act(() => window.view.setSearch("Mail"));
  assert.equal(window.view.search, "Mail");
  await act(() => window.view.setSort({ column: "name", direction: "ascending" }));
  assert.deepEqual(db.run.mock.calls[1].arguments[1], ["Mail", "name", "ascending", null, null]);
});

test("a window database that the last start still holds is asked for again, and what was saved comes back", async t => {
  const db = await LiveDb.open(":memory:");
  t.after(() => db.raw.close());
  const open = t.mock.method(LiveDb, "openState", async () => ({ db }));
  await openWindowState();
  db.raw.exec("INSERT INTO windows (id, search, sort_column, direction, width, height) VALUES (1, 'Mail', 'name', 'ascending', 735, 500)");
  open.mock.resetCalls();
  open.mock.mockImplementationOnce(async () => ({ reason: "inUse" }));
  const saved = await openWindowState();
  assert.deepEqual(saved?.view, { search: "Mail", sort: { column: "name", direction: "ascending" }, size: { width: 735, height: 500 } });
  assert.equal(open.mock.callCount(), 2);
});

test("a window database that stays in use is given up after twenty more tries", async t => {
  const open = t.mock.method(LiveDb, "openState", async () => ({ reason: "inUse" }));
  assert.equal(await openWindowState(), undefined);
  assert.equal(open.mock.callCount(), 21);
});
