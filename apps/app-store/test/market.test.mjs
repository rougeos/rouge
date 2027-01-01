import assert from "node:assert/strict";
import { mkdir } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import { createElement } from "react";
import { act, create } from "react-test-renderer";
import { bundleControllers } from "./bundleControllers.mjs";

const { folder, controllers } = await bundleControllers("market", `
  export { LiveDb, setDb } from "@rouge-kit/live-query";
  export { appsService } from "@rouge-kit/system";
  export { startFakeService } from "@rouge-kit/system/testing";
  export { createStoreIndex } from "./src/useStoreIndex.ts";
  export { CatalogChanged, checkCatalog } from "./src/readCatalog.ts";
  export { useMarket, marketSession } from "./src/useMarket.ts";
`);
const { LiveDb, setDb, appsService, createStoreIndex, useMarket, marketSession } = controllers;
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const id = "org.example.Map";
const publisher = { name: "primary", title: "Primary", ours: true, state: "on", branch: "stable", mark: "first",
  catalogue: { path: "/generated/catalog", asked: 50, mark: "edition", source_mark: "first" } };
const other = { ...publisher, name: "other", title: "Other" };

async function open(t, name, read, readIcon, mode = "manage") {
  const db = await LiveDb.open(join(folder, name));
  createStoreIndex(db);
  setDb(db);
  const calls = [];
  function call(method, args, { signal, onProgress }) {
    const { promise, resolve } = Promise.withResolvers();
    calls.push({ method, args, signal, onProgress, resolve });
    return promise;
  }
  const services = marketSession(mode, call, call, read, readIcon);
  let root, view;
  function Screen({ route }) {
    view = useMarket({ section: "search", query: "map", limit: 24, ...route }, services);
    return null;
  }
  await act(() => { root = create(createElement(Screen)); });
  t.after(async () => {
    await act(() => root.unmount());
    db.raw.close();
  });
  const all = method => calls.filter(c => c.method === method);
  async function answer(method, fields) {
    const next = all(method).find(c => !c.done && !c.signal.aborted);
    assert.ok(next, "expected a pending call");
    next.done = true;
    await act(async () => next.resolve({ kind: "done", value: method.read(fields) }));
  }
  const [watch] = all(appsService.watch);
  assert.equal(all(appsService.watch).length, 1);
  await act(() => watch.onProgress(appsService.watch.read({ jobs: [], updates: "on", sources_mark: "v1" })));
  return {
    watch: jobs => act(() => watch.onProgress(appsService.watch.read({ jobs, updates: "on", sources_mark: "v1" }))),
    db, calls, all, answer, get view() { return view; },
    list: sources => answer(appsService.list, { apps: [], sources, image_apps: "known", sources_mark: "v1" }),
    async interruptList(result) {
      const list = all(appsService.list).at(-1);
      list.done = true;
      await act(async () => list.resolve(result));
    },
    close: () => act(() => root.unmount()),
    render: route => act(() => root.update(createElement(Screen, { route }))),
  };
}

function clock(t) {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  // Wait for the read and any resulting render after each retry.
  return ms => act(async () => t.mock.timers.tick(ms));
}

test("T2609 browse repeats only a closed List while Watch stays connected for a five-second outage", async t => {
  const tick = clock(t);
  const s = await open(t, "list-resumes", async (source, arch) => [{
    bundle: `app/${id}/${arch}/stable`, name: "Maps", summary: source.title,
  }], undefined, "browse");
  await s.list([publisher]);
  const previous = s.view;
  await act(() => previous.live.store.reload());
  for (const [pause, result] of [
    [1_000, { kind: "unknown", reason: "closed" }],
    [2_000, { kind: "notSent", reason: "noConnection" }],
    [4_000, { kind: "notSent", reason: "noService" }],
  ]) {
    const count = s.calls.length;
    await s.interruptList(result);
    assert.equal(s.view.apps, undefined);
    assert.equal(s.view.live.store.isStale, true);
    assert.equal(previous.live.selectionFor(previous.apps[0]), undefined);
    await tick(pause - 1);
    assert.equal(s.calls.length, count);
    await tick(1);
    assert.equal(s.calls.length, count + 1);
    assert.equal(s.calls.at(-1).method, appsService.list);
  }
  await s.list([other]);
  assert.deepEqual(s.view.apps.map(app => app.summary), ["Other"]);
  assert.equal(s.view.live.store.failure, undefined);
  await tick(60_000);
  assert.deepEqual(s.calls.map(c => c.method.method), ["List", "Watch", "List", "List", "List", "List"]);
});

test("T2609 replacing a List ignores its late answer and closing the page cancels the next retry", async t => {
  const tick = clock(t);
  const s = await open(t, "list-retired", async () => [], undefined, "browse");
  const closed = { kind: "unknown", reason: "closed" };
  await s.interruptList(closed);
  await tick(1_000);
  const old = s.calls.at(-1);
  await act(() => s.view.live.store.reload());
  assert.ok(old.signal.aborted);
  await s.interruptList({ kind: "failed", error: "com.rougeos.Apps.NotAllowed", parameters: {} });
  await act(async () => old.resolve({ kind: "done", value: appsService.list.read({ apps: [], sources: [publisher] }) }));
  await tick(60_000);
  assert.equal(s.view.live.store.inventory, undefined);
  assert.equal(s.view.live.store.failure.kind, "failed");
  assert.equal(s.all(appsService.list).length, 3);
  await act(() => s.view.live.store.reload());
  await s.interruptList(closed);
  await s.close();
  await tick(60_000);
  assert.equal(s.all(appsService.list).length, 4);
  assert.ok(s.calls.every(c => c.signal.aborted));
});

