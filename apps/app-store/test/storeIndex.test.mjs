import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { after, test } from "node:test";
import { pathToFileURL } from "node:url";
import { build } from "esbuild";
import { createElement } from "react";
import { act, create } from "react-test-renderer";

const app = join(import.meta.dirname, "..");
const scratch = join(app, "../../build");
mkdirSync(scratch, { recursive: true });
const folder = mkdtempSync(join(scratch, "store-index-"));
after(() => rmSync(folder, { recursive: true, force: true }));
const bundle = join(folder, "controller.mjs");
await build({
  stdin: {
    contents: `
      export { LiveDb, setDb } from "@rouge-kit/live-query";
      export { appsService } from "@rouge-kit/system";
      export { catalogKey, createStoreIndex, useStoreIndex } from "./src/useStoreIndex.ts";
      export { prepareListings, prepareSearch, resolveListings, searchKeys } from "./src/listings.ts";
      export { storeJobs } from "./src/useStoreJobs.ts";
      export { useStoreActions } from "./src/useStoreActions.ts";
      export { useStoreInventory } from "./src/useStoreInventory.ts";
      export { useStoreIcons } from "./src/useStoreIcons.ts";
    `,
    resolveDir: app,
  },
  outfile: bundle,
  platform: "node",
  format: "esm",
  bundle: true,
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
});
const { LiveDb, setDb, appsService, catalogKey, createStoreIndex, useStoreIndex, prepareListings, prepareSearch,
  resolveListings, searchKeys, storeJobs, useStoreActions, useStoreInventory, useStoreIcons } = await import(pathToFileURL(bundle).href);
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const main = { name: "main", title: "Store", ours: true, state: "on", branch: "stable", mark: "one",
  catalogue: { path: "/generated/apps", asked: 50, mark: "edition" } };
const other = { ...main, name: "other" };
const id = "org.example.Studio";
function item(name, branch = "stable", appId = id, cpu = "x86_64") {
  return { bundle: `app/${appId}/${cpu}/${branch}`, name };
}

// Stand in for a completed import. Only the matcher chooses search rows
// and resolves conflicting builds and artwork.
function publish(db, input, entries, locale = "fr-CA", cpu = "x86_64") {
  const [source] = appsService.list.read({ apps: [], sources: [input] }).sources;
  const key = catalogKey(source, cpu, locale);
  const { apps, rows } = resolveListings(source, cpu, entries);
  const chosen = new Set(rows);
  const builds = [...apps.values()].flatMap(branches => [...branches.values()].filter(Boolean));
  const keys = searchKeys(builds, locale);
  db.transaction(() => {
    db.run("DELETE FROM store_listings WHERE catalog = ?", [key], ["store_listings"]);
    keys.forEach(({ row, name, words }, ordinal) => {
      const { origin, ...data } = row;
      db.run("INSERT INTO store_listings VALUES (?, ?, ?, ?, ?, ?, ?)",
        [key, row.bundle, JSON.stringify(data), ordinal, Number(chosen.has(row)), name, words], ["store_listings"]);
    });
  });
}

async function session(t, name, sources, readIcon = async () => undefined, initialMark) {
  const db = await LiveDb.open(join(folder, name));
  createStoreIndex(db);
  setDb(db);
  const calls = [];
  const latest = [];
  const watches = [];
  const jobs = storeJobs((method, _, { onProgress, signal }) => {
    assert.equal(method, appsService.watch);
    const { promise, resolve } = Promise.withResolvers();
    watches.push({
      signal,
      send: (mark, updates = "on") => onProgress(method.read({
        jobs: [], updates, sources_mark: mark, sources_mark_missing: mark === undefined ? "not-known" : undefined,
      })),
      end: () => resolve({ kind: "unknown", reason: "closed" }),
    });
    return promise;
  });
  let store, icons, root;
  function call(method) {
    const { promise, resolve } = Promise.withResolvers();
    calls.push({ method, resolve });
    return promise;
  }
  function Reader({ current, catalogs, index, query = "", offset, locale = "fr-CA", cpu = "x86_64" }) {
    const page = useStoreIndex(current, catalogs, cpu, locale, query, offset);
    latest[index] = page;
    return index === 0 ? createElement(Icons, { current, page }) : null;
  }
  function Icons({ current, page }) {
    icons = useStoreIcons(current, page.matches, page.pageCatalog, readIcon);
    return null;
  }
  function Screen({ selection, ...search }) {
    store = useStoreInventory(selection, call, call);
    const { catalogs } = useStoreActions(store, jobs, call);
    return [0, 1].map(index => createElement(Reader, { key: index, index, current: store, catalogs, ...search }));
  }
  async function answer(method, fields) {
    const next = calls.shift();
    assert.equal(next.method, method);
    await act(async () => next.resolve(fields ? { kind: "done", value: method.read(fields) } : { kind: "unknown", reason: "timeout" }));
  }
  const list = (sources, mark) => answer(appsService.list, sources && { apps: [], sources, sources_mark: mark });
  await act(() => { root = create(createElement(Screen)); });
  async function close() {
    if (!root) return;
    await act(() => root.unmount());
    root = undefined;
    db.raw.close();
  }
  t.after(close);
  await list(sources, initialMark);
  return {
    db, latest, watches, calls, answer, list, close,
    get store() { return store; },
    get icons() { return icons; },
    get page() { return latest[0]; },
    render: options => act(() => root.update(createElement(Screen, options))),
    reread: async sources => {
      await act(() => store.rereadLocal());
      await list(sources);
    },
    check(total, names) {
      for (const page of latest) {
        assert.equal(page.total, total);
        assert.deepEqual(page.matches.map(row => row.name), names);
      }
    },
  };
}

