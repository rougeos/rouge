import assert from "node:assert/strict";
import { join } from "node:path";
import { test } from "node:test";
import { createElement } from "react";
import { act, create } from "react-test-renderer";
import { bundleControllers } from "./bundleControllers.mjs";

const { folder, controllers } = await bundleControllers("index", `
  export { LiveDb, setDb } from "@rouge-kit/live-query";
  export { SurfaceContext } from "@rouge-kit/react";
  export { appsService } from "@rouge-kit/system";
  export { catalogKey, createStoreIndex, publishCatalog, useStoreIndex } from "./src/useStoreIndex.ts";
  export { prepareListings, prepareSearch, resolveListings } from "./src/listings.ts";
  export { storeJobs } from "./src/useStoreJobs.ts";
  export { useStoreActions } from "./src/useStoreActions.ts";
  export { useStoreInventory } from "./src/useStoreInventory.ts";
  export { useStoreCatalogs } from "./src/useStoreCatalogs.ts";
  export { storeRefreshes, useStoreRefresh } from "./src/useStoreRefresh.ts";
  export { useStoreIcons } from "./src/useStoreIcons.ts";
`);
const { LiveDb, setDb, appsService, catalogKey, createStoreIndex, publishCatalog, useStoreIndex, prepareListings, prepareSearch,
  resolveListings, storeJobs, useStoreActions, useStoreInventory, useStoreIcons,
  storeRefreshes, useStoreRefresh, useStoreCatalogs } = controllers;
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const main = { name: "main", title: "Store", ours: true, state: "on", branch: "stable", mark: "one",
  catalogue: { path: "/generated/apps", asked: 50, mark: "edition", source_mark: "one" } };
const other = { ...main, name: "other" };
const id = "org.example.Studio";
function item(name, branch = "stable", appId = id, cpu = "x86_64") {
  return { bundle: `app/${appId}/${cpu}/${branch}`, name };
}