test("an interrupted List resumes in management mode without repeating the online Look", async t => {
  const tick = clock(t);
  const s = await open(t, "resume-management", async (_, arch) => [{
    bundle: `app/${id}/${arch}/stable`, name: "Maps",
  }]);
  await s.list([publisher]);
  await s.render({ selection: s.view.live.selectionFor(s.view.apps[0]) });
  await act(() => s.view.live.store.reload());
  await s.interruptList({ kind: "unknown", reason: "closed" });
  await tick(1_000);
  await s.list([publisher]);
  assert.equal(s.view.live.store.page.isLookDeferred, true);
  assert.equal(s.view.live.actions.install, undefined);
  assert.deepEqual(s.calls.map(call => call.method.method), ["List", "Watch", "Look", "List", "List"]);
});

test("T2609 an absent socket gets three retries and leaves the catalog unavailable", async t => {
  const tick = clock(t);
  let transfers = 0;
  const absent = { kind: "notSent", reason: "noService" };
  const s = await open(t, "absent", async () => {
    transfers++;
    controllers.checkCatalog(absent);
  }, undefined, "browse");
  for (const pause of [1_000, 2_000, 4_000, 60_000]) {
    await s.interruptList(absent);
    await tick(pause);
  }
  assert.equal(s.all(appsService.list).length, 4);
  assert.equal(s.view.live.store.failure, absent);
  await act(() => s.view.live.store.reload());
  await s.list([publisher]);
  for (const pause of [1_000, 2_000, 4_000, 60_000]) {
    await tick(pause);
  }
  assert.equal(transfers, 4);
  assert.equal(s.view.live.isReading, false);
  assert.equal(s.view.live.hasMissing, true);
});

test("T2609 interrupted Text and Art resume with both marks, skipping a permanently failed source", async t => {
  const tick = clock(t);
  const text = [], art = [];
  const icon = { releases: 0, release() { this.releases++; } };
  const s = await open(t, "streams", async (source, arch) => {
    text.push(source);
    if (source.name === "primary" && text.length < 5) {
      controllers.checkCatalog({ kind: "interrupted", reason: "closed" });
      return undefined;
    }
    if (source.name === "other") {
      controllers.checkCatalog({ kind: "failed", error: "Failed" });
      return undefined;
    }
    return [{ bundle: `app/${id}/${arch}/stable`, name: "Maps",
      artwork: [{ type: "cached", name: "map.png", width: 64, height: 64 }] }];
  }, async (row, variant, target, signal) => {
    art.push({ row, variant, signal });
    if (art.length === 1) {
      controllers.checkCatalog({ kind: "notSent", reason: "noConnection" });
      return undefined;
    }
    return icon;
  }, "browse");
  await s.list([publisher, other]);
  assert.deepEqual(text.map(source => source.name), ["primary", "other"]);
  assert.equal(s.db.get("SELECT count(*) AS n FROM store_catalogs").n, 0);
  for (const pause of [1_000, 2_000, 4_000]) {
    const count = text.length;
    await tick(pause - 1);
    assert.equal(text.length, count);
    assert.equal(s.view.live.isReading, true);
    assert.equal(s.view.live.total, 0);
    await tick(1);
    assert.equal(text.length, count + 1);
    assert.equal(text.at(-1), text[0]);
  }
  assert.equal(s.view.live.hasMissing, true);
  assert.equal(s.view.apps[0].name, "Maps");
  assert.equal(art.length, 1);
  assert.equal(s.view.apps[0].icon, undefined);
  await tick(1_000);
  assert.equal(art.length, 2);
  assert.equal(art[1].row, art[0].row);
  assert.equal(art[1].variant, art[0].variant);
  assert.equal(s.view.apps[0].icon, icon);
  await act(() => s.view.live.store.reload());
  await s.list([]);
  await tick(60_000);
  assert.equal(art.length, 2);
  assert.ok(art[1].signal.aborted);
  assert.equal(icon.releases, 1);
  assert.equal(s.view.live.total, 0);
  assert.deepEqual(s.calls.map(c => c.method.method), ["List", "Watch", "List"]);
});

test("T2609 replacing the inventory cancels paused Text and Art reads", async t => {
  const tick = clock(t);
  const reads = [];
  const s = await open(t, "retire-streams", async (source, arch, signal) => {
    reads.push(signal);
    if (source.name === "other") {
      controllers.checkCatalog({ kind: "interrupted", reason: "closed" });
      return undefined;
    }
    return [{ bundle: `app/${id}/${arch}/stable`, name: "Maps",
      artwork: [{ type: "cached", name: "map.png", width: 64, height: 64 }] }];
  }, async (_, variant, target, signal) => {
    reads.push(signal);
    controllers.checkCatalog({ kind: "interrupted", reason: "closed" });
  }, "browse");
  await s.list([publisher, other]);
  assert.equal(reads.length, 3);
  await act(() => s.view.live.store.reload());
  await s.list([]);
  assert.ok(reads.every(signal => signal.aborted));
  await tick(60_000);
  assert.equal(reads.length, 3);
  assert.equal(s.view.live.total, 0);
});