test("both readers filter before paging and reject a withdrawn source even after late publication and restart", async t => {
  const s = await session(t, "catalog.db", [main, other]);
  const entries = Array.from({ length: 26 }, (_, i) => item("Main " + i, "stable", "org.example.App" + i));
  await act(() => publish(s.db, other, [item("Other")]));
  s.check(1, ["Other"]);
  await act(() => publish(s.db, main, entries));
  s.check(27, entries.slice(0, 24).map(row => row.name));
  await s.render({ offset: 24 });
  s.check(27, ["Main 24", "Main 25", "Other"]);
  await s.render({ offset: 48 });
  s.check(27, []);
  await s.render({});
  const previous = s.page;
  const first = previous.matches[0];
  assert.ok(previous.selectionFor(first));
  await act(() => {
    s.store.rereadLocal();
    assert.equal(previous.selectionFor(first), undefined);
  });
  s.check(0, []);
  await s.list([{ ...main, state: "off" }, other]);
  s.check(1, ["Other"]);
  const replacement = { ...main, mark: "two" };
  for (const changed of [replacement, { ...main, catalogue: { ...main.catalogue, mark: "next" } },
      { ...main, branch: "beta" }, { ...main, mark: undefined }, { ...main, catalogue: { ...main.catalogue, mark: undefined } }]) {
    await s.reread([changed, other]);
    s.check(1, ["Other"]);
  }
  await s.reread([main, replacement, other]);
  s.check(1, ["Other"]);
  await s.reread([replacement, other]);
  await act(() => publish(s.db, replacement, [item("Replacement")]));
  const current = s.page;
  await act(() => publish(s.db, main, entries));
  s.check(2, ["Replacement", "Other"]);
  assert.ok(current.selectionFor(current.matches[1]));
  assert.equal(previous.selectionFor(first), undefined);
  await s.reread(undefined);
  s.check(0, []);
  await s.reread([other]);
  s.check(1, ["Other"]);
  await s.close();
  const reopened = await session(t, "catalog.db", [other, replacement]);
  reopened.check(2, ["Other", "Replacement"]);
  await act(() => reopened.store.refresh("main"));
  await reopened.answer(appsService.refresh, undefined);
  await reopened.list([other, replacement]);
  reopened.check(2, ["Other", "Replacement"]);
  assert.equal(reopened.calls.length, 0);
});

test("use Store search order and locale for every query and retire previous visits and publications", async t => {
  const s = await session(t, "search.db", [main, other]);
  const first = [{ ...item("Dessiner"), description: "Photo 100%" }, item("Hidden", "beta"),
    item("Conflict", "stable", "C"), item("Also", "stable", "C"), item("Other branch", "beta", "C")];
  const second = [item("Photo École")];
  await act(() => {
    publish(s.db, main, first);
    publish(s.db, other, second);
    publish(s.db, main, [item("Draw")], "en-US");
    publish(s.db, main, [item("Arm", "stable", id, "aarch64")], "fr-CA", "aarch64");
  });
  const catalogs = s.store.inventory.sources.map((source, i) => prepareListings(source, "x86_64", [first, second][i]));
  const search = prepareSearch(s.store, catalogs, "fr-CA");
  const old = s.page;
  for (const query of ["", " Photo ", "e\u0301cole photo", "ecole", "100%", "_", "Hidden", "C", ""]) {
    await s.render({ query });
    const rows = search.matchesFor(s.store, query);
    s.check(rows.length, rows.map(row => row.name));
  }
  assert.equal(old.selectionFor(old.matches[0]), undefined);
  await s.render({ cpu: "aarch64" });
  s.check(1, ["Arm"]);
  await s.render({ locale: "en-US" });
  s.check(1, ["Draw"]);
  const before = s.page;
  await act(() => {
    publish(s.db, main, [], "en-US");
    assert.equal(before.selectionFor(before.matches[0]), undefined);
  });
  s.check(0, []);
});