// Keep other editions to exercise stale results, architectures and locales
// alongside the current one. The importer tests cover retirement.
function publish(db, input, entries, locale = "fr-CA", cpu = "x86_64") {
  const [source] = appsService.list.read({ apps: [], sources: [input] }).sources;
  publishCatalog(db, source, cpu, locale, entries, [catalogKey(source, cpu, locale)]);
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
  let store, actions, icons, root;
  function call(method, args) {
    const { promise, resolve } = Promise.withResolvers();
    calls.push({ method, args, resolve });
    return promise;
  }
  function Reader({ current, catalogs, index, query = "", offset, locale = "fr-CA", cpu = "x86_64", distinctApps }) {
    const page = useStoreIndex(current, catalogs, cpu, locale, query, offset, 24, { distinctApps, sources: current.inventory?.sources });
    latest[index] = page;
    return index === 0 ? createElement(Icons, { current, page }) : null;
  }
  function Icons({ current, page }) {
    icons = useStoreIcons(current, page.matches, page.pageCatalog, readIcon);
    return null;
  }
  function Screen({ selection, ...search }) {
    const view = search.distinctApps ? { architecture: search.cpu ?? "x86_64", locale: search.locale ?? "fr-CA" } : undefined;
    store = useStoreInventory("manage", selection, call, call, undefined, view);
    actions = useStoreActions(store, jobs, call);
    const { catalogs } = actions;
    return [0, 1].map(index => createElement(Reader, { key: index, index, current: store, catalogs, ...search }));
  }
  async function answer(method, fields) {
    const next = calls.shift();
    assert.equal(next.method, method);
    await act(async () => next.resolve(fields ? { kind: "done", value: method.read(fields) } : { kind: "unknown", reason: "timeout" }));
  }
  const list = (sources, mark, apps = []) => answer(appsService.list,
    sources && { apps, sources, image_apps: "known", sources_mark: mark });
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
    get actions() { return actions; },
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
  const replacement = { ...main, mark: "two", catalogue: { ...main.catalogue, source_mark: "two" } };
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

test("even an exact saved key waits for the source that supplied the catalog", async t => {
  const s = await session(t, "origin.db", [main, other]);
  await act(() => {
    publish(s.db, main, [item("Main")]);
    publish(s.db, other, [item("Other")]);
  });
  s.check(2, ["Main", "Other"]);
  const before = s.page;
  for (const source_mark of [undefined, "previous"]) {
    const input = { ...main, catalogue: { ...main.catalogue, source_mark } };
    await s.reread([input, other]);
    s.check(1, ["Other"]);
    const [source] = s.store.inventory.sources;
    assert.equal(catalogKey(source, "x86_64", "fr-CA"), undefined);
    assert.equal(resolveListings(source, "x86_64", [item("Main")]).rows.length, 0);
  }
  await s.reread([main, other]);
  s.check(2, ["Main", "Other"]);
  assert.equal(before.selectionFor(before.matches[0]), undefined);
  assert.equal(s.calls.length, 0);
});

const flatport = { ...main, name: "flatport", ours: false };
const flathub = { ...main, name: "flathub", ours: false };
const grouped = { distinctApps: true };
const hub = { id, sourceMark: "one", offer: { source: "flathub" } };
const port = { id, sourceMark: "one", offer: { source: "flatport" } };

test("distinct search uses List order for the whole app even when only the other source matched", async t => {
  const s = await session(t, "order.db", [main, flatport, flathub]);
  await s.render(grouped);
  await act(() => {
    publish(s.db, flathub, [item("Sketch")]);
    publish(s.db, flatport, [item("Draw")]);
    publish(s.db, main, [item("Wrong arch", "stable", id, "aarch64")]);
  });
  s.check(1, ["Draw"]);
  await s.render({ ...grouped, query: "sketch" });
  s.check(1, ["Draw"]);
  assert.deepEqual(s.page.openFor(s.page.matches[0]), port);
  await s.reread([flathub, flatport]);
  s.check(1, ["Sketch"]);
  assert.deepEqual(s.page.openFor(s.page.matches[0]), hub);
  await s.reread([{ ...flatport, state: "off" }, flathub]);
  assert.deepEqual(s.page.openFor(s.page.matches[0]), hub);
  const copies = Array.from({ length: 25 }, (_, i) => item("Row " + i, "stable", id + i));
  await s.reread([flatport, flathub]);
  await act(() => {
    publish(s.db, flatport, copies);
    publish(s.db, flathub, copies);
  });
  await s.render({ ...grouped, offset: 24 });
  s.check(25, ["Row 24"]);
});

test("unavailable or disputed higher sources require a choice, while a complete empty one permits a default", async t => {
  const s = await session(t, "no-default.db", [flatport, flathub]);
  await s.render(grouped);
  await act(() => publish(s.db, flathub, [item("Sketch")]));
  for (const sources of [[flatport, flathub], [{ ...flatport, mark: undefined }, flathub],
      [{ ...flatport, catalogue: undefined, catalogue_missing: "never-fetched" }, flathub],
      [flatport, flatport, flathub]]) {
    await s.reread(sources);
    s.check(1, ["Sketch"]);
    const selection = s.page.openFor(s.page.matches[0]);
    assert.deepEqual(selection, { id });
    await s.render({ ...grouped, selection });
    const choices = s.store.page.choices;
    assert.equal(choices.status, "pending");
    assert.equal(choices.unavailable[0].name, "flatport");
    assert.deepEqual(choices.choose(choices.available[0]), hub);
    await s.render(grouped);
    assert.equal(choices.choose(choices.available[0]), undefined);
  }
  await s.reread([flatport, flathub]);
  await act(() => publish(s.db, flatport, [item("One"), item("Two")]));
  assert.deepEqual(s.page.openFor(s.page.matches[0]), { id });
  await act(() => publish(s.db, flatport, []));
  assert.deepEqual(s.page.openFor(s.page.matches[0]), hub);
  assert.equal(s.calls.length, 0);
});

test("a chosen supplier survives a refresh but loss, replacement and a missing branch cannot authorize Install", async t => {
  const s = await session(t, "selection.db", [flatport, flathub]);
  await act(() => {
    s.watches[0].send();
    publish(s.db, flatport, [item("Draw")]);
    publish(s.db, flathub, [item("Sketch"), item("Beta", "beta")]);
  });
  await s.render({ ...grouped, selection: { id } });
  const choices = s.store.page.choices;
  assert.equal(choices.status, "choose");
  assert.deepEqual(choices.available.map(row => row.source), ["flatport", "flathub"]);
  const selection = choices.choose(choices.available[1]);
  assert.deepEqual(selection, hub);
  await s.render({ ...grouped, selection });
  assert.deepEqual(s.calls[0].args, { id, source: "flathub" });
  const answer = () => s.answer(appsService.look, { id, source: "flathub", commit: "v2", branch: "beta",
    name: "Beta", can: "yes", disk: 4, download: 3, brings: [] });
  await answer();
  assert.equal(s.store.page.choices.status, "selected");
  const start = s.actions.install;
  assert.ok(start);
  await act(() => {
    publish(s.db, flathub, [item("Sketch")]);
    start();
  });
  assert.equal(s.store.page.choices.status, "lost");
  assert.equal(s.actions.install, undefined);
  await s.reread([flatport, { ...flathub, catalogue: undefined, catalogue_missing: "never-fetched" }]);
  assert.equal(s.store.page.choices.status, "pending");
  assert.equal(s.store.page.source, undefined);
  const refreshed = { ...flathub, catalogue: { ...flathub.catalogue, mark: "next" } };
  await s.reread([flatport, refreshed]);
  assert.equal(s.store.page.choices.status, "pending");
  await act(() => publish(s.db, refreshed, [item("Still here"), item("Beta", "beta")]));
  assert.equal(s.store.page.choices.status, "selected");
  assert.equal(s.store.page.source.name, "flathub");
  assert.equal(s.store.page.isLookDeferred, true);
  await act(() => s.store.reload());
  await s.list([flatport, refreshed]);
  await answer();
  const press = s.actions.install;
  assert.ok(press);
  await act(() => {
    s.store.rereadLocal();
    press();
  });
  await s.list([flatport, refreshed]);
  await act(() => publish(s.db, refreshed, []));
  assert.equal(s.store.page.choices.status, "lost");
  assert.equal(s.store.page.source, undefined);
  assert.deepEqual(s.store.page.choices.choose(s.store.page.choices.available[0]), port);
  for (const sources of [[flatport], [flatport, { ...flathub, state: "off" }],
      [flatport, { ...flathub, mark: "new" }]]) {
    await s.reread(sources);
    assert.equal(s.store.page.choices.status, "lost");
    assert.equal(s.store.page.source, undefined);
    assert.equal(s.actions.install, undefined);
  }
  assert.equal(s.calls.length, 0);
});

test("opening an installed app retains its source even when the first supplier offers another copy", async t => {
  const s = await session(t, "installed.db", [flatport, flathub]);
  await act(() => {
    publish(s.db, flatport, [item("Draw")]);
    publish(s.db, flathub, [item("Sketch")]);
    s.store.rereadLocal();
  });
  await s.list([flatport, flathub], undefined, [{ ...account, source: "flathub", installation: "account" }]);
  await s.render(grouped);
  const selection = s.page.openFor(s.page.matches[0]);
  assert.deepEqual(selection, { id });
  await s.render({ ...grouped, selection });
  assert.equal(s.store.page.choices.status, "installed");
  assert.equal(s.store.page.installed.source, "flathub");
  assert.equal(s.store.page.choices.choose(s.store.page.choices.available[0]), undefined);
  assert.deepEqual(s.calls.map(call => call.method), [appsService.access]);
  assert.equal(s.actions.install, undefined);
});

function validated(entry, tier) {
  return { ...entry, flatport: {
    bundle: entry.bundle,
    catalog: { source: "flatport", sourceMark: "one", catalogueMark: "edition" },
    details: { wayland: "native", sandbox: "strict", disclosures: [],
      tested: { tier, version: "1.0", architectures: ["x86_64"], date: "2026-12-26" } },
  } };
}

test("FlatPort tests follow the exact indexed source and Look branch across restarts", async t => {
  const cpu = "aarch64";
  const stable = validated(item("Studio", "stable", id, cpu), "gold");
  const beta = validated(item("Beta", "beta", id, cpu), "silver");
  const s = await session(t, "validation.db", [flatport, other]);
  await s.render({ cpu });
  await act(() => {
    // Same name and marks, but a version 1 import made before Software
    // could read tests must not satisfy the new key.
    publish(s.db, { ...flatport, ours: true }, [item("Old", "stable", id, cpu)], "fr-CA", cpu);
    publish(s.db, other, [stable], "fr-CA", cpu);
  });
  s.check(1, ["Studio"]);
  assert.equal(s.page.matches[0].flatport, undefined);
  await act(() => publish(s.db, flatport, [stable, beta], "fr-CA", cpu));
  s.check(2, ["Studio", "Studio"]);
  assert.deepEqual(s.page.matches.map(row => row.flatport), [stable.flatport.details, undefined]);
  await s.close();

  const reopened = await session(t, "validation.db", [flatport]);
  reopened.check(0, []);
  await reopened.render({ cpu });
  reopened.check(1, ["Studio"]);
  const [row] = reopened.page.matches;
  assert.deepEqual(row.flatport, stable.flatport.details);
  await reopened.render({ cpu, selection: reopened.page.selectionFor(row) });
  assert.equal(reopened.page.pageCatalog, undefined);
  await reopened.answer(appsService.look, { id, source: "flatport", commit: "fresh", branch: "beta", name: "Beta",
    can: "yes", disk: 4, download: 3, brings: [] });
  const page = reopened.page.pageCatalog;
  assert.deepEqual(page.offeredFor(reopened.store).flatport, beta.flatport.details);
  await reopened.render({ cpu });
  const replacement = { ...flatport, mark: "two", catalogue: { ...flatport.catalogue, source_mark: "two" } };
  for (const sources of [[replacement], [flatport, replacement], [{ ...flatport, state: "off" }],
      [{ ...flatport, catalogue: { ...flatport.catalogue, mark: "next" } }]]) {
    await reopened.reread(sources);
    reopened.check(0, []);
    assert.equal(page.offeredFor(reopened.store), undefined);
  }
});

test("conflicting tests leave the preferred listing in place without any rating", async t => {
  const s = await session(t, "duplicates.db", [flatport]);
  const stable = item("Studio");
  const gold = validated(stable, "gold");
  const silver = validated(stable, "silver");
  const beta = validated(item("Beta", "beta"), "silver");
  const source = s.store.inventory.sources[0];
  const memory = prepareListings(source, "x86_64", [gold]);
  assert.deepEqual(memory.rowsFor(s.store)[0].flatport, gold.flatport.details);
  assert.deepEqual(memory.rowsFor({ ...s.store, inventory: { sources: [source, { ...source }] } }), []);
  await act(() => publish(s.db, flatport, [gold, gold, beta]));
  assert.deepEqual(s.page.matches[0].flatport, gold.flatport.details);
  for (const copies of [[gold, silver, gold], [stable, gold], [gold, stable]]) {
    await act(() => publish(s.db, flatport, [...copies, beta]));
    s.check(1, ["Studio"]);
    assert.equal(s.page.matches[0].flatport, undefined);
  }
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

test("indexed icons follow overlapping results while presses stay with the original view", async t => {
  const images = [];
  const s = await session(t, "overlap.db", [main], async (row, variant, size) => {
    const image = { size, releases: 0, release() { this.releases++; } };
    images.push(image);
    return image;
  });
  const entries = Array.from({ length: 36 }, (_, i) => ({
    ...item("Item " + i, "stable", id + i),
    artwork: [64, 128].map(size => ({ type: "cached", name: i + ".png", width: size, height: size })),
  }));
  await act(() => publish(s.db, main, entries));
  const selection = s.page.selectionFor(s.page.matches[0]);
  await s.render({ selection });
  await s.answer(appsService.look, { id: selection.id, source: "main", commit: "fresh", branch: "stable",
    name: "Item 0", can: "yes", disk: 4, download: 3, brings: [] });
  const page = s.icons.page;
  assert.equal(page.size, 128);
  assert.equal(images.length, 25);

  for (const [query, position] of [["", 12], ["item", 0]]) {
    const previous = s.page;
    const row = previous.matches[position];
    const image = s.icons.results.get(row);
    await s.render({ selection, offset: 12, query });
    const fresh = s.page.matches[0];
    assert.equal(fresh.id, row.id);
    assert.notEqual(fresh, row);
    assert.equal(previous.selectionFor(row), undefined);
    assert.equal(s.page.selectionFor(row), undefined);
    assert.equal(s.page.selectionFor(fresh).id, row.id);
    assert.equal(s.icons.results.has(row), false);
    assert.equal(s.icons.results.get(fresh), image);
    assert.equal(image.releases, 0);
    assert.equal(s.icons.results.size, 24);
    assert.equal(s.icons.page, page);
    assert.equal(images.length, 37);
    assert.equal(images.filter(image => image.releases === 1).length, 12);
  }
  await s.close();
  assert.ok(images.every(image => image.releases === 1));
});

test("indexed icons retire a pending read, changed artwork and the previous catalog", async t => {
  const calls = [];
  const s = await session(t, "changed-icons.db", [main], (row, variant, size, signal) => {
    const { promise, resolve } = Promise.withResolvers();
    const image = { releases: 0, release() { this.releases++; } };
    calls.push({ signal, image, answer: () => act(async () => resolve(image)) });
    return promise;
  });
  const entry = { ...item("Studio"), artwork: [
    { type: "cached", width: 64, height: 64, name: "studio.png" },
    { type: "cached", width: 128, height: 128, name: "alternate.png" },
  ] };
  await act(() => publish(s.db, main, [entry]));
  await s.render({ query: "studio" });
  assert.equal(calls[0].signal.aborted, true);
  await calls[0].answer();
  assert.equal(calls[0].image.releases, 1);
  assert.equal(s.icons.results.size, 0);
  await calls[1].answer();
  assert.equal(s.icons.results.get(s.page.matches[0]), calls[1].image);

  // The chosen file still matches, but the full set of variants changed.
  const changed = { ...entry, artwork: entry.artwork.slice(0, 1) };
  await act(() => publish(s.db, main, [changed]));
  assert.equal(calls[1].image.releases, 1);
  assert.equal(s.icons.results.size, 0);
  await calls[2].answer();
  await act(() => publish(s.db, main, [changed], "en-US"));
  await s.render({ query: "studio", locale: "en-US" });
  assert.equal(calls[2].image.releases, 1);
  assert.equal(s.icons.results.size, 0);
  await calls[3].answer();
  const old = s.page.matches[0];
  await s.reread([main]);
  assert.notEqual(s.page.matches[0].origin, old.origin);
  assert.equal(calls[3].image.releases, 1);
  assert.equal(s.icons.results.size, 0);
  await s.close();
  assert.equal(calls[4].signal.aborted, true);
  await calls[4].answer();
  assert.equal(calls.length, 5);
  assert.ok(calls.every(call => call.image.releases === 1));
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
  assert.deepEqual(selection, { id, sourceMark: "one", offer: { source: "main" } });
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
  const replacement = { ...main, mark: "replacement", catalogue: { ...main.catalogue, source_mark: "replacement" } };
  await act(() => watch.send("C"));
  await s.list([replacement, other], "C");
  s.check(1, ["Studio B"]);
  await act(() => publish(s.db, replacement, [item("New Studio")]));
  s.check(2, ["Studio B", "New Studio"]);
  await act(() => watch.send("D"));
  await s.list([{ ...replacement, catalogue: { ...replacement.catalogue, mark: "next" } }, other], "D");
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
    assert.deepEqual(s.page.selectionFor(s.page.matches[0]), { id, sourceMark: "one", offer: { source: "other" } });
    await act(() => current.send(undefined));
    assert.equal(s.calls.length, 0);
  });
}

// One direct reader and one saved index in the same opening. Each window
// can sample a different source under the same name before the next Watch.
const moved = { ...main, mark: "two" };
const fetched = { ...moved, catalogue: { ...main.catalogue, source_mark: "two" } };
async function windows(t, name, withChoices = false) {
  const db = await LiveDb.open(join(folder, name));
  createStoreIndex(db);
  setDb(db);
  const entries = source => [item(source.name)];
  for (const source of [main, other]) publish(db, source, entries(source));
  const calls = [];
  const live = [];
  const selections = [];
  function client(win) {
    return (method, args, { signal, onProgress }) => {
      const { promise, resolve } = Promise.withResolvers();
      calls.push({ win, method, args, signal, onProgress, resolve });
      return promise;
    };
  }
  const follow = client(-1);
  const jobs = storeJobs(follow);
  const shared = storeRefreshes(jobs, follow, "manage");
  const clients = [client(0), client(1)];
  const surfaces = [{}, {}];
  function listen(hear, surface) {
    surface.hear = hear;
    return () => { delete surface.hear; };
  }
  const read = async source => entries(source);
  function Direct({ store, actions }) {
    const search = useStoreCatalogs(store, actions.catalogs, "x86_64", read, "fr-CA");
    live[0] = { store, actions, search };
    return null;
  }
  function Saved({ store, actions, sources }) {
    const search = useStoreIndex(store, actions.catalogs, "x86_64", "fr-CA", "", 0, 24,
      withChoices ? { distinctApps: false, sources } : undefined);
    live[1] = { store, actions, search };
    return null;
  }
  function Window({ win, selection }) {
    const inventory = useStoreInventory("manage", selection, clients[win], follow, shared,
      withChoices && win === 1 ? { architecture: "x86_64", locale: "fr-CA" } : undefined);
    const actions = useStoreActions(inventory, jobs, clients[win]);
    const store = useStoreRefresh(inventory, actions.catalogs, shared, listen);
    return createElement(win === 0 ? Direct : Saved, { store, actions, sources: inventory.inventory?.sources });
  }
  let root;
  const render = () => act(() => root.update([0, 1].map(win =>
    createElement(controllers.SurfaceContext.Provider, { key: win, value: surfaces[win] },
      createElement(Window, { win, selection: selections[win] })))));
  const all = method => calls.filter(c => c.method === method);
  async function answer(method, win, fields) {
    const call = all(method).find(c => c.win === win && !c.done && !c.signal.aborted);
    assert.ok(call, `expected ${method.method} for window ${win}`);
    call.done = true;
    await act(async () => call.resolve(fields ? { kind: "done", value: method.read(fields) } : { kind: "unknown", reason: "closed" }));
  }
  const watch = (jobs = [], mark, updates = "on") => act(() => all(appsService.watch)[0].onProgress(appsService.watch.read({
    jobs, updates, sources_mark: mark, sources_mark_missing: mark ? undefined : "not-known",
  })));
  const list = (win, source, apps = [], mark) => answer(appsService.list, win, {
    apps, sources: [source, other], image_apps: "known", sources_mark: mark,
    sources_mark_missing: mark ? undefined : "not-known",
  });
  const look = win => answer(appsService.look, win, {
    id, source: "main", branch: "stable", commit: "v1", name: "Studio", can: "yes", disk: 4, download: 3, brings: [],
  });
  await act(() => { root = create(null); });
  t.after(async () => {
    await act(() => root.unmount());
    db.raw.close();
    assert.ok(surfaces.every(surface => !surface.hear));
    assert.equal(all(appsService.watch).length, 1);
    assert.ok(calls.every(c => c.done || c.signal.aborted));
  });
  await render();
  await watch();
  await list(0, main);
  await list(1, main);
  for (const { search } of live) assert.deepEqual(search.matches.map(row => row.source), ["main", "other"]);
  return {
    live, all, answer, watch, list, look,
    signal: (win, kind) => act(() => surfaces[win].hear({ kind })),
    close: () => act(() => root.unmount()),
    reload: () => act(() => live.forEach(w => w.store.reload())),
    publish: () => act(() => publish(db, fetched, entries(fetched))),
    async show(win) {
      const { search } = live[win];
      selections[win] = search.selectionFor(search.matches[0]);
      await render();
      await look(win);
      assert.ok(live[win].actions.install);
    },
  };
}

test("a metered catalog waits for a press across windows, delayed replies and Watch changes", async t => {
  const s = await windows(t, "metered.db");
  const missing = { ...main, catalogue: undefined, catalogue_missing: "never-fetched" };
  const metered = { ...missing, catalogue_fetch: "metered" };
  await s.reload();
  await s.list(1, metered);
  await s.list(0, missing);
  const stale = s.live[1].store.refresh;
  await s.watch([], "waiting");
  // Matching answers delivered in reverse order must still allow a press.
  for (const win of [1, 0]) await s.list(win, metered, [], "waiting");
  await act(() => stale("main"));
  assert.equal(s.all(appsService.refresh).length, 0);
  await act(() => s.live.forEach(w => w.store.refresh("main")));
  assert.deepEqual(s.all(appsService.refresh).map(call => call.args), [{ source: "main" }]);
  await s.answer(appsService.refresh, -1);
  for (const win of [0, 1]) await s.list(win, metered, [], "waiting");
  await s.watch([], "retry");
  for (const win of [0, 1]) await s.list(win, metered, [], "retry");
  assert.equal(s.all(appsService.refresh).length, 1);
});

test("service fetch states keep the matching catalog and never refresh a changed supplier", async t => {
  const s = await windows(t, "fetch-states.db");
  for (const word of ["fetching", "offline", "failed", "metered", "future"]) {
    for (const source of [main, moved]) {
      const mark = word + source.mark;
      await s.watch([], mark);
      for (const win of [0, 1]) await s.list(win, { ...source, catalogue_fetch: word }, [], mark);
      for (const { search } of s.live) {
        assert.deepEqual(search.matches.map(row => row.source), source === main ? ["main", "other"] : ["other"]);
      }
      assert.equal(s.all(appsService.refresh).length, 0);
    }
  }
});

test("an unresolved supplier gets a local List on refocus, Watch and once at five minutes", async t => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const s = await windows(t, "unresolved.db");
  const lists = () => s.all(appsService.list).map(call => call.win);
  await s.reload();
  for (const win of [0, 1]) await s.list(win, moved);
  for (const { search } of s.live) {
    assert.deepEqual(search.matches.map(row => row.source), ["other"]);
    assert.equal(search.selectionFor(search.matches[0]).offer.source, "other");
  }
  await s.signal(0, "focus");
  assert.equal(lists().length, 4);
  await s.signal(0, "blur");
  await s.signal(0, "focus");
  await s.signal(0, "focus");
  assert.deepEqual(lists().slice(4), [0]);
  await s.list(0, moved);
  await s.watch([], undefined, "off");
  for (const win of [0, 1]) await s.list(win, moved);
  await s.watch([], "changed");
  for (const win of [0, 1]) await s.list(win, moved, [], "changed");
  await act(() => t.mock.timers.tick(299_999));
  assert.equal(lists().length, 9);
  await act(() => t.mock.timers.tick(1));
  for (const win of [0, 1]) await s.list(win, moved, [], "changed");
  await act(() => t.mock.timers.tick(600_000));
  assert.equal(lists().length, 11);
  assert.equal(s.all(appsService.refresh).length, 0);
});

test("a missing supplier mark stops waiting on metered status and after the last window closes", async t => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const s = await windows(t, "no-supplier.db");
  const missing = { ...main, catalogue: { ...main.catalogue, source_mark: undefined } };
  await s.reload();
  for (const win of [0, 1]) await s.list(win, missing);
  const stale = s.live[1].store.refresh;
  for (const { search } of s.live) assert.deepEqual(search.matches.map(row => row.source), ["other"]);
  await s.signal(0, "blur");
  await s.signal(0, "focus");
  await s.list(0, { ...missing, catalogue_fetch: "metered" });
  await act(() => stale("main"));
  await act(() => t.mock.timers.tick(300_000));
  assert.equal(s.all(appsService.list).length, 5);
  await s.reload();
  for (const win of [0, 1]) await s.list(win, missing);
  await s.close();
  await act(() => t.mock.timers.tick(300_000));
  assert.equal(s.all(appsService.list).length, 7);
  assert.equal(s.all(appsService.refresh).length, 0);
});

