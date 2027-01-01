import assert from "node:assert/strict";
import { mkdir } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { createElement } from "react";
import { act, create } from "react-test-renderer";
import { bundleControllers } from "./bundleControllers.mjs";

// The whole page over a fake service, while List is read again (T3037, T3039).
const { folder, controllers } = await bundleControllers("reread", `
  export { LiveDb, setDb } from "@rouge-kit/live-query";
  export { appsService } from "@rouge-kit/system";
  export { fake, realOf, Fakes, SurfaceContext } from "@rouge-kit/react";
  export { createStoreIndex } from "./src/useStoreIndex.ts";
  export { AppStore } from "./src/appStore.tsx";
  export { AppTile } from "./src/appTile.tsx";
  export { useMarket, marketSession } from "./src/useMarket.ts";
  export { useStoreRefresh } from "./src/useStoreRefresh.ts";
  export { useOpenApp } from "./src/useOpenApp.ts";
  export { AppIcon, Button, Dialog, Select } from "@rouge-kit/components";
`, [styleCompilerEsbuild()]);
const { LiveDb, setDb, appsService, fake, realOf, Fakes, SurfaceContext, createStoreIndex,
  AppStore, AppTile, useMarket, marketSession, useStoreRefresh, Button, Dialog, Select, AppIcon, useOpenApp } = controllers;
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const source = { name: "primary", title: "Primary", ours: true, state: "on", branch: "stable", mark: "first",
  catalogue: { path: "/generated/catalog", asked: 50, mark: "edition", source_mark: "first" } };
const offline = { ...source, name: "second", title: "Second", catalogue: undefined,
  catalogue_missing: "never-fetched", catalogue_fetch: "offline" };
const LINE = "You’re offline. Connect to a network to get all apps.";

async function open(t, name, { entries = 12, readIcon, read, fakes: extra = [] } = {}) {
  const db = await LiveDb.open(join(folder, name));
  createStoreIndex(db);
  setDb(db);
  const calls = [];
  function call(method, args, { signal, onProgress }) {
    const { promise, resolve } = Promise.withResolvers();
    calls.push({ method, signal, onProgress, resolve });
    return promise;
  }
  const maps = async (_, arch) => Array.from({ length: entries }, (_, n) =>
    ({ bundle: `app/org.example.Map${n}/${arch}/stable`, name: "Map " + n,
      ...readIcon && { artwork: [{ type: "cached", name: `map${n}.png`, width: 64, height: 64 }] } }));
  const services = marketSession("manage", call, call, read ?? maps, readIcon);
  const surface = {};
  function listen(hear, of) {
    of.hear = hear;
    return () => { delete of.hear; };
  }
  const fakes = [
    fake(useMarket, route => realOf(useMarket)(route, services)),
    fake(useStoreRefresh, (store, catalogs, shared) => realOf(useStoreRefresh)(store, catalogs, shared, listen)),
    ...extra,
  ];
  await mkdir(folder, { recursive: true });
  let screen;
  await act(() => {
    screen = create(createElement(SurfaceContext.Provider, { value: surface },
      createElement(Fakes, { fakes }, createElement(AppStore, { testID: "software" }))));
  });
  t.after(async () => {
    await act(() => screen.unmount());
    db.raw.close();
  });
  const all = method => calls.filter(c => c.method === method);
  const watch = (mark, jobs = []) => act(() => all(appsService.watch)[0].onProgress(
    appsService.watch.read({ jobs, updates: "on", sources_mark: mark })));
  /** Answers the newest pending call of a method. */
  async function answer(method, value) {
    const next = all(method).findLast(c => !c.done);
    assert.ok(next, "expected a pending call");
    next.done = true;
    await act(async () => next.resolve({ kind: "done", value: method.read ? method.read(value) : value }));
  }
  async function list(sources, mark, apps = []) {
    const next = all(appsService.list).find(c => !c.done && !c.signal.aborted);
    assert.ok(next, "expected a pending List");
    next.done = true;
    await act(async () => next.resolve({ kind: "done",
      value: appsService.list.read({ apps, sources, image_apps: "known", sources_mark: mark }) }));
  }
  const page = () => screen.root.findAll(n => typeof n.type === "string" && n.props.role === "main")[0];
  // The element itself: a scroll position goes with it, and another one starts at the top.
  const element = () => page()?._fiber.stateNode;
  const shows = () => ({
    isGridShown: !!page(),
    tiles: screen.root.findAllByType(AppTile).length,
    hasLine: JSON.stringify(screen.toJSON()).includes(LINE),
  });
  return { screen, answer, watch, list, all, page, element, shows, surface, signal: kind => act(() => surface.hear({ kind })) };
}