test("Software's default session manages an account copy without refreshing a metered catalog", { timeout: 5000 }, async t => {
  const db = await LiveDb.open(":memory:");
  createStoreIndex(db);
  setDb(db);
  const copy = { id, source: publisher.name, branch: "stable", commit: "a".repeat(64), place: "account",
    installation: "first", disk: 32, in_image: false, running: false, update: true, others: [] };
  const sources = [{ ...publisher, catalogue: undefined, catalogue_missing: "never-fetched", catalogue_fetch: "metered" }];
  const requests = { List: Promise.withResolvers(), Access: Promise.withResolvers(), Update: Promise.withResolvers() };
  const service = await controllers.startFakeService(appsService.list.service, call => {
    if (call.method === "Watch") {
      call.progress({ jobs: [], updates: "on", sources_mark: "v1" });
    } else {
      requests[call.method]?.resolve(call);
    }
  });
  const previous = process.env.XDG_RUNTIME_DIR;
  process.env.XDG_RUNTIME_DIR = service.folder;
  let root, view;
  t.after(async () => {
    await act(() => root?.unmount());
    if (previous === undefined) {
      delete process.env.XDG_RUNTIME_DIR;
    } else {
      process.env.XDG_RUNTIME_DIR = previous;
    }
    await service.stop();
    db.raw.close();
  });
  function Screen() {
    view = useMarket({ section: "library", selection: { id }, query: "", limit: 24 });
    return null;
  }
  await act(() => { root = create(createElement(Screen)); });
  assert.equal(view.live.store.canManage, true);
  await act(async () => {
    const list = await requests.List.promise;
    list.answer({ apps: [copy], sources, image_apps: "known", sources_mark: "v1" });
    await list.left;
  });
  await act(async () => {
    const access = await requests.Access.promise;
    access.answer({ ...copy, first_start_missing: "not-for-you", asks: ["files"], access: {
      gets: [], refused: [{ what: { kind: "folder", name: "home", level: "write" }, part: [] }],
    } });
    await access.left;
  });
  const report = view.live.store.page.access.value;
  assert.equal(report.commit, copy.commit);
  assert.deepEqual(report.isFirstStart, { kind: "missing", reason: "not-known" });
  // What the build asks for is kept; the page says it as a request (T3053).
  assert.equal(report.access.kind, "value");
  assert.equal(report.hasRequests, true);
  assert.deepEqual(report.summaryGrants, []);
  const { update, remove } = view.live.actions;
  await act(() => { update(); update(); remove(); });
  const write = await requests.Update.promise;
  assert.deepEqual(write.parameters, { id, installations: ["first"] });
  assert.deepEqual(service.calls.toSorted(), ["Access", "List", "Update", "Watch"]);
});

test("a missing catalog without a fetch state gets one delayed List and no implicit download", async t => {
  const tick = clock(t);
  const s = await open(t, "missing-catalog", async () => []);
  const missing = { ...publisher, catalogue: undefined, catalogue_missing: "never-fetched" };
  await s.list([missing]);
  await tick(299_999);
  assert.deepEqual(s.calls.map(call => call.method.method), ["List", "Watch"]);
  await tick(1);
  assert.deepEqual(s.calls.map(call => call.method.method), ["List", "Watch", "List"]);
  await s.list([missing]);
  await tick(600_000);
  assert.deepEqual(s.calls.map(call => call.method.method), ["List", "Watch", "List"]);
});

test("browse mode reads the local catalog and installed apps without permission or management calls", async t => {
  const s = await open(t, "browse", async (source, arch) => [{
    bundle: `app/${id}/${arch}/stable`, name: "Maps", summary: source.title + " listing",
  }], undefined, "browse");
  const missing = { ...other, catalogue: undefined, catalogue_missing: "never-fetched" };
  await s.list([publisher, missing]);
  const selection = s.view.live.selectionFor(s.view.apps[0]);
  await s.render({ selection });
  assert.equal(s.view.live.store.canManage, false);
  assert.equal(s.view.live.selected.name, "Maps");
  assert.equal(s.view.live.selected.summary, "Primary listing");
  assert.equal(s.view.live.selected.flatport, undefined);
  assert.equal(s.view.live.actions.install, undefined);
  await act(() => {
    s.view.live.store.refresh(missing.name);
    s.view.change(id, "start");
    s.view.live.store.reload();
  });
  await s.list([publisher, other]);
  const choices = s.view.live.store.page.choices;
  await s.render({ selection: choices.choose(choices.available[1]) });
  assert.equal(s.view.live.selected.summary, "Other listing");
  await act(() => s.view.live.store.reload());
  const copy = { id, name: "Map", source: "primary", branch: "stable", commit: "c1", place: "account",
    installation: "first", disk: 32, in_image: false, running: false, update: true, others: [] };
  await s.answer(appsService.list, { apps: [copy], sources: [publisher], image_apps: "known", sources_mark: "v1" });
  await s.render({ section: "library", selection: { id } });
  assert.equal(s.view.live.store.page.access, undefined);
  assert.equal(s.view.live.store.page.offered, undefined);
  assert.equal(s.view.live.selected.name, "Map");
  assert.equal(s.view.live.actions.remove, undefined);
  assert.equal(s.view.live.actions.update, undefined);
  assert.equal(s.view.live.actions.cancel, undefined);
  await act(() => { s.view.change(id, "remove"); s.view.change(id, "start"); s.view.change(id, "cancel"); });
  await s.render({ section: "updates" });
  assert.equal(s.view.apps[0].id, id);
  assert.equal(s.view.live.updates.updateAll, undefined);
  await s.watch([{ job: "group", kind: "update_all", id_missing: "many", by: "itself", step: "waiting" }]);
  assert.equal(s.view.group.isAutomatic, true);
  assert.equal(s.view.group.updateNow, undefined);
  assert.equal(s.view.group.cancel, undefined);
  assert.ok(s.calls.every(c => [appsService.watch, appsService.list].includes(c.method)));
});