test("shared Store withholds a disputed listing during Refresh and retains another source", async t => {
  const s = await windows(t, "disputed.db");
  const previous = s.live[1].search;
  await s.reload();
  await s.list(0, moved);
  assert.equal(s.all(appsService.refresh).length, 0);
  await act(() => s.live[0].store.refresh("main"));
  await s.list(1, main);
  for (const { search } of s.live) {
    assert.deepEqual(search.matches.map(row => row.source), ["other"]);
    assert.ok(search.selectionFor(search.matches[0]));
  }
  assert.equal(previous.selectionFor(previous.matches[0]), undefined);
  assert.equal(s.all(appsService.refresh).length, 1);
});

test("shared Store does not repeat a failed Refresh after a conflicting List", async t => {
  const s = await windows(t, "retry.db");
  await s.reload();
  await s.list(0, moved);
  await act(() => s.live[0].store.refresh("main"));
  await s.list(1, main);
  await s.answer(appsService.refresh, -1);
  for (const win of [0, 1]) await s.list(win, moved);
  assert.equal(s.all(appsService.refresh).length, 1);
  await act(() => s.live.forEach(w => w.store.refresh("main")));
  assert.equal(s.all(appsService.refresh).length, 2);
  await s.answer(appsService.refresh, -1, { step: "done", changed: false });
  for (const win of [0, 1]) await s.list(win, fetched);
  assert.deepEqual(s.live[1].search.matches.map(row => row.source), ["other"]);
  await s.publish();
  for (const { search } of s.live) assert.equal(search.selectionFor(search.matches[0]).sourceMark, "two");
  assert.equal(s.all(appsService.look).length, 0);
});