test("T3037 the page stays when the window comes to the front while a source is offline", async t => {
  const s = await open(t, "front");
  await s.watch("v1");
  await s.list([source, offline], "v1");
  const before = s.shows();
  assert.deepEqual(before, { isGridShown: true, tiles: 12, hasLine: true });
  const element = s.element();
  await act(() => s.page().props.onScroll({ x: 0, y: 340 }));
  await s.signal("blur");
  await s.signal("focus");
  assert.equal(s.all(appsService.list).length, 2, "the front asked for a List");
  assert.deepEqual(s.shows(), before);
  assert.ok(s.element() === element, "the same element");
  await s.list([source, offline], "v1");
  assert.deepEqual(s.shows(), before);
  assert.ok(s.element() === element, "the same element");
});

test("T3037 the page stays through an ordinary reread", async t => {
  const s = await open(t, "ordinary");
  await s.watch("v1");
  await s.list([source], "v1");
  const before = s.shows();
  assert.equal(before.tiles, 12);
  const element = s.element();
  await s.watch("v2");
  assert.equal(s.all(appsService.list).length, 2, "the mark asked for a List");
  assert.deepEqual(s.shows(), before);
  await s.list([source], "v2");
  assert.deepEqual(s.shows(), before);
  assert.ok(s.element() === element, "the same element");
});

test("T3037 rows of a source that another one replaced do not stay", async t => {
  const s = await open(t, "replaced");
  await s.watch("v1");
  await s.list([source], "v1");
  await s.watch("v2");
  await s.list([{ ...source, mark: "second", catalogue: undefined, catalogue_missing: "never-fetched" }], "v2");
  assert.equal(s.shows().tiles, 0);
});

test("T3037 an app's page is not read again only because a source is offline", async t => {
  const s = await open(t, "app");
  await s.watch("v1");
  await s.list([source, offline], "v1");
  await act(() => s.screen.root.findAllByType(AppTile)[0].props.onPress());
  const element = s.element();
  assert.ok(element);
  await s.signal("blur");
  await s.signal("focus");
  assert.equal(s.all(appsService.list).length, 1);
  assert.ok(s.element() === element, "the same element");
});

test("T3037 Library stays through a reread", async t => {
  const s = await open(t, "library");
  const copy = { id: "org.example.Map0", name: "Map 0", source: "primary", branch: "stable", commit: "c1", place: "account",
    installation: "first", disk: 32, in_image: false, running: false, update: false, others: [] };
  await s.watch("v1");
  await s.list([source], "v1", [copy]);
  const sidebar = () => s.screen.root.find(n => typeof n.type === "string" && n.props.role === "tree");
  await act(() => sidebar().props.onFocus({ isFromKeyboard: true }));
  await act(() => sidebar().props.onKeyDown({ key: "ArrowDown" }));
  await act(() => sidebar().props.onKeyDown({ key: "Enter" }));
  const before = s.shows();
  assert.equal(before.tiles, 1);
  const element = s.element();
  await s.watch("v2");
  assert.equal(s.all(appsService.list).length, 2);
  assert.deepEqual(s.shows(), before);
  await s.list([source], "v2", [copy]);
  assert.deepEqual(s.shows(), before);
  assert.ok(s.element() === element, "the same element");
});