test("the chosen supplier and Look branch reach one install, even across repeated presses", async t => {
  const tick = clock(t);
  let reads = 0;
  const s = await open(t, "selection", async (source, arch) => {
    reads++;
    return ["stable", "beta"].map(branch => ({
      bundle: `app/${id}/${arch}/${branch}`, name: "Map", summary: source.title + " " + branch,
    }));
  });
  await s.list([publisher, other]);
  assert.deepEqual(s.view.apps.map(app => app.publisher), ["Primary"]);
  assert.equal(s.view.live.total, 1);
  const before = s.view;
  await s.render({ query: "no matches" });
  assert.equal(s.view.live.total, 0);
  assert.equal(before.live.selectionFor(before.apps[0]), undefined);
  await s.render({});
  const initial = s.view.live.selectionFor(s.view.apps[0]);
  assert.deepEqual(initial, { id, offer: { source: "primary" }, sourceMark: "first" });
  await s.render({ selection: initial });
  const { choices } = s.view.live.store.page;
  assert.deepEqual(choices.available.map(row => row.source), ["primary", "other"]);
  const selection = choices.choose(choices.available[1]);
  assert.deepEqual(selection, { id, offer: { source: "other" }, sourceMark: "first" });
  await s.render({ selection });
  assert.equal(s.view.live.actions.install, undefined);
  assert.deepEqual(s.all(appsService.look).map(c => c.args), [{ id, source: "primary" }, { id, source: "other" }]);
  assert.equal(s.all(appsService.look)[0].signal.aborted, true);
  await s.answer(appsService.look, {
    id, source: "other", branch: "beta", commit: "v2", name: "New Map", can: "yes",
    disk: 12, download: 10, brings: [], permissions: { gets: [], refused: [] },
  });
  assert.equal(s.view.live.selected.summary, "Other beta");
  assert.equal(s.view.live.selected.name, "New Map");
  assert.equal(s.view.live.store.page.offered.value.hasRequests, false);
  const start = s.view.live.actions.install;
  await act(() => { start(); start(); });
  await act(async () => s.all(appsService.install)[0].resolve({ kind: "unknown", reason: "closed" }));
  await tick(60_000);
  assert.equal(s.all(appsService.look).length, 2);
  assert.deepEqual(s.all(appsService.install).map(c => c.args), [{ id, source: "other", commit: "v2" }]);
  assert.equal(reads, 2);
  assert.equal(s.db.get("SELECT count(*) AS n FROM store_listings WHERE instr(payload, '/generated')").n, 0);
});

test("an earlier unavailable catalog requires a choice and a lost choice never silently installs another copy", async t => {
  const s = await open(t, "missing-choice", async (source, arch) => [{
    bundle: `app/${id}/${arch}/stable`, name: "Map",
  }]);
  await s.list([{ ...publisher, catalogue: undefined }, other]);
  const initial = s.view.live.selectionFor(s.view.apps[0]);
  assert.deepEqual(initial, { id });
  await s.render({ selection: initial });
  assert.equal(s.all(appsService.look).length, 0);
  const { choices } = s.view.live.store.page;
  assert.equal(choices.status, "pending");
  assert.equal(choices.unavailable[0].title, "Primary");
  assert.equal(s.view.live.actions.install, undefined);
  const selection = choices.choose(choices.available[0]);
  await s.render({ selection });
  await s.answer(appsService.look, {
    id, source: "other", branch: "stable", commit: "v2", name: "Map", can: "yes",
    disk: 12, download: 10, brings: [], permissions: { gets: [], refused: [] },
  });
  const start = s.view.live.actions.install;
  assert.equal(typeof start, "function");
  await act(() => s.view.live.store.reload());
  await s.list([publisher]);
  assert.equal(s.view.live.store.page.choices.status, "lost");
  assert.equal(s.view.live.actions.install, undefined);
  await act(() => start());
  assert.equal(s.all(appsService.install).length, 0);
  assert.ok(s.all(appsService.look).every(c => c.args.source === "other"));
});

test("a newly installed copy replaces the open offer even when its original source disappears", async t => {
  const s = await open(t, "installed-during-review", async (source, arch) => [{
    bundle: `app/${id}/${arch}/stable`, name: "Map", summary: source.title,
  }]);
  await s.list([publisher, other]);
  const selection = s.view.live.selectionFor(s.view.apps[0]);
  await s.render({ selection });
  const { choices } = s.view.live.store.page;
  assert.equal(s.view.live.selected.source, "primary");
  await act(() => s.view.live.store.reload());
  const app = { id, name: "Installed Map", source: "other", branch: "stable", commit: "c1", place: "account",
    installation: "first", disk: 32, in_image: false, running: false, update: false, others: [] };
  await s.answer(appsService.list, { apps: [app], sources: [other], image_apps: "known", sources_mark: "v1" });
  const { selected, store, actions } = s.view.live;
  assert.equal(store.page.choices.status, "installed");
  assert.equal(selected.source, "other");
  assert.equal(selected.name, "Installed Map");
  assert.equal(selected.summary, "");
  assert.equal(selected.publisher, "Other");
  assert.equal(store.page.offered, undefined);
  assert.equal(choices.choose(choices.available[0]), undefined);
  assert.equal(actions.install, undefined);
  assert.equal(s.all(appsService.look)[0].signal.aborted, true);
  assert.equal(s.all(appsService.access).length, 1);
});

test("a product reports only the FlatPort result on the branch returned by Look", async t => {
  const origin = { ...publisher, name: "flatport", title: "Flatport", ours: false };
  const s = await open(t, "flatport-page", async (source, arch) => ["stable", "beta"].map(branch => {
    const bundle = `app/${id}/${arch}/${branch}`;
    return {
      bundle, name: "Map", flatport: { bundle,
        catalog: { source: "flatport", sourceMark: "first", catalogueMark: "edition" },
        details: { wayland: "native", sandbox: "strict", disclosures: [], tested: {
          tier: branch === "beta" ? "silver" : "gold", version: "1", architectures: ["x86_64"], date: "2026-12-26",
        } },
      },
    };
  }));
  await s.list([origin]);
  const selection = s.view.live.selectionFor(s.view.apps[0]);
  await s.render({ selection });
  assert.equal(s.view.live.selected.flatport, undefined);
  await s.answer(appsService.look, {
    id, source: "flatport", branch: "beta", commit: "v2", name: "Map", can: "yes",
    disk: 12, download: 10, brings: [], permissions: { gets: [], refused: [] },
  });
  assert.equal(s.view.live.selected.flatport.tested.tier, "silver");
  await act(() => s.view.live.store.reload());
  await s.list([other]);
  assert.equal(s.view.live.selected.flatport, undefined);
});