test("a higher source hidden by another window blocks the default, while a fresh explicit choice remains possible", async t => {
  const s = await windows(t, "choice-windows.db", true);
  await s.show(1);
  await s.reload();
  await s.list(1, main);
  await s.look(1);
  const press = s.live[1].actions.install;
  assert.ok(press);
  await s.list(0, moved);
  const { search, store, actions } = s.live[1];
  assert.deepEqual(search.matches.map(row => row.source), ["other"]);
  assert.deepEqual(search.openFor(search.matches[0]), { id });
  assert.equal(store.page.choices.status, "pending");
  assert.deepEqual(store.page.choices.unavailable.map(row => row.name), ["main"]);
  assert.deepEqual(store.page.choices.choose(store.page.choices.available[0]),
    { id, sourceMark: "one", offer: { source: "other" } });
  assert.equal(actions.install, undefined);
  await act(() => press());
  assert.equal(s.all(appsService.install).length, 0);
});

test("shared Store withdraws Install when an earlier read contradicts a later one", async t => {
  const s = await windows(t, "offer.db");
  await s.show(1);
  await s.reload();
  await s.list(1, main);
  await s.look(1);
  const press = s.live[1].actions.install;
  assert.ok(press);
  await s.list(0, moved);
  const disputed = s.live[1].actions.install;
  await act(() => { press(); disputed?.(); });
  assert.equal(s.all(appsService.install).length, 0);
  assert.equal(disputed, undefined);
  assert.equal(s.all(appsService.refresh).length, 0);
  await s.watch([], "next");
  for (const win of [0, 1]) await s.list(win, fetched, [], "next");
  await s.publish();
  assert.equal(s.live[1].actions.install, undefined);
  await s.show(1);
  await act(() => press());
  assert.equal(s.all(appsService.install).length, 0);
});