const ID = "org.example.Map0";
const copy = { id: ID, name: "Map 0", source: "primary", branch: "stable", commit: "c1", place: "account",
  installation: "first", disk: 32, in_image: false, running: false, update: false, others: [] };
const looked = { id: ID, source: "primary", branch: "stable", commit: "v2", name: "Map 0", can: "yes",
  disk: 12, download: 10, brings: [], permissions: { gets: [], refused: [] } };
const access = { ...copy, first_start: false, access: { gets: [], refused: [] } };

const textOf = node => typeof node === "string" ? node : node.children.map(textOf).join("");
const words = s => textOf(s.screen.root.find(n => typeof n.type === "string" && n.props.role === "main"));
const buttons = (s, label) => s.screen.root.findAllByType(Button).filter(b => textOf(b) === label);
function button(s, label) {
  const found = buttons(s, label);
  assert.equal(found.length, 1, `one ${label} button`);
  return found[0];
}
const press = found => act(() => found.props.onPress?.());

/** The page of an app, opened from Discover or Library, with its reports answered. */
async function app(t, name, { installed, sources = [source], jobs = [], fakes } = {}) {
  const s = await open(t, name, { entries: 1, fakes });
  await s.watch("v1", jobs);
  await s.list(sources, "v1", installed ? [installed] : []);
  await act(() => s.screen.root.findAllByType(AppTile)[0].props.onPress());
  if (s.all(appsService.look).length) await s.answer(appsService.look, looked);
  if (installed) await s.answer(appsService.access, { ...access, ...installed });
  return s;
}

/** A change elsewhere has List read again. The page, its words and its place stay,
 *  and the button is where it was, turned off, with nothing to do. */
async function held(s, label, method, { mark = "v2", jobs = [] } = {}) {
  const before = button(s, label);
  assert.ok(!before.props.isDisabled);
  const old = before.props.onPress;
  const shown = words(s);
  const element = s.element();
  await act(() => s.page().props.onScroll({ x: 0, y: 120 }));
  const calls = s.all(method).length;
  await s.watch(mark, jobs);
  assert.ok(s.element() === element, "the same element");
  assert.equal(words(s), shown);
  const during = button(s, label);
  assert.equal(during.props.isDisabled, true);
  await press(during);
  await act(() => old());
  assert.equal(s.all(method).length, calls, "a press sends nothing");
  assert.equal(s.screen.root.findAllByType(Dialog).length, 0);
  return { element, shown };
}

test("T3039 Install: the app's page stays through a reread, and no press acts on the old answer", async t => {
  const s = await app(t, "install");
  const { element } = await held(s, "Install", appsService.install);
  await s.list([source], "v2");
  assert.ok(s.element() === element, "the same element");
  const now = button(s, "Install");
  assert.ok(!now.props.isDisabled);
  await press(now);
  assert.equal(s.all(appsService.install).length, 1);
});

test("T3039 Update: held with the page, and gone from its place when the new answer has none", async t => {
  const s = await app(t, "update", { installed: { ...copy, update: true } });
  await held(s, "Update", appsService.update);
  await s.list([source], "v2", [{ ...copy, update: true }]);
  // The reports are asked again: the page stays as it was until they are there.
  assert.equal(button(s, "Update").props.isDisabled, true);
  await s.answer(appsService.access, access);
  assert.ok(!button(s, "Update").props.isDisabled);
  await press(button(s, "Update"));
  assert.equal(s.all(appsService.update).length, 1);
});

test("T3039 Remove: held, with an open question about it withdrawn", async t => {
  const s = await app(t, "remove", { installed: copy });
  await press(button(s, "Remove…"));
  const confirm = s.screen.root.findByType(Dialog).props.onConfirm;
  // The question is about the copy of the old answer, and closes with it.
  await s.watch("v2");
  assert.equal(s.screen.root.findAllByType(Dialog).length, 0);
  await act(() => confirm());
  assert.equal(s.all(appsService.remove).length, 0);
  await s.list([source], "v2", [copy]);
  await s.answer(appsService.access, access);
  await held(s, "Remove…", appsService.remove, { mark: "v3" });
  await s.list([source], "v3", [copy]);
  await s.answer(appsService.access, access);
  await press(button(s, "Remove…"));
  await act(() => s.screen.root.findByType(Dialog).props.onConfirm());
  assert.equal(s.all(appsService.remove).length, 1);
});