test("a read-only catalog still describes the selected app without granting an install", async t => {
  const s = await open(t, "read-only", async (source, arch) => [{
    bundle: `app/${id}/${arch}/stable`, name: "Maps", summary: source.title + " listing",
    artwork: [{ type: "cached", name: source.name + ".png", width: 64, height: 64 }],
  }], async (_, variant, target) => ({ variant, target, releases: 0, release() { this.releases++; } }));
  await s.list([other, publisher]);
  const selection = s.view.live.selectionFor(s.view.apps[0]);
  await s.render({ selection });
  await act(async () => s.all(appsService.look)[0].resolve({
    kind: "failed", error: "com.rougeos.Apps.NotAllowed", parameters: {},
  }));
  assert.equal(s.view.live.selected.name, "Maps");
  assert.equal(s.view.live.selected.summary, "Other listing");
  const page = s.view.live.selected.icon;
  assert.deepEqual(page.variant, { size: 64, name: "other.png" });
  assert.equal(page.target, 128);
  assert.equal(s.view.live.selected.version, undefined);
  assert.equal(s.view.live.actions.install, undefined);
  assert.equal(s.view.live.store.canManage, false);
  await act(() => s.view.live.store.reload());
  await s.list([publisher]);
  assert.equal(page.releases, 1);
  assert.equal(s.view.live.selected.icon, undefined);
  assert.equal(s.view.live.selected.name, id);
  assert.equal(s.view.live.selected.summary, "");
  assert.equal(s.view.live.actions.install, undefined);
});

test("an older service refusing Access leaves the installed copy readable and retires its actions", async t => {
  const s = await open(t, "read-only-library", async () => []);
  const copy = { id, source: publisher.name, branch: "stable", commit: "v1", place: "account",
    installation: "first", disk: 32, in_image: false, running: false, update: true, others: [] };
  await s.answer(appsService.list, { apps: [copy], sources: [publisher], image_apps: "known", sources_mark: "v1" });
  await s.render({ section: "library", selection: { id } });
  const previous = s.view;
  await act(async () => s.all(appsService.access)[0].resolve({
    kind: "failed", error: "com.rougeos.Apps.NotAllowed", parameters: {},
  }));
  assert.equal(s.view.live.selected.id, id);
  assert.equal(s.view.live.store.canManage, false);
  assert.equal(s.view.live.actions.remove, undefined);
  assert.equal(s.view.live.actions.update, undefined);
  await act(() => { previous.change(id, "start"); previous.change(id, "remove"); });
  assert.deepEqual(s.calls.map(call => call.method.method), ["List", "Watch", "Access"]);
});

test("default Art rechecks a changed edition once and never shows provisional pixels", { timeout: 5000 }, async t => {
  const replies = [Promise.withResolvers(), Promise.withResolvers()];
  const service = await controllers.startFakeService(appsService.list.service, call => {
    assert.equal(call.method, "Art");
    assert.deepEqual(call.parameters, { size: 64, catalogue: {
      source: "primary", source_mark: "first", catalogue_mark: "edition", names: ["map.png"],
    } });
    call.progress({ picture: { item: 0, kind: "png", bytes: "QQ==" } });
    call.answer({ end: "changed" });
    replies[service.calls.length - 1].resolve(call.left);
  });
  t.after(() => service.stop());
  const app = "com.rougeos.Store";
  const cache = join(folder, app, "cache");
  await mkdir(cache, { recursive: true });
  for (const [key, value] of Object.entries({ KIT_APP_ID: app, XDG_RUNTIME_DIR: service.folder, XDG_CACHE_HOME: cache })) {
    const previous = process.env[key];
    process.env[key] = value;
    t.after(() => {
      if (previous === undefined) delete process.env[key];
      else process.env[key] = previous;
    });
  }
  const s = await open(t, "art-changed", async (_, arch) => [{
    bundle: `app/${id}/${arch}/stable`, name: "Maps",
    artwork: [64, 128].map(width => ({ type: "cached", name: "map.png", width, height: width })),
  }]);
  for (const reply of replies) {
    await s.list([publisher]);
    await act(async () => reply.promise);
  }
  assert.equal(s.all(appsService.list).length, 2);
  assert.equal(s.view.apps[0].icon, undefined);
});

test("catalog icon ownership follows the exact listing from search to the offered build", async t => {
  const images = [];
  const s = await open(t, "artwork", async (source, arch) => ["stable", "beta"].map(branch => ({
    bundle: `app/${id}/${arch}/${branch}`, name: "Map", artwork: [64, 128].map(width => ({
      type: "cached", name: branch + ".png", width, height: width,
    })),
  })), async (row, icon, target) => {
    const image = { source: row.source, icon, target, releases: 0, release() { this.releases++; } };
    images.push(image);
    return image;
  });
  await s.list([other]);
  assert.equal(images.length, 1);
  assert.equal(s.view.apps[0].icon, images[0]);
  assert.deepEqual(images[0].icon, { size: 64, name: "stable.png" });
  const selection = s.view.live.selectionFor(s.view.apps[0]);
  await s.render({ selection });
  assert.equal(images[0].releases, 1);
  assert.equal(s.view.live.selected.icon, undefined);
  await s.answer(appsService.look, {
    id, source: "other", branch: "beta", commit: "v2", name: "New Map", can: "yes",
    disk: 12, download: 10, brings: [], permissions: { gets: [], refused: [] },
  });
  assert.equal(images.length, 2);
  assert.equal(s.view.live.selected.icon, images[1]);
  assert.deepEqual(images[1].icon, { size: 128, name: "beta.png" });
  assert.equal(images[1].source, "other");
  assert.equal(images[1].target, 128);
  await s.render({ section: "library" });
  assert.equal(images[1].releases, 1);
  assert.equal(images.length, 2);
});