const account = { id, branch: "stable", commit: "v1", source: "main", place: "account",
  disk: 100, in_image: false, running: false, update: false, others: [] };
const unidentified = { ...account, installation_missing: "not-recorded" };

async function completedInstall(t, name) {
  const s = await windows(t, name);
  await s.show(0);
  await s.show(1);
  await act(() => s.live.forEach(w => w.actions.install()));
  assert.deepEqual(s.all(appsService.install).map(c => c.args), [{ id, source: "main", commit: "v1" }]);
  const job = { job: "install", kind: "install", id, source: "main", by: "person", step: "waiting" };
  await s.answer(appsService.install, 0, { job: job.job });
  await s.watch([job]);
  await s.watch([{ ...job, step: "done", changed: true, restart: false }]);
  const done = s.live[0].actions.job;
  assert.equal(done.step, "done");
  t.after(() => {
    assert.equal(s.all(appsService.install).length, 1);
    assert.equal(s.all(appsService.look).length, 2);
    for (const method of [appsService.cancel, appsService.remove, appsService.update]) {
      assert.equal(s.all(method).length, 0);
    }
  });
  return {
    ...s,
    async both(source, apps, mark) {
      for (const win of [0, 1]) {
        await s.list(win, source, apps, mark);
      }
    },
    check(expected) {
      for (const { actions } of s.live) {
        assert.equal(actions.job, done);
        assert.equal(actions.request.isPending, false);
        assert.equal(actions.installSource, expected);
      }
    },
  };
}