test("T3039 Cancel: held with the page while List is read", async t => {
  const s = await app(t, "cancel");
  await press(button(s, "Install"));
  await s.answer(appsService.install, { job: "j1" });
  const job = { job: "j1", id: ID, kind: "install", by: "person", source: "primary", step: "downloading", percent: 5 };
  await s.watch("v1", [job]);
  await held(s, "Cancel", appsService.cancel, { jobs: [job] });
  await s.list([source], "v2");
  // It takes no press in its first moment (T3074).
  const later = Date.now() + 2000;
  t.mock.method(Date, "now", () => later);
  await press(button(s, "Cancel"));
  assert.equal(s.all(appsService.cancel).length, 1);
});

test("T3039 the choice of a source is held with the page", async t => {
  const second = { ...source, name: "second", title: "Second" };
  const s = await app(t, "choose", { sources: [source, second] });
  const select = () => s.screen.root.findByType(Select);
  assert.ok(!select().props.isDisabled);
  const chosen = select().props.value;
  const other = select().props.options.find(option => option.value && option.value !== chosen).value;
  const old = select().props.onChange;
  const looks = s.all(appsService.look).length;
  await s.watch("v2");
  assert.equal(select().props.isDisabled, true);
  await act(() => { select().props.onChange(other); old(other); });
  assert.equal(select().props.value, chosen);
  assert.equal(s.all(appsService.look).length, looks);
  await s.list([source, second], "v2");
  assert.ok(!select().props.isDisabled);
  await act(() => select().props.onChange(other));
  assert.equal(select().props.value, other);
});

test("T3039 an installed app's Install leaves its place to nothing, never to Remove", async t => {
  const s = await app(t, "installed");
  const host = node => {
    let above = node.parent;
    while (typeof above.type !== "string") above = above.parent;
    return above;
  };
  const place = host(button(s, "Install"))._fiber.stateNode;
  await press(button(s, "Install"));
  await s.answer(appsService.install, { job: "j1" });
  const job = { job: "j1", id: ID, kind: "install", by: "person", source: "primary", step: "done",
    changed: true, restart: false };
  await s.watch("v1", [job]);
  await s.list([source], "v1", [copy]);
  await s.answer(appsService.access, access);
  assert.ok(!button(s, "Remove…").props.isDisabled);
  // The same element as before, and now without a button.
  const slot = s.screen.root.find(node => typeof node.type === "string" && node._fiber.stateNode === place);
  assert.equal(slot.findAllByType(Button).length, 0);
});

const updates = async (t, name, jobs = []) => {
  const s = await open(t, name, { entries: 1 });
  await s.watch("v1", jobs);
  await s.list([source], "v1", [{ ...copy, update: true }]);
  const sidebar = () => s.screen.root.find(n => typeof n.type === "string" && n.props.role === "tree");
  await act(() => sidebar().props.onFocus({ isFromKeyboard: true }));
  for (const key of ["ArrowDown", "ArrowDown", "Enter"]) await act(() => sidebar().props.onKeyDown({ key }));
  return s;
};

test("T3039 Update All is held with the Updates list, and its line does not change", async t => {
  const s = await updates(t, "update-all");
  const { element } = await held(s, "Update All", appsService.updateAll);
  await s.list([source], "v2", [{ ...copy, update: true }]);
  assert.ok(s.element() === element, "the same element");
  await press(button(s, "Update All"));
  assert.equal(s.all(appsService.updateAll).length, 1);
});

test("T3039 the automatic group's Update All is held", async t => {
  const group = { job: "g1", kind: "update_all", id_missing: "many", by: "itself", step: "downloading", percent: 5 };
  const s = await updates(t, "group", [group]);
  await held(s, "Update All", appsService.updateAll, { jobs: [group] });
});