test("an empty publication is reused, missing inputs retry, and Show More keeps the same snapshot", async t => {
  const reads = [];
  const s = await open(t, "paging", async (source, arch) => {
    reads.push(source.name);
    if (source.name === "primary") return [];
    if (reads.length === 2) return undefined;
    return Array.from({ length: 30 }, (_, n) => ({ bundle: `app/${id}${n}/${arch}/stable`, name: "Map " + n }));
  });
  await s.list([publisher, other]);
  assert.equal(s.view.live.hasMissing, true);
  assert.equal(s.db.get("SELECT count(*) AS n FROM store_catalogs").n, 1);
  await act(() => s.view.live.store.reload());
  await s.list([publisher, other]);
  assert.equal(s.view.live.hasMissing, false);
  assert.equal(s.view.live.total, 30);
  assert.equal(s.view.apps.length, 24);
  await s.render({ limit: 48 });
  assert.equal(s.view.apps.length, 30);
  assert.deepEqual(reads, ["primary", "other", "other"]);
});

test("an interrupted replacement preserves the previous catalog and its completion marker together", async t => {
  let reads = 0;
  const s = await open(t, "rollback", async (source, arch) => {
    reads++;
    return [{ bundle: `app/${id}/${arch}/stable`, name: "Map " + source.catalogue.value.mark.value }];
  });
  const next = { ...publisher, catalogue: { ...publisher.catalogue, mark: "replacement" } };
  await s.list([publisher]);
  assert.equal(s.view.apps[0].name, "Map edition");
  s.db.raw.exec(`CREATE TRIGGER interrupted BEFORE INSERT ON store_catalogs
    BEGIN SELECT RAISE(ABORT, 'interrupted'); END`);
  await act(() => s.view.live.store.reload());
  await s.list([next]);
  assert.equal(s.view.live.hasMissing, true);
  assert.equal(s.view.live.total, 0);
  s.db.raw.exec("DROP TRIGGER interrupted");
  await act(() => s.view.live.store.reload());
  await s.list([publisher]);
  assert.equal(s.view.apps[0].name, "Map edition");
  assert.equal(reads, 2);
  await act(() => s.view.live.store.reload());
  await s.list([next]);
  assert.equal(s.view.apps[0].name, "Map replacement");
  assert.equal(s.db.get("SELECT count(*) AS n FROM store_catalogs").n, 1);
  assert.equal(s.db.get("SELECT count(*) AS n FROM store_listings").n, 1);
});

test("a retired read cannot publish after its source is withdrawn", async t => {
  const pending = Promise.withResolvers();
  let signal;
  const s = await open(t, "withdraw", async (_, arch, abort) => {
    signal = abort;
    await pending.promise;
    return [{ bundle: `app/${id}/${arch}/stable`, name: "Map" }];
  });
  await s.list([publisher]);
  assert.equal(s.view.live.isReading, true);
  await act(() => s.view.live.store.reload());
  assert.equal(signal.aborted, true);
  await s.list([]);
  await act(async () => pending.resolve());
  assert.equal(s.view.live.total, 0);
  assert.equal(s.db.get("SELECT count(*) AS n FROM store_catalogs").n, 0);
});

test("a changed catalog asks for a fresh list once and never publishes either disputed reply", async t => {
  let reads = 0;
  const s = await open(t, "changed", async () => {
    reads++;
    throw new controllers.CatalogChanged();
  });
  await s.list([publisher]);
  await s.list([publisher]);
  assert.equal(reads, 2);
  assert.equal(s.all(appsService.list).length, 2);
  assert.equal(s.view.live.hasMissing, true);
  assert.equal(s.db.get("SELECT count(*) AS n FROM store_catalogs").n, 0);
});

test("a replacement waits for the previous reader to close before requesting text", async t => {
  const closing = Promise.withResolvers();
  const reads = [];
  const s = await open(t, "replace", async (source, arch) => {
    reads.push(source.name);
    if (source.name === "primary") await closing.promise;
    return [{ bundle: `app/${id}/${arch}/stable`, name: "Map" }];
  });
  await s.list([publisher]);
  await act(() => s.view.live.store.reload());
  await s.list([other]);
  assert.deepEqual(reads, ["primary"]);
  await act(async () => closing.resolve());
  assert.deepEqual(reads, ["primary", "other"]);
  assert.deepEqual(s.view.apps.map(row => row.source), ["other"]);
  assert.equal(s.db.get("SELECT count(*) AS n FROM store_catalogs").n, 1);
});

test("Library remains usable without Text and an old removal cannot target a reinstall", async t => {
  const s = await open(t, "library", async () => undefined);
  const copy = { id, name: "Map", source: "primary", branch: "stable", commit: "c1", place: "account",
    installation: "first", disk: 32, in_image: false, running: false, update: false, others: [] };
  const list = app => s.answer(appsService.list,
    { apps: [app], sources: [publisher], image_apps: "known", sources_mark: "v1" });
  await list(copy);
  assert.equal(s.view.live.hasMissing, true);
  await s.render({ section: "library" });
  assert.equal(s.view.apps.length, 1);
  const selection = s.view.live.selectionFor(s.view.apps[0]);
  assert.deepEqual(selection, { id });
  await s.render({ section: "library", selection });
  assert.equal(s.all(appsService.look).length, 0);
  assert.equal(s.all(appsService.access).length, 1);
  assert.equal(s.view.live.actions.install, undefined);
  assert.equal(s.view.live.selected.name, "Map");
  const remove = s.view.live.actions.remove;
  assert.ok(remove);
  await act(() => s.view.live.store.reload());
  await list({ ...copy, installation: "second" });
  await act(remove);
  assert.equal(s.all(appsService.remove).length, 0);
  const current = s.view.live.actions.remove;
  await act(() => { current(); current(); });
  assert.deepEqual(s.all(appsService.remove).map(c => c.args), [{ id, installations: ["second"] }]);
});

