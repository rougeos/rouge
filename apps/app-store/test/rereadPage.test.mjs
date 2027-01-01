import assert from "node:assert/strict";
import { mkdir } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { createElement } from "react";
import { act, create } from "react-test-renderer";
import { bundleControllers } from "./bundleControllers.mjs";

// The whole page over a fake service, while List is read again (T3037).
const { folder, controllers } = await bundleControllers("reread", `
  export { LiveDb, setDb } from "@rouge-kit/live-query";
  export { appsService } from "@rouge-kit/system";
  export { fake, realOf, Fakes, SurfaceContext } from "@rouge-kit/react";
  export { createStoreIndex } from "./src/useStoreIndex.ts";
  export { AppStore } from "./src/appStore.tsx";
  export { AppTile } from "./src/appTile.tsx";
  export { useMarket, marketSession } from "./src/useMarket.ts";
  export { useStoreRefresh } from "./src/useStoreRefresh.ts";
`, [styleCompilerEsbuild()]);
const { LiveDb, setDb, appsService, fake, realOf, Fakes, SurfaceContext, createStoreIndex,
  AppStore, AppTile, useMarket, marketSession, useStoreRefresh } = controllers;
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const source = { name: "primary", title: "Primary", ours: true, state: "on", branch: "stable", mark: "first",
  catalogue: { path: "/generated/catalog", asked: 50, mark: "edition", source_mark: "first" } };
const offline = { ...source, name: "second", title: "Second", catalogue: undefined,
  catalogue_missing: "never-fetched", catalogue_fetch: "offline" };
const LINE = "You’re offline. Connect to a network to get all apps.";

async function open(t, name) {
  const db = await LiveDb.open(join(folder, name));
  createStoreIndex(db);
  setDb(db);
  const calls = [];
  function call(method, args, { signal, onProgress }) {
    const { promise, resolve } = Promise.withResolvers();
    calls.push({ method, signal, onProgress, resolve });
    return promise;
  }
  const services = marketSession("manage", call, call, async (_, arch) => Array.from({ length: 12 }, (_, n) =>
    ({ bundle: `app/org.example.Map${n}/${arch}/stable`, name: "Map " + n })));
  const surface = {};
  function listen(hear, of) {
    of.hear = hear;
    return () => { delete of.hear; };
  }
  const fakes = [
    fake(useMarket, route => realOf(useMarket)(route, services)),
    fake(useStoreRefresh, (store, catalogs, shared) => realOf(useStoreRefresh)(store, catalogs, shared, listen)),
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
  const watch = mark => act(() => all(appsService.watch)[0].onProgress(
    appsService.watch.read({ jobs: [], updates: "on", sources_mark: mark })));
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
  return { screen, watch, list, all, page, element, shows, surface, signal: kind => act(() => surface.hear({ kind })) };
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
  // A press finds no offer to go to until the new answer.
  await act(() => s.screen.root.findAllByType(AppTile)[0].props.onPress());
  assert.deepEqual(s.shows(), before);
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