test("T3039 the line of an up to date Updates page does not change for a reread", async t => {
  const s = await open(t, "line", { entries: 1 });
  await s.watch("v1");
  await s.list([source], "v1", [copy]);
  const sidebar = () => s.screen.root.find(n => typeof n.type === "string" && n.props.role === "tree");
  await act(() => sidebar().props.onFocus({ isFromKeyboard: true }));
  for (const key of ["ArrowDown", "ArrowDown", "Enter"]) await act(() => sidebar().props.onKeyDown({ key }));
  const shown = words(s);
  await s.watch("v2");
  assert.equal(words(s), shown);
  await s.list([source], "v2", [copy]);
  assert.equal(words(s), shown);
});

test("T3039 the picture of an app's page is kept through a reread", async t => {
  const readIcon = async () => ({ releases: 0, release() { this.releases++; } });
  const s = await open(t, "picture", { entries: 1, readIcon });
  await s.watch("v1");
  await s.list([source], "v1");
  await act(() => s.screen.root.findAllByType(AppTile)[0].props.onPress());
  await s.answer(appsService.look, looked);
  const picture = () => s.screen.root.findByType(AppIcon).props.icon;
  const before = picture();
  assert.ok(before);
  await s.watch("v2");
  assert.equal(picture(), before);
  assert.equal(before.releases, 0);
  await s.list([source], "v2");
  assert.equal(picture(), before);
  assert.equal(before.releases, 0);
});

test("T3039 Open is off while the page is held", async t => {
  const opened = [];
  const openable = fake(useOpenApp, id => ({ availability: "open", status: "idle", open: () => opened.push(id) }));
  const s = await app(t, "open", { installed: copy, fakes: [openable] });
  assert.ok(!button(s, "Open").props.isDisabled);
  await s.watch("v2");
  assert.equal(button(s, "Open").props.isDisabled, true);
  await s.list([source], "v2", [copy]);
  await s.answer(appsService.access, access);
  assert.ok(!button(s, "Open").props.isDisabled);
  await press(button(s, "Open"));
  assert.deepEqual(opened, [ID]);
});

/** Two apps with a picture each, and the pictures that were read for them. */
async function pictured(t, name) {
  const images = [];
  const readIcon = async (row) => {
    const image = { bundle: row.bundle, releases: 0, release() { this.releases++; } };
    images.push(image);
    return image;
  };
  // Another edition of the catalogue has the second app under another bundle.
  const read = async (from, arch) => [0, 1].map(n => ({
    bundle: `app/org.example.Map${n}/${arch}/${n && from.catalogue.mark !== "edition" ? "next" : "stable"}`,
    name: "Map " + n, artwork: [{ type: "cached", name: `map${n}.png`, width: 64, height: 64 }],
  }));
  const s = await open(t, name, { readIcon, read });
  await s.watch("v1");
  await s.list([source], "v1");
  const icons = () => s.screen.root.findAllByType(AppTile).map(tile => tile.props.app.icon);
  const before = icons();
  assert.equal(before.filter(Boolean).length, 2);
  await s.watch("v2");
  const kept = () => {
    assert.ok(icons().every((icon, i) => icon === before[i]), "the same pictures");
    assert.deepEqual(before.map(image => image.releases), [0, 0]);
  };
  kept();
  return { s, images, icons, before, kept };
}

test("T3037 a picture stays through a reread, and into its answer", async t => {
  const { s, images, kept } = await pictured(t, "pictures");
  await s.list([source], "v2");
  kept();
  assert.equal(images.length, 2);
});

test("T3037 a picture of another catalogue or another bundle replaces the held one", async t => {
  const { s, images, icons, before } = await pictured(t, "edition");
  await s.list([{ ...source, catalogue: { ...source.catalogue, mark: "next" } }], "v2");
  assert.deepEqual(before.map(image => image.releases), [1, 1]);
  assert.equal(images.length, 4);
  assert.ok(icons().every((icon, i) => icon === images[i + 2]));
  assert.match(images[3].bundle, /Map1\/.*\/next$/);
});