test("active updates remain on the page when the inventory no longer advertises a newer build", async t => {
  const s = await open(t, "active", async () => []);
  const app = { id, name: "Map", source: "primary", branch: "stable", commit: "current", place: "account",
    installation: "first", disk: 32, in_image: false, running: false, update: false, others: [] };
  await s.answer(appsService.list, { apps: [app], sources: [publisher], image_apps: "known", sources_mark: "v1" });
  await s.render({ section: "updates" });
  assert.equal(s.view.apps.length, 0);
  const job = { id, kind: "update", by: "itself", source: "primary", job: "j1", step: "downloading", percent: 43 };
  await s.watch([job]);
  assert.equal(s.view.live.hasActiveUpdate, true);
  assert.equal(s.view.jobs[0].downloadPercent, 43);
  assert.deepEqual(s.view.apps.map(row => row.id), [id]);
  assert.deepEqual(s.view.recent, []);
  await s.watch([{ ...job, source: "other" }]);
  assert.deepEqual(s.view.apps, []);
});

// A source's fetch is part of the service's mark of all sources, so its end
// reaches an open page as a Watch with another mark and one more List (T851).
const unreached = { ...publisher, name: "first", title: "First", mark: "unreached",
  catalogue: undefined, catalogue_missing: "never-fetched", catalogue_fetch: "fetching" };
const looked = { id, source: "primary", branch: "stable", commit: "v2", name: "Map", can: "yes",
  disk: 12, download: 10, brings: [], permissions: { gets: [], refused: [] } };

async function chosen(t, name) {
  const s = await open(t, name, async (source, arch) => [{
    bundle: `app/${id}/${arch}/stable`, name: "Map", summary: source.title,
  }]);
  await s.list([unreached, publisher]);
  await s.render({ selection: s.view.live.selectionFor(s.view.apps[0]) });
  const { choices } = s.view.live.store.page;
  assert.equal(choices.status, "pending");
  await s.render({ selection: choices.choose(choices.available[0]) });
  assert.equal(s.all(appsService.look).length, 1);
  let mark = 1;
  // The other source's fetch ends, and the chosen one is what `changed` says.
  s.fetchEnds = async (changed = publisher) => {
    const sources_mark = `v${++mark}`;
    const before = s.all(appsService.list).length;
    await act(() => s.all(appsService.watch)[0].onProgress(
      appsService.watch.read({ jobs: [], updates: "on", sources_mark })));
    assert.equal(s.all(appsService.list).length, before + 1, "the Watch asked for a List");
    assert.equal(s.view.live.actions.install, undefined, "no press while the List is pending");
    await s.answer(appsService.list, { apps: [], image_apps: "known", sources_mark,
      sources: [{ ...unreached, catalogue_fetch: "offline" }, changed] });
  };
  return s;
}

test("T851 a Look still pending when another source's fetch ends is kept, not asked again", async t => {
  const s = await chosen(t, "fetch-pending");
  await s.fetchEnds();
  assert.equal(s.view.live.store.page.isLookDeferred, false);
  assert.equal(s.all(appsService.look).length, 1);
  assert.equal(s.all(appsService.look)[0].signal.aborted, false);
  assert.equal(s.view.live.store.page.offered.kind, "loading");
  await s.answer(appsService.look, looked);
  assert.equal(typeof s.view.live.actions.install, "function");
});

test("T851 an answered Look stays through another source's fetch, also a second time", async t => {
  const s = await chosen(t, "fetch-answered");
  await s.answer(appsService.look, looked);
  await s.fetchEnds();
  await s.fetchEnds();
  assert.equal(s.view.live.store.page.isLookDeferred, false);
  assert.equal(s.view.live.store.page.offered.value.commit, "v2");
  assert.equal(s.all(appsService.look).length, 1);
  const { install } = s.view.live.actions;
  await act(() => install());
  assert.deepEqual(s.all(appsService.install).map(call => call.args), [{ id, source: "primary", commit: "v2" }]);
});

test("T851 a failed Look stays failed through another source's fetch, with no Install", async t => {
  const s = await chosen(t, "fetch-failed");
  await act(async () => s.all(appsService.look)[0].resolve({ kind: "unknown", reason: "closed" }));
  await s.fetchEnds();
  assert.equal(s.view.live.store.page.offered.kind, "unknown");
  assert.equal(s.view.live.actions.install, undefined);
  assert.equal(s.all(appsService.look).length, 1);
});

test("T851 a new edition of the chosen catalog asks again before offering Install", async t => {
  const s = await chosen(t, "fetch-edition");
  await s.answer(appsService.look, looked);
  await s.fetchEnds({ ...publisher, catalogue: { ...publisher.catalogue, mark: "next" } });
  assert.equal(s.all(appsService.look).length, 2);
  assert.equal(s.view.live.actions.install, undefined);
  await s.answer(appsService.look, { ...looked, commit: "v3" });
  assert.equal(s.view.live.store.page.offered.value.commit, "v3");
  assert.equal(typeof s.view.live.actions.install, "function");
});

test("T851 another source under the chosen name drops the answer, with no Install and no Look", async t => {
  const s = await chosen(t, "fetch-replaced");
  await s.answer(appsService.look, looked);
  await s.fetchEnds({ ...publisher, mark: "second",
    catalogue: { ...publisher.catalogue, source_mark: "second" } });
  assert.equal(s.view.live.actions.install, undefined);
  assert.equal(s.view.live.store.page.offered, undefined);
  assert.equal(s.all(appsService.look).length, 1);
});

test("T851 a removed app's page keeps the name it had, not its ID", async t => {
  const s = await open(t, "removed-name", async () => undefined);
  const copy = { id, name: "Map", source: "primary", branch: "stable", commit: "c1", place: "account",
    installation: "first", disk: 32, in_image: false, running: false, update: false, others: [] };
  const list = apps => s.answer(appsService.list,
    { apps, sources: [publisher], image_apps: "known", sources_mark: "v1" });
  await list([copy]);
  await s.render({ section: "library" });
  await s.render({ section: "library", selection: s.view.live.selectionFor(s.view.apps[0]) });
  await act(() => s.view.live.actions.remove());
  await act(() => s.view.live.store.reload());
  assert.equal(s.view.live.selected.name, "Map", "while the List is pending");
  await list([]);
  assert.equal(s.view.live.store.page.installed, undefined);
  assert.equal(s.view.live.selected.name, "Map");
});