test("only a fresh Look selects the exact branch for artwork, and a retired icon cannot reappear", async t => {
  const images = [];
  const s = await session(t, "icons.db", [main], async (row, variant, size, signal) => {
    const { promise, resolve } = Promise.withResolvers();
    images.push({ row, variant, size, signal, resolve });
    return promise;
  });
  const picture = (name, size) => ({ type: "cached", width: size, height: size, name });
  await act(() => publish(s.db, main, [
    { ...item("Studio"), artwork: [picture("small.png", 64), picture("claimed.png", 128)] },
    { ...item("Beta", "beta"), artwork: [picture("large.png", 128)] },
    { ...item("Dev", "dev"), artwork: [picture("claimed.png", 128)] },
  ]));
  const row = s.page.matches[0];
  const selection = s.page.selectionFor(row);
  assert.deepEqual(selection, { id, offer: { source: "main" } });
  assert.deepEqual(row.artwork.map(icon => icon.name), ["small.png"]);
  await s.render({ selection });
  assert.equal(s.page.pageCatalog, undefined);
  assert.equal(images.length, 1);
  await s.answer(appsService.look, { id, source: "main", commit: "fresh", branch: "beta", name: "Beta",
    can: "yes", disk: 4, download: 3, brings: [] });
  assert.deepEqual(images.map(image => [image.size, image.variant.name]), [[64, "small.png"], [128, "large.png"]]);
  const previous = s.page.pageCatalog;
  let released = 0;
  const image = { release: () => released++ };
  await act(async () => images[0].resolve(image));
  assert.equal(s.icons.results.get(row), image);
  await s.reread([{ ...main, mark: "changed" }]);
  assert.equal(previous.offeredFor(s.store), undefined);
  assert.ok(images.every(image => image.signal.aborted));
  await act(async () => images[1].resolve(image));
  assert.equal(released, 2);
  assert.equal(s.icons.page, undefined);
  s.check(0, []);
  assert.equal(s.calls.length, 0);
});

test("Watch retires a catalog press before render and rereads locally without selecting an app", async t => {
  let released = 0;
  const s = await session(t, "watch.db", [main, other], async () => ({ release: () => released++ }), "A");
  const [watch] = s.watches;
  await act(() => watch.send("A"));
  await s.render({ query: "studio" });
  await act(() => {
    publish(s.db, main, [{ ...item("Studio"), artwork: [{ type: "cached", width: 64, height: 64, name: "studio.png" }] }]);
    publish(s.db, other, [item("Studio B"), item("Unrelated", "stable", "X")]);
  });
  s.check(2, ["Studio", "Studio B"]);
  const before = s.page;
  const row = before.matches[0];
  assert.ok(s.icons.results.has(row));
  await act(() => {
    watch.send("B");
    assert.equal(before.selectionFor(row), undefined);
  });
  s.check(0, []);
  assert.equal(released, 1);
  await s.list([{ ...main, state: "off" }, other], "B");
  s.check(1, ["Studio B"]);
  const replacement = { ...main, mark: "replacement" };
  await act(() => watch.send("C"));
  await s.list([replacement, other], "C");
  s.check(1, ["Studio B"]);
  await act(() => publish(s.db, replacement, [item("New Studio")]));
  s.check(2, ["Studio B", "New Studio"]);
  await act(() => watch.send("D"));
  await s.list([{ ...replacement, catalogue: { ...main.catalogue, mark: "next" } }, other], "D");
  s.check(1, ["Studio B"]);
  assert.equal(before.selectionFor(row), undefined);
  assert.equal(s.icons.results.size, 0);
  assert.equal(s.watches.length, 1);
  assert.equal(s.calls.length, 0);
});