test("shared Store keeps Done separate from a disputed source confirmation", async t => {
  const s = await completedInstall(t, "receipt.db");
  const apps = [{ ...account, installation: "new" }];
  await s.list(1, main, apps);
  await s.list(0, moved, apps);
  s.check("unknown");
  for (const [mark, source, expected] of [["next", fetched, "changed"], ["back", main, "verified"]]) {
    await s.watch([], mark);
    await s.both(source, apps, mark);
    s.check(expected);
  }
});

for (const first of ["absent", "unidentified"]) {
  test(`shared Store never confirms a reinstall after a gap, first copy ${first}`, async t => {
    const s = await completedInstall(t, first + ".db");
    if (first === "unidentified") {
      await s.both(main, [unidentified]);
      s.check("verified");
      await s.watch([], "gone");
    }
    await s.both(main, [], first === "absent" ? undefined : "gone");
    s.check("unknown");

    for (const source of [main, fetched]) {
      await s.watch([], source.mark);
      await s.both(source, [{ ...account, installation: "replacement" }], source.mark);
      s.check("unknown");
      assert.equal(s.live[0].actions.request.completed.installation, undefined);
    }
  });
}

test("shared Store rechecks an empty List superseded by Watch before giving up the build", async t => {
  const s = await completedInstall(t, "superseded.db");
  await s.watch([], "current");
  await s.both(main, [], "older");
  await s.both(main, [], "older");
  s.check("unknown");
  await act(() => s.live.forEach(w => w.store.rereadLocal()));
  await s.both(main, [unidentified], "current");
  s.check("verified");
});

test("shared Store ignores failed and older empty readings when matching an install", async t => {
  const s = await completedInstall(t, "delayed.db");
  for (const win of [0, 1]) {
    await s.answer(appsService.list, win);
  }
  s.check("unknown");

  await act(() => s.live.forEach(w => w.store.rereadLocal()));
  const [older, newer] = s.all(appsService.list).slice(-2);
  await s.list(newer.win, main, [unidentified]);
  await s.list(older.win, main);
  s.check("verified");

  for (const [mark, source, installation, expected] of [
    ["first", main, "original", "verified"],
    ["moved", fetched, "original", "changed"],
    ["again", main, "replacement", "unknown"],
  ]) {
    await s.watch([], mark);
    await s.both(source, [{ ...account, installation }], mark);
    s.check(expected);
  }
});