test("T851 a removed app is said to be open only while the service says so", async t => {
  const s = await open(t, "removed-open", async () => undefined);
  const copy = { id, name: "Map", source: "primary", branch: "stable", commit: "c1", place: "account",
    installation: "first", disk: 32, in_image: false, running: true, update: false, others: [] };
  const kept = running => ({ id, name: "Map", removed: 50, has_data: "yes", running,
    branches: [{ branch: "stable", source: "primary", installation: "first" }] });
  const list = (fields, open_mark) => s.answer(appsService.list, { apps: [], sources: [publisher],
    image_apps: "known", kept_apps: "known", sources_mark: "v1", open_mark, ...fields });
  const opened = open_mark => act(() => s.all(appsService.watch)[0].onProgress(
    appsService.watch.read({ jobs: [done], updates: "on", sources_mark: "v1", open_mark })));
  const done = { job: "gone", id, kind: "remove", by: "person", source: "primary", step: "done", changed: true, restart: false };
  await list({ apps: [copy] }, "open");
  await s.render({ section: "library" });
  await s.render({ section: "library", selection: s.view.live.selectionFor(s.view.apps[0]) });
  await act(() => s.view.live.actions.remove());
  await act(async () => s.all(appsService.remove)[0].resolve({ kind: "done", value: { job: "gone" } }));
  await opened("open");
  assert.equal(s.view.live.isRemovedButOpen, false, "the List has not said it yet");
  await list({ kept: [kept(true)] }, "open");
  assert.equal(s.view.live.isRemovedButOpen, true);
  // Closing it changes the mark of what is open, which asks for one List.
  await opened("closed");
  assert.equal(s.view.live.isRemovedButOpen, true, "until the next List answers");
  await list({ kept: [kept(false)] }, "closed");
  assert.equal(s.view.live.isRemovedButOpen, false);
  // What is open cannot be told: nothing is claimed.
  await act(() => s.view.live.store.reload());
  await s.answer(appsService.list, { apps: [], sources: [publisher], image_apps: "known", kept_apps: "known",
    sources_mark: "v1", open_mark_missing: "not-known", kept: [kept(false)] });
  assert.equal(s.view.live.isRemovedButOpen, false);
  assert.equal(s.all(appsService.look).length, 0);
});

// A source without a list, as List says it: what the page says comes from why (T3037).
const listless = fetch => ({ ...unreached, catalogue_fetch: fetch });
const editions = async (_, arch) => [{ bundle: `app/${id}/${arch}/stable`, name: "Map" }];

for (const word of ["fetching", "offline", "failed", "metered"]) {
  test(`T3037 a source with no list because it is ${word} gives that reason`, async t => {
    const s = await open(t, `reason-${word}`, editions);
    await s.list([listless(word), publisher]);
    assert.equal(s.view.live.hasMissing, true);
    assert.equal(s.view.live.missingReason, word);
  });
}

test("T3037 of several reasons the one a person can act on first is given", async t => {
  const s = await open(t, "reason-first", editions);
  const rows = words => words.map((word, n) => ({ ...listless(word), name: "s" + n }));
  for (const [words, reason] of [
    [["fetching", "failed", "metered", "offline"], "offline"],
    [["fetching", "failed", "metered"], "metered"],
    [["fetching", "failed"], "failed"],
    [[undefined, "fetching"], "fetching"],
    [[undefined], undefined],
    [["a-later-word"], undefined],
  ]) {
    await act(() => s.view.live.store.reload());
    await s.list([...rows(words), publisher]);
    assert.equal(s.view.live.missingReason, reason, String(words));
    assert.equal(s.view.live.hasMissing, true);
  }
  // A source that is off, or still has an older list, is not missing.
  await act(() => s.view.live.store.reload());
  await s.list([{ ...listless("offline"), state: "off" }, { ...publisher, catalogue_fetch: "offline" }]);
  assert.equal(s.view.live.missingReason, undefined);
});

test("T3037 a list that arrives late is imported without a press and the reason goes", async t => {
  const s = await open(t, "late", editions);
  await s.list([listless("fetching")]);
  assert.equal(s.view.live.total, 0);
  assert.equal(s.view.live.missingReason, "fetching");
  await act(() => s.all(appsService.watch)[0].onProgress(
    appsService.watch.read({ jobs: [], updates: "on", sources_mark: "v2" })));
  // The words do not change while the List is read again.
  assert.equal(s.view.live.missingReason, "fetching");
  await s.answer(appsService.list, { apps: [], image_apps: "known", sources_mark: "v2",
    sources: [{ ...publisher, name: "first", title: "First" }] });
  assert.equal(s.view.live.total, 1);
  assert.equal(s.view.live.hasMissing, false);
  assert.equal(s.view.live.missingReason, undefined);
});

for (const word of ["offline", "failed"]) {
  test(`T3037 a List is asked again without a press after a source was ${word}`, async t => {
    const tick = clock(t);
    const s = await open(t, `again-${word}`, editions);
    await s.list([listless(word), publisher]);
    assert.equal(s.all(appsService.list).length, 1);
    await tick(300_000);
    assert.equal(s.all(appsService.list).length, 2);
    await s.answer(appsService.list, { apps: [], image_apps: "known", sources_mark: "v1",
      sources: [{ ...publisher, name: "first", title: "First" }, publisher] });
    assert.equal(s.view.live.missingReason, undefined);
    assert.equal(s.view.live.hasMissing, false);
  });
}