test("a first Watch without a sources mark retires a marked List even before render", async t => {
  const s = await session(t, "first.db", [main, other], undefined, "A");
  await act(() => {
    publish(s.db, main, [item("Studio")]);
    publish(s.db, other, [item("Alternative")]);
  });
  const [watch] = s.watches;
  const before = s.page;
  const row = before.matches[0];
  assert.ok(before.selectionFor(row));
  assert.equal(s.calls.length, 0);
  await act(() => {
    watch.send(undefined);
    assert.equal(before.selectionFor(row), undefined);
  });
  s.check(0, []);
  await act(() => watch.send(undefined, "off"));
  assert.deepEqual(s.calls.map(c => c.method), [appsService.list]);
  await s.list([{ ...main, mark: undefined, mark_missing: "not-known" }, other], "B");
  await act(() => watch.send(undefined));
  s.check(1, ["Alternative"]);
  assert.equal(before.selectionFor(row), undefined);
  assert.ok(s.page.selectionFor(s.page.matches[0]));
  assert.equal(s.calls.length, 0);
});

test("stale, missing and failed inventory observations are bounded, reconnect uses one local read", async t => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const s = await session(t, "reconnect.db", [main]);
  await act(() => publish(s.db, main, [item("Studio")]));
  const [watch] = s.watches;
  const before = s.page;
  await act(() => {
    watch.send(undefined);
    assert.ok(before.selectionFor(before.matches[0]));
  });
  s.check(1, ["Studio"]);
  assert.ok(s.page.selectionFor(s.page.matches[0]));
  assert.equal(s.calls.length, 0);
  await act(() => watch.send("A"));
  await s.list([main]);
  s.check(1, ["Studio"]);
  await act(() => watch.send("A", "off"));
  assert.equal(s.calls.length, 0);
  await act(() => watch.send("B"));
  await act(() => watch.send("C"));
  assert.equal(s.calls.length, 1);
  await s.list([main], "B");
  await s.list([main], "B");
  await act(() => watch.send("C", "off"));
  assert.equal(s.calls.length, 0);
  await act(() => watch.send("D"));
  await s.list(undefined);
  await act(() => watch.send("D", "off"));
  s.check(0, []);
  assert.equal(s.calls.length, 0);
  await act(() => watch.send("E"));
  await s.list([main], "E");
  s.check(1, ["Studio"]);
  await act(async () => watch.end());
  s.check(0, []);
  await act(() => t.mock.timers.tick(1000));
  assert.equal(s.watches.length, 2);
  await act(() => s.watches[1].send("E"));
  await s.list([main], "E");
  s.check(1, ["Studio"]);
  assert.equal(s.calls.length, 0);
});

for (const reconnect of [false, true]) {
  test(`a missing sources mark reconciles each source once, reconnect ${reconnect}`, async t => {
    t.mock.timers.enable({ apis: ["setTimeout"] });
    const image = Promise.withResolvers();
    const s = await session(t, `missing-${reconnect}.db`, [main, other], () => image.promise, "A");
    const [watch] = s.watches;
    await act(() => watch.send("A"));
    await s.render({ query: "studio" });
    await act(() => {
      publish(s.db, main, [{ ...item("Studio"), artwork: [{ type: "cached", width: 64, height: 64, name: "studio.png" }] }]);
      publish(s.db, other, [item("Studio B"), item("Unrelated", "stable", "X")]);
    });
    s.check(2, ["Studio", "Studio B"]);
    const before = s.page;
    const row = before.matches[0];
    assert.ok(before.selectionFor(row));
    if (reconnect) {
      await act(async () => watch.end());
      s.check(0, []);
      await act(() => t.mock.timers.tick(1000));
    }
    const current = s.watches.at(-1);
    await act(() => {
      current.send(undefined);
      assert.equal(before.selectionFor(row), undefined);
    });
    assert.equal(s.page.selectionFor(row), undefined);
    s.check(0, []);
    assert.deepEqual(s.calls.map(c => c.method), [appsService.list]);
    await act(() => current.send(undefined, "off"));
    await s.list([{ ...main, mark: undefined, mark_missing: "not-known" }, other]);
    s.check(1, ["Studio B"]);
    let released = 0;
    await act(async () => image.resolve({ release: () => released++ }));
    assert.equal(released, 1);
    assert.equal(s.icons.results.size, 0);
    assert.equal(before.selectionFor(row), undefined);
    assert.deepEqual(s.page.selectionFor(s.page.matches[0]), { id, offer: { source: "other" } });
    await act(() => current.send(undefined));
    assert.equal(s.calls.length, 0);
  });
}