// T3063: a press is down on a result while the results arrive anew. A click reaches a button only
// when the one it went down on is still there at the release.
async function pressed(t, name, read) {
  const s = await open(t, name, { read });
  await s.watch("v1");
  await s.list([source], "v1");
  const row = () => s.screen.root.findAll(n => typeof n.type === "string" && n.props.role === "button" &&
    (n.props["aria-label"] ?? n.props.label) === "Map 1")[0];
  const down = row()._fiber.stateNode;
  const release = async () => {
    assert.ok(row()?._fiber.stateNode === down, "the row that was pressed is still there");
    await act(() => (row().props.onPress ?? row().props.onClick)());
  };
  const opened = () => s.screen.root.findAllByType(AppTile).length === 0 && s.page()?.props["aria-label"] === "Map 1";
  const edition = mark => [{ ...source, catalogue: { ...source.catalogue, mark } }];
  return { s, row, release, opened, edition };
}

test("T3063 a press holds while a new edition of the catalogue replaces the results", async t => {
  const importing = Promise.withResolvers();
  const maps = (arch) => Array.from({ length: 3 }, (_, n) =>
    ({ bundle: `app/org.example.Map${n}/${arch}/stable`, name: "Map " + n }));
  const p = await pressed(t, "press-edition", async (from, arch) => {
    if (from.catalogue.value.mark.value !== "edition") {
      await importing.promise;
    }
    return maps(arch);
  });
  await p.s.watch("v2");
  await p.s.list(p.edition("next"), "v2");
  assert.ok(p.row(), "the results stay while the edition is read");
  await act(async () => importing.resolve());
  await p.release();
  assert.ok(p.opened());
});

test("T3063 a release while the results are read again opens the page with their answer", async t => {
  const p = await pressed(t, "press-reading");
  await p.s.watch("v2");
  await p.release();
  assert.equal(p.opened(), false);
  await p.s.list([source], "v2");
  assert.ok(p.opened());
});

test("T3063 a result that the new answer no longer has opens nothing, then or later", async t => {
  let apps = [0, 1];
  const p = await pressed(t, "press-gone", async (from, arch) => apps.map(n =>
    ({ bundle: `app/org.example.Map${n}/${arch}/stable`, name: "Map " + n })));
  await p.s.watch("v2");
  await p.release();
  apps = [0];
  await p.s.list(p.edition("next"), "v2");
  assert.equal(p.s.shows().tiles, 1);
  apps = [0, 1];
  await p.s.watch("v3");
  await p.s.list(p.edition("later"), "v3");
  assert.equal(p.s.shows().tiles, 2);
});

// T3063: rows are keyed by the app alone, so a list has one tile for an app however many copies.
test("T3063 an app that two sources offer, or that is installed twice, has one tile", async t => {
  const s = await open(t, "one-tile");
  const copy = { id: "org.example.Map0", name: "Map 0", source: "primary", branch: "stable", commit: "c1", place: "account",
    installation: "first", disk: 32, in_image: false, running: false, update: false, others: [] };
  const second = { ...source, name: "second", title: "Second" };
  await s.watch("v1");
  await s.list([source, second], "v1",
    [copy, { ...copy, source: "second", branch: "beta", place: "image", installation: "other" }]);
  const names = () => s.screen.root.findAllByType(AppTile).map(tile => tile.props.app.id);
  assert.equal(names().length, 12);
  assert.equal(new Set(names()).size, 12);
  const sidebar = () => s.screen.root.find(n => typeof n.type === "string" && n.props.role === "tree");
  await act(() => sidebar().props.onFocus({ isFromKeyboard: true }));
  await act(() => sidebar().props.onKeyDown({ key: "ArrowDown" }));
  await act(() => sidebar().props.onKeyDown({ key: "Enter" }));
  assert.deepEqual(names(), ["org.example.Map0"]);
});
