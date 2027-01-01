import assert from "node:assert/strict";
import { test } from "node:test";
import { createElement, StrictMode, useLayoutEffect } from "react";
import { act, create } from "react-test-renderer";
import { bundleControllers } from "./bundleControllers.mjs";

const { controllers } = await bundleControllers("access", `
  export { appsService } from "@rouge-kit/system";
  export { unreadableImage } from "@rouge-kit/system/testing";
  export { prepareListings, prepareSearch } from "./src/listings.ts";
  export { useAppAccess } from "./src/useAppAccess.ts";
  export { useStoreIcons } from "./src/useStoreIcons.ts";
  export { useStoreCatalogs } from "./src/useStoreCatalogs.ts";
  export { storeJobs, useStoreJobs } from "./src/useStoreJobs.ts";
  export { useStoreUpdates } from "./src/useStoreUpdates.ts";
  export { useStoreActions } from "./src/useStoreActions.ts";
  export { useStoreInventory } from "./src/useStoreInventory.ts";
`);
const { appsService, prepareListings, prepareSearch, storeJobs, unreadableImage,
  useAppAccess, useStoreCatalogs, useStoreIcons, useStoreActions, useStoreInventory, useStoreJobs, useStoreUpdates } = controllers;
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const id = "org.example.Studio";
const offer = { source: "store", commit: "new" };
const installed = { id, source: "previous", branch: "stable", commit: "old", place: "account", first_start: false };
const selected = { id, offer, installed };
const listing = { id, ...offer, branch: "beta", name: "Studio", version: "1", can: "OtherSource", disk: 400, download: 120, brings: [] };

function useActionsAndUpdates(store, source, call) {
  return { ...useStoreActions(store, source, call), updates: useStoreUpdates(store, source, call) };
}

// Kit decodes every generated reply. This stand-in only schedules delivery,
// including answers already on their way when a request is retired.
async function session(t, useController = useAppAccess, readerCount = 0) {
  const calls = [];
  const isOwner = useController === useStoreActions || useController === useStoreUpdates || useController === useActionsAndUpdates;
  function call(method, parameters, { signal, onProgress }) {
    if (method === appsService.watch || method === appsService.install || method === appsService.update ||
        method === appsService.remove || method === appsService.cancel || method === appsService.updateAll) {
      if (method === appsService.watch || method === appsService.cancel) assert(isOwner);
      else if (useController !== useActionsAndUpdates) {
        assert.equal(useController, method === appsService.updateAll ? useStoreUpdates : useStoreActions);
      }
      if (method !== appsService.watch) assert.equal(onProgress, undefined);
      else assert.deepEqual(parameters, {});
    } else if (onProgress) assert.equal(method, appsService.refresh);
    else assert.ok(method === appsService.list || method === appsService.look || method === appsService.access);
    const { promise, resolve } = Promise.withResolvers();
    calls.push({
      method: method.method, parameters, signal,
      deliver: fields => onProgress(method.read(fields)),
      progress: async fields => act(() => onProgress(method.read(fields))),
      finish: async result => act(async () => resolve(result)),
      answer: async fields => act(async () => resolve({ kind: "done", value: method.read(fields) })),
    });
    return promise;
  }
  const views = [];
  const peer = [];
  const jobs = storeJobs(call);
  const readers = Array.from({ length: readerCount }, () => []);
  function Reader({ log, cancel, updateAll, updateNow }) {
    const reading = useStoreJobs(jobs);
    useLayoutEffect(() => { log.push({ snapshot: reading.snapshot, cancel, updateAll, updateNow }); });
    return null;
  }
  let firstLayout;
  function Child({ owner, press }) {
    useLayoutEffect(() => press(owner));
    return null;
  }
  function Probe({ selection, log = views }) {
    if (isOwner) {
      const store = useStoreInventory("manage", useController === useStoreUpdates ? undefined : selection, call, call);
      const owner = useController(store, jobs, call);
      // An ignored late reply can cause a discarded render. Only committed
      // actions reach a view.
      useLayoutEffect(() => {
        log.push({ store, ...owner });
        firstLayout?.parent(store, owner);
        firstLayout = undefined;
      });
      if (firstLayout) return createElement(Child, { owner, press: firstLayout.child });
      return selection && readers.map((log, key) => createElement(Reader, {
        key, log, cancel: owner.cancel, updateAll: owner.updateAll, updateNow: owner.updateNow,
      }));
    } else if (useController === useStoreInventory) {
      views.push(useStoreInventory("manage", selection, call, call));
    } else views.push(useController(selection, call, call));
    return null;
  }
  let root;
  await act(() => { root = create(createElement(Probe, { key: 0 })); });
  t.after(() => act(() => root.unmount()));
  assert.deepEqual(calls.map(c => c.method), isOwner ? ["List", "Watch"] :
    useController === useStoreInventory ? ["List"] : []);
  return {
    calls, readers,
    unmount: () => act(() => root.unmount()),
    get current() { return views.at(-1); },
    get peer() { return peer.at(-1); },
    async details(first, second) {
      await act(() => root.update([
        first && createElement(Probe, { key: 0, selection: first }),
        second && createElement(Probe, { key: 1, selection: second, log: peer }),
      ]));
    },
    async select(selection, layout) {
      firstLayout = layout;
      const first = views.length;
      await act(() => root.update(createElement(Probe, { key: 0, selection })));
      return views[first];
    },
  };
}

const network = { kind: "share", name: "network" };
const wayland = { kind: "socket", name: "wayland" };
const dri = { kind: "device", name: "dri" };
const allDevices = { kind: "device", name: "all" };
const baseline = { what: { kind: "folder", name: "~/files", level: "write" }, from: "image", asked: false };
const given = (...items) => items.map(what => ({ what, from: "app", asked: true }));
const empty = { gets: [], refused: [] };

test("T782 full, partial and refused requests, including the baseline-only request", async t => {
  const s = await session(t);
  const cases = [
    { gets: [...given(wayland, { kind: "socket", name: "pulseaudio" }, network, dri), baseline], refused: [] },
    { gets: [...given(network, wayland, dri), baseline], refused: [{ what: allDevices, part: [dri] }] },
    { gets: [baseline], refused: [
      { kind: "socket", name: "session-bus" },
      { kind: "folder", name: "host", level: "write" },
      { kind: "session_name", name: "org.freedesktop.Flatpak", level: "talk" },
    ].map(what => ({ what, part: [] })) },
    { gets: [{ ...baseline, asked: true }], refused: [] },
    { gets: [baseline], refused: [] },
    empty,
  ];
  for (const [index, permissions] of cases.entries()) {
    const commit = String(index);
    await s.select({ id, offer: { ...offer, commit } });
    assert.equal(s.calls.length, index + 1);
    await s.calls[index].answer({ ...listing, commit, permissions });
    const app = s.current.offered.value;
    assert.equal(app.hasRequests, index < 4);
    assert.deepEqual(app.summaryGrants, app.permissions.value.gets);
    assert.deepEqual(app.permissions.value.gets.map(g => [g.what.name, g.from, g.isAsked]),
      permissions.gets.map(g => [g.what.name, g.from, g.asked]));
    assert.deepEqual(app.permissions.value.refused.map(r => [r.what.kind, r.what.name, r.what.level, r.part.map(p => p.name)]),
      permissions.refused.map(r => [r.what.kind, r.what.name, r.what.level, r.part.map(p => p.name)]));
  }
});

test("the access summary omits only the two shared style grants and keeps both full reports", async t => {
  const s = await session(t);
  await s.select(selected);
  const gtk3 = { what: { kind: "folder", name: "xdg-config/gtk-3.0/gtk.css", level: "read" }, from: "image", asked: false };
  const gtk4 = { ...gtk3, what: { ...gtk3.what, name: "xdg-config/gtk-4.0/gtk.css", only_if: [] } };
  const keep = [
    { ...gtk3, asked: true },
    { ...gtk4, from: "account" },
    { ...gtk3, from: "future" },
    { ...gtk3, what: { ...gtk3.what, only_if: ["future-condition"] } },
    { ...gtk4, what: { ...gtk4.what, level: "write" } },
    { ...gtk3, what: { ...gtk3.what, kind: "future" } },
    { ...gtk3, what: { ...gtk3.what, name: "xdg-config/gtk-3.0" } },
    { ...gtk3, what: { ...gtk3.what, name: "xdg-config/gtk-3.0/gtk.css.bak" } },
  ];
  const refused = [{ what: { ...gtk3.what, level: "write" }, part: [gtk3.what] }];
  const look = { ...listing, permissions: { gets: [gtk4, ...keep, gtk3], refused } };
  const access = { ...installed, access: { gets: [gtk3, gtk4], refused: [] } };
  await s.calls[1].answer(access);
  await s.calls[0].answer(look);

  const offered = s.current.offered.value;
  const copy = s.current.installed.value;
  assert.deepEqual(offered.permissions, appsService.look.read(look).permissions);
  assert.deepEqual(offered.summaryGrants, offered.permissions.value.gets.slice(1, -1));
  assert.equal(offered.hasRequests, true);
  assert.deepEqual(copy.access, appsService.access.read(access).access);
  assert.deepEqual(copy.summaryGrants, []);
  assert.equal(copy.hasRequests, false);
});

test("the installed grant is independent of the offered build and late replies", async t => {
  const s = await session(t);
  await s.select(selected);
  const [look, access] = s.calls;
  assert.deepEqual(s.calls.map(c => [c.method, c.parameters]), [["Look", { id, source: "store" }], ["Access", { id }]]);
  await access.answer({ ...installed, access: { gets: [{ what: allDevices, from: "account", asked: true }], refused: [] } });
  const current = s.current.installed;
  assert.equal(current.value.access.value.gets[0].from, "account");
  assert.deepEqual(current.value.summaryGrants, current.value.access.value.gets);
  assert.equal(current.value.hasRequests, true);
  assert.equal(s.current.offered.kind, "loading");

  const next = { ...selected, offer: { ...offer, commit: "next" } };
  await s.select(next);
  assert.ok(look.signal.aborted);
  assert.equal(s.calls.length, 3);
  assert.equal(s.current.installed, current);
  await s.calls[2].answer({ ...listing, commit: "next", permissions: { gets: given(dri), refused: [{ what: allDevices, part: [dri] }] } });
  const offered = s.current.offered;
  await look.answer({ ...listing, permissions: empty });
  assert.equal(s.current.offered, offered);
  assert.equal(offered.value.commit, "next");
  assert.equal(offered.value.permissions.value.refused[0].part[0].name, "dri");
  assert.equal(s.current.installed.value.commit, "old");

  const first = await s.select({ ...next, installed: { ...installed, commit: "replacement" } });
  assert.equal(first.installed.kind, "loading");
  assert.equal(first.offered, offered);
  const pending = s.calls[3];
  await s.select({ ...next, installed: undefined });
  await pending.answer({ ...installed, commit: "replacement", access: empty });
  assert.ok(pending.signal.aborted);
  assert.equal(s.current.installed, undefined);
  assert.equal(s.current.offered, offered);
});

test("changing source or app and returning never reuses the old request", async t => {
  const s = await session(t);
  await s.select(selected);
  const [original, copy] = s.calls;
  await s.select({ ...selected, offer: { ...offer, source: "another" } });
  assert.equal(s.calls.length, 3);
  assert.ok(original.signal.aborted);
  assert.ok(!copy.signal.aborted);
  await s.select({ ...selected, id: "org.example.Other" });
  assert.equal(s.current.installed, undefined);
  assert.ok(copy.signal.aborted);
  assert.equal(s.calls.length, 4);
  await s.select(selected);
  await original.answer({ ...listing, permissions: empty });
  await copy.answer({ ...installed, access: empty });
  assert.equal(s.current.offered.kind, "loading");
  assert.equal(s.current.installed.kind, "loading");
  await s.calls[4].answer({ ...listing, permissions: empty });
  await s.calls[5].answer({ ...installed, access: empty });
  const cleared = await s.select(undefined);
  assert.equal(cleared.offered, undefined);
  assert.equal(cleared.installed, undefined);
});

test("mismatched IDs, sources, commits and installed locations are never displayed", async t => {
  const s = await session(t);
  await s.select(selected);
  for (const change of [{ id: "other" }, { source: "unknown" }, { commit: "different" }, { commit: "" }]) {
    await s.calls.at(-2).answer({ ...listing, ...change, permissions: empty });
    await s.calls.at(-1).answer({ ...installed, ...change, access: empty });
    assert.deepEqual(s.current.offered, { kind: "changed" });
    assert.deepEqual(s.current.installed, { kind: "changed" });
    await act(() => s.current.reload());
  }
  await s.calls.at(-1).answer({ ...installed, place: "image", access: empty });
  assert.equal(s.current.installed.kind, "changed");
});

test("missing rules leave the listing intact, unknown rights and conditions survive", async t => {
  const s = await session(t);
  await s.select({ ...selected, offer: { source: offer.source } });
  await s.calls[0].answer({ ...listing, permissions_missing: "rules-not-readable" });
  await s.calls[1].answer({ ...installed, access_missing: "rules-not-readable" });
  const app = s.current.offered.value;
  assert.deepEqual(app.permissions, { kind: "missing", reason: "rules-not-readable" });
  assert.deepEqual(s.current.installed.value.access, app.permissions);
  assert.equal(app.hasRequests, undefined);
  assert.equal(app.summaryGrants, undefined);
  assert.equal(s.current.installed.value.summaryGrants, undefined);
  assert.deepEqual([app.name.value, app.disk, app.download, app.can, app.commit], ["Studio", 400, 120, "OtherSource", "new"]);

  await act(() => s.current.reload());
  await s.calls[2].answer({ ...listing, permissions_missing: "later" });
  assert.deepEqual(s.current.offered.value.permissions, { kind: "missing", reason: "not-known" });
  await s.calls[3].answer({ ...installed, access: {
    gets: [{ what: { kind: "future", name: "feature", level: "custom", only_if: ["!has-moon"] }, from: "later", asked: false }],
    refused: [],
  } });
  assert.deepEqual(s.current.installed.value.access.value.gets, [{
    what: { kind: "unknown", name: "feature", level: "custom", onlyIf: ["!has-moon"] }, from: "not-known", isAsked: false,
  }]);
});

test("a service error or interrupted read is distinct from no requests", async t => {
  const s = await session(t);
  await s.select(selected);
  const offline = { kind: "failed", error: "io.rouge.Apps.Offline", parameters: {} };
  const timeout = { kind: "unknown", reason: "timeout" };
  await s.calls[0].finish(offline);
  await s.calls[1].finish(timeout);
  assert.deepEqual(s.current.offered, offline);
  assert.deepEqual(s.current.installed, timeout);
  await act(() => s.current.reload());
  const stopped = { kind: "notSent", reason: "noService" };
  await s.calls[2].finish(stopped);
  assert.deepEqual(s.current.offered, stopped);
  assert.equal(s.current.installed.kind, "loading");
});

const source = { name: "store", title: "Store", ours: true, state: "on", branch: "stable",
  mark: "source", catalogue: { path: "/generated/apps", asked: 50, mark: "edition", source_mark: "source" } };
const active = { id, source: "previous", commit: "old", place: "account", disk: 425,
  in_image: true, running: true, update_missing: "unknown-source" };
const inventory = { apps: [active], sources: [source], shared_disk_missing: "not-measured", open_mark: "one" };
const page = { id, offer };
const offline = { kind: "failed", error: "io.rouge.Apps.Offline", parameters: {} };

const available = { apps: [], image_apps: "known", sources: [source, { ...source, name: "second" }], open_mark: "one" };
const offered = { ...listing, can: "yes" };
const selectedJob = { id, source: "store", kind: "install", job: "ours", by: "person", step: "waiting" };
const completed = { ...selectedJob, step: "done", changed: true, restart: false };
const snapshot = (...jobs) => ({ jobs, updates: "on", open_mark: "one" });

async function installing(t, readerCount, useController = useStoreActions) {
  const s = await session(t, useController, readerCount);
  await s.select(page);
  await s.calls[0].answer(available);
  await s.calls[2].answer(offered);
  assert.equal(s.current.install, undefined);
  await s.calls[1].progress(snapshot());
  assert.equal(typeof s.current.install, "function");
  return s;
}

test("Install requires known absence, a matching offer, and no work on this app from either source", async t => {
  const s = await installing(t);
  const former = s.current.install;
  await act(() => {
    s.calls[1].deliver(snapshot({ ...selectedJob, source: "second", step: "future" }));
    former();
  });
  assert.equal(s.current.install, undefined);
  await s.calls[1].progress(snapshot());
  const eligible = s.current.install;
  await act(() => { s.current.store.reload(); eligible(); });
  for (const partial of [{ ...available, image_apps: undefined }, { ...available, image_apps: "not-known" }]) {
    await s.calls.at(-1).answer(partial);
    await s.calls.at(-1).answer(offered);
    assert.equal(s.current.store.page.offered.value.can, "yes");
    assert.equal(s.current.install, undefined);
    await act(() => s.current.store.reload());
  }
  await s.calls.at(-1).answer({ ...available, apps: [active] });
  await s.calls.at(-2).answer(offered);
  assert.equal(s.current.store.page.installed.source, "previous");
  assert.equal(s.current.install, undefined);
  await act(() => s.current.store.reload());
  await s.calls.at(-1).answer(available);
  await s.calls.at(-1).answer({ ...offered, commit: "changed" });
  assert.equal(s.current.store.page.offered.kind, "changed");
  assert.equal(s.current.install, undefined);
  assert.ok(!s.calls.some(c => c.method === "Install"));
});

test("a system app identified by Look cannot be installed separately", async t => {
  const preview = await session(t, useStoreActions);
  await preview.select(page);
  await preview.calls[0].answer(available);
  await preview.calls[2].answer({ ...offered, can: "Reserved" });
  await preview.calls[1].progress(snapshot());
  assert.equal(preview.current.reservation, "app");
  assert.equal(preview.current.install, undefined);
});

test("a Reserved refusal at Install retires the previous action", async t => {
  const direct = await installing(t);
  const press = direct.current.install;
  await act(press);
  await direct.calls.at(-1).finish({ kind: "failed", error: "com.rougeos.Apps.Reserved", parameters: {} });
  assert.equal(direct.current.reservation, "app");
  assert.equal(direct.current.install, undefined);
  await act(press);
  assert.equal(direct.calls.filter(c => c.method === "Install").length, 1);
});

test("a Reserved job can refer to a required component of the offered build", async t => {
  const queued = await installing(t);
  await act(queued.current.install);
  await queued.calls.at(-1).answer({ job: "ours" });
  await queued.calls[1].progress(snapshot({ ...selectedJob, step: "failed", error: "Reserved" }));
  await queued.calls.at(-1).answer(available);
  assert.equal(queued.current.reservation, "package");
  assert.equal(queued.current.install, undefined);
});

test("Install belongs to one visit and one build, including a press during Refresh", async t => {
  const s = await installing(t);
  const first = s.current.install;
  const other = { id, offer: { source: "second" } };
  await s.select(other);
  await s.calls.at(-1).answer({ ...offered, source: "second" });
  const second = s.current.install;
  await s.select(page);
  await s.calls.at(-1).answer(offered);
  const again = s.current.install;
  await act(() => { first(); second(); s.current.store.refresh("store"); again(); });
  assert.equal(s.current.install, undefined);
  await s.calls.at(-1).answer({ step: "done", changed: true });
  await s.calls.at(-1).answer(available);
  assert.equal(s.current.store.page.isLookDeferred, true);
  await s.select(other);
  await s.calls.at(-1).answer({ ...offered, source: "second", commit: "other-build" });
  const submit = s.current.install;
  await act(() => { second(); submit(); submit(); });
  assert.deepEqual(s.calls.filter(c => c.method === "Install").map(c => c.parameters),
    [{ id, source: "second", commit: "other-build" }]);
  assert.equal(s.current.request.reply.kind, "sending");
  const write = s.calls.at(-1);
  await s.unmount();
  assert.ok(write.signal.aborted && s.calls[1].signal.aborted);
  await write.answer({ job: "late" });
  submit();
  assert.equal(s.calls.at(-1), write);
});

test("the exact Install job finishes on either side of the reply, then only List and Access run", async t => {
  for (const before of [false, true]) {
    const s = await installing(t);
    await act(s.current.install);
    const write = s.calls.at(-1);
    assert.deepEqual(write.parameters, { id, ...offer });
    const live = s.calls[1];
    const unrelated = { ...completed, job: "another" };
    if (before) await live.progress(snapshot(unrelated, completed));
    else await live.progress(snapshot(unrelated));
    assert.equal(s.current.job, undefined);
    assert.equal(s.calls.at(-1), write);
    await write.answer({ job: "ours" });
    if (!before) {
      assert.equal(s.current.install, undefined);
      assert.equal(s.current.job, undefined);
      await live.progress(snapshot(unrelated, selectedJob));
      assert.equal(s.current.job.step, "waiting");
      assert.equal(s.calls.at(-1), write);
      await live.progress(snapshot(unrelated, completed));
    }
    const copy = { ...active, branch: "stable", source: offer.source, commit: offer.commit };
    await s.calls.at(-1).answer({ ...available, apps: [copy] });
    await s.calls.at(-1).answer({ ...copy, access: empty });
    assert.equal(s.current.job.job, "ours");
    assert.equal(s.current.request.isPending, false);
    await live.progress(snapshot(completed));
    assert.equal(s.current.install, undefined);
    assert.equal(s.current.store.page.installed.commit, "new");
    assert.equal(s.current.store.page.isLookDeferred, true);
    assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "Look", "Install", "List", "Access"]);
    await s.unmount();
  }
});

test("a Changed reply or early Changed job looks anew by itself and waits for a deliberate press", async t => {
  for (const early of [false, true]) {
    const s = await installing(t);
    const press = s.current.install;
    await act(press);
    const write = s.calls.at(-1);
    if (early) {
      await s.calls[1].progress(snapshot({ ...selectedJob, step: "failed", error: "Changed" }));
      await write.answer({ job: selectedJob.job });
    } else {
      await write.finish({ kind: "failed", error: "com.rougeos.Apps.Changed", parameters: {} });
    }
    await s.calls.at(-1).answer(available);
    if (early) assert.equal(s.current.job.error, "Changed");
    // Looked up anew without a press (T3094), and nothing is installed by that.
    assert.equal(s.calls.at(-1).method, "Look");
    assert.equal(s.current.install, undefined);
    await act(press);
    assert.equal(s.calls.filter(c => c.method === "Install").length, 1);
    await s.select({ id, offer: { source: offer.source } });
    await act(() => s.current.store.reload());
    await s.calls.at(-1).answer(available);
    await s.calls.at(-1).answer({ ...offered, commit: "next" });
    await act(() => { press(); s.current.install(); });
    assert.deepEqual(s.calls.filter(c => c.method === "Install").map(c => c.parameters.commit), ["new", "next"]);
    await s.unmount();
  }
});

test("a refusal stays visible without a reload or automatic resubmission", async t => {
  const s = await installing(t);
  const press = s.current.install;
  await act(press);
  const refusal = { kind: "failed", error: "com.rougeos.Apps.NotAllowed", parameters: {} };
  await s.calls.at(-1).finish(refusal);
  assert.deepEqual(s.current.request.reply, refusal);
  assert.equal(s.current.request.isPending, false);
  await act(press);
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "Look", "Install"]);
  await act(s.current.install);
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "Look", "Install", "Install"]);
});

test("a lost reply needs a fresh Watch even with identical heartbeats, then a local List", async t => {
  const s = await installing(t);
  const press = s.current.install;
  await act(press);
  await s.calls.at(-1).finish({ kind: "unknown", reason: "timeout" });
  const one = s.calls.at(-1);
  assert.equal(one.method, "Watch");
  assert.equal(s.current.request.reply.kind, "unknown");
  assert.equal(s.current.install, undefined);
  await s.calls[1].progress(snapshot());
  await s.calls[1].progress({ jobs: [], updates: "off" });
  assert.equal(s.calls.at(-1), one);
  assert.equal(one.signal.aborted, false);
  await one.answer(snapshot());
  await s.calls.at(-1).answer(available);
  assert.equal(s.current.install, undefined);
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "Look", "Install", "Watch", "List"]);
  await act(() => s.current.store.reload());
  await s.calls.at(-1).answer(available);
  await s.calls.at(-1).answer(offered);
  await act(() => { press(); s.current.install(); });
  assert.equal(s.calls.filter(c => c.method === "Install").length, 2);
});

test("a one-time Watch after a lost reply cannot overrule a live job or survive close", async t => {
  const s = await installing(t);
  await act(s.current.install);
  await s.calls.at(-1).finish({ kind: "unknown", reason: "closed" });
  const one = s.calls.at(-1);
  await s.calls[1].progress(snapshot(selectedJob));
  await one.answer(snapshot());
  assert.ok(one.signal.aborted);
  assert.equal(s.current.job, undefined);
  assert.equal(s.current.cancel, undefined);
  assert.equal(s.current.request.isPending, true);
  assert.equal(s.current.install, undefined);
  assert.equal(s.calls.at(-1), one);
  await s.calls[1].progress(snapshot(completed));
  const retry = s.calls.at(-1);
  await s.unmount();
  assert.ok(retry.signal.aborted);
  await retry.answer(snapshot());
  assert.equal(s.calls.at(-1), retry);
});

test("an accepted job that expired during disconnect needs a fresh local reading", async t => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const s = await installing(t);
  await act(s.current.install);
  await s.calls.at(-1).answer({ job: "ours" });
  await s.calls[1].progress(snapshot(selectedJob));
  await s.calls[1].finish({ kind: "unknown", reason: "closed" });
  await act(() => t.mock.timers.tick(601_000));
  const reconnect = s.calls.at(-1);
  await reconnect.progress(snapshot());
  assert.equal(s.current.request.isPending, true);
  assert.equal(s.current.job, undefined);
  await s.calls.at(-1).answer(snapshot());
  await s.calls.at(-1).answer(available);
  assert.equal(s.current.request.isPending, false);
  assert.equal(s.current.job, undefined);
  assert.equal(s.current.install, undefined);
  assert.equal(s.current.store.page.isLookDeferred, true);
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "Look", "Install", "Watch", "Watch", "List"]);
});

test("an unavailable one-time Watch stays uncertain until a deliberate reload", async t => {
  const s = await installing(t);
  await act(s.current.install);
  await s.calls.at(-1).finish({ kind: "unknown", reason: "closed" });
  await s.calls.at(-1).finish({ kind: "notSent", reason: "noService" });
  await s.calls[1].progress(snapshot({ ...completed, id: "other" }));
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "Look", "Install", "Watch"]);
  assert.equal(s.current.request.isPending, true);
  assert.equal(s.current.install, undefined);
  await act(() => s.current.store.reload());
  await s.calls.at(-1).answer(available);
  const retry = s.calls.findLast(c => c.method === "Watch");
  const look = s.calls.findLast(c => c.method === "Look");
  await look.answer(offered);
  assert.equal(s.current.install, undefined);
  await retry.answer(snapshot());
  await s.calls.at(-1).answer(available);
  assert.equal(s.current.request.isPending, false);
  assert.equal(s.current.store.page.isLookDeferred, true);
  assert.equal(s.calls.filter(c => c.method === "Install").length, 1);
});

test("a long download neither holds another app nor changes its page when it finishes", async t => {
  const s = await installing(t);
  await act(s.current.install);
  await s.calls.at(-1).answer({ job: "ours" });
  const live = s.calls[1];
  await live.progress(snapshot({ ...selectedJob, step: "downloading", percent: 1 }));
  const other = "org.example.Second";
  await s.select({ id: other, offer });
  await s.calls.at(-1).answer({ ...offered, id: other });
  assert.equal(s.current.request, undefined);
  await act(s.current.install);
  const write = s.calls.at(-1);
  assert.deepEqual(write.parameters, { id: other, ...offer });
  await live.progress(snapshot(completed));
  assert.equal(s.calls.at(-1), write);
  assert.equal(s.current.request.build.id, other);
  assert.equal(s.current.store.page.offered.value.id, other);
  await write.answer({ job: "second" });
  await s.select(page);
  assert.equal(s.current.install, undefined);
  assert.equal(s.calls.at(-1).method, "List");
  await s.calls.at(-1).answer(available);
  assert.equal(s.current.job.job, "ours");
  assert.equal(s.current.request.isPending, false);
  assert.equal(s.current.store.page.isLookDeferred, true);
  assert.equal(s.calls.filter(c => c.method === "Install").length, 2);
});

test("a delayed recovery read retires with its page, even at the same app from a second source", async t => {
  const s = await installing(t);
  await act(s.current.install);
  await s.calls.at(-1).finish({ kind: "unknown", reason: "closed" });
  const previous = s.calls.at(-1);
  await s.select({ id, offer: { source: "second" } });
  assert.ok(previous.signal.aborted);
  const next = s.calls.at(-1);
  assert.equal(next.method, "Watch");
  await previous.answer(snapshot());
  assert.equal(s.calls.at(-1), next);
  await next.answer(snapshot(selectedJob));
  assert.equal(s.current.request.isPending, true);
  assert.equal(s.current.install, undefined);
  assert.equal(s.calls.at(-1), next);
});

test("two views share a single Cancel for the acknowledged Install, only before installing", async t => {
  for (const step of ["waiting", "preparing", "downloading"]) {
    const s = await installing(t, 2);
    const [first, second] = s.readers;
    await act(s.current.install);
    const write = s.calls.at(-1);
    const watch = s.calls[1];
    const other = { ...selectedJob, job: "another" };
    await watch.progress(snapshot(other, { ...selectedJob, step, percent: 31 }));
    assert.equal(first.at(-1).cancel, undefined);
    await write.answer({ job: "ours" });
    assert.equal(second.at(-1).snapshot.value.jobs.length, 2);
    await act(() => { first.at(-1).cancel(); second.at(-1).cancel(); });
    assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "Look", "Install", "Cancel"]);
    const stop = s.calls.at(-1);
    assert.deepEqual(stop.parameters, { job: "ours" });
    assert.equal(s.current.request.cancelReply.kind, "sending");
    assert.equal(s.current.cancel, undefined);
    await stop.answer({});
    assert.equal(s.current.request.cancelReply.kind, "done");
    assert.equal(s.current.job.step, step);
    assert.equal(s.current.request.isPending, true);
    await watch.progress(snapshot(other, { ...selectedJob, step: "cancelled" }));
    assert.equal(s.calls.at(-1).method, "List");
    await s.calls.at(-1).answer(available);
    assert.equal(s.current.job.step, "cancelled");
    assert.equal(s.current.request.isPending, false);
    assert.equal(s.current.request.cancelReply.kind, "done");
    assert.equal(s.current.cancel, undefined);
    assert.equal(s.current.install, undefined);
    await s.unmount();
  }
});

test("Cancel never borrows another job, even one from the same app, source or person", async t => {
  const s = await installing(t);
  await act(s.current.install);
  await s.calls.at(-1).answer({ job: "ours" });
  const watch = s.calls[1];
  // Include inconsistent or newer fields on the acknowledged ID.
  for (const change of [
    { job: "someone-else" }, { kind: "update" }, { kind: "update_all" }, { by: "itself" },
    { source: "second" }, { source: undefined }, { id: "org.example.Other" },
    { id: undefined, id_missing: "many" }, { step: "future" }, { step: "installing" },
  ]) {
    await watch.progress(snapshot({ ...selectedJob, ...change }));
    assert.equal(s.current.cancel, undefined);
  }
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "Look", "Install"]);
});

test("Cancel retires on a page change, a new build or source, a reload and a live change before render", async t => {
  const s = await installing(t);
  await act(s.current.install);
  await s.calls.at(-1).answer({ job: "ours" });
  const watch = s.calls[1];
  await watch.progress(snapshot(selectedJob));
  const old = s.current.cancel;
  for (const visit of [undefined, { id, offer: { source: "second" } }, { id, offer: { ...offer, commit: "later" } }]) {
    await s.select(visit);
    assert.equal(s.current.cancel, undefined);
  }
  await s.select(page);
  await s.calls.at(-1).answer(offered);
  await act(old);
  const again = s.current.cancel;
  await act(() => { s.current.store.reload(); again(); });
  await s.calls.at(-1).answer(available);
  await s.calls.at(-1).answer(offered);
  const before = s.current.cancel;
  await act(() => {
    watch.deliver(snapshot({ ...selectedJob, step: "installing" }));
    before();
  });
  assert.equal(s.current.cancel, undefined);
  assert.equal(s.current.job.step, "installing");
  assert.ok(!s.calls.some(c => c.method === "Cancel"));
});

test("TooLate and an unknown Cancel reply leave Watch authoritative, even across reconnect", async t => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const lost = { kind: "unknown", reason: "closed" };
  for (const reply of [{ kind: "failed", error: "com.rougeos.Apps.TooLate", parameters: {} }, lost]) {
    const s = await installing(t);
    await act(s.current.install);
    await s.calls.at(-1).answer({ job: "ours" });
    const watch = s.calls[1];
    await watch.progress(snapshot(selectedJob));
    const old = s.current.cancel;
    await act(old);
    const stop = s.calls.at(-1);
    await watch.progress(snapshot({ ...selectedJob, step: "installing" }));
    await stop.finish(reply);
    assert.deepEqual(s.current.request.cancelReply, reply);
    assert.equal(s.current.job.step, "installing");
    await watch.finish(lost);
    assert.equal(s.current.job, undefined);
    await act(() => t.mock.timers.tick(1_000));
    const live = s.calls.at(-1);
    await live.progress(snapshot(selectedJob));
    await act(old);
    assert.equal(s.current.cancel, undefined);
    await live.progress(snapshot(completed));
    await s.calls.at(-1).answer(available);
    assert.equal(s.current.job.step, "done");
    assert.deepEqual(s.current.request.cancelReply, reply);
    assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "Look", "Install", "Cancel", "Watch", "List"]);
    await s.unmount();
  }
});

test("leaving the app page during Cancel keeps the eventual answer separate from the finished job", async t => {
  const s = await installing(t);
  await act(s.current.install);
  await s.calls.at(-1).answer({ job: "ours" });
  const watch = s.calls[1];
  await watch.progress(snapshot(selectedJob));
  const stale = s.current.cancel;
  await act(stale);
  const stop = s.calls.at(-1);
  await s.select(undefined);
  await watch.progress(snapshot({ ...selectedJob, step: "cancelled" }));
  await act(stale);
  assert.equal(s.calls.at(-1), stop);
  await s.select(page);
  await s.calls.at(-1).answer(available);
  assert.equal(s.current.job.step, "cancelled");
  assert.equal(s.current.request.cancelReply.kind, "sending");
  await stop.finish({ kind: "unknown", reason: "closed" });
  assert.equal(s.current.request.cancelReply.kind, "unknown");
  assert.equal(s.current.request.isPending, false);
  assert.equal(s.current.job.step, "cancelled");
  assert.equal(s.current.cancel, undefined);
  assert.deepEqual(s.calls.filter(c => c.method === "Install" || c.method === "Cancel").map(c => c.method),
    ["Install", "Cancel"]);
});

test("a late Cancel answer cannot mark a new Install of the same build or reactivate an expired job", async t => {
  const s = await installing(t);
  await act(s.current.install);
  await s.calls.at(-1).answer({ job: "ours" });
  const live = s.calls[1];
  await live.progress(snapshot(selectedJob));
  const old = s.current.cancel;
  await act(old);
  const stop = s.calls.at(-1);
  await live.progress(snapshot());
  assert.equal(s.current.cancel, undefined);
  assert.equal(s.calls.at(-1).method, "Watch");
  await s.calls.at(-1).answer(snapshot());
  await s.calls.at(-1).answer(available);
  assert.equal(s.current.job, undefined);
  assert.equal(s.current.request.isPending, false);
  await act(() => s.current.store.reload());
  await s.calls.at(-1).answer(available);
  await s.calls.at(-1).answer(offered);
  await act(s.current.install);
  await s.calls.at(-1).answer({ job: "next" });
  await live.progress(snapshot({ ...selectedJob, job: "next" }));
  await stop.answer({});
  assert.equal(s.current.request.cancelReply, undefined);
  await act(() => { old(); s.current.cancel(); });
  assert.deepEqual(s.calls.filter(c => c.method === "Cancel").map(c => c.parameters), [{ job: "ours" }, { job: "next" }]);
  const final = s.calls.at(-1);
  await s.unmount();
  assert.ok(final.signal.aborted);
  await final.answer({});
  assert.equal(s.calls.at(-1), final);
});

test("only a confirmed unsent Cancel allows a fresh press on the still eligible job", async t => {
  const s = await installing(t);
  await act(s.current.install);
  await s.calls.at(-1).answer({ job: "ours" });
  const live = s.calls[1];
  await live.progress(snapshot(selectedJob));
  const stale = s.current.cancel;
  await act(stale);
  const first = s.calls.at(-1);
  await first.finish({ kind: "notSent", reason: "busy" });
  assert.equal(s.current.request.cancelReply.kind, "notSent");
  assert.equal(typeof s.current.cancel, "function");
  await act(stale);
  assert.equal(s.calls.at(-1), first);
  const retry = s.current.cancel;
  await act(() => { retry(); retry(); });
  await s.calls.at(-1).finish({ kind: "unknown", reason: "timeout" });
  await live.progress(snapshot({ ...selectedJob, step: "preparing" }));
  assert.equal(s.current.cancel, undefined);
  await act(retry);
  assert.deepEqual(s.calls.filter(c => c.method === "Cancel").map(c => c.parameters), [{ job: "ours" }, { job: "ours" }]);
});

const beta = { branch: "beta", source: "second", installation: "beta-id" };
const account = {
  ...active, ...installed, source: "store", installation: "stable-id", others: [beta],
  open: [{ commit: "old", count: 2 }], restart: false,
};
const removal = { ...selectedJob, job: "removal", kind: "remove" };

async function installedPage(t, row, selection = { id }) {
  const s = await session(t, useStoreActions);
  await s.select(selection);
  await s.calls[0].answer(row);
  assert.equal(s.current.remove, undefined);
  assert.equal(s.current.update, undefined);
  await s.calls[1].progress(openWatch(row.open_mark));
  return s;
}

test("Remove sends only the app and the complete account set, even with unknown system coverage", async t => {
  const s = await installedPage(t, {
    apps: [{ ...account, in_image: false }], sources: [{ ...source, state: "off" }],
    open_mark: "one", image_apps: "not-known",
  }, page);
  const copy = s.current.store.page.installed;
  assert.equal(copy.isInImage, undefined);
  assert.equal(copy.isRunning, true);
  assert.equal(copy.openBuilds.value[0].count, 2);
  assert.equal(s.current.install, undefined);
  const press = s.current.remove;
  await act(() => { press(); press(); });
  const write = s.calls.at(-1);
  assert.deepEqual(write.parameters, { id, installations: ["stable-id", "beta-id"] });
  assert.equal(s.current.request.kind, "remove");
  assert.deepEqual(s.current.request.build, { id, source: "store", commit: "old" });
  await write.answer({ job: removal.job });
  await s.calls[1].progress(snapshot(removal));
  assert.equal(s.current.cancel, undefined);
  assert.equal(s.current.remove, undefined);
  await s.calls[1].progress(snapshot({ ...removal, step: "done", changed: true, restart: false }));
  await s.calls.at(-1).answer({ ...available, apps: [], image_apps: "not-known" });
  assert.equal(s.current.store.page.installed, undefined);
  assert.equal(s.current.install, undefined);
  // The person removed it here: the source is asked again (T3051).
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "Access", "Remove", "List", "Look"]);
});

test("an image copy, repeated app or uncertain branch set cannot be removed", async t => {
  const s = await installedPage(t, { ...available, apps: [{ ...account, place: "image" }] });
  assert.equal(s.current.remove, undefined);
  for (const apps of [
    [account, { ...account, installation: "extra" }],
    [{ ...account, installation: "" }], [{ ...account, others: undefined }],
    [{ ...account, others: [{ ...beta, installation: "stable-id" }] }],
    [{ ...account, others: [{ ...beta, installation: undefined, installation_missing: "not-recorded" }] }],
  ]) {
    await act(() => s.current.store.reload());
    await s.calls.at(-1).answer({ ...available, apps });
    assert.equal(s.current.remove, undefined);
  }
  assert.ok(!s.calls.some(c => c.method === "Remove"));
});

test("Remove retires on source or visit changes, a contrary report, new List and new live work", async t => {
  const s = await installedPage(t, { ...available, apps: [account] });
  const old = s.current.remove;
  await s.select({ id, offer: { source: "second" } });
  assert.equal(s.current.remove, undefined);
  await s.select(page);
  await s.calls.at(-1).answer(offered);
  assert.equal(s.current.remove, undefined);
  await s.select({ id });
  await act(old);
  const again = s.current.remove;
  await act(() => { s.current.store.reload(); again(); });
  await s.calls.at(-1).answer({ ...available, apps: [{ ...account, source: "second", others: [] }] });
  await act(again);
  const next = s.current.remove;
  await act(() => {
    s.calls[1].deliver(snapshot(selectedJob));
    next();
  });
  assert.equal(s.current.remove, undefined);
  await s.calls[1].progress(snapshot());
  await act(s.current.remove);
  assert.deepEqual(s.calls.filter(c => c.method === "Remove").map(c => c.parameters),
    [{ id, installations: ["stable-id"] }]);
  assert.equal(s.current.request.build.source, "second");
});

test("a later Access answer can contradict the account copy without another network lookup", async t => {
  for (const missing of [false, true]) {
    const s = await installedPage(t, { ...available, apps: [account] });
    const old = s.current.remove;
    const access = s.calls.at(-1);
    if (missing) await access.finish({ kind: "failed", error: "com.rougeos.Apps.UnknownApp", parameters: {} });
    else await access.answer({ ...account, commit: "replacement", access: empty });
    await act(old);
    assert.equal(s.current.remove, undefined);
    assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "Access"]);
    await s.unmount();
  }
});

test("Changed at submission or in the job needs a new choice for a replaced beta branch", async t => {
  for (const early of [false, true]) {
    const s = await installedPage(t, { ...available, apps: [account] });
    const old = s.current.remove;
    await act(old);
    const write = s.calls.at(-1);
    if (early) {
      await s.calls[1].progress(snapshot({ ...removal, step: "failed", error: "Changed" }));
      await write.answer({ job: removal.job });
    } else {
      await write.finish({ kind: "failed", error: "com.rougeos.Apps.Changed", parameters: {} });
    }
    const replaced = { ...account, others: [{ ...beta, installation: "new-beta" }] };
    await s.calls.at(-1).answer({ ...available, apps: [replaced] });
    await act(old);
    assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "Access", "Remove", "List", "Access"]);
    await act(s.current.remove);
    assert.deepEqual(s.calls.filter(c => c.method === "Remove").map(c => c.parameters.installations),
      [["stable-id", "beta-id"], ["stable-id", "new-beta"]]);
    await s.unmount();
  }
});

test("a service refusal saying the account copy has gone retires the old List", async t => {
  for (const error of ["NotInstalled", "InImage"]) {
    const s = await installedPage(t, { ...available, apps: [account] });
    await act(s.current.remove);
    await s.calls.at(-1).finish({ kind: "failed", error: "com.rougeos.Apps." + error, parameters: {} });
    assert.equal(s.current.remove, undefined);
    assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "Access", "Remove", "List"]);
    await s.unmount();
  }
});

test("lost Remove needs fresh local readings and a new press even for the same installed set", async t => {
  const present = { ...available, apps: [account] };
  const s = await installedPage(t, present);
  const old = s.current.remove;
  await act(old);
  await s.calls.at(-1).finish({ kind: "unknown", reason: "closed" });
  assert.equal(s.current.remove, undefined);
  await s.calls.at(-1).answer(snapshot());
  await s.calls.at(-1).answer(present);
  assert.equal(s.current.request.reply.kind, "unknown");
  await act(old);
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "Access", "Remove", "Watch", "List", "Access"]);
  await act(s.current.remove);
  const retry = s.calls.at(-1);
  assert.equal(retry.method, "Remove");
  assert.deepEqual(retry.parameters, { id, installations: ["stable-id", "beta-id"] });
});

test("a source-less no-change Remove still reconciles the acknowledged job and restored system copy", async t => {
  const s = await installedPage(t, { ...available, apps: [account] }, page);
  await s.calls[2].answer({ ...listing, can: "AlreadyInstalled" });
  await act(s.current.remove);
  const write = s.calls.at(-1);
  const end = { ...removal, step: "done", source: undefined, changed: false, restart: false };
  await s.calls[1].progress(snapshot({ ...end, job: "other" }, end));
  await write.answer({ job: removal.job });
  const image = { ...account, source: "image", place: "image", installation: undefined,
    installation_missing: "not-recorded", others: [], commit: "shipped" };
  await s.calls.at(-1).answer({ ...available, apps: [image] });
  await s.calls.at(-1).answer({ ...image, access: empty });
  assert.equal(s.current.job.job, removal.job);
  assert.equal(s.current.job.hasChanged, false);
  assert.equal(s.current.job.source, undefined);
  assert.equal(s.current.store.page.installed.place, "image");
  assert.equal(s.current.store.page.access.value.commit, "shipped");
  assert.equal(s.current.remove, undefined);
  assert.equal(s.current.install, undefined);
  // The person removed it here: the source is asked again (T3051).
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "Look", "Access", "Remove", "List", "Look", "Access"]);
});

const updatable = { ...account, update: true, update_missing: undefined };
const currentList = { ...available, apps: [updatable] };
const updating = { ...selectedJob, kind: "update" };

async function twoDetails(t, selection, list) {
  const s = await session(t, useStoreActions);
  await s.details(selection, selection);
  await s.calls[1].progress(openWatch(list.open_mark));
  for (const read of s.calls.filter(c => c.method === "List")) await read.answer(list);
  for (const read of s.calls.filter(c => c.method === "Look")) await read.answer(offered);
  assert.notEqual(s.current.store.inventory, s.peer.store.inventory);
  return s;
}

test("T1340 separate windows share an app even across Update and Remove, but read back independently", async t => {
  for (const action of ["update", "remove"]) {
    const s = await twoDetails(t, { id }, currentList);
    const first = s.current[action];
    const { update, remove } = s.peer;
    await act(() => { first(); update(); remove(); });
    assert.deepEqual(s.calls.filter(c => ["Update", "Remove"].includes(c.method)).map(c => c.method),
      [action === "update" ? "Update" : "Remove"]);
    assert.equal(s.peer.remove, undefined);
    assert.equal(s.peer.update, undefined);
    await s.calls.at(-1).answer({ job: "ours" });
    await s.calls[1].progress(snapshot({ ...completed, kind: action }));
    assert.equal(s.calls.filter(c => c.method === "List").length, 4);
    for (const read of s.calls.slice(-2)) await read.answer(available);
    assert.equal(s.current.request.isPending, false);
    assert.equal(s.peer.request.isPending, false);
    assert.equal(s.calls.filter(c => c.method === "Watch").length, 1);
    await s.unmount();
  }
});

test("T1340 only the acknowledged Install can be cancelled once, even if its window closes", async t => {
  const s = await twoDetails(t, page, available);
  const first = s.current.install;
  const second = s.peer.install;
  await act(() => { first(); second(); });
  const write = s.calls.at(-1);
  assert.equal(s.calls.filter(c => c.method === "Install").length, 1);
  await s.calls[1].progress(snapshot(selectedJob));
  assert.equal(s.peer.cancel, undefined);
  await write.answer({ job: "ours" });
  const cancel = s.current.cancel;
  const other = s.peer.cancel;
  await act(() => { cancel(); other(); });
  const stop = s.calls.at(-1);
  assert.deepEqual(s.calls.filter(c => c.method === "Cancel").map(c => c.parameters), [{ job: "ours" }]);
  await s.details(undefined, page);
  assert.equal(stop.signal.aborted, false);
  await stop.answer({});
  assert.equal(s.peer.request.cancelReply.kind, "done");
  assert.equal(s.peer.request.isPending, true);
  assert.equal(s.peer.cancel, undefined);
  await s.calls[1].progress(snapshot({ ...selectedJob, step: "cancelled" }));
  await s.calls.at(-1).answer(available);
  assert.equal(s.peer.request.isPending, false);
  assert.equal(s.calls.filter(c => c.method === "List").length, 3);
});

test("T1340 another selection can start while a reply is pending, and the last reader releases both", async t => {
  const s = await twoDetails(t, page, available);
  const second = { id: "org.example.Second", offer };
  const old = s.peer.install;
  await act(s.current.install);
  const first = s.calls.at(-1);
  await s.details(page, second);
  await s.calls.at(-1).answer({ ...offered, id: second.id });
  await act(() => { old(); s.peer.install(); });
  const next = s.calls.at(-1);
  await s.details(undefined, page);
  const returning = s.calls.at(-1);
  assert.equal(returning.method, "Look");
  await returning.answer(offered);
  assert.equal(first.signal.aborted, false);
  assert.equal(s.peer.install, undefined);
  await s.calls[1].progress(snapshot(selectedJob));
  assert.equal(s.peer.job, undefined);
  assert.equal(s.peer.cancel, undefined);
  await first.answer({ job: "ours" });
  assert.equal(s.peer.job.job, "ours");
  assert.deepEqual(s.calls.filter(c => c.method === "Install").map(c => c.parameters.id), [id, second.id]);
  await s.unmount();
  assert.ok(next.signal.aborted);
  assert.ok(s.calls[1].signal.aborted);
  await next.answer({ job: "late" });
  assert.equal(s.calls.at(-1), returning);
});

test("T1340 the peer keeps one lost-reply check alive without claiming a matching job", async t => {
  const s = await twoDetails(t, page, available);
  await act(s.current.install);
  await s.calls.at(-1).finish({ kind: "unknown", reason: "closed" });
  const check = s.calls.at(-1);
  assert.equal(s.calls.filter(c => c.method === "Watch").length, 2);
  await s.details(undefined, page);
  assert.equal(check.signal.aborted, false);
  await check.answer(snapshot(selectedJob));
  await s.calls[1].progress(snapshot(selectedJob));
  assert.equal(s.peer.job, undefined);
  assert.equal(s.peer.cancel, undefined);
  await s.calls[1].progress(snapshot(completed));
  await s.calls.at(-1).answer(snapshot());
  await s.calls.at(-1).answer(available);
  assert.equal(s.peer.request.isPending, false);
  assert.equal(s.calls.filter(c => c.method === "Install").length, 1);
  assert.equal(s.calls.filter(c => c.method === "List").length, 3);
});

test("two readers and the action owner share setting changes without reopening Watch", async t => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const s = await session(t, useStoreActions, 2);
  await s.select({ id });
  await s.calls[0].answer(currentList);
  const watch = s.calls[1];
  const jobs = [{ ...completed, id: "other", changed: false }];
  await watch.progress({ jobs, updates: "on" });
  const [first, second] = s.readers;
  const on = first.at(-1);
  const before = s.current;
  await watch.progress({ jobs, updates: "off" });
  assert.notEqual(first.at(-1), on);
  assert.deepEqual(on.snapshot.value.updates, { kind: "value", value: "on" });
  const off = first.at(-1).snapshot;
  assert.equal(off, second.at(-1).snapshot);
  assert.deepEqual(off.value.updates, { kind: "value", value: "off" });
  assert.deepEqual(off.value.jobs, on.snapshot.value.jobs);
  await act(() => { before.update(); before.remove(); });
  const renders = s.readers.map(log => log.length);
  await watch.progress({ jobs, updates: "off" });
  assert.deepEqual(s.readers.map(log => log.length), renders);
  for (const [fields, reason] of [
    [{ updates_missing: "not-readable" }, "not-readable"], [{}, "not-known"], [{ updates: "future" }, "not-known"],
  ]) {
    await watch.progress({ jobs, ...fields });
    for (const log of s.readers) assert.deepEqual(log.at(-1).snapshot.value.updates, { kind: "missing", reason });
    assert.equal(typeof s.current.update, "function");
    assert.equal(typeof s.current.remove, "function");
  }
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "Access"]);
  const stale = s.current;
  await watch.finish({ kind: "unknown", reason: "closed" });
  for (const log of s.readers) assert.equal(log.at(-1).snapshot.kind, "unknown");
  assert.equal(s.current.update, undefined);
  assert.equal(s.current.remove, undefined);
  await act(() => t.mock.timers.tick(1_000));
  const next = s.calls.at(-1);
  await next.progress({ jobs, updates: "off" });
  await watch.progress({ jobs, updates: "on" });
  for (const log of s.readers) assert.deepEqual(log.at(-1).snapshot, off);
  // Matching jobs cannot rule out an installation that changed during the gap.
  assert.equal(s.current.update, undefined);
  assert.equal(s.current.remove, undefined);
  await s.calls.at(-1).answer(currentList);
  await act(() => { stale.update(); stale.remove(); });
  assert.equal(typeof s.current.update, "function");
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "Access", "Watch", "List", "Access"]);
});

test("a service missing before the first Watch answer can also hide a change", async t => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const s = await session(t, useStoreActions);
  await s.select({ id });
  await s.calls[0].answer(currentList);
  await s.calls[1].finish({ kind: "notSent", reason: "noService" });
  await act(() => t.mock.timers.tick(1_000));
  await s.calls.at(-1).progress(snapshot());
  assert.equal(s.current.remove, undefined);
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "Access", "Watch", "List"]);
});

test("a dropped initial Watch checks the old offer once, with or without the completed job", async t => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  for (const rows of [[], [completed]]) {
    const s = await session(t, useStoreActions);
    await s.select(page);
    await s.calls[0].answer(available);
    await s.calls[2].answer(offered);
    await s.calls[1].finish({ kind: "unknown", reason: "closed" });
    await act(() => t.mock.timers.tick(1_000));
    const retry = s.calls.at(-1);
    await retry.progress(snapshot(...rows));
    assert.equal(s.current.install, undefined);
    await s.calls.at(-1).answer(currentList);
    await retry.progress(snapshot(...rows));
    await retry.progress({ jobs: rows, updates: "off" });
    assert.equal(s.current.store.page.installed.commit, account.commit);
    assert.equal(s.current.store.page.isLookDeferred, true);
    assert.equal(s.current.cancel, undefined);
    assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "Look", "Watch", "List", "Access"]);
    await s.unmount();
  }
});

test("an initial Watch can be Busy until the installation has left the job list", async t => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const s = await session(t, useStoreActions);
  await s.select(page);
  await s.calls[0].answer(available);
  await s.calls[2].answer(offered);
  let watch = s.calls[1];
  for (let elapsed = 0; elapsed <= 600_000; elapsed += 30_000) {
    await watch.finish({ kind: "failed", error: "com.rougeos.Apps.Busy", parameters: {} });
    assert.equal(s.current.install, undefined);
    await act(() => t.mock.timers.tick(30_000));
    assert.notEqual(s.calls.at(-1), watch);
    watch = s.calls.at(-1);
  }
  await watch.progress(snapshot());
  assert.equal(s.current.install, undefined);
  await s.calls.at(-1).answer(currentList);
  assert.equal(s.current.store.page.installed.commit, account.commit);
  assert.deepEqual(s.calls.map(c => c.method).filter(m => m !== "Watch"), ["List", "Look", "List", "Access"]);
});

test("an initial Watch gap also refreshes the inventory without a selected page", async t => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const s = await session(t, useStoreActions);
  await s.calls[0].answer(available);
  await s.calls[1].finish({ kind: "unknown", reason: "timeout" });
  await act(() => t.mock.timers.tick(1_000));
  await s.calls[2].progress(snapshot());
  assert.equal(s.current.store.isStale, true);
  await s.calls.at(-1).answer(currentList);
  assert.equal(s.current.store.inventory.apps[0].commit, account.commit);
  await s.select({ id });
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "Watch", "List", "Access"]);
});

for (const [error, copy] of [
  ["AlreadyInstalled", { ...account, in_image: false }],
  ["OtherSource", { ...account, source: "second", in_image: false }],
  ["InImage", { ...account, place: "image", source: "system" }],
]) {
  test(`${error} after a healthy initial Watch retires Install and checks the local copy`, async t => {
    const s = await installing(t);
    const press = s.current.install;
    await act(press);
    const refusal = { kind: "failed", error: "com.rougeos.Apps." + error, parameters: {} };
    await s.calls.at(-1).finish(refusal);
    assert.equal(s.current.install, undefined);
    await act(press);
    await s.calls.at(-1).answer({ ...available, apps: [copy] });
    await act(press);
    assert.deepEqual(s.current.request.reply, refusal);
    assert.equal(s.current.store.page.installed.source, copy.source);
    assert.equal(s.current.store.page.installed.place, copy.place);
    assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "Look", "Install", "List", "Access"]);
  });
}

const automatic = { ...updating, job: "automatic", by: "itself" };
const updated = { ...automatic, step: "done", changed: true, restart: true };
const nextBuild = { ...updatable, commit: "next", restart: true, update: false };

const openList = (mark, row = nextBuild) => ({
  ...available, apps: row ? [row] : [], open_mark: mark,
});
const openWatch = (mark, ...jobs) => ({ ...snapshot(...jobs), open_mark: mark });
const closedBuild = { ...nextBuild, open: [], running: false, restart: false };

test("T1652 a page follows exits, relaunches and removal on the shared Watch", async t => {
  const s = await installedPage(t, openList("old"), page);
  const watch = s.calls[1];
  await watch.progress(openWatch("old"));
  await watch.progress({ ...openWatch("old"), updates: "off" });
  const before = s.calls.length;
  for (const [mark, row] of [
    ["none", closedBuild],
    ["new", { ...closedBuild, running: true, open: [{ commit: "next", count: 1 }] }],
    ["other", { ...nextBuild, open: [{ commit: "old", count: 1 }] }],
    ["removed", null],
  ]) {
    const n = s.calls.length;
    await watch.progress(openWatch(mark));
    assert.deepEqual(s.calls.slice(n).map(c => c.method), ["List"]);
    await s.calls.at(-1).answer(openList(mark, row));
    const detail = s.current.store.page;
    assert.deepEqual(detail.selection, page);
    assert.equal(detail.source.name, offer.source);
    assert.equal(detail.installed?.needsRestart.value, row?.restart);
    assert.equal(s.current.needsRestart, row?.restart);
    assert.equal(detail.installed?.openBuilds.value[0]?.commit.value, row?.open[0]?.commit);
    assert.equal(detail.installed?.isRunning, row?.running);
    assert.equal(s.current.store.isStale, false);
  }
  assert.deepEqual(s.calls.slice(before).map(c => c.method),
    ["List", "Access", "List", "Access", "List", "Access", "List"]);
  assert.equal(s.calls.filter(c => c.method === "Watch").length, 1);
});

test("T1652 a late List checks the latest mark, including A to brief B and back to A", async t => {
  const s = await session(t, useStoreActions);
  const [initial, watch] = s.calls;
  await s.select(page);
  await watch.progress(openWatch("A"));
  await initial.answer(openList("B"));
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "List"]);
  await s.calls.at(-1).answer(openList("A", closedBuild));
  const n = s.calls.length;
  await act(s.current.store.rereadLocal);
  await s.calls.at(-1).answer(openList("B"));
  // The service never sampled this launch. Watch stays on A.
  assert.deepEqual(s.calls.slice(n).map(c => c.method), ["List", "List"]);
  const late = s.calls.at(-1);
  await watch.progress(openWatch("C"));
  await watch.progress(openWatch("D"));
  await late.answer(openList("C"));
  assert.deepEqual(s.calls.slice(n).map(c => c.method), ["List", "List", "List"]);
  const latest = s.calls.at(-1);
  await act(s.current.store.rereadLocal);
  assert.ok(latest.signal.aborted);
  await s.calls.at(-1).answer(openList("D", closedBuild));
  await latest.answer(openList("B"));
  assert.equal(s.current.store.page.installed.needsRestart.value, false);
  assert.deepEqual(s.calls.slice(n).map(c => c.method), ["List", "List", "List", "List", "Access"]);
});

test("T1652 missing observations and repeated disagreements do not poll", async t => {
  const unknown = { ...closedBuild, restart: undefined, restart_missing: "not-known" };
  const missing = { ...openList(undefined, unknown), open_mark_missing: "not-known" };
  const s = await installedPage(t, missing);
  const watch = s.calls[1];
  const n = s.calls.length;
  await watch.progress({ ...openWatch(undefined), open_mark_missing: "not-known" });
  assert.equal(s.calls.length, n);
  assert.equal(s.current.store.page.installed.needsRestart.kind, "missing");
  await watch.progress(openWatch("one"));
  assert.equal(s.calls.at(-1).method, "List");
  await s.calls.at(-1).answer(missing);
  await watch.progress({ ...openWatch("one"), updates: "off" });
  assert.equal(s.current.store.page.installed.needsRestart.kind, "missing");
  await watch.progress(openWatch("two"));
  await s.calls.at(-1).answer(openList("three"));
  assert.equal(s.calls.at(-1).method, "List");
  await s.calls.at(-1).answer(openList("three"));
  await watch.progress({ ...openWatch("two"), updates: "off" });
  assert.deepEqual(s.calls.slice(n).map(c => c.method), ["List", "Access", "List", "List", "Access"]);
  assert.equal(s.current.needsRestart, undefined);
  await watch.progress(openWatch("three"));
  assert.equal(s.current.needsRestart, true);
  await watch.progress(openWatch(undefined));
  assert.equal(s.current.needsRestart, undefined);
  assert.equal(s.current.store.page.installed.needsRestart.value, true);
  assert.equal(s.calls.length, n + 5);
  await watch.progress(openWatch("four"));
  await s.calls.at(-1).answer(openList("four", unknown));
  assert.equal(s.current.needsRestart, undefined);
  assert.deepEqual(s.calls.slice(n + 5).map(c => c.method), ["List", "Access"]);
});

test("T1652 a failed local read keeps old data stale until a new observation or reconnect", async t => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const s = await installedPage(t, openList("old"), page);
  const watch = s.calls[1];
  const n = s.calls.length;
  const old = s.current.store.inventory;
  await watch.progress(openWatch("A"));
  const failure = { kind: "unknown", reason: "closed" };
  await s.calls.at(-1).finish(failure);
  await watch.progress({ ...openWatch("A"), updates: "off" });
  assert.equal(s.current.store.inventory, old);
  assert.equal(s.current.needsRestart, undefined);
  assert.equal(s.current.store.isStale, true);
  assert.equal(s.current.store.page, undefined);
  assert.equal(s.calls.length, n + 1);
  await watch.progress(openWatch("old"));
  assert.equal(s.calls.length, n + 2);
  await s.calls.at(-1).finish(failure);
  await watch.finish(failure);
  await act(() => t.mock.timers.tick(1_000));
  await s.calls.at(-1).progress(openWatch("old"));
  await s.calls.at(-1).answer(openList("old"));
  assert.equal(s.current.store.isStale, false);
  assert.deepEqual(s.calls.slice(n).map(c => c.method), ["List", "List", "Watch", "List", "Access"]);
});

test("T1652 job completion and open builds share a local check without rewriting job history", async t => {
  const s = await installedPage(t, openList("old", updatable));
  const watch = s.calls[1];
  await watch.progress(openWatch("old"));
  await act(s.current.update);
  await s.calls.at(-1).answer({ job: updating.job });
  await watch.progress(openWatch("old", updating));
  const n = s.calls.length;
  const end = { ...updating, step: "done", changed: true, restart: true };
  await watch.progress(openWatch("staged", end));
  await s.calls.at(-1).answer(openList("staged"));
  await watch.progress(openWatch("closed", end));
  assert.equal(s.current.job?.job, end.job);
  assert.equal(s.current.needsRestart, undefined);
  await s.calls.at(-1).answer(openList("closed", closedBuild));
  assert.equal(s.current.job.needsRestart, true);
  assert.equal(s.current.needsRestart, false);
  assert.equal(s.current.store.page.installed.needsRestart.value, false);
  const second = { ...updated, job: "another" };
  await watch.progress(openWatch("second", end, second));
  await s.calls.at(-1).answer(openList("second", { ...nextBuild, commit: "third" }));
  assert.equal(s.current.store.page.installed.commit, "third");
  assert.equal(s.current.needsRestart, true);
  assert.equal(s.current.store.page.installed.needsRestart.value, true);
  assert.deepEqual(s.calls.slice(n).map(c => c.method), ["List", "Access", "List", "Access", "List", "Access"]);
});

test("T1652 a local failure waits for the next mark, including first contact and a failed reconnect", async t => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const s = await session(t, useStoreActions);
  const [first, watch] = s.calls;
  await s.select(page);
  await watch.progress(openWatch("A"));
  const failure = { kind: "unknown", reason: "closed" };
  await first.finish(failure);
  await watch.progress({ ...openWatch("A"), updates: "off" });
  assert.equal(s.calls.length, 2);
  await watch.progress(openWatch("B"));
  assert.equal(s.calls.at(-1).method, "List");
  await s.calls.at(-1).answer(openList("B"));
  await watch.finish(failure);
  await act(() => t.mock.timers.tick(1_000));
  const renewed = s.calls.at(-1);
  await renewed.progress(openWatch("C"));
  await s.calls.at(-1).finish(failure);
  await renewed.progress({ ...openWatch("C"), updates: "off" });
  assert.equal(s.current.store.isStale, true);
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "List", "Access", "Watch", "List"]);
});

test("T1652 a missing mark waits through older replies and a fresh Watch recovers it locally", async t => {
  const s = await installedPage(t, openList(undefined), page);
  const watch = s.calls[1];
  const offerRead = s.calls[2];
  await offerRead.answer({ ...listing, can: "AlreadyInstalled" });
  await watch.progress({ ...openWatch(undefined), updates: "off" });
  assert.equal(s.current.store.page.installed.needsRestart.value, true);
  assert.equal(s.current.needsRestart, undefined);
  assert.equal(s.calls.length, 4);
  await watch.progress(openWatch("A"));
  const refresh = s.calls.at(-1);
  assert.equal(refresh.method, "List");
  await refresh.answer(openList("A"));
  assert.deepEqual(s.current.store.page.selection, page);
  assert.equal(s.current.store.page.source.name, offer.source);
  assert.equal(s.current.store.page.offered.value.can, "AlreadyInstalled");
  assert.equal(s.current.store.page.isLookDeferred, false);
  assert.equal(s.current.needsRestart, true);
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "Look", "Access", "List", "Access"]);
});

test("T1652 two detail readers share Watch and retire only the departing page's pending List", async t => {
  const s = await twoDetails(t, { id }, openList("old"));
  const watch = s.calls[1];
  await watch.progress(openWatch("old"));
  assert.equal(s.current.needsRestart, true);
  assert.equal(s.peer.needsRestart, true);
  const n = s.calls.length;
  await watch.progress(openWatch("new"));
  const [first, second] = s.calls.slice(n);
  assert.equal(s.current.needsRestart, undefined);
  assert.equal(s.peer.needsRestart, undefined);
  await s.details(undefined, { id });
  assert.ok(first.signal.aborted);
  assert.equal(second.signal.aborted, false);
  await second.answer(openList("new", closedBuild));
  await first.answer(openList("old"));
  assert.equal(s.peer.needsRestart, false);
  await watch.finish({ kind: "unknown", reason: "closed" });
  assert.equal(s.peer.needsRestart, undefined);
  assert.deepEqual(s.calls.slice(n).map(c => c.method), ["List", "List", "Access"]);
  assert.equal(s.calls.filter(c => c.method === "Watch").length, 1);
});

test("an automatic update retires the old permissions and reads the running builds locally", async t => {
  const s = await installedPage(t, currentList, page);
  await s.calls[2].answer({ ...listing, can: "AlreadyInstalled" });
  await s.calls[3].answer({ ...account, access: { gets: given(network), refused: [] } });
  assert.equal(s.current.store.page.access.value.hasRequests, true);
  const old = s.current;
  const watch = s.calls[1];
  await watch.progress(snapshot(automatic));
  assert.equal(s.current.remove, undefined);
  await watch.progress(snapshot(updated));
  await act(() => { old.update(); old.remove(); });
  assert.equal(s.current.store.page, undefined);
  assert.equal(s.current.update, undefined);
  await s.calls.at(-1).answer({ ...available, apps: [nextBuild] });
  await s.calls.at(-1).answer({ ...nextBuild, access: empty });
  const { installed, access } = s.current.store.page;
  assert.equal(installed.openBuilds.value[0].commit.value, account.commit);
  assert.equal(installed.needsRestart.value, true);
  assert.equal(access.value.commit, nextBuild.commit);
  assert.equal(access.value.hasRequests, false);
  assert.equal(s.current.update, undefined);
  assert.equal(typeof s.current.remove, "function");
  await watch.progress(snapshot(updated));
  await watch.progress({ jobs: [updated], updates: "off" });
  await watch.progress(snapshot());
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "Look", "Access", "List", "Access"]);
});

test("another window removes the app while List is pending, including a return to its page", async t => {
  const s = await installedPage(t, { ...available, apps: [{ ...updatable, in_image: false }] });
  const old = s.current;
  const watch = s.calls[1];
  await watch.progress(snapshot(updated));
  const pending = s.calls.at(-1);
  assert.equal(pending.method, "List");
  await s.select({ id: "other" });
  await s.select({ id });
  const removed = { ...removal, step: "done", changed: true, restart: false };
  await watch.progress(snapshot({ ...updated, job: "another" }, updated));
  await watch.progress(snapshot(removed, updated));
  await act(() => { old.update(); old.remove(); });
  assert.equal(s.calls.at(-1), pending);
  assert.equal(s.current.remove, undefined);
  await pending.answer({ ...available, apps: [{ ...nextBuild, in_image: false }] });
  assert.equal(s.current.store.page, undefined);
  assert.equal(s.current.remove, undefined);
  // The intermediate inventory did not start another Access. The original
  // report can still arrive after both inventory reads retired it.
  const late = s.calls[2];
  assert.equal(late.method, "Access");
  assert.ok(late.signal.aborted);
  await s.calls.at(-1).answer(available);
  await late.answer({ ...updatable, access: empty });
  assert.equal(s.current.store.page.installed, undefined);
  assert.equal(s.current.store.page.access, undefined);
  assert.equal(s.current.remove, undefined);
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "Access", "List", "List"]);
});

test("a completion without changes on another page keeps this offer and adds no Look on return", async t => {
  for (const count of [1, 100]) {
    const other = { ...updatable, id: "other" };
    const s = await installedPage(t, { ...available, apps: [updatable, other] }, { id: other.id, offer });
    await s.calls[2].answer({ ...listing, id: other.id, can: "AlreadyInstalled" });
    await s.calls[3].answer({ ...other, access: empty });
    const previous = s.current.store.page;
    const jobs = Array.from({ length: count }, (_, i) => ({
      ...updated, id: i ? "app" + i : id, job: "j" + i, changed: false, restart: false,
    }));
    await s.calls[1].progress(snapshot(...jobs));
    await s.calls[1].progress(snapshot());
    assert.equal(s.current.store.page.offered, previous.offered);
    assert.equal(s.current.store.page.access, previous.access);
    const returning = await s.select(page);
    await act(() => { returning.update?.(); returning.remove?.(); });
    assert.equal(s.current.update, undefined);
    assert.equal(s.current.remove, undefined);
    assert.equal(s.calls.at(-1).method, "List");
    await s.calls.at(-1).answer({ ...available, apps: [nextBuild, other] });
    assert.equal(s.current.store.page.installed.commit, nextBuild.commit);
    assert.equal(s.current.store.page.isLookDeferred, true);
    assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "Look", "Access", "List", "Access"]);
    await s.unmount();
  }
});

test("an empty inventory still catches an external install after unrelated work", async t => {
  const s = await installing(t);
  const watch = s.calls[1];
  const other = { ...completed, id: "other", job: "other" };
  await watch.progress(snapshot(other));
  const install = s.current.install;
  assert.equal(typeof install, "function");
  await act(() => {
    watch.deliver(snapshot(completed, other));
    install();
  });
  assert.equal(s.current.install, undefined);
  assert.equal(s.calls.at(-1).method, "List");
  await s.calls.at(-1).answer(currentList);
  assert.equal(s.current.store.page.installed.commit, account.commit);
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "Look", "List", "Access"]);
});

test("a first retained completion needs one check, even when that local check fails", async t => {
  const s = await session(t, useStoreActions);
  await s.select({ id });
  await s.calls[1].progress(snapshot(updated));
  await s.calls[0].answer(currentList);
  assert.equal(s.calls.at(-1).method, "List");
  await s.calls.at(-1).finish(offline);
  await s.calls[1].progress(snapshot(updated));
  await s.calls[1].progress({ jobs: [updated], updates: "off" });
  assert.equal(s.current.store.isStale, true);
  assert.equal(s.current.store.page, undefined);
  assert.equal(s.current.update, undefined);
  assert.equal(s.current.remove, undefined);
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "List"]);
});

test("a new setting retires old Install and Cancel presses before the next render", async t => {
  const s = await installing(t, 2);
  const watch = s.calls[1];
  const stale = s.current.install;
  await act(() => { watch.deliver({ jobs: [], updates: "off" }); stale(); });
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "Look"]);
  await act(s.current.install);
  await s.calls.at(-1).answer({ job: selectedJob.job });
  await watch.progress({ jobs: [selectedJob], updates: "off" });
  const before = s.current.cancel;
  await act(() => { watch.deliver(snapshot(selectedJob)); before(); });
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "Look", "Install"]);
  const cancel = s.current.cancel;
  await watch.finish({ kind: "unknown", reason: "closed" });
  assert.equal(s.current.cancel, undefined);
  await act(cancel);
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "Look", "Install"]);
});

test("Update needs a complete account set, known system inventory and enabled sources for every branch", async t => {
  const s = await installedPage(t, { ...available, apps: [{ ...updatable, place: "image" }] });
  assert.equal(s.current.update, undefined);
  for (const change of [
    { apps: [{ ...updatable, others: undefined }] },
    { apps: [{ ...updatable, others: [{ ...beta, installation: undefined }] }] },
    { apps: [updatable, account] },
    { apps: [account] },
    { apps: [{ ...updatable, update: false }] },
    { image_apps: undefined }, { image_apps: "not-known" },
    { sources: [source] },
    { sources: [source, { ...source, name: "second", state: "off" }] },
    { sources: [{ ...source, state: "off" }, available.sources[1]] },
  ]) {
    await act(s.current.store.reload);
    await s.calls.at(-1).answer({ ...currentList, ...change });
    assert.equal(s.current.update, undefined);
  }
  assert.equal(typeof s.current.remove, "function");
  assert.ok(s.calls.every(c => ["List", "Watch", "Access"].includes(c.method)));
});

test("Update retires on a different source, a contradictory report, a reload and incoming work", async t => {
  const s = await installedPage(t, currentList);
  const first = s.current.update;
  await s.select({ id, offer: { source: "second" } });
  assert.equal(s.current.update, undefined);
  await s.select(page);
  await act(first);
  await s.calls.at(-1).finish({ kind: "failed", error: "com.rougeos.Apps.SourceOff", parameters: {} });
  assert.equal(s.current.update, undefined);
  assert.equal(typeof s.current.remove, "function");
  await s.select({ id });
  await s.calls[2].answer({ ...account, commit: "replacement", access: empty });
  assert.equal(s.current.update, undefined);
  await act(s.current.store.reload);
  await s.calls.at(-1).answer(currentList);
  const beforeReload = s.current.update;
  await act(() => { s.current.store.reload(); beforeReload(); });
  await s.calls.at(-1).answer(currentList);
  const beforeJob = s.current.update;
  await act(() => {
    s.calls[1].deliver(snapshot({ ...updating, by: "itself", source: "second" }));
    beforeJob();
  });
  assert.equal(s.current.update, undefined);
  await s.calls[1].progress(snapshot());
  await act(() => { beforeJob(); beforeReload(); });
  assert.equal(typeof s.current.update, "function");
  assert.ok(!s.calls.some(c => c.method === "Update"));
});

test("Update and Remove exclude one another even when Look has the installed commit", async t => {
  for (const method of ["Update", "Remove"]) {
    const s = await installedPage(t, currentList, { id, offer: { source: account.source } });
    await s.calls[2].answer({ ...listing, can: "AlreadyInstalled", commit: account.commit });
    const { update, remove } = s.current;
    const [first, other] = method === "Update" ? [update, remove] : [remove, update];
    await act(() => { first(); other(); first(); });
    assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "Look", "Access", method]);
    assert.deepEqual(s.calls.at(-1).parameters, { id, installations: ["stable-id", "beta-id"] });
    assert.equal(s.current.request.kind, method.toLowerCase());
    assert.equal(s.current.update, undefined);
    assert.equal(s.current.remove, undefined);
    await s.unmount();
  }
});

for (const restart of [true, false, undefined]) {
  test(`a staged visit checks only a known pending restart (${restart})`, async t => {
    const row = { ...nextBuild, restart };
    const s = await installedPage(t, { ...available, apps: [row] }, { id });
    const first = s.current;
    const count = s.calls.length;
    await s.select({ id });
    assert.equal(s.calls.length, count);
    await s.select(undefined);
    const returning = await s.select({ id });
    if (restart === true) {
      assert.equal(s.current.store.isLoading, true);
      assert.equal(s.current.store.page, undefined);
      await act(() => { first.remove(); returning.remove?.(); });
      assert.deepEqual(s.calls.slice(count).map(c => c.method), ["List"]);
      await s.calls.at(-1).answer({ ...available, apps: [{ ...row, open: [{ commit: "next", count: 1 }], restart: false }] });
      assert.equal(s.current.store.page.installed.needsRestart.value, false);
      assert.equal(s.current.store.page.installed.openBuilds.value[0].commit.value, "next");
      assert.deepEqual(s.calls.slice(count).map(c => c.method), ["List", "Access"]);
    } else {
      assert.deepEqual(s.calls.slice(count).map(c => c.method), ["Access"]);
    }
  });
}

test("a staged visit cannot act in the first parent or child layout", async t => {
  const s = await installedPage(t, { ...available, apps: [nextBuild] }, { id });
  const initial = s.current;
  assert.equal(typeof initial.remove, "function");
  await s.select(undefined);
  const n = s.calls.length;
  const order = [];
  let first;
  await s.select({ id }, {
    child(owner) {
      order.push("child");
      initial.remove();
      owner.remove?.();
    },
    parent(store, owner) {
      order.push("parent");
      first = { loading: store.isLoading, page: !!store.page, remove: !!owner.remove };
      owner.remove?.();
    },
  });
  assert.deepEqual(order, ["child", "parent"]);
  assert.deepEqual(s.calls.slice(n).map(c => c.method), ["List"]);
  assert.deepEqual(first, { loading: true, page: false, remove: false });
  await s.calls.at(-1).answer({ ...available, apps: [nextBuild] });
  assert.equal(typeof s.current.remove, "function");
});

test("a staged visit waits before the intended offer and does not loop while an old copy remains", async t => {
  const list = { ...available, apps: [nextBuild] };
  const s = await installedPage(t, list, page);
  const n = s.calls.length;
  await s.select(undefined);
  await s.select(page);
  assert.deepEqual(s.calls.slice(n).map(c => c.method), ["List"]);
  await s.calls.at(-1).answer(list);
  assert.equal(s.current.store.page.installed.needsRestart.value, true);
  await s.select({ id, offer: { ...offer } });
  assert.deepEqual(s.calls.slice(n).map(c => c.method), ["List", "Look", "Access"]);
  await act(s.current.store.reload);
  await s.calls.at(-1).answer(list);
  assert.deepEqual(s.calls.slice(n + 3).map(c => c.method), ["List", "Look", "Access"]);
});

test("a staged visit with a failed List stays stale until a deliberate retry", async t => {
  const list = { ...available, apps: [nextBuild] };
  const s = await installedPage(t, list, page);
  const n = s.calls.length;
  await s.select(undefined);
  await s.select(page);
  await s.calls.at(-1).finish(offline);
  assert.equal(s.current.store.isStale, true);
  assert.equal(s.current.store.page, undefined);
  assert.equal(s.current.remove, undefined);
  await s.select(page);
  assert.deepEqual(s.calls.slice(n).map(c => c.method), ["List"]);
  await act(s.current.store.reload);
  await s.calls.at(-1).answer(list);
  assert.deepEqual(s.calls.slice(n).map(c => c.method), ["List", "List", "Look", "Access"]);
});

test("a staged visit dropped while checking cannot request the previous offer", async t => {
  const other = { ...updatable, id: "other" };
  const list = { ...available, apps: [nextBuild, other] };
  const s = await installedPage(t, list, page);
  const n = s.calls.length;
  await s.select(undefined);
  await s.select(page);
  const pending = s.calls.at(-1);
  assert.equal(pending.method, "List");
  await s.select({ id: other.id });
  await pending.answer(list);
  assert.equal(s.current.store.page.installed.id, other.id);
  assert.deepEqual(s.calls.slice(n).map(c => c.method), ["List", "Access"]);
  assert.equal(s.calls.at(-1).parameters.id, other.id);
});

test("a fast staged visit replaces the previous read and ignores its late answer", async t => {
  const list = { ...available, apps: [nextBuild] };
  const s = await installedPage(t, list, page);
  const n = s.calls.length;
  await s.select(undefined);
  await s.select(page);
  const first = s.calls.at(-1);
  await s.select(undefined);
  await s.select(page);
  const second = s.calls.at(-1);
  assert.ok(first.signal.aborted);
  assert.deepEqual(s.calls.slice(n).map(c => c.method), ["List", "List"]);
  await second.answer({ ...available, apps: [{ ...nextBuild, restart: false, running: false, open: [] }] });
  await first.answer(list);
  assert.equal(s.current.store.page.installed.needsRestart.value, false);
  assert.deepEqual(s.calls.slice(n).map(c => c.method), ["List", "List", "Look", "Access"]);
});

test("a staged visit and an off-page completion share one local check with no Look", async t => {
  const list = { ...available, apps: [nextBuild] };
  const s = await installedPage(t, list, page);
  const n = s.calls.length;
  await s.select(undefined);
  await s.calls[1].progress(snapshot(updated));
  await s.select(page);
  assert.deepEqual(s.calls.slice(n).map(c => c.method), ["List"]);
  await s.calls.at(-1).answer(list);
  assert.equal(s.current.store.page.isLookDeferred, true);
  assert.deepEqual(s.calls.slice(n).map(c => c.method), ["List", "Access"]);
});

test("a staged visit that starts with an explicit Reload takes one List", async t => {
  const list = { ...available, apps: [nextBuild] };
  const s = await installedPage(t, list, page);
  await s.select(undefined);
  const n = s.calls.length;
  await act(async () => {
    s.current.store.reload();
    await s.select(page);
  });
  assert.deepEqual(s.calls.slice(n).map(c => c.method), ["List"]);
  await s.calls.at(-1).answer({ ...available, apps: [{ ...nextBuild, restart: undefined }] });
  assert.equal(s.current.store.page.installed.needsRestart.kind, "missing");
  assert.deepEqual(s.calls.slice(n).map(c => c.method), ["List", "Look", "Access"]);
});

test("a staged visit after an acknowledged Update finished off-page reads only local details", async t => {
  const s = await installedPage(t, currentList, page);
  await s.calls[2].answer({ ...listing, can: "AlreadyInstalled" });
  await act(s.current.update);
  await s.calls.at(-1).answer({ job: updating.job });
  await s.select(undefined);
  await s.calls[1].progress(snapshot({ ...updating, step: "done", changed: true, restart: true }));
  const n = s.calls.length;
  await s.select(page);
  assert.deepEqual(s.calls.slice(n).map(c => c.method), ["List"]);
  await s.calls.at(-1).answer({ ...available, apps: [{ ...nextBuild, restart: false, running: false, open: [] }] });
  assert.equal(s.current.job.needsRestart, true);
  assert.equal(s.current.store.page.installed.needsRestart.value, false);
  assert.equal(s.current.store.page.isLookDeferred, true);
  assert.deepEqual(s.calls.slice(n).map(c => c.method), ["List", "Access"]);
});

test("Update uses the refreshed List for the next launch and running copies, even with an older job retained", async t => {
  const s = await installedPage(t, currentList, page);
  await s.calls[2].answer({ ...listing, can: "AlreadyInstalled" });
  await act(s.current.update);
  await s.calls.at(-1).answer({ job: updating.job });
  await s.calls[1].progress(snapshot(updating));
  assert.equal(s.current.cancel, undefined);
  await s.calls[1].progress(snapshot({ ...updating, step: "done", changed: true, restart: true }));
  const latest = { commit: "newest", version: "2", count: 1 };
  const older = { commit: "old", version: "2", count: 2 };
  const staged = { ...updatable, commit: latest.commit, version: latest.version, update: false, restart: true, open: [latest, older] };
  await s.calls.at(-1).answer({ ...available, apps: [staged] });
  const copy = s.current.store.page.installed;
  assert.equal(copy.commit, "newest");
  assert.deepEqual(copy.needsRestart, { kind: "value", value: true });
  assert.deepEqual(copy.openBuilds.value.map(b => [b.commit.value, b.version.value, b.count]), [["newest", "2", 1], ["old", "2", 2]]);
  assert.equal(s.current.update, undefined);
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "Look", "Access", "Update", "List", "Access"]);
  await act(s.current.store.rereadLocal);
  await s.calls.at(-1).answer({ ...available, apps: [{ ...staged, open: undefined, restart: undefined }] });
  assert.equal(s.current.store.page.installed.needsRestart.kind, "missing");
  assert.equal(s.current.store.page.installed.openBuilds.kind, "missing");
  await act(s.current.store.rereadLocal);
  await s.calls.at(-1).answer({ ...available, apps: [{ ...staged, open: [latest], restart: false }] });
  const running = s.current.store.page.installed;
  assert.equal(running.openBuilds.value[0].commit.value, running.commit);
  assert.deepEqual(running.needsRestart, { kind: "value", value: false });
  assert.equal(s.current.job.needsRestart, true);
});

test("a source or installation refusal withdraws Update until a local reread", async t => {
  for (const error of ["SourceOff", "UnknownSource", "InImage", "NotInstalled"]) {
    const s = await installedPage(t, currentList);
    await act(s.current.update);
    await s.calls.at(-1).finish({ kind: "failed", error: "com.rougeos.Apps." + error, parameters: {} });
    assert.equal(s.current.update, undefined);
    assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "Access", "Update", "List"]);
    await s.unmount();
  }
});

test("a replaced branch, lost Update or failed job needs a fresh local reading and deliberate retry", async t => {
  for (const outcome of ["Changed", "unknown", "Offline", "NoRoom", "unchanged"]) {
    const s = await installedPage(t, currentList);
    const old = s.current.update;
    await act(old);
    const write = s.calls.at(-1);
    if (outcome === "Changed") {
      await write.finish({ kind: "failed", error: "com.rougeos.Apps.Changed", parameters: {} });
    } else if (outcome === "unknown") {
      await write.finish({ kind: "unknown", reason: "closed" });
      assert.equal(s.current.update, undefined);
      await s.calls.at(-1).answer(snapshot());
    } else {
      const result = outcome === "unchanged" ? { step: "done", changed: false, restart: false } : { step: "failed", error: outcome };
      await s.calls[1].progress(snapshot({ ...updating, ...result }));
      await write.answer({ job: updating.job });
    }
    assert.equal(s.current.update, undefined);
    const replaced = { ...updatable, others: [{ ...beta, installation: "replacement" }] };
    await s.calls.at(-1).answer({ ...available, apps: [replaced] });
    await act(old);
    if (outcome === "Offline" || outcome === "NoRoom") {
      assert.equal(s.current.job.error, outcome);
    }
    if (outcome === "unchanged") assert.equal(s.current.job.hasChanged, false);
    if (outcome === "unknown") assert.equal(s.current.request.reply.kind, "unknown");
    if (outcome === "Changed") assert.equal(s.current.request.reply.error, "com.rougeos.Apps.Changed");
    assert.deepEqual(s.calls.map(c => c.method), [
      "List", "Watch", "Access", "Update", ...(outcome === "unknown" ? ["Watch"] : []), "List", "Access",
    ]);
    await act(s.current.update);
    assert.deepEqual(s.calls.filter(c => c.method === "Update").map(c => c.parameters.installations),
      [["stable-id", "beta-id"], ["stable-id", "replacement"]]);
    await s.unmount();
  }
});

test("an empty inventory distinguishes known absence, incomplete coverage and a failed reread", async t => {
  const s = await session(t, useStoreInventory);
  await s.select({ id });
  await s.calls[0].answer({ apps: [], sources: [], image_apps: "known" });
  assert.equal(s.current.inventory.imageApps, "known");
  assert.deepEqual(s.current.inventory.apps, []);
  await act(() => s.current.reload());
  await s.calls[1].answer({ apps: [], sources: [], image_apps: "not-known" });
  const partial = s.current.inventory;
  assert.equal(partial.imageApps, "not-known");
  assert.deepEqual(partial.apps, []);
  assert.equal(s.current.isStale, false);
  assert.equal(s.current.page.access, undefined);
  await act(() => s.current.reload());
  await s.calls[2].finish(offline);
  assert.equal(s.current.inventory, partial);
  assert.equal(s.current.isStale, true);
  assert.equal(s.current.failure, offline);
  assert.equal(s.current.page, undefined);
});

test("partial coverage keeps account access, retires both older reports and leaves an uncertain offer unknown", async t => {
  const s = await session(t, useStoreInventory);
  const { List, Look } = unreadableImage;
  const [app] = List.apps;
  const offer = { source: app.source };
  const account = { ...app, branch: "stable", first_start: false, access: empty };
  await s.select({ id: app.id, offer });
  await s.calls[0].answer({ ...List, image_apps: "known", apps: [{ ...app, in_image: true }] });
  assert.equal(s.current.page.installed.isInImage, true);
  await act(() => s.current.refresh(app.source));
  assert.ok(s.calls[1].signal.aborted && s.calls[2].signal.aborted);
  await s.calls[3].answer({ step: "done", changed: false });
  await s.calls[4].answer(List);
  assert.equal(s.current.inventory.imageApps, "not-known");
  assert.equal(s.current.isStale, false);
  assert.equal(s.current.page.installed.isInImage, undefined);
  assert.deepEqual(s.current.page.installed.hasUpdate, { kind: "missing", reason: "not-known" });
  assert.equal(s.current.page.isLookDeferred, true);
  await s.calls[2].answer({ ...account, access: { gets: given(network), refused: [] } });
  assert.equal(s.current.page.access.kind, "loading");
  await s.calls[5].answer(account);
  assert.equal(s.current.page.access.value.hasRequests, false);
  await s.select({ id: Look.id, offer });
  assert.equal(s.current.page.installed, undefined);
  await s.calls[6].answer(Look);
  await s.calls[1].answer({ ...Look, id: app.id, can: "yes", can_missing: undefined });
  assert.equal(s.current.page.offered.value.can, "not-known");
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Look", "Access", "Refresh", "List", "Access", "Look"]);
});

test("an older list preserves explicit answers without claiming complete coverage", async t => {
  const s = await session(t, useStoreInventory);
  await s.select(page);
  const account = { ...active, in_image: false, update_missing: undefined, update: true };
  const image = { ...active, place: "image", source: "image" };
  await s.calls[0].answer({ ...inventory, apps: [account, image] });
  assert.equal(s.current.inventory.imageApps, "not-known");
  // The Kit reader keeps the first row of a repeated ID. Access must still match.
  assert.equal(s.current.inventory.apps.length, 1);
  assert.equal(s.current.page.installed.place, "account");
  assert.equal(s.current.page.installed.isInImage, undefined);
  assert.deepEqual(s.current.page.installed.hasUpdate, { kind: "value", value: true });
  await s.calls[1].answer({ ...listing, can: "yes" });
  await s.calls[2].answer({ ...installed, place: "image", access: empty });
  assert.equal(s.current.page.offered.value.can, "yes");
  assert.equal(s.current.page.access.kind, "changed");
});

test("one List for thousands of apps, then one chosen offer and one active copy", async t => {
  const s = await session(t, useStoreInventory);
  const apps = Array.from({ length: 5_406 }, (_, i) => ({ ...active, id: `org.example.Tool${i}`, in_image: false }));
  apps.push(active);
  const answer = { ...inventory, apps };
  assert.ok(Buffer.byteLength(JSON.stringify(answer)) < (1 << 20));
  assert.equal(s.current.isLoading, true);
  await s.calls[0].answer(answer);
  assert.equal(s.current.inventory.apps.length, 5_407);
  assert.equal(s.calls.length, 1);
  await s.select(page);
  assert.deepEqual(s.calls.map(c => [c.method, c.parameters]), [
    ["List", {}], ["Look", { id, source: "store" }], ["Access", { id }],
  ]);
  await s.calls[2].answer({ ...installed, access: empty });
  await s.calls[1].finish(offline);
  const view = s.current.page;
  assert.equal(view.source.name, "store");
  assert.equal(view.installed.place, "account");
  assert.equal(view.installed.isInImage, true);
  assert.deepEqual(view.installed.hasUpdate, { kind: "missing", reason: "unknown-source" });
  assert.equal(view.access.value.source, "previous");
  assert.deepEqual(view.offered, offline);
  assert.equal(s.current.isStale, false);
  await s.select(undefined);
  assert.equal(s.current.page, undefined);
  assert.equal(s.calls.length, 3);
});

test("missing and disabled offer sources do not redirect the page to the installed source", async t => {
  const s = await session(t, useStoreInventory);
  await s.select(page);
  const image = { ...active, source: "image", place: "image", update_missing: undefined, update: false };
  const fromImage = { ...source, name: "image" };
  await s.calls[0].answer({ apps: [image], sources: [fromImage] });
  assert.equal(s.current.page.selection.offer.source, "store");
  assert.equal(s.current.page.source, undefined);
  assert.deepEqual(s.current.page.installed.hasUpdate, { kind: "value", value: false });
  await s.calls[1].answer({ ...installed, source: "image", place: "image", access: empty });
  assert.equal(s.current.page.access.value.place, "image");
  await act(() => s.current.reload());
  await s.calls[2].answer({ apps: [image], sources: [fromImage, { ...source, state: "off" }] });
  assert.equal(s.current.page.source.isOn, false);
  assert.equal(s.current.page.isLookDeferred, false);
  assert.equal(s.current.page.offered, undefined);
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Access", "List", "Access"]);
});

test("changing pages retires both reports, including replies already in flight", async t => {
  const s = await session(t, useStoreInventory);
  await s.calls[0].answer(inventory);
  await s.select(page);
  const other = "org.example.Other";
  const first = await s.select({ id: other, offer });
  assert.equal(first.page.installed, undefined);
  assert.equal(first.page.access, undefined);
  assert.equal(first.page.offered.kind, "loading");
  assert.ok(s.calls[1].signal.aborted && s.calls[2].signal.aborted);
  await s.calls[3].answer({ ...listing, id: other, permissions: empty });
  await s.calls[1].answer({ ...listing, permissions: empty });
  await s.calls[2].answer({ ...installed, access: empty });
  assert.equal(s.current.page.offered.value.id, other);
  assert.equal(s.current.page.access, undefined);
  assert.equal(s.calls.length, 4);
});

test("a second source changes only Look, and Access must still match the active build", async t => {
  const s = await session(t, useStoreInventory);
  await s.calls[0].answer({ ...inventory, sources: [source, { ...source, name: "second" }] });
  await s.select(page);
  await s.select({ id, offer: { source: "second" } });
  const [, former, access, current] = s.calls;
  assert.equal(s.calls.length, 4);
  assert.ok(former.signal.aborted);
  assert.ok(!access.signal.aborted);
  assert.deepEqual(current.parameters, { id, source: "second" });
  await current.answer({ ...listing, source: "second", permissions: empty });
  await former.answer({ ...listing, permissions: empty });
  await access.answer({ ...installed, commit: "replaced", access: empty });
  assert.equal(s.current.page.offered.value.source, "second");
  assert.equal(s.current.page.installed.commit, "old");
  assert.deepEqual(s.current.page.access, { kind: "changed" });
});

test("refresh retires builds and grants even at identical source, path, time and commit", async t => {
  const s = await session(t, useStoreInventory);
  await s.select(page);
  await s.calls[0].answer(inventory);
  await s.calls[1].answer({ ...listing, permissions: empty });
  assert.equal(s.current.page.offered.value.hasRequests, false);
  await act(() => s.current.reload());
  assert.equal(s.current.page, undefined);
  assert.equal(s.current.isStale, true);
  assert.ok(s.calls[2].signal.aborted);
  await s.calls[3].answer(inventory);
  assert.equal(s.current.page.offered.kind, "loading");
  assert.equal(s.current.page.access.kind, "loading");
  const permissions = { gets: given(network), refused: [] };
  await s.calls[5].answer({ ...installed, access: permissions });
  await s.calls[4].answer({ ...listing, branch: "stable", permissions });
  await s.calls[2].answer({ ...installed, access: empty });
  assert.equal(s.current.page.access.value.hasRequests, true);
  assert.equal(s.current.page.offered.value.branch, "stable");
  assert.equal(s.current.page.offered.value.hasRequests, true);
  assert.equal(s.calls.length, 6);
});

test("a failed newer List keeps stale rows only, ignores older replies and waits for a retry", async t => {
  const s = await session(t, useStoreInventory);
  await s.calls[0].finish({ kind: "notSent", reason: "noService" });
  assert.equal(s.current.inventory, undefined);
  assert.equal(s.current.failure.reason, "noService");
  await act(() => s.current.reload());
  await s.calls[1].answer(inventory);
  const original = s.current.inventory;
  await s.select(page);
  await s.calls[2].answer({ ...listing, can: "yes", permissions: empty });
  await act(() => s.current.reload());
  await act(() => s.current.reload());
  assert.ok(s.calls[4].signal.aborted);
  await s.calls[5].finish(offline);
  await s.calls[4].answer({ apps: [], sources: [] });
  await s.calls[3].answer({ ...installed, access: empty });
  await s.select({ ...page });
  assert.equal(s.current.inventory, original);
  assert.equal(s.current.isLoading, false);
  assert.equal(s.current.isStale, true);
  assert.deepEqual(s.current.failure, offline);
  assert.equal(s.current.page, undefined);
  assert.equal(s.calls.length, 6);
  await act(() => s.current.reload());
  await s.calls[6].answer({ apps: [], sources: [source] });
  assert.equal(s.current.isStale, false);
  assert.equal(s.current.failure, undefined);
  assert.equal(s.current.page.installed, undefined);
  assert.equal(s.current.page.offered.kind, "loading");
  assert.deepEqual(s.calls.slice(6).map(c => c.method), ["List", "Look"]);
});

test("only an explicit enabled source starts Refresh, and only the last reply ends it", async t => {
  const s = await session(t, useStoreInventory);
  await act(() => s.current.refresh("store"));
  await s.calls[0].answer({ ...inventory, sources: [source, { ...source, name: "off", state: "off" }] });
  const original = s.current.inventory;
  await act(() => {
    s.current.refresh("missing");
    s.current.refresh("off");
    s.current.refresh("store");
    s.current.refresh("store");
  });
  assert.deepEqual(s.calls.map(c => [c.method, c.parameters]), [["List", {}], ["Refresh", { source: "store" }]]);
  const watch = s.calls[1];
  for (const progress of [
    { step: "waiting" }, { step: "asking" }, { step: "fetching", percent: 5 },
    { step: "fetching", percent: 5 }, { step: "fetching", percent: 100 },
  ]) {
    await watch.progress(progress);
    assert.deepEqual(s.current.refreshState, { source: "store", status: { kind: "following", progress } });
    assert.equal(s.current.inventory, original);
    assert.ok(s.current.isStale);
  }
  await act(() => s.current.refresh("store"));
  assert.equal(s.calls.length, 2);
  await watch.answer({ step: "done", changed: true });
  assert.equal(s.current.refreshState.status.value.hasChanged, true);
  assert.equal(s.current.inventory, original);
  assert.ok(s.current.isStale);
  await s.calls[2].answer(inventory);
  assert.equal(s.current.isStale, false);
  await watch.progress({ step: "asking" });
  assert.equal(s.current.refreshState.status.kind, "done");
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Refresh", "List"]);
});

test("switching watches drops old notices and preserves the chosen page without another network Look", async t => {
  const s = await session(t, useStoreInventory);
  const both = { ...inventory, sources: [source, { ...source, name: "other" }] };
  await s.calls[0].answer(both);
  await s.select(page);
  await act(() => s.current.refresh("store"));
  assert.ok(s.calls[1].signal.aborted && s.calls[2].signal.aborted);
  const old = s.calls[3];
  await old.progress({ step: "asking" });
  const chosen = { id, offer: { source: "other" } };
  await s.select(chosen);
  await act(() => s.current.refresh("other"));
  assert.ok(old.signal.aborted);
  const watch = s.calls[4];
  assert.deepEqual(watch.parameters, { source: "other" });
  assert.deepEqual(s.current.refreshState, { source: "other", status: { kind: "following" } });
  await watch.progress({ step: "waiting" });
  await old.progress({ step: "fetching", percent: 99 });
  await old.answer({ step: "done", changed: true });
  assert.deepEqual(s.current.refreshState, { source: "other", status: { kind: "following", progress: { step: "waiting" } } });
  assert.equal(s.current.page.selection, chosen);
  assert.equal(s.current.page.access, undefined);
  await watch.answer({ step: "done", changed: false });
  assert.equal(s.current.refreshState.status.value.hasChanged, false);
  assert.equal(s.current.page.selection, chosen);
  const replacement = { ...active, update_missing: undefined, update: true, commit: "replacement" };
  await s.calls[5].answer({ ...both, apps: [replacement] });
  await s.calls[2].answer({ ...installed, access: empty });
  assert.equal(s.current.page.access.kind, "loading");
  await s.calls[6].answer({ ...installed, commit: "replacement", access: empty });
  assert.equal(s.current.page.access.value.commit, "replacement");
  assert.equal(s.current.page.installed.hasUpdate.value, true);
  assert.equal(s.current.page.source.name, "other");
  assert.equal(s.current.page.isLookDeferred, true);
  assert.equal(s.current.page.offered, undefined);
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Look", "Access", "Refresh", "Refresh", "List", "Access"]);
  await s.select(page);
  assert.deepEqual(s.calls[7].parameters, { id, source: "store" });
});

test("a lost reply or service error rereads local state once and keeps its own outcome", async t => {
  const s = await session(t, useStoreInventory);
  await s.calls[0].answer(inventory);
  await s.select(page);
  for (const outcome of [offline, { kind: "unknown", reason: "closed" }, { kind: "notSent", reason: "noService" }]) {
    const start = s.calls.length;
    await act(() => s.current.refresh("store"));
    await s.calls[start].finish(outcome);
    await s.calls[start + 1].answer(inventory);
    assert.deepEqual(s.current.refreshState.status, outcome);
    assert.deepEqual(s.calls.slice(start).map(c => c.method), ["Refresh", "List", "Access"]);
  }
  const previous = s.current.inventory;
  await act(() => s.current.refresh("store"));
  await s.calls.at(-1).answer({ step: "fetching", percent: 100 });
  assert.deepEqual(s.current.refreshState.status, { kind: "unknown", reason: "unreadable" });
  assert.equal(s.calls.at(-1).method, "List");
  await s.calls.at(-1).finish(offline);
  assert.equal(s.current.inventory, previous);
  assert.ok(s.current.isStale);
  assert.equal(s.current.page.selection, page);
  assert.equal(s.current.page.access, undefined);
  const count = s.calls.length;
  await act(() => s.current.refresh("store"));
  assert.equal(s.calls.length, count);
});

test("only an explicit reload asks for deferred details on the same page", async t => {
  const s = await session(t, useStoreInventory);
  await s.calls[0].answer(inventory);
  await s.select(page);
  await act(() => s.current.refresh("store"));
  await s.calls[3].answer({ step: "done", changed: true });
  await s.calls[4].answer(inventory);
  await s.select({ id, offer: { ...offer, commit: "updated" } });
  assert.equal(s.current.page.isLookDeferred, true);
  assert.equal(s.current.page.offered, undefined);
  await act(() => s.current.reload());
  await s.calls[6].answer(inventory);
  assert.equal(s.current.page.isLookDeferred, false);
  assert.equal(s.current.page.offered.kind, "loading");
  await s.calls[7].answer({ ...listing, commit: "updated", permissions: empty });
  assert.equal(s.current.page.offered.value.commit, "updated");
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Look", "Access", "Refresh", "List", "Access", "List", "Look", "Access"]);
});

test("Reload belongs to one app and offer, even after returning to the same page", async t => {
  const s = await session(t, useStoreInventory);
  await s.calls[0].answer({ ...inventory, sources: [source, { ...source, name: "second" }] });
  await s.select(page);
  const saved = s.current.reload;
  for (const next of [{ id: "org.example.Other", offer }, { id, offer: { source: "second" } },
    { id, offer: { ...offer, commit: "updated" } }]) {
    const previous = s.current.reload;
    await s.select(next);
    const start = s.calls.length;
    await act(() => previous());
    assert.equal(s.calls.length, start);
    await s.select(page);
    const returned = s.calls.length;
    await act(() => saved());
    assert.equal(s.calls.length, returned);
  }
  const count = s.calls.length;
  await s.unmount();
  await act(() => s.current.reload());
  assert.equal(s.calls.length, count);
});

test("a saved Reload cannot lift the local-only read after Refresh", async t => {
  const s = await session(t, useStoreInventory);
  await s.calls[0].answer(inventory);
  await s.select(page);
  const earlier = s.current.reload;
  await act(() => s.current.refresh("store"));
  const following = s.current.reload;
  await s.calls[3].answer({ step: "done", changed: true });
  const loading = s.current.reload;
  await s.calls[4].answer(inventory);
  await act(() => { earlier(); following(); loading(); });
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Look", "Access", "Refresh", "List", "Access"]);
  assert.equal(s.current.page.isLookDeferred, true);

  const current = s.current.reload;
  await s.select({ id, offer: { ...offer } });
  await act(() => { current(); current(); });
  await act(() => current());
  assert.equal(s.calls.length, 7);
  assert.equal(s.calls[6].signal.aborted, false);
  await s.calls[6].answer(inventory);
  assert.deepEqual(s.calls.slice(6).map(c => c.method), ["List", "Look", "Access"]);
});

test("a current Reload can replace a pending List and retry a failure", async t => {
  const s = await session(t, useStoreInventory);
  await s.select(page);
  const loading = s.current.reload;
  await act(() => loading());
  assert.ok(s.calls[0].signal.aborted);
  const retrying = s.current.reload;
  await act(() => loading());
  assert.equal(s.calls.length, 2);
  await s.calls[1].finish(offline);
  await act(() => retrying());
  assert.equal(s.calls.length, 2);
  assert.deepEqual(s.current.failure, offline);
  await act(() => s.current.reload());
  await s.calls[2].answer(inventory);
  assert.deepEqual(s.calls.map(c => c.method), ["List", "List", "List", "Look", "Access"]);
});

test("T508 simultaneous inventory readers leave room for Watch, Text and Art and drop closed pages", async t => {
  const calls = [];
  const views = new Map();
  function call(method, parameters, { signal }) {
    assert.equal(method, appsService.list);
    const { promise, resolve } = Promise.withResolvers();
    calls.push({ signal, answer: () => act(async () => resolve({ kind: "done", value: method.read(available) })) });
    return promise;
  }
  function Page({ index }) {
    const store = useStoreInventory("manage", undefined, call);
    useLayoutEffect(() => { views.set(index, store); });
    return null;
  }
  const pages = Array.from({ length: 10 }, (_, index) => createElement(Page, { key: index, index }));
  let root;
  await act(() => { root = create(pages); });
  t.after(() => act(() => root.unmount()));
  assert.equal(calls.length, 2);
  // The third page leaves before its read starts. The fourth takes the first free slot.
  await act(() => root.update(pages.filter((_, index) => index !== 2)));
  await calls[1].answer();
  assert.equal(calls.length, 3);
  await calls[2].answer();
  assert.equal(views.get(3).isCurrent(), true);
  assert.ok(views.get(3).listOrder > views.get(1).listOrder);
  await calls[0].answer();
  assert.ok(views.get(0).listOrder < views.get(1).listOrder);
  await act(() => root.update([]));
  assert.equal(calls.length, 5);
  assert.ok(calls[3].signal.aborted && calls[4].signal.aborted);
  await calls[3].answer();
  await calls[4].answer();
  assert.equal(calls.length, 5);
});

test("a saved action cannot replace a live watch after the old source is disabled", async t => {
  const s = await session(t, useStoreInventory);
  await s.calls[0].answer(inventory);
  const saved = s.current.refresh;
  await act(() => {
    s.current.reload();
    saved("store");
  });
  assert.equal(s.calls.length, 2);
  const other = { ...source, name: "other" };
  await s.calls[1].answer({ ...inventory, sources: [{ ...source, state: "off" }, other, { ...source, name: "third" }] });
  await act(() => s.current.refresh("other"));
  const watch = s.calls[2];
  await act(() => saved("store"));
  assert.equal(watch.signal.aborted, false);
  assert.equal(s.calls.length, 3);
  await act(() => s.current.refresh("third"));
  assert.ok(watch.signal.aborted);
  assert.equal(s.calls[3].parameters.source, "third");
});

test("a saved refresh action cannot start work after unmount", async t => {
  const s = await session(t, useStoreInventory);
  await s.calls[0].answer(inventory);
  const saved = s.current.refresh;
  await s.unmount();
  await act(() => saved("store"));
  assert.equal(s.calls.length, 1);
});

const icon = (name, size = 64) => ({ type: "cached", name, width: size, height: size });
const entry = (branch, description, app = id, arch = "x86_64") => ({
  bundle: `app/${app}/${arch}/${branch}`, description, artwork: [icon(`${description}.png`)],
});

test("search chooses one bundle per source and ID by default, stable, then UTF-8 byte order", async t => {
  const s = await session(t, useStoreInventory);
  const sources = [{ ...source, branch: "preview" }, { ...source, name: "second", branch: "missing" }];
  await s.calls[0].answer({ ...inventory, sources });
  const [first, second] = s.current.inventory.sources;
  const entries = [
    entry("stable", "release"), entry("preview", "trial"), entry("preview", "trial"),
    entry("preview", "other machine", id, "aarch64"),
    entry("\u{10000}", "supplementary", "org.example.Other"), entry("\uE000", "private", "org.example.Other"),
    ...["runtime/not.app/x86_64/stable", "app/no/x86_64/", "app//x86_64/a", "app/no/x86_64/a/b",
      "app/bad id/x86_64/stable"].map(bundle => ({ bundle })),
  ];
  for (const records of [entries, entries.toReversed()]) {
    const a = prepareListings(first, "x86_64", records);
    const b = prepareListings(second, "x86_64", records);
    const rows = [...a.rowsFor(s.current), ...b.rowsFor(s.current)];
    assert.equal(rows.length, 4);
    assert.deepEqual(rows.filter(row => row.id === id).map(row => [row.source, row.description]),
      [["store", "trial"], ["second", "release"]]);
    assert.ok(rows.filter(row => row.id !== id).every(row => row.description === "private"));
  }
  assert.equal(s.calls.length, 1);
});

test("only the selected source's exact offered branch supplies text and art, independent of Access", async t => {
  const s = await session(t, useStoreInventory);
  await s.calls[0].answer({ ...inventory, sources: [source, { ...source, name: "second", branch: "beta" }] });
  const [first, second] = s.current.inventory.sources;
  const a = prepareListings(first, "x86_64", [entry("stable", "release"), entry("beta", "trial")]);
  const b = prepareListings(second, "x86_64", [
    entry("beta", "second"), entry("stable", "arm", id, "aarch64"),
    { ...entry("stable", "wrong bundle", "org.example.Other"), componentId: id },
  ]);
  const choice = { id, offer: { source: "store" } };
  await s.select(choice);
  await s.calls[2].answer({ ...installed, access: empty });
  assert.equal(a.offeredFor(s.current), undefined);
  await s.calls[1].answer(listing);
  assert.equal(a.rowsFor(s.current)[0].branch, "stable");
  assert.equal(a.offeredFor(s.current).description, "trial");
  assert.deepEqual(a.offeredFor(s.current).artwork, [{ size: 64, name: "trial.png" }]);
  assert.equal(b.offeredFor(s.current), undefined);
  const access = s.current.page.access;
  await s.select({ id, offer: { source: "second" } });
  await s.calls[3].answer({ ...listing, source: "second", branch: "stable", commit: "other" });
  assert.equal(s.current.page.offered.value.commit, "other");
  assert.equal(b.offeredFor(s.current), undefined);
  assert.equal(a.offeredFor(s.current), undefined);
  const returning = await s.select(choice);
  assert.equal(a.offeredFor(returning), undefined);
  await s.calls[4].answer(listing);
  assert.equal(a.offeredFor(s.current).description, "trial");
  assert.equal(s.current.page.access, access);
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Look", "Access", "Look", "Look"]);
});

test("conflicting copies withhold only their own branch even after an identical duplicate", async t => {
  const s = await session(t, useStoreInventory);
  await s.calls[0].answer(inventory);
  const stable = entry("stable", "release");
  const entries = [stable, { ...stable, artwork: [icon("conflict.png")] }, stable, entry("beta", "trial")];
  const catalog = prepareListings(s.current.inventory.sources[0], "x86_64", entries);
  assert.deepEqual(catalog.rowsFor(s.current), []);
  await s.select(page);
  await s.calls[1].answer({ ...listing, branch: "stable" });
  assert.equal(catalog.offeredFor(s.current), undefined);
  await s.select({ id, offer: { source: "store" } });
  await s.calls[3].answer(listing);
  assert.equal(catalog.offeredFor(s.current).description, "trial");
});

test("replacement retires a delayed read even at the same path, second and offered commit", async t => {
  const s = await session(t, useStoreInventory);
  await s.calls[0].answer(inventory);
  const initial = s.current.inventory.sources[0];
  const original = prepareListings(initial, "x86_64", [entry("beta", "original")]);
  const choice = { id, offer: { source: "store" } };
  await s.select(choice);
  await s.calls[1].answer(listing);
  const search = prepareSearch(s.current, [original]);
  assert.equal(original.offeredFor(s.current).description, "original");
  assert.deepEqual(original.offeredFor(s.current).artwork, [{ size: 64, name: "original.png" }]);
  await s.select({ id, offer: { source: "store", commit: listing.commit } });
  const lateLook = s.calls[3];
  await act(() => s.current.refresh("store"));
  assert.deepEqual(original.rowsFor(s.current), []);
  assert.deepEqual(search.allFor(s.current), []);
  assert.ok(lateLook.signal.aborted);
  await lateLook.answer(listing);
  assert.equal(original.offeredFor(s.current), undefined);
  await s.calls[4].answer({ step: "done", changed: true });
  await s.calls[5].answer(inventory);
  const replaced = s.current.inventory.sources[0];
  await s.calls[6].answer({ ...installed, access: empty });
  assert.equal(s.current.page.isLookDeferred, true);
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Look", "Access", "Look", "Refresh", "List", "Access"]);
  await act(() => s.current.reload());
  await s.calls[7].answer(inventory);
  await s.calls[8].answer(listing);
  const current = s.current.inventory.sources[0];
  assert.deepEqual(current, initial);
  const fresh = prepareListings(current, "x86_64", [entry("beta", "fresh")]);
  const late = prepareListings(replaced, "x86_64", [entry("beta", "late")]);
  assert.equal(original.offeredFor(s.current), undefined);
  assert.deepEqual(late.rowsFor(s.current), []);
  assert.equal(late.offeredFor(s.current), undefined);
  assert.equal(fresh.offeredFor(s.current).description, "fresh");
  assert.deepEqual(search.allFor(s.current), []);
  assert.deepEqual(fresh.offeredFor(s.current).artwork, [{ size: 64, name: "fresh.png" }]);
  await act(() => s.current.reload());
  await s.calls[10].answer({ ...inventory, sources: [{ ...source, state: "off" }] });
  const disabled = prepareListings(s.current.inventory.sources[0], "x86_64", [entry("beta", "off")]);
  assert.deepEqual(disabled.rowsFor(s.current), []);
  assert.equal(disabled.offeredFor(s.current), undefined);
  assert.equal(fresh.offeredFor(s.current), undefined);
  assert.deepEqual(s.current.page.selection, page);
  assert.deepEqual(s.calls.slice(10).map(c => c.method), ["List", "Access"]);
});

test("search combines localized partial terms across fields and separates name prefixes from All Apps order", async t => {
  const s = await session(t, useStoreInventory);
  await s.calls[0].answer(inventory);
  const catalog = prepareListings(s.current.inventory.sources[0], "x86_64", [
    { ...entry("stable", "Retoucher les portraits"), name: "Éditeur 10", summary: "Ajuster les couleurs",
      publisher: "Atelier Lumière", categoryLabel: "Photo et vidéo" },
    { ...entry("stable", "Un autre éditeur", "org.example.Draw"), name: "Éditeur 2" },
    { bundle: "app/org.example.Bare/x86_64/stable" },
  ]);
  const search = prepareSearch(s.current, [catalog], "fr");
  const [ten, two, bare] = catalog.rowsFor(s.current);
  assert.deepEqual(search.matchesFor(s.current, "  ÉDI   lumiÈr\tVIDÉ  portR coul  stu "), [ten]);
  assert.deepEqual(search.matchesFor(s.current, "Éditeur"), [ten, two]);
  assert.deepEqual(search.matchesFor(s.current, "org.example.ba"), [bare]);
  assert.deepEqual(search.matchesFor(s.current, "undefined"), []);
  assert.equal(bare.publisher, undefined);
  assert.equal(bare.categoryLabel, undefined);
  assert.deepEqual(search.matchesFor(s.current, "   "), [ten, two, bare]);
  assert.deepEqual(search.allFor(s.current), [two, ten, bare]);
  assert.equal(search.allFor(s.current), search.allFor(s.current));
  assert.equal(s.calls.length, 1);
});

test("prefix priority spans sources without blending metadata or using the search branch for Look", async t => {
  const s = await session(t, useStoreInventory);
  await s.calls[0].answer({ ...inventory, sources: [source, { ...source, name: "other" }] });
  const [first, second] = s.current.inventory.sources;
  const a = prepareListings(first, "x86_64", [
    { ...entry("stable", "Audio mixer"), name: "Wave", publisher: "Lake" },
    { ...entry("beta", "Unlisted in search"), publisher: "River", categoryLabel: "Tools" },
  ]);
  const b = prepareListings(second, "x86_64", [
    { ...entry("stable", "Music"), name: "Audio Mixer", publisher: "Sea" },
  ]);
  const search = prepareSearch(s.current, [a, b]);
  const hits = search.matchesFor(s.current, "audio mix");
  assert.deepEqual(hits.map(hit => [hit.source, hit.id]), [["other", id], ["store", id]]);
  assert.deepEqual(search.matchesFor(s.current, "audio sea lake"), []);
  assert.deepEqual(search.matchesFor(s.current, "river"), []);
  assert.equal(s.calls.length, 1);
  const hit = hits[1];
  await s.select({ id: hit.id, offer: { source: hit.source } });
  await s.calls[1].answer(listing);
  assert.equal(a.offeredFor(s.current).publisher, "River");
  assert.equal(a.offeredFor(s.current).categoryLabel, "Tools");
  assert.equal(b.offeredFor(s.current), undefined);
  assert.equal(search.matchesFor(s.current, "lake")[0], hit);
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Look", "Access"]);
});

test("disagreeing publisher or category withholds both the row and the exact offer", async t => {
  const s = await session(t, useStoreInventory);
  await s.calls[0].answer(inventory);
  await s.select(page);
  await s.calls[1].answer(listing);
  const record = { ...entry("beta", "Studio"), publisher: "Lake", categoryLabel: "Music" };
  for (const change of [{ publisher: "Sea" }, { categoryLabel: "Audio" }]) {
    const catalog = prepareListings(s.current.inventory.sources[0], "x86_64", [record, { ...record, ...change }, record]);
    const search = prepareSearch(s.current, [catalog]);
    assert.deepEqual(search.matchesFor(s.current, "studio"), []);
    assert.deepEqual(search.allFor(s.current), []);
    assert.equal(catalog.offeredFor(s.current), undefined);
  }
});

test("search retires old, stale and disabled rows even with identical catalog paths and times", async t => {
  const s = await session(t, useStoreInventory);
  await s.calls[0].answer(inventory);
  const prepare = text => prepareListings(s.current.inventory.sources[0], "x86_64", [entry("stable", text)]);
  const old = prepare("old");
  const search = prepareSearch(s.current, [old]);
  assert.equal(search.matchesFor(s.current, "old").length, 1);
  await act(() => s.current.refresh("store"));
  assert.deepEqual(search.matchesFor(s.current, "old"), []);
  assert.deepEqual(search.allFor(s.current), []);
  await s.calls[1].answer({ step: "done", changed: true });
  await s.calls[2].answer(inventory);
  const fresh = prepare("fresh");
  const replaced = prepareSearch(s.current, [old, fresh]);
  assert.deepEqual(search.matchesFor(s.current, "old"), []);
  assert.deepEqual(replaced.matchesFor(s.current, "old"), []);
  assert.equal(replaced.matchesFor(s.current, "fresh").length, 1);
  await act(() => s.current.reload());
  await s.calls[3].answer({ ...inventory, sources: [{ ...source, state: "off" }] });
  assert.deepEqual(replaced.allFor(s.current), []);
  assert.deepEqual(prepareSearch(s.current, [prepare("disabled")]).matchesFor(s.current, "disabled"), []);
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Refresh", "List", "List"]);
});

test("equivalent spellings of É match within text and lead by name without changing the listing", async t => {
  const s = await session(t, useStoreInventory);
  await s.calls[0].answer(inventory);
  const catalog = prepareListings(s.current.inventory.sources[0], "x86_64", [
    { ...entry("stable", "Un éditeur"), name: "Studio" },
    { ...entry("stable", "Un e\u0301diteur", "org.example.Paint"), name: "Paint" },
    { ...entry("stable", "", "org.example.One"), name: "Éditeur" },
    { ...entry("stable", "", "org.example.Two"), name: "E\u0301diteur" },
  ]);
  const search = prepareSearch(s.current, [catalog], "fr");
  const [studio, paint, one, two] = catalog.rowsFor(s.current);
  for (const query of ["édi", "e\u0301di"]) {
    assert.deepEqual(search.matchesFor(s.current, query), [one, two, studio, paint]);
  }
  assert.deepEqual(search.matchesFor(s.current, "edi"), []);
  assert.equal(two.name, "E\u0301diteur");
  assert.equal(two.id, "org.example.Two");
  assert.equal(paint.description, "Un e\u0301diteur");
});

test("icon claims are per source and size, including branches hidden by search", async t => {
  const s = await session(t, useStoreInventory);
  await s.calls[0].answer({ ...inventory, sources: [source, { ...source, name: "other" }] });
  const [first, second] = s.current.inventory.sources;
  const shared = icon("org.example.Studio.desktop.png");
  const stable = { ...entry("stable", "Studio"), artwork: [shared, icon("release.png", 128)] };
  const beta = { ...entry("beta", "Studio"), artwork: [icon(shared.name, 128), shared] };
  const duplicate = { ...beta, artwork: [{ ...shared, scale: 1 }, ...beta.artwork.toReversed()] };
  const elsewhere = prepareListings(second, "x86_64", [stable]);
  await s.select(page);
  await s.calls[1].answer(listing);
  for (const records of [[stable, beta, duplicate], [duplicate, beta, stable]]) {
    const catalog = prepareListings(first, "x86_64", records);
    const search = prepareSearch(s.current, [catalog, elsewhere]);
    const [local, other] = search.matchesFor(s.current, "Studio");
    assert.deepEqual(local.artwork, [{ size: 128, name: "release.png" }]);
    assert.deepEqual(other.artwork, [{ size: 64, name: shared.name }, { size: 128, name: "release.png" }]);
    assert.deepEqual(catalog.offeredFor(s.current).artwork, [{ size: 128, name: shared.name }]);
    assert.equal(elsewhere.offeredFor(s.current), undefined);
  }
  assert.deepEqual(s.calls.map(call => call.method), ["List", "Look", "Access"]);
});

test("an ambiguous size, remote art and unsafe local names leave the other size usable", async t => {
  const s = await session(t, useStoreInventory);
  await s.calls[0].answer(inventory);
  const source = s.current.inventory.sources[0];
  const record = entry("stable", "Studio");
  const cached = icon("listed.desktop.png", 128);
  const invalid = [
    { ...icon("remote.png"), type: "remote" }, { ...icon("stock.png"), type: "stock" },
    icon(["array.png"]), icon("small.png", 48), { ...icon("double.png"), scale: 2 }, { ...icon("zero.png"), scale: 0 },
    { ...icon("rectangle.png"), height: 128 },
    ...["", ".", "..", "/app.png", "a/b.png", "a\\b.png", "../app.png", "a\0.png", "a\n.png", "a.svg",
      "https://example.invalid/p.png", "%2e%2e.png", "a".repeat(252) + ".png"].map(name => icon(name)),
  ];
  for (const artwork of [[], undefined, invalid]) {
    const catalog = prepareListings(source, "x86_64", [{ ...record, artwork }]);
    assert.deepEqual(catalog.rowsFor(s.current)[0].artwork, []);
  }
  const variants = [icon("one.png"), icon("two.png"), cached, ...invalid];
  for (const artwork of [variants, variants.toReversed()]) {
    const catalog = prepareListings(source, "x86_64", [{ ...record, artwork }]);
    assert.deepEqual(catalog.rowsFor(s.current)[0].artwork, [{ size: 128, name: cached.name }]);
  }
});

test("a conflicting duplicate still claims its shared file, unlike another architecture", async t => {
  const s = await session(t, useStoreInventory);
  await s.calls[0].answer(inventory);
  await s.select(page);
  await s.calls[1].answer(listing);
  const common = icon("shared.png");
  const stable = { ...entry("stable", "Studio"), artwork: [common] };
  const beta = { ...entry("beta", "Trial"), artwork: [common, icon("large.png", 128)] };
  const arm = { ...entry("beta", "Arm", id, "aarch64"), artwork: [icon("large.png", 128)] };
  const records = [stable, { ...stable, artwork: [] }, beta, arm];
  for (const entries of [records, records.toReversed()]) {
    const catalog = prepareListings(s.current.inventory.sources[0], "x86_64", entries);
    assert.deepEqual(catalog.rowsFor(s.current), []);
    assert.deepEqual(catalog.offeredFor(s.current).artwork, [{ size: 128, name: "large.png" }]);
  }
});

test("two app IDs in one catalog cannot both claim the same file", async t => {
  const s = await session(t, useStoreInventory);
  await s.calls[0].answer(inventory);
  const catalog = prepareListings(s.current.inventory.sources[0], "x86_64", [
    entry("stable", "shared"), entry("stable", "shared", "org.example.Other"),
  ]);
  assert.deepEqual(catalog.rowsFor(s.current).map(row => row.artwork), [[], []]);
});

function iconCatalog() {
  const inventory = appsService.list.read({ apps: [], sources: [source] });
  const store = { inventory, isStale: false };
  const catalog = prepareListings(inventory.sources[0], "x86_64", [
    ...["Studio", "Brush", "Pen", "Paint"].map(name => ({
      ...entry("stable", name, "org.example." + name), name, summary: name.startsWith("P") ? "drawing" : undefined,
      artwork: [icon(name + ".png"), icon(name + ".png", 128)],
    })),
    { ...entry("beta", "trial"), artwork: [icon("trial.png"), icon("trial.png", 128)] },
    { name: "Bare", bundle: "app/org.example.Bare/x86_64/stable" },
  ]);
  const search = prepareSearch(store, [catalog]);
  const select = (branch, commit) => ({
    ...store, page: { source: inventory.sources[0], offered: { kind: "done", value: appsService.look.read({ ...listing, branch, commit }) } },
  });
  return { store, catalog, select, rows: search.allFor(store), matches: query => search.matchesFor(store, query) };
}

async function iconSession(t) {
  const calls = [];
  const views = [];
  let active = 0;
  let peak = 0;
  function read(row, variant, target, signal) {
    const { promise, resolve, reject } = Promise.withResolvers();
    peak = Math.max(peak, ++active);
    const image = { releases: 0, release() { this.releases++; } };
    calls.push({
      row, variant, target, signal, image,
      answer: () => act(async () => resolve(image)),
      miss: () => act(async () => resolve(undefined)),
      fail: () => act(async () => reject(new Error("unavailable"))),
    });
    return promise.finally(() => { active--; });
  }
  function Probe({ store, visible, catalog, reader }) {
    views.push(useStoreIcons(store, visible, catalog, reader));
    return null;
  }
  let root;
  t.after(async () => {
    await act(() => root.unmount());
    assert.ok(peak <= 2);
    assert.equal(active, 0);
  });
  return {
    calls,
    get current() { return views.at(-1); },
    async show({ store, catalog }, visible, reader = read) {
      const before = views.length;
      const tree = createElement(StrictMode, {}, createElement(Probe, { store, visible, catalog, reader }));
      await act(() => { if (root) root.update(tree); else root = create(tree); });
      return views[before];
    },
    close: () => act(() => root.unmount()),
  };
}

test("only visible icons load, first available appears, overlap survives query and scroll", async t => {
  const s = await iconSession(t);
  const c = iconCatalog();
  const [bare, brush, paint, pen, studio] = c.rows;
  await s.show(c, [bare, brush, paint, pen, brush]);
  const [first, second] = s.calls;
  assert.deepEqual(s.calls.map(call => call.row), [brush, paint]);
  assert.equal(first.target, 64);
  assert.equal(first.variant.size, 64);
  await second.answer();
  assert.deepEqual([...s.current.results], [[paint, second.image]]);
  const third = s.calls[2];
  assert.equal(third.row, pen);
  const changed = await s.show(c, c.matches("drawing"));
  assert.equal(changed.results.get(paint), second.image);
  await s.show(c, [pen, paint]);
  assert.equal(first.signal.aborted, true);
  assert.equal(third.signal.aborted, false);
  assert.equal(s.calls.length, 3);
  const next = await s.show(c, [studio]);
  assert.equal(next.results.size, 0);
  assert.equal(second.image.releases, 1);
  assert.equal(s.calls.length, 3);
  await s.show(c, [brush]);
  await first.answer();
  assert.equal(first.image.releases, 1);
  assert.deepEqual(s.calls.map(call => call.row), [brush, paint, pen, brush]);
  assert.equal(s.current.results.size, 0);
  await third.miss();
  await s.calls[3].answer();
  assert.equal(s.current.results.get(brush), s.calls[3].image);
  await s.close();
  assert.equal(s.calls[3].image.releases, 1);
  assert.equal(second.image.releases, 1);
});

test("open app uses the exact offer and prefers 128, then its own smaller variant", async t => {
  const s = await iconSession(t);
  const c = iconCatalog();
  const beta = { ...c, store: c.select("beta", "one") };
  const [studio] = c.matches("Studio");
  await s.show(beta, [studio]);
  const [large, row] = s.calls;
  assert.equal(large.variant.name, "trial.png");
  assert.equal(large.variant.size, 128);
  assert.equal(row.variant.name, "Studio.png");
  await large.miss();
  const small = s.calls[2];
  assert.equal(small.variant.size, 64);
  assert.equal(small.target, 128);
  await small.answer();
  await row.answer();
  assert.equal(s.current.page, small.image);
  await s.show(beta, [studio]);
  assert.equal(s.calls.length, 3);
  const changed = await s.show({ ...c, store: c.select("beta", "two") }, [studio]);
  assert.equal(changed.page, undefined);
  assert.equal(small.image.releases, 1);
  assert.equal(changed.results.get(studio), row.image);
  await s.show({ ...c, store: c.select("stable", "three") }, []);
  assert.equal(row.image.releases, 1);
  assert.equal(s.calls[4].variant.name, "Studio.png");
  await s.show(beta, []);
  assert.equal(s.calls.length, 5);
  await s.calls[3].answer();
  assert.equal(s.calls[3].image.releases, 1);
  assert.equal(s.current.page, undefined);
  await s.calls[4].miss();
  await s.calls[5].answer();
  assert.equal(s.current.page, s.calls[5].image);
  const fresh = iconCatalog();
  const replaced = await s.show({ ...fresh, store: fresh.select("beta", "one") }, [studio]);
  assert.equal(replaced.page, undefined);
  assert.equal(s.calls[5].image.releases, 1);
  assert.equal(s.calls.length, 7);
  await s.close();
  assert.equal(s.calls[6].signal.aborted, true);
  await s.calls[6].answer();
  assert.equal(s.calls[6].image.releases, 1);
});

test("inventory replacement, a stale list and missing or failed reads leave no borrowed image", async t => {
  const s = await iconSession(t);
  const c = iconCatalog();
  const rows = c.matches("Studio");
  await s.show(c, rows);
  await s.calls[0].answer();
  const next = iconCatalog();
  const first = await s.show(next, rows);
  assert.equal(first.results.size, 0);
  assert.equal(s.calls[0].image.releases, 1);
  assert.equal(s.calls.length, 1);
  const fresh = next.matches("Studio");
  await s.show(next, fresh);
  await s.calls[1].miss();
  assert.equal(s.calls[2].variant.size, 128);
  assert.equal(s.calls[2].target, 64);
  await s.calls[2].miss();
  await s.show(next, fresh);
  assert.equal(s.calls.length, 3);
  await s.show(next, next.matches("Brush"));
  await s.calls[3].fail();
  await s.show(next, fresh);
  await s.calls[4].answer();
  const stale = await s.show({ ...next, store: { ...next.store, isStale: true } }, fresh);
  assert.equal(stale.results.size, 0);
  assert.equal(s.calls[4].image.releases, 1);
});

test("a replacement reader cannot inherit a borrowed image or an earlier read", async t => {
  const s = await iconSession(t);
  const c = iconCatalog();
  const visible = c.rows.slice(1, 3);
  await s.show(c, visible);
  await s.calls[0].answer();
  const missing = async () => undefined;
  const first = await s.show(c, visible, missing);
  assert.equal(first.results.size, 0);
  assert.equal(s.calls[0].image.releases, 1);
  assert.equal(s.calls[1].signal.aborted, true);
  await s.calls[1].answer();
  assert.equal(s.calls[1].image.releases, 1);
  assert.equal(s.current.results.size, 0);
});

function catalogSession(t) {
  const calls = [];
  const views = [];
  let active = 0;
  let peak = 0;
  function read(origin, architecture, signal, locale) {
    const { promise, resolve, reject } = Promise.withResolvers();
    peak = Math.max(peak, ++active);
    calls.push({
      origin, architecture, signal, locale,
      answer: entries => act(async () => resolve(entries)),
      fail: () => act(async () => reject(new Error("unavailable"))),
    });
    return promise.finally(() => { active--; });
  }
  function Probe({ store, architecture, reader, locale, query }) {
    views.push(useStoreCatalogs(store, { isStale: false, isCurrent: () => true }, architecture, reader, locale, query));
    return null;
  }
  let root;
  t.after(async () => {
    await act(() => root.unmount());
    assert.ok(peak <= 2);
    assert.equal(active, 0);
  });
  return {
    calls,
    get current() { return views.at(-1); },
    async show(store, architecture = "x86_64", reader = read, locale = "fr", query = "") {
      const before = views.length;
      const tree = createElement(StrictMode, {}, createElement(Probe, { store, architecture, reader, locale, query }));
      await act(() => { if (root) root.update(tree); else root = create(tree); });
      return views[before];
    },
    close: () => act(() => root.unmount()),
  };
}

test("complete sources appear as they finish in List order, including empty, missing and failed catalogs", async t => {
  const c = catalogSession(t);
  const sources = ["first", "second", "empty", "gone", "broken"].map(name => ({ ...source, name }));
  sources.push({ ...source, name: "off", state: "off" },
    { ...source, name: "absent", catalogue: undefined, catalogue_missing: "never-fetched" });
  const store = { inventory: appsService.list.read({ apps: [], sources }), isStale: false };
  const first = await c.show(store);
  assert.deepEqual(first.sources.map(item => item.kind), ["loading", "loading", "loading", "loading", "loading", "missing"]);
  assert.equal(c.calls.length, 2);
  await c.calls[1].answer([entry("stable", "second")]);
  const [second] = c.current.search.matchesFor(store, "");
  assert.equal(second.origin, store.inventory.sources[1]);
  await c.calls[2].answer([]);
  await c.calls[3].answer(undefined);
  await c.calls[4].fail();
  assert.deepEqual(c.current.sources.map(item => item.kind), ["loading", "ready", "ready", "missing", "failed", "missing"]);
  assert.deepEqual(c.current.sources[2].catalog.rowsFor(store), []);
  assert.deepEqual(c.current.search.allFor(store), [second]);
  await c.calls[0].answer([entry("stable", "first")]);
  const rows = c.current.search.matchesFor(store, "");
  assert.deepEqual(rows.map(row => row.source), ["first", "second"]);
  assert.equal(rows[1], second);
  assert.equal(c.calls.length, 5);
  assert.ok(c.calls.every((call, i) => call.origin === store.inventory.sources[i] && call.locale === "fr"));
});

test("wait for a catalog from this source before reading its folder", async t => {
  const c = catalogSession(t);
  const old = { ...source, mark: "changed" };
  const unknown = { ...source, name: "unknown", catalogue: { ...source.catalogue, source_mark: undefined } };
  const good = { ...source, name: "good" };
  const read = first => ({ inventory: appsService.list.read({ apps: [], sources: [first, unknown, good] }),
    isStale: false, isCurrent: () => true });
  await c.show(read(old));
  assert.deepEqual(c.calls.map(call => call.origin.name), ["good"]);
  await c.calls[0].answer([entry("stable", "independent")]);
  const before = c.current;
  assert.deepEqual(before.matches.map(row => row.source), ["good"]);
  await c.show(read({ ...old, catalogue: { ...old.catalogue, source_mark: "changed" } }));
  assert.equal(before.selectionFor(before.matches[0]), undefined);
  await c.calls[1].answer([entry("stable", "fresh")]);
  await c.calls[2].answer([entry("stable", "independent")]);
  assert.deepEqual(c.current.matches.map(row => row.source), ["store", "good"]);
});

test("late catalogs match a full sort and preserve every earlier result", async t => {
  const c = catalogSession(t);
  const sources = ["first", "middle", "empty", "broken", "last"].map(name => ({ ...source, name }));
  const store = { inventory: appsService.list.read({ apps: [], sources }), isStale: false };
  await c.show(store);
  const batch = ["Sketch 10", "Éditeur", "Sketch 2", "E\u0301diteur", "Sketch 02", "Sketch 2"].map((name, index) => ({
    ...entry("stable", "editor", id + index), name,
  }));
  const snapshots = [];
  const read = search => [
    search.allFor(store),
    ...["", "éditeur", "sketch 2", "editor"].map(query => search.matchesFor(store, query)),
  ];
  for (const index of [1, 2, 3, 4, 0]) {
    if (index === 3) await c.calls[index].fail();
    else await c.calls[index].answer(index === 2 ? [] : batch);
    const catalogs = c.current.sources.flatMap(item => item.kind === "ready" ? [item.catalog] : []);
    snapshots.push([c.current.search, read(prepareSearch(store, catalogs, "fr"))]);
    for (const [published, expected] of snapshots) {
      const actual = read(published);
      expected.forEach((rows, i) => {
        assert.equal(actual[i].length, rows.length);
        rows.forEach((row, j) => assert.equal(actual[i][j], row));
      });
    }
  }
  assert.deepEqual(c.current.search.matchesFor(store, "éditeur").map(row => row.source),
    ["first", "first", "middle", "middle", "last", "last"]);
});

test("a new language prepares all search keys again without changing an earlier search", async t => {
  const c = catalogSession(t);
  const sources = [source, { ...source, name: "second" }];
  const store = { inventory: appsService.list.read({ apps: [], sources }), isStale: false };
  const rows = [{ ...entry("stable", "Édition"), name: "ISPARTA" }];
  await c.show(store);
  await c.calls[1].answer(rows);
  const partial = c.current.search;
  await c.calls[0].answer(rows);
  const first = c.current.search;
  const matches = (search, text) => search.matchesFor(store, text).map(row => row.source);
  assert.deepEqual(matches(partial, "isparta"), ["second"]);
  assert.deepEqual(matches(first, "isparta"), ["store", "second"]);

  assert.equal((await c.show(store, "x86_64", undefined, "tr")).search, undefined);
  await c.calls[2].answer(rows);
  await c.calls[3].answer(rows);
  assert.deepEqual(matches(c.current.search, "isparta"), []);
  assert.deepEqual(matches(c.current.search, "ısparta e\u0301dition"), ["store", "second"]);
  assert.deepEqual(matches(c.current.search, "edition"), []);
  assert.deepEqual(matches(partial, "isparta"), ["second"]);
  assert.deepEqual(matches(first, "ısparta"), []);
});

test("a held search result follows the exact listing across a same-ID reorder and leaves the build to Look", async t => {
  const s = await session(t, useStoreInventory);
  const c = catalogSession(t);
  await s.calls[0].answer(available);
  const show = () => c.show(s.current, "x86_64", undefined, "en", "paint");
  await show();
  await c.calls[1].answer([entry("stable", "paint"), entry("beta", "preview")]);
  const { matches, selectionFor } = c.current;
  const [row] = matches;
  assert.equal(selectionFor({ ...row }), undefined);
  await c.calls[0].answer([entry("stable", "paint")]);
  assert.deepEqual(c.current.matches.map(item => item.source), ["store", "second"]);
  assert.deepEqual(matches, [row]);
  assert.equal(c.current.matches[1], row);
  const selected = selectionFor(row);
  assert.deepEqual(selected, { id, sourceMark: "source", offer: { source: "second" } });
  const published = c.current.matches;
  await s.select(selected);
  assert.deepEqual(s.calls[1].parameters, { id, source: "second" });
  await s.calls[1].answer({ ...listing, source: "second" });
  await show();
  assert.equal(c.current.matches, published);
  assert.equal(c.current.pageCatalog.offeredFor(s.current).description, "preview");
  assert.equal(selectionFor(row), undefined);
});

test("a search action expires across query, language and reader changes, and on close", async t => {
  const s = await session(t, useStoreInventory);
  const c = catalogSession(t);
  await s.calls[0].answer({ apps: [], sources: [source] });
  const show = (query, locale = "en", reader) => c.show(s.current, "x86_64", reader, locale, query);
  const entries = [entry("stable", "paint")];
  await show("paint");
  await c.calls[0].answer(entries);
  const { matches: [row], selectionFor } = c.current;
  const choice = { id, sourceMark: "source", offer: { source: "store" } };
  assert.deepEqual(selectionFor(row), choice);
  await show("audio");
  assert.deepEqual(c.current.matches, []);
  assert.equal(selectionFor(row), undefined);
  assert.equal(c.current.selectionFor(row), undefined);
  await show("");
  const cleared = c.current.selectionFor;
  assert.deepEqual(cleared(row), choice);
  await show("paint");
  assert.equal(selectionFor(row), undefined);
  assert.equal(cleared(row), undefined);
  const restored = c.current.selectionFor;
  assert.deepEqual(restored(row), choice);
  assert.equal(c.calls.length, 1);
  await show("paint", "fr");
  assert.equal(restored(row), undefined);
  await c.calls[1].answer(entries);
  const translated = c.current;
  assert.equal(translated.selectionFor(row), undefined);
  assert.deepEqual(translated.selectionFor(translated.matches[0]), choice);
  await show("paint", "fr", async () => entries);
  assert.equal(translated.selectionFor(translated.matches[0]), undefined);
  assert.equal(c.current.selectionFor(translated.matches[0]), undefined);
  const latest = c.current;
  assert.deepEqual(latest.selectionFor(latest.matches[0]), choice);
  await c.close();
  assert.equal(latest.selectionFor(latest.matches[0]), undefined);
});

for (const action of ["reload", "refresh"]) {
  test(`a ${action} retires a search press before rendering the stale inventory`, async t => {
    const s = await session(t, useStoreInventory);
    const c = catalogSession(t);
    await s.calls[0].answer({ apps: [], sources: [source] });
    await c.show(s.current);
    await c.calls[0].answer([entry("stable", "paint")]);
    const { matches: [row], selectionFor } = c.current;
    assert.deepEqual(selectionFor(row), { id, sourceMark: "source", offer: { source: "store" } });
    await act(() => {
      if (action === "refresh") s.current.refresh("store");
      else s.current.reload();
      assert.equal(selectionFor(row), undefined);
    });
    await c.show(s.current);
    assert.deepEqual(c.current.matches, []);
    if (action === "refresh") await s.calls[1].answer({ step: "done", changed: true });
    await s.calls.at(-1).answer({ apps: [], sources: [{ ...source, state: "off" }] });
    await c.show(s.current);
    assert.equal(selectionFor(row), undefined);
    assert.equal(c.current.selectionFor(row), undefined);
    assert.deepEqual(c.current.matches, []);
  });
}

test("page and icon use the offered branch while query and selection changes reuse the catalogs", async t => {
  const s = await session(t, useStoreInventory);
  const c = catalogSession(t);
  const icons = await iconSession(t);
  await s.calls[0].answer({ apps: [], sources: [source, { ...source, name: "second" }] });
  await c.show(s.current);
  await c.calls[1].answer([entry("beta", "other")]);
  await s.select(page);
  await s.calls[1].answer(listing);
  await c.show(s.current);
  assert.equal(c.current.pageCatalog, undefined);
  await c.calls[0].answer([entry("stable", "release"), entry("beta", "trial")]);
  const { search, pageCatalog } = c.current;
  const [row] = search.matchesFor(s.current, "release");
  assert.equal(row.branch, "stable");
  assert.deepEqual(search.matchesFor(s.current, "trial"), []);
  assert.equal(pageCatalog.offeredFor(s.current).description, "trial");
  await icons.show({ store: s.current, catalog: pageCatalog }, [row]);
  assert.deepEqual(icons.calls.map(call => call.variant.name), ["trial.png", "release.png"]);
  assert.ok(icons.calls.every(call => call.row.origin === s.current.page.source));
  await icons.calls[0].answer();
  await icons.calls[1].answer();
  await s.select({ id, offer: { source: "second" } });
  assert.equal((await c.show(s.current)).pageCatalog.offeredFor(s.current), undefined);
  await s.calls[2].answer({ ...listing, source: "second" });
  await c.show(s.current);
  assert.equal(c.current.pageCatalog.offeredFor(s.current).description, "other");
  assert.equal(c.current.search, search);
  assert.equal(c.calls.length, 2);
  assert.deepEqual(s.calls.map(call => call.method), ["List", "Look", "Look"]);
});

for (const reason of ["not-listed", "no-catalogue"]) {
  test(`a ${reason} offer withdraws the page details and icon, keeping the search result`, async t => {
    const s = await session(t, useStoreInventory);
    const c = catalogSession(t);
    const icons = await iconSession(t);
    await s.calls[0].answer({ apps: [], sources: [source] });
    await c.show(s.current);
    await c.calls[0].answer([entry("beta", "earlier")]);
    const { search } = c.current;
    const [row] = search.matchesFor(s.current, "earlier");
    async function visit(answer) {
      await s.select(undefined);
      await s.select(page);
      await s.calls.at(-1).answer(answer);
      const { pageCatalog } = await c.show(s.current);
      assert.equal(c.current.search, search);
      assert.equal(search.matchesFor(s.current, "earlier")[0], row);
      const first = await icons.show({ store: s.current, catalog: pageCatalog }, [row]);
      assert.equal(first.page, undefined);
      return pageCatalog.offeredFor(s.current);
    }

    // A valid entry can have no name, publisher or version.
    const sparse = { ...listing, name: undefined, version: undefined,
      name_missing: "not-listed", developer_missing: "not-listed", version_missing: "not-given" };
    const missing = { ...sparse, name_missing: reason, developer_missing: reason, version_missing: reason };
    assert.equal(await visit(sparse), row);
    const [large, small] = icons.calls;
    await small.answer();
    await large.answer();
    assert.equal(icons.current.page, large.image);

    assert.equal(await visit(missing), undefined);
    assert.equal(large.image.releases, 1);
    assert.equal(icons.current.results.get(row), small.image);
    assert.equal(icons.calls.length, 2);

    assert.equal(await visit({ ...listing, name: "Atelier" }), row);
    const late = icons.calls[2];
    assert.equal(await visit(missing), undefined);
    assert.ok(late.signal.aborted);
    assert.equal(await visit(sparse), row);
    const restored = icons.calls[3];
    await restored.answer();
    await late.answer();
    assert.equal(late.image.releases, 1);
    assert.equal(icons.current.page, restored.image);
    assert.equal(icons.current.results.get(row), small.image);
    assert.deepEqual(icons.calls.map(call => call.target), [128, 64, 128, 128]);
    assert.equal(c.calls.length, 1);
    assert.deepEqual(s.calls.map(call => call.method), ["List", "Look", "Look", "Look", "Look", "Look"]);
  });
}

test("a refresh retires completed and pending catalogs before a same-path List replaces them", async t => {
  const s = await session(t, useStoreInventory);
  const c = catalogSession(t);
  const list = { apps: [], sources: [source, { ...source, name: "slow" }] };
  await s.calls[0].answer(list);
  await c.show(s.current);
  await c.calls[0].answer([entry("stable", "old")]);
  assert.equal(c.current.search.allFor(s.current).length, 1);
  await act(() => s.current.refresh("store"));
  const stale = await c.show(s.current);
  assert.equal(stale.search, undefined);
  assert.deepEqual(stale.sources, []);
  assert.ok(c.calls.every(call => call.signal.aborted));
  await s.calls[1].answer({ step: "done", changed: true });
  await s.calls[2].answer(list);
  assert.equal((await c.show(s.current)).search, undefined);
  assert.equal(c.calls.length, 3);
  assert.deepEqual(c.calls[0].origin, c.calls[2].origin);
  assert.notEqual(c.calls[0].origin, c.calls[2].origin);
  await c.calls[1].answer([entry("stable", "late")]);
  assert.equal(c.current.search, undefined);
  await c.calls[2].answer([entry("stable", "fresh")]);
  assert.deepEqual(c.current.search.allFor(s.current).map(row => row.description), ["fresh"]);
  await c.close();
  assert.equal(c.calls[3].signal.aborted, true);
  await c.calls[3].answer([entry("stable", "after-close")]);
  assert.equal(c.calls.length, 4);
});

test("only the latest architecture and reader take freed slots, even with two old reads draining", async t => {
  const c = catalogSession(t);
  const sources = [source, { ...source, name: "second" }, { ...source, name: "third" }];
  const store = { inventory: appsService.list.read({ apps: [], sources }), isStale: false };
  await c.show(store);
  await c.show(store, "aarch64");
  await c.show(store);
  await c.show(store, "aarch64");
  assert.equal(c.calls.length, 2);
  assert.ok(c.calls.every(call => call.signal.aborted));
  await c.calls[0].fail();
  assert.equal(c.calls[2].architecture, "aarch64");
  await c.calls[2].answer([entry("stable", "wrong"), entry("stable", "arm", id, "aarch64")]);
  assert.deepEqual(c.current.search.allFor(store).map(row => row.description), ["arm"]);
  const replacement = async () => [entry("stable", "replacement")];
  const first = await c.show(store, "x86_64", replacement);
  assert.equal(first.search, undefined);
  assert.equal(c.calls[3].signal.aborted, true);
  await c.calls[1].answer([entry("stable", "late")]);
  await c.calls[3].answer([entry("stable", "late", id, "aarch64")]);
  assert.deepEqual(c.current.search.allFor(store).map(row => row.description), Array(3).fill("replacement"));
});

test("a replaced reader hides its results immediately, and closing retires the remaining queue", async t => {
  const c = catalogSession(t);
  const sources = [source, { ...source, name: "slow" }, { ...source, name: "later" }];
  const store = { inventory: appsService.list.read({ apps: [], sources }), isStale: false };
  await c.show(store);
  await c.calls[0].answer([entry("stable", "old")]);
  assert.equal(c.current.search.allFor(store).length, 1);
  const calls = [];
  const pending = Promise.withResolvers();
  const first = await c.show(store, "x86_64", (source, _, signal) => {
    calls.push({ source, signal });
    return pending.promise;
  });
  assert.equal(first.search, undefined);
  assert.deepEqual(first.sources.map(item => item.kind), ["loading", "loading", "loading"]);
  assert.ok(c.calls.every(call => call.signal.aborted));
  assert.equal(calls.length, 0);
  await c.calls[1].fail();
  assert.equal(calls.length, 1);
  assert.equal(calls[0].source, store.inventory.sources[0]);
  await c.close();
  assert.equal(calls[0].signal.aborted, true);
  await c.calls[2].answer([]);
  await act(async () => pending.resolve([]));
  assert.equal(calls.length, 1);
});

const group = { job: "group", kind: "update_all", id_missing: "many", by: "person", step: "waiting" };
const groupDone = { ...group, step: "done", changed: true, restart: false };
const part = { ...selectedJob, kind: "update", job: "part", step: "failed", error: "Offline" };

async function updates(t) {
  const s = await session(t, useStoreUpdates, 2);
  await s.select(page);
  await s.calls[0].answer(available);
  assert.equal(s.current.updateAll, undefined);
  await s.calls[1].progress(snapshot());
  return s;
}

async function lostReceipts(t, first = "Install") {
  const s = await installing(t, 0, useActionsAndUpdates);
  const calls = method => s.calls.filter(c => c.method === method);
  const { install, updates } = s.current;
  const press = () => { install(); updates.updateAll(); };
  await act(press);
  const other = first === "Install" ? "UpdateAll" : "Install";
  for (const method of [first, other]) {
    await calls(method)[0].finish({ kind: "unknown", reason: "closed" });
  }
  assert.equal(calls("Watch").length, 2);
  return { s, calls, press };
}

test("T508 lost Install and Update All receipts take turns beside the live Watch and survive Busy", async t => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const { s, calls, press } = await lostReceipts(t);
  const busy = { kind: "failed", error: "com.rougeos.Apps.Busy", parameters: {} };
  await calls("Watch")[1].finish(busy);
  assert.equal(calls("Watch").length, 3);
  await calls("Watch")[2].finish(busy);
  await act(() => t.mock.timers.tick(60_000));
  assert.equal(calls("Watch").length, 3);
  assert.equal(s.current.request.isPending, true);
  assert.equal(s.current.updates.request.isPending, true);
  assert.equal(s.current.install, undefined);
  assert.equal(s.current.updates.updateAll, undefined);
  await act(s.current.store.reload);
  await calls("List").at(-1).finish(busy);
  assert.deepEqual(s.current.store.failure, busy);
  assert.equal(s.current.store.isStale, true);
  assert.equal(calls("Watch").length, 3);
  await act(s.current.store.reload);
  await calls("List").at(-1).answer(available);
  assert.equal(calls("Watch").length, 4);
  await calls("Watch")[3].answer(snapshot());
  assert.equal(s.current.request.isPending, false);
  assert.equal(s.current.updates.request.isPending, true);
  assert.equal(calls("Watch").length, 5);
  await calls("Watch")[4].answer(snapshot());
  await calls("List").at(-1).answer(available);
  assert.equal(s.current.updates.request.isPending, false);
  assert.equal(s.current.store.isStale, false);
  assert.equal(s.current.store.page.isLookDeferred, true);
  assert.equal(calls("Watch")[0].signal.aborted, false);
  await act(press);
  assert.equal(calls("Install").length, 1);
  assert.equal(calls("UpdateAll").length, 1);
});

test("T508 an active group retires its queued receipt check without stopping an app's check", async t => {
  const { s, calls } = await lostReceipts(t);
  const [live, app] = calls("Watch");
  await live.progress(snapshot(group));
  assert.equal(app.signal.aborted, false);
  await app.answer(snapshot(group));
  assert.equal(calls("Watch").length, 2);
  assert.equal(s.current.request.isPending, false);
  assert.equal(s.current.updates.request.isPending, true);
  await live.progress(snapshot(groupDone));
  await calls("List").at(-1).answer(available);
  await calls("Watch")[2].answer(snapshot(groupDone));
  assert.equal(s.current.updates.request.isPending, false);
  assert.equal(s.current.updates.job, undefined);
  assert.equal(calls("UpdateAll").length, 1);
});

test("T508 aborting the first check frees one turn even when its answer arrives late", async t => {
  const { s, calls } = await lostReceipts(t, "UpdateAll");
  const [live, first] = calls("Watch");
  await live.progress(snapshot(group));
  assert.ok(first.signal.aborted);
  const app = calls("Watch")[2];
  await live.progress(snapshot());
  await first.answer(snapshot());
  assert.equal(calls("Watch").length, 3);
  assert.equal(s.current.updates.request.isPending, true);
  assert.equal(s.current.request.isPending, true);
  await app.answer(snapshot());
  assert.equal(calls("Watch").length, 4);
  assert.equal(s.current.request.isPending, false);
  await calls("Watch")[3].answer(snapshot());
  assert.equal(s.current.updates.request.isPending, false);
  assert.equal(calls("Install").length, 1);
  assert.equal(calls("UpdateAll").length, 1);
});

for (const target of ["Install", "UpdateAll"]) {
  for (const order of ["busy first", "end first", "active and end together"]) {
    test(`T1344 ${target} rechecks once after a lost receipt, ${order}`, async t => {
      const isGroup = target === "UpdateAll";
      const s = isGroup ? await updates(t) : await twoDetails(t, page, available);
      const active = isGroup ? group : selectedJob;
      const ended = isGroup ? groupDone : completed;
      const other = { ...completed, id: "org.example.Other", job: "other" };
      const watch = s.calls[1];
      const calls = method => s.calls.filter(c => c.method === method);
      await act(isGroup ? s.current.updateAll : s.current.install);
      await s.calls.at(-1).finish({ kind: "unknown", reason: "closed" });
      const first = s.calls.at(-1);
      assert.equal(first.method, "Watch");
      if (order !== "end first") await first.answer(snapshot(active));

      await watch.progress(snapshot(other));
      assert.equal(s.calls.at(-1), first);
      assert.equal(first.signal.aborted, false);
      await act(() => {
        if (order === "active and end together") watch.deliver(snapshot(active, other));
        watch.deliver(snapshot(ended, other));
      });
      if (isGroup) await calls("List").at(-1).answer(available);
      if (order === "end first") {
        assert.ok(first.signal.aborted);
        await first.answer(snapshot(active));
      }
      const fresh = calls("Watch").at(-1);
      assert.notEqual(fresh, first);
      assert.equal(s.current.request.isPending, true);
      await watch.progress({ ...snapshot(ended, other), updates: "off" });
      assert.equal(fresh.signal.aborted, false);
      await fresh.answer(snapshot(ended, other));
      if (!isGroup) for (const read of calls("List").slice(2)) await read.answer(available);
      for (const view of isGroup ? [s.current] : [s.current, s.peer]) {
        assert.equal(view.request.reply.kind, "unknown");
        assert.equal(view.request.isPending, false);
        assert.equal(view.job, undefined);
        assert.equal(view.cancel, undefined);
      }
      await watch.progress(snapshot());
      assert.equal(calls("List").length, isGroup ? 2 : 4);
      assert.equal(calls("Watch").length, 3);
      assert.equal(calls(target).length, 1);
      assert.equal(calls("Cancel").length, 0);
    });
  }
}

for (const first of ["receipt", "completion"]) {
  test(`T1337 one group survives its readers and retains individual failures, ${first} first`, async t => {
    const s = await updates(t);
    const [a, b] = s.readers;
    const stale = a.at(-1).updateAll;
    await act(() => { stale(); b.at(-1).updateAll(); });
    const [, watch, start] = s.calls;
    assert.equal(start.method, "UpdateAll");
    assert.deepEqual(start.parameters, {});
    await s.select(undefined);
    assert(!watch.signal.aborted && !start.signal.aborted);
    if (first === "receipt") await start.answer({ job: group.job });
    await watch.progress(snapshot({ ...group, step: "downloading", percent: 33 }, part));
    await s.select(page);
    const shared = { ...groupDone, kind: "update", job: "shared", id_missing: "shared" };
    const ended = snapshot(groupDone, shared, part, selectedJob);
    await watch.progress(ended);
    assert.equal(s.calls.at(-1).method, "List");
    await s.calls.at(-1).answer(currentList);
    if (first === "completion") await start.answer({ job: group.job });
    await watch.progress(ended);
    await act(stale);
    assert.equal(s.current.request.isPending, false);
    assert.equal(s.current.job.kind, "updateAll");
    assert.equal(s.current.job.step, "done");
    assert.equal(s.current.cancel, undefined);
    assert.equal(s.current.store.inventory.apps.length, 1);
    const snapshotA = a.at(-1).snapshot;
    assert.equal(snapshotA, b.at(-1).snapshot);
    assert.equal(snapshotA.value.jobs[1].appId.reason, "shared");
    assert.equal(snapshotA.value.jobs[2].error, "Offline");
    assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "UpdateAll", "List"]);
  });
}

test("T1337 an automatic sweep waits for an explicit press, an unrelated job is independent", async t => {
  const s = await updates(t);
  const [, watch] = s.calls;
  const stale = s.current.updateAll;
  await act(() => { watch.deliver(snapshot({ ...group, by: "itself" })); stale(); });
  assert.equal(s.current.updateAll, undefined);
  assert.equal(s.current.cancel, undefined);
  assert.equal(s.current.request, undefined);
  await watch.progress(snapshot({ ...groupDone, by: "itself" }, selectedJob));
  await s.calls.at(-1).answer(available);
  await act(stale);
  await act(s.current.updateAll);
  await s.calls.at(-1).finish({ kind: "failed", error: "com.rougeos.Apps.Busy", parameters: {} });
  assert.equal(s.current.request.isPending, false);
  assert.equal(s.current.request.reply.kind, "failed");
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "List", "UpdateAll"]);
});

test("T1337 lost receipt checks fresh and live jobs without claiming one or repeating", async t => {
  const s = await updates(t);
  const [, watch] = s.calls;
  await act(s.current.updateAll);
  await s.calls.at(-1).finish({ kind: "unknown", reason: "closed" });
  const check = s.calls.at(-1);
  assert.equal(check.method, "Watch");
  await watch.progress(snapshot(group));
  await check.answer(snapshot());
  assert.equal(s.current.job, undefined);
  assert.equal(s.current.cancel, undefined);
  assert.equal(s.current.updateAll, undefined);
  await watch.progress(snapshot(selectedJob));
  await s.calls.at(-1).answer(snapshot(group));
  assert.equal(s.current.updateAll, undefined);
  await watch.progress(snapshot(group));
  await watch.progress(snapshot(groupDone));
  await s.calls.findLast(c => c.method === "List").answer(available);
  await s.calls.findLast(c => c.method === "Watch").answer(snapshot(groupDone));
  assert.equal(s.current.request.isPending, false);
  assert.equal(s.current.request.reply.kind, "unknown");
  assert.equal(s.current.job, undefined);
  assert.equal(typeof s.current.updateAll, "function");
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "UpdateAll", "Watch", "Watch", "Watch", "List"]);
});

test("T1337 cancel only the acknowledged active personal group, ignore a late answer", async t => {
  const s = await updates(t);
  const [, watch] = s.calls;
  await act(s.current.updateAll);
  await watch.progress(snapshot(group));
  assert.equal(s.current.cancel, undefined);
  await s.calls.at(-1).answer({ job: group.job });
  const stale = s.current.cancel;
  for (const wrong of [{ ...group, job: "other" }, { ...group, by: "itself" }, { ...group, step: "future" },
    { ...group, id_missing: "shared" }, { ...group, kind: "update" }]) {
    await watch.progress(snapshot(wrong, selectedJob));
    assert.equal(s.current.cancel, undefined);
  }
  const verification = s.calls.at(-1);
  assert.equal(verification.method, "Watch");
  await act(stale);
  await watch.progress(snapshot(group, selectedJob));
  assert(verification.signal.aborted);
  await verification.answer(snapshot());
  const [a, b] = s.readers;
  await act(() => { a.at(-1).cancel(); b.at(-1).cancel(); });
  const cancel = s.calls.at(-1);
  assert.equal(cancel.method, "Cancel");
  assert.deepEqual(cancel.parameters, { job: group.job });
  await watch.progress(snapshot(groupDone));
  await s.calls.at(-1).answer(available);
  await act(s.current.updateAll);
  await cancel.answer({});
  assert.equal(s.current.request.reply.kind, "sending");
  assert.equal(s.current.request.cancelReply, undefined);
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "UpdateAll", "Watch", "Cancel", "List", "UpdateAll"]);
});

test("T1337 lost Cancel leaves Watch authoritative", async t => {
  const s = await updates(t);
  await act(s.current.updateAll);
  await s.calls.at(-1).answer({ job: group.job });
  await s.calls[1].progress(snapshot(group));
  await act(s.current.cancel);
  await s.calls.at(-1).finish({ kind: "unknown", reason: "closed" });
  assert.equal(s.current.cancel, undefined);
  assert.equal(s.current.request.isPending, true);
  await s.calls[1].progress(snapshot({ ...group, step: "cancelled" }));
  assert.equal(s.current.request.isPending, false);
  assert.equal(s.current.job.step, "cancelled");
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "UpdateAll", "Cancel", "List"]);
});

test("T1337 initial absence, then a terminal group on reconnect before its receipt", async t => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const s = await session(t, useStoreUpdates);
  await s.calls[0].answer(available);
  await s.calls[1].finish({ kind: "notSent", reason: "noService" });
  assert.equal(s.current.updateAll, undefined);
  await act(() => t.mock.timers.tick(1_000));
  const next = s.calls.at(-1);
  await next.progress(snapshot());
  await s.calls.at(-1).answer(available);
  await act(s.current.updateAll);
  const start = s.calls.at(-1);
  await next.finish({ kind: "unknown", reason: "closed" });
  await act(() => t.mock.timers.tick(1_000));
  const last = s.calls.at(-1);
  await last.progress(snapshot(groupDone));
  await s.calls.at(-1).answer(currentList);
  await next.progress(snapshot(group));
  await start.answer({ job: group.job });
  assert.equal(s.current.job.step, "done");
  assert.equal(s.current.request.isPending, false);
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "Watch", "List", "UpdateAll", "Watch", "List"]);
});

test("T1337 expired group during a gap does not take another job or reread twice", async t => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const s = await updates(t);
  await act(s.current.updateAll);
  await s.calls.at(-1).answer({ job: group.job });
  const [, watch] = s.calls;
  await watch.progress(snapshot(group));
  await watch.finish({ kind: "unknown", reason: "closed" });
  await act(() => t.mock.timers.tick(1_000));
  await s.calls.at(-1).progress(snapshot(selectedJob));
  const check = s.calls.findLast(c => c.method === "Watch");
  await check.answer(snapshot(selectedJob));
  await s.calls.findLast(c => c.method === "List").answer(available);
  assert.equal(s.current.request.isPending, false);
  assert.equal(s.current.job, undefined);
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "UpdateAll", "Watch", "Watch", "List"]);
});

test("T1337 failed verification waits for a fresh read and never repeats Update All", async t => {
  const s = await updates(t);
  await act(s.current.updateAll);
  await s.calls.at(-1).finish({ kind: "unknown", reason: "timeout" });
  await s.calls.at(-1).finish({ kind: "unknown", reason: "closed" });
  await s.calls[1].progress(snapshot(selectedJob));
  assert.equal(s.current.updateAll, undefined);
  await act(s.current.store.reload);
  await s.calls.at(-1).answer(currentList);
  const check = s.calls.at(-1);
  assert.equal(check.method, "Watch");
  await s.unmount();
  assert(check.signal.aborted && s.calls[1].signal.aborted);
  await check.answer(snapshot());
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "UpdateAll", "Watch", "List", "Watch"]);
});

test("T1337 a failed sweep refreshes once without changing the automatic update reading", async t => {
  const s = await updates(t);
  await act(s.current.updateAll);
  await s.calls.at(-1).answer({ job: group.job });
  const ended = { jobs: [{ ...group, step: "failed", error: "Offline" }, part], updates: "off" };
  await s.calls[1].progress(ended);
  await s.calls.at(-1).answer(available);
  await s.calls[1].progress({ ...ended, jobs: [...ended.jobs, selectedJob] });
  assert.equal(s.current.job.error, "Offline");
  assert.equal(s.current.request.isPending, false);
  assert.equal(s.current.cancel, undefined);
  assert.equal(s.readers[1].at(-1).snapshot.value.updates.value, "off");
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "UpdateAll", "List"]);
});

const automaticGroup = { ...group, by: "itself" };

const sharedEnd = { kind: "update", id_missing: "shared", by: "itself", job: "shared",
  step: "done", changed: true, restart: false };
const otherEnd = { ...completed, id: "org.example.Other", job: "other" };
const closedApp = { ...updatable, version: "1", running: false, open: [] };
const repaired = { ...closedApp, update: false };

for (const [label, end] of [
  ["a standalone shared update", sharedEnd],
  ["another app's install", otherEnd],
  ["another app's update", { ...otherEnd, kind: "update" }],
]) {
  const other = { ...repaired, id: otherEnd.id, installation: "other", others: [] };
  const before = { ...available, apps: end.kind === "install" ? [closedApp] : [closedApp, other] };
  const after = { ...available, apps: [repaired, other] };

  test(`T2277 ${label} refreshes both installed readers without changing the app version`, async t => {
    const s = await twoDetails(t, { id }, before);
    const watch = s.calls[1];
    const stale = s.current.update;
    assert.equal(typeof stale, "function");
    await act(() => { watch.deliver(snapshot(end)); stale(); });
    await watch.progress(snapshot(end));
    const reads = s.calls.filter(c => c.method === "List").slice(2);
    assert.equal(reads.length, 2);
    for (const read of reads) await read.answer(after);
    await watch.progress({ ...snapshot(end), updates: "off" });
    for (const view of [s.current, s.peer]) {
      assert.equal(view.store.page.installed.commit, closedApp.commit);
      assert.equal(view.store.page.installed.version.value, closedApp.version);
      assert.equal(view.update, undefined);
      assert.equal(view.needsRestart, false);
      assert.equal(view.request, undefined);
      assert.equal(view.job, undefined);
    }
    assert.deepEqual(s.calls.map(c => c.method),
      ["List", "Watch", "List", "Access", "Access", "List", "List", "Access", "Access"]);
  });

  test(`T2277 Updates rechecks once after ${label} without adopting its job`, async t => {
    const s = await session(t, useStoreUpdates);
    const watch = s.calls[1];
    await s.calls[0].answer(before);
    await watch.progress(snapshot({ ...sharedEnd, changed: false, job: "unchanged" },
      { ...otherEnd, changed: false, job: "unchanged-install" }));
    assert.equal(s.calls.length, 2);
    await watch.progress(snapshot(end));
    assert.equal(s.calls.at(-1).method, "List");
    await watch.progress(snapshot(end));
    await s.calls.at(-1).answer(after);
    await watch.progress({ ...snapshot(end), updates: "off" });
    assert.equal(s.current.store.inventory.apps[0].hasUpdate.value, false);
    assert.equal(s.current.job, undefined);
    assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "List"]);
  });
}

test("T2277 a shared end during List leaves the uninstalled lookup alone until an installed page opens", async t => {
  const s = await session(t, useStoreActions);
  await s.select({ id: "another", offer });
  await s.calls[1].progress(snapshot(sharedEnd));
  await s.calls[0].answer(openList("one", closedApp));
  const look = s.calls.at(-1);
  assert.equal(look.method, "Look");
  await s.calls[1].progress(snapshot(sharedEnd, otherEnd));
  assert.equal(s.calls.at(-1), look);
  assert.equal(look.signal.aborted, false);
  await s.select(page);
  assert.equal(s.calls.at(-1).method, "List");
  await s.calls.at(-1).answer(openList("one", repaired));
  assert.equal(s.current.update, undefined);
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "Look", "List", "Access"]);
});

test("T2277 a shared end during the first List cannot leave an installed app offering a repair", async t => {
  const s = await session(t, useStoreActions);
  await s.select(page);
  await s.calls[1].progress(snapshot(sharedEnd));
  await s.calls[0].answer(openList("one", closedApp));
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "List"]);
  await s.calls.at(-1).answer(openList("one", repaired));
  assert.equal(s.current.update, undefined);
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "List", "Access"]);
});

test("T2277 a changed peer neither settles a pending update nor supplies its restart advice", async t => {
  const s = await installedPage(t, currentList);
  const watch = s.calls[1];
  await act(s.current.update);
  const receipt = s.calls.at(-1);
  await watch.progress(snapshot(otherEnd));
  assert.equal(s.current.request.isPending, true);
  assert.equal(s.current.job, undefined);
  assert.equal(s.calls.at(-1), receipt);
  const done = { ...completed, kind: "update", changed: false };
  await watch.progress(snapshot(done, otherEnd));
  await receipt.answer({ job: done.job });
  assert.equal(s.calls.at(-1).method, "List");
  await watch.progress(openWatch("repaired", done, otherEnd));
  await s.calls.at(-1).answer(openList("repaired", { ...updatable, update: false, restart: true }));
  assert.equal(s.current.job.job, done.job);
  assert.equal(s.current.job.hasChanged, false);
  assert.equal(s.current.needsRestart, true);
  await watch.progress(openWatch("quit", done, otherEnd));
  assert.equal(s.current.needsRestart, undefined);
  await s.calls.at(-1).answer(openList("quit", repaired));
  assert.equal(s.current.needsRestart, false);
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "Access", "Update", "List", "Access", "List", "Access"]);
});

test("T2277 a shared repair leaves a missing group receipt's independent check alive", async t => {
  const s = await session(t, useStoreUpdates);
  await s.calls[0].answer(openList("one", closedApp));
  await s.calls[1].progress(snapshot());
  await act(s.current.updateAll);
  await s.calls.at(-1).finish({ kind: "unknown", reason: "closed" });
  const check = s.calls.at(-1);
  await s.calls[1].progress(snapshot(sharedEnd));
  assert.equal(s.calls.at(-1).method, "List");
  await s.calls.at(-1).answer(openList("one", repaired));
  assert.equal(check.signal.aborted, false);
  assert.equal(s.current.request.isPending, true);
  assert.equal(s.current.job, undefined);
  await check.answer(snapshot(sharedEnd));
  assert.equal(s.current.request.isPending, false);
  assert.equal(s.current.job, undefined);
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "UpdateAll", "Watch", "List"]);
});

test("T2166 a round can leave an open app waiting without changing a build or posting an app job", async t => {
  const s = await installedPage(t, openList("one", { ...updatable, update: false }));
  const watch = s.calls[1];
  const end = snapshot({ ...groupDone, by: "itself", changed: false });
  assert.equal(s.current.update, undefined);
  await watch.progress(snapshot(automaticGroup));
  const stale = s.current.remove;
  await act(() => { watch.deliver(end); stale(); });
  await watch.progress(end);
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "Access", "List"]);
  assert.ok(s.calls[2].signal.aborted);
  assert.equal(s.current.needsRestart, undefined);
  await s.calls.at(-1).answer(currentList);
  await watch.progress({ ...end, updates: "off" });
  assert.equal(s.current.store.page.installed.commit, account.commit);
  assert.equal(typeof s.current.update, "function");
  assert.equal(s.current.needsRestart, false);
  assert.equal(s.current.request, undefined);
  assert.equal(s.current.job, undefined);
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "Access", "List", "Access"]);
});

test("T2166 a List started before the round ended cannot settle update availability", async t => {
  const s = await session(t, useStoreActions);
  await s.select(page);
  await s.calls[1].progress(snapshot());
  await s.calls[1].progress(snapshot({ ...groupDone, by: "itself", changed: false }));
  await s.calls[0].answer(currentList);
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "List"]);
  await s.calls.at(-1).answer(openList("one", { ...account, update_missing: "not-known" }));
  assert.deepEqual(s.current.store.page.installed.hasUpdate, { kind: "missing", reason: "not-known" });
  assert.equal(s.current.store.page.isLookDeferred, true);
  assert.equal(s.current.update, undefined);
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "List", "Access"]);
});

test("T2166 a round may finish between List and the first Watch, even if the check then fails", async t => {
  const s = await session(t, useStoreActions);
  await s.select({ id });
  await s.calls[0].answer(currentList);
  const end = snapshot(groupDone);
  await s.calls[1].progress(end);
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "Access", "List"]);
  await s.calls.at(-1).finish(offline);
  await s.calls[1].progress({ ...end, updates: "off" });
  assert.equal(s.current.store.isStale, true);
  assert.equal(s.current.update, undefined);
  assert.equal(s.calls.length, 4);
});

test("T2166 a retained round on the first Watch only rechecks installed pages", async t => {
  const s = await session(t, useStoreActions);
  await s.select({ id: "another", offer });
  await s.calls[0].answer(currentList);
  const look = s.calls.at(-1);
  assert.equal(look.method, "Look");
  const end = snapshot(groupDone);
  await s.calls[1].progress(end);
  await s.calls[1].progress(end);
  assert.equal(s.calls.at(-1), look);
  assert.equal(look.signal.aborted, false);
  const first = await s.select({ id });
  await act(() => first.update?.());
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "Look", "List"]);
  await s.calls.at(-1).answer(currentList);
  await s.calls[1].progress(end);
  assert.equal(typeof s.current.update, "function");
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "Look", "List", "Access"]);
});

test("T2166 a group and an app ending together share a read and wait for the app receipt", async t => {
  const s = await installedPage(t, currentList);
  await act(s.current.update);
  const send = s.calls.at(-1);
  const end = snapshot(groupDone, { ...updated, job: updating.job, by: "person" });
  await s.calls[1].progress(end);
  assert.equal(s.current.job, undefined);
  assert.equal(s.current.request.isPending, true);
  assert.equal(s.calls.at(-1), send);
  await send.answer({ job: updating.job });
  assert.equal(s.calls.at(-1).method, "List");
  await s.calls.at(-1).answer(openList("one", closedBuild));
  await s.calls[1].progress(end);
  assert.equal(s.current.job.job, updating.job);
  assert.equal(s.current.job.needsRestart, true);
  assert.equal(s.current.needsRestart, false);
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "Access", "Update", "List", "Access"]);
  await s.calls[1].progress(snapshot({ ...groupDone, job: "later" }, ...end.jobs));
  assert.equal(s.calls.at(-1).method, "List");
  assert.equal(s.current.job.job, updating.job);
  assert.equal(s.current.request.isPending, false);
  await s.unmount();
  assert.ok(s.calls.at(-1).signal.aborted);
  assert.ok(s.calls[1].signal.aborted);
});

test("a deferred app updates on its own after the earlier automatic group ended", async t => {
  const s = await updates(t);
  const watch = s.calls[1];
  const sweep = { ...groupDone, by: "itself", changed: false };
  await watch.progress(snapshot(sweep));
  await s.calls.at(-1).answer(currentList);
  await watch.progress(snapshot(automatic, sweep));
  await watch.progress(snapshot({ ...updated, restart: false }, sweep));
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "List", "List"]);
  await s.calls.at(-1).answer({ ...available, apps: [closedBuild] });
  await watch.progress({ ...snapshot({ ...updated, restart: false }, sweep), updates: "off" });
  assert.equal(s.current.store.inventory.apps[0].hasUpdate.value, false);
  assert.equal(s.current.job, undefined);
  assert.equal(s.calls.length, 4);
});

for (const reconnect of [false, true]) {
  test(`T1789 one List after a manual app update${reconnect ? " on reconnect" : ""}`, async t => {
    if (reconnect) t.mock.timers.enable({ apis: ["setTimeout"] });
    const s = await session(t, useStoreUpdates);
    await s.calls[0].answer(currentList);
    const first = s.calls[1];
    await first.progress(snapshot(updating));
    if (reconnect) {
      await first.finish({ kind: "unknown", reason: "closed" });
      await act(() => t.mock.timers.tick(1_000));
    }
    const watch = s.calls.at(-1);
    const done = { ...updating, step: "done", changed: true, restart: true };
    await watch.progress(snapshot(done));
    await watch.progress(snapshot(done));
    const read = s.calls.at(-1);
    assert.equal(read.method, "List");
    await read.answer({ ...available, apps: [nextBuild] });
    await watch.progress({ ...snapshot(done), updates: "off" });
    assert.equal(s.current.store.inventory.apps[0].commit, nextBuild.commit);
    assert.equal(s.current.job, undefined);
    assert.equal(s.current.cancel, undefined);
    assert.deepEqual(s.calls.map(c => c.method), reconnect
      ? ["List", "Watch", "Watch", "List"] : ["List", "Watch", "List"]);
  });
}

test("T1789 a group finishing covers all its parts with one List", async t => {
  const s = await updates(t);
  const watch = s.calls[1];
  const waiting = { ...automatic, id: "org.example.Second", job: "second", step: "waiting" };
  const second = { ...waiting, step: "done", changed: true, restart: false };
  await watch.progress(snapshot(automaticGroup, automatic, waiting));
  await watch.progress(snapshot(automaticGroup, updated, waiting));
  await watch.progress(snapshot(automaticGroup, updated, second));
  assert.equal(s.calls.length, 2);
  const end = snapshot({ ...groupDone, by: "itself" }, updated, second);
  await watch.progress(end);
  assert.equal(s.calls.at(-1).method, "List");
  await s.calls.at(-1).answer({ ...available, apps: [nextBuild] });
  await watch.progress(end);
  assert.equal(s.current.store.inventory.apps[0].hasUpdate.value, false);
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "List"]);
});

test("T1789 a separate waiting group covers an individual finish even if cancelled", async t => {
  const s = await updates(t);
  const watch = s.calls[1];
  await watch.progress(snapshot(automatic));
  await watch.progress(snapshot(automatic, group));
  await watch.progress(snapshot(updated, group));
  assert.equal(s.calls.length, 2);
  await watch.progress(snapshot(updated, { ...group, step: "cancelled" }));
  assert.equal(s.calls.at(-1).method, "List");
  await s.calls.at(-1).answer({ ...available, apps: [nextBuild] });
  await watch.progress(snapshot(updated));
  assert.equal(s.current.store.inventory.apps[0].commit, nextBuild.commit);
  assert.equal(s.current.cancel, undefined);
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "List"]);
});

for (const first of ["receipt", "watch"]) {
  test(`T1338 Update Now claims the same group only after both answers, ${first} first`, async t => {
    const s = await updates(t);
    const watch = s.calls[1];
    const [a, b] = s.readers;
    await watch.progress(snapshot(automaticGroup, part));
    const press = a.at(-1).updateNow;
    assert.equal(typeof press, "function");
    assert.equal(s.current.updateAll, undefined);
    await act(() => { press(); b.at(-1).updateNow(); });
    const send = s.calls.at(-1);
    assert.equal(send.method, "UpdateAll");
    assert.deepEqual(send.parameters, {});
    assert.equal(s.current.updateNow, undefined);
    if (first === "receipt") await send.answer({ job: group.job });
    else await watch.progress(snapshot(group, part));
    assert.equal(s.current.job, undefined);
    assert.equal(s.current.cancel, undefined);
    if (first === "watch") await send.answer({ job: group.job });
    else await watch.progress(snapshot(group, part));
    assert.equal(s.current.job.job, automaticGroup.job);
    assert.equal(s.current.job.by, "person");
    const staleCancel = s.current.cancel;
    assert.equal(typeof staleCancel, "function");
    await watch.progress(snapshot(group, { ...group, job: "another" }));
    assert.equal(s.current.cancel, undefined);
    await act(() => {
      watch.deliver(snapshot({ ...group, step: "downloading", percent: 90 }, part));
      staleCancel();
      press();
    });
    await act(() => { a.at(-1).cancel(); b.at(-1).cancel(); });
    const cancel = s.calls.at(-1);
    assert.equal(cancel.method, "Cancel");
    assert.deepEqual(cancel.parameters, { job: group.job });
    await cancel.answer({});
    assert.equal(s.current.request.isPending, true);
    await watch.progress(snapshot({ ...group, step: "cancelled" }));
    assert.equal(s.current.request.isPending, false);
    assert.equal(s.current.job.step, "cancelled");
    assert.equal(typeof s.current.updateAll, "function");
    assert.equal(s.current.updateNow, undefined);
    assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "UpdateAll", "Cancel", "List"]);
  });
}

test("T1338 Update Now refuses stale, solo, ambiguous and replaced jobs, even before render", async t => {
  const s = await updates(t);
  const watch = s.calls[1];
  const solo = { ...selectedJob, kind: "update", by: "itself" };
  const other = { ...automaticGroup, job: "next" };
  for (const rows of [
    [solo], [group], [automaticGroup, other], [automaticGroup, { ...solo, job: group.job }],
    [{ ...automaticGroup, id_missing: "shared" }], [{ ...automaticGroup, step: "future" }],
    [{ ...automaticGroup, step: "installing" }], [{ ...automaticGroup, job: "" }],
  ]) {
    await watch.progress(snapshot(...rows));
    assert.equal(s.current.updateNow, undefined);
    assert.equal(s.current.cancel, undefined);
  }
  await watch.progress(snapshot({ ...automaticGroup, step: "preparing" }));
  const old = s.current.updateNow;
  assert.equal(typeof old, "function");
  await act(() => { watch.deliver(snapshot(other)); old(); });
  const next = s.current.updateNow;
  await watch.progress(snapshot(automaticGroup));
  await act(() => { old(); next(); });
  const prior = s.current.updateNow;
  await act(s.current.store.rereadLocal);
  await s.calls.at(-1).answer(available);
  await act(prior);
  const current = s.current.updateNow;
  await act(() => {
    watch.deliver(snapshot({ ...automaticGroup, step: "cancelled" }));
    current();
  });
  assert.equal(s.current.updateNow, undefined);
  assert.equal(s.current.request, undefined);
  await s.unmount();
  await act(current);
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "List", "List"]);
});

for (const receipt of ["lost", "replacement"]) {
  test(`T1338 ${receipt} receipt grants no ownership, cancellation or automatic repeat`, async t => {
    const s = await updates(t);
    const watch = s.calls[1];
    await watch.progress(snapshot({ ...automaticGroup, step: "downloading", percent: 20 }));
    const press = s.current.updateNow;
    assert.equal(typeof press, "function");
    await act(press);
    const send = s.calls.at(-1);
    const observed = receipt === "lost" ? group : { ...group, job: "another" };
    await watch.progress(snapshot(observed));
    if (receipt === "lost") await send.finish({ kind: "unknown", reason: "closed" });
    else await send.answer({ job: observed.job });
    await act(press);
    assert.equal(s.current.request.isPending, true);
    assert.equal(s.current.request.automaticJob, group.job);
    assert.equal(s.current.job, undefined);
    assert.equal(s.current.cancel, undefined);
    assert.equal(s.current.updateNow, undefined);
    await watch.progress(snapshot({ ...observed, step: "cancelled" }));
    await s.calls.findLast(c => c.method === "List").answer(currentList);
    await s.calls.findLast(c => c.method === "Watch").answer(snapshot());
    assert.equal(s.current.request.isPending, false);
    assert.equal(s.current.job, undefined);
    assert.equal(typeof s.current.updateAll, "function");
    assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "UpdateAll", "Watch", "List"]);
  });
}

test("T1338 staging can finish before its receipt and only the reported result says to restart", async t => {
  const s = await updates(t);
  const watch = s.calls[1];
  await watch.progress(snapshot(automaticGroup));
  assert.equal(typeof s.current.updateNow, "function");
  await act(s.current.updateNow);
  const send = s.calls.at(-1);
  await watch.progress(snapshot({ ...groupDone, restart: true }, part));
  assert.equal(s.current.job, undefined);
  await send.answer({ job: group.job });
  assert.equal(s.current.job.needsRestart, true);
  assert.equal(s.current.request.isPending, false);
  assert.equal(s.current.cancel, undefined);
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "UpdateAll", "List"]);
});

test("T1338 a refused takeover and reconnect never repeat the press or revive stale actions", async t => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const s = await updates(t);
  const watch = s.calls[1];
  await watch.progress(snapshot(automaticGroup));
  const first = s.current.updateNow;
  assert.equal(typeof first, "function");
  await act(first);
  await s.calls.at(-1).finish({ kind: "failed", error: "com.rougeos.Apps.Busy", parameters: {} });
  assert.equal(s.current.request.isPending, false);
  assert.equal(s.current.job, undefined);
  const retry = s.current.updateNow;
  assert.equal(typeof retry, "function");
  await watch.finish({ kind: "unknown", reason: "closed" });
  assert.equal(s.current.updateNow, undefined);
  await act(() => t.mock.timers.tick(1_000));
  await s.calls.at(-1).progress(snapshot(automaticGroup));
  await s.calls.at(-1).answer(available);
  await act(() => { first(); retry(); });
  assert.equal(typeof s.current.updateNow, "function");
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "UpdateAll", "Watch", "List"]);
});

test("T1338 a mismatched receipt cannot leave a stale verification blocking the next press", async t => {
  const s = await updates(t);
  const watch = s.calls[1];
  await watch.progress(snapshot(automaticGroup));
  await act(s.current.updateNow);
  await s.calls.at(-1).answer({ job: "replacement" });
  await watch.progress(snapshot({ ...groupDone, by: "itself" }));
  const first = s.calls.findLast(c => c.method === "Watch");
  assert.notEqual(first, watch);
  const replacement = { ...group, job: "replacement" };
  await act(() => {
    watch.deliver(snapshot(groupDone, replacement));
    watch.deliver(snapshot(groupDone, { ...groupDone, job: replacement.job }));
  });
  await s.calls.findLast(c => c.method === "List").answer(available);
  await first.answer(snapshot(replacement));
  await s.calls.findLast(c => c.method === "Watch").answer(snapshot());
  assert.equal(s.current.job, undefined);
  assert.equal(s.current.request.isPending, false);
  assert.ok(first.signal.aborted);
  assert.equal(typeof s.current.updateAll, "function");
  assert.equal(s.calls.filter(c => c.method === "UpdateAll").length, 1);
});

test("source and open build observations share one local List and keep the answered offer", async t => {
  const s = await session(t, useStoreActions);
  const [first, watch] = s.calls;
  await s.select(page);
  await watch.progress({ ...openWatch("old"), sources_mark: "A" });
  assert.equal(s.calls.length, 2);
  await first.answer({ ...openList("old"), sources_mark: "A" });
  await s.calls[2].answer({ ...listing, can: "AlreadyInstalled" });
  assert.equal(s.current.store.page.offered.kind, "done");
  const start = s.calls.length;
  await watch.progress({ ...openWatch("next"), sources_mark: "B" });
  await s.calls.at(-1).answer({ ...openList("next", closedBuild), sources_mark: "B" });
  assert.equal(s.current.needsRestart, false);
  assert.equal(s.current.store.page.offered.value.can, "AlreadyInstalled");
  await watch.progress({ ...openWatch("next"), sources_mark: "C" });
  assert.equal(s.calls.at(-1).method, "List");
  await s.calls.at(-1).answer({ ...openList("next", closedBuild), sources_mark: "C" });
  assert.equal(s.current.store.page.offered.value.can, "AlreadyInstalled");
  assert.deepEqual(s.calls.slice(start).map(c => c.method), ["List", "Access", "List", "Access"]);
});

test("a late offer and superseded Lists cannot restore a source after Watch changes", async t => {
  const s = await session(t, useStoreActions);
  const [first, watch] = s.calls;
  await s.select(page);
  const mark = sources_mark => ({ ...snapshot(), sources_mark });
  const listed = sources_mark => ({ ...available, sources_mark });
  await watch.progress(mark("B"));
  await first.answer(listed("A"));
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "List"]);
  await s.calls.at(-1).answer(listed("B"));
  assert.equal(s.current.store.page.isLookDeferred, true);
  await act(s.current.store.reload);
  await s.calls.at(-1).answer(listed("B"));
  const look = s.calls.at(-1);
  assert.equal(look.method, "Look");
  await watch.progress(mark("C"));
  assert.equal(look.signal.aborted, false);
  const stale = s.calls.at(-1);
  assert.equal(stale.method, "List");
  await watch.progress(mark("D"));
  assert.equal(s.calls.at(-1), stale);
  await act(s.current.store.rereadLocal);
  assert.ok(stale.signal.aborted && look.signal.aborted);
  const latest = s.calls.at(-1);
  await latest.answer({ ...listed("D"), sources: [] });
  await stale.answer(listed("C"));
  await look.answer(offered);
  assert.equal(s.current.store.page.source, undefined);
  assert.equal(s.current.store.page.offered, undefined);
  assert.equal(s.current.install, undefined);
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "List", "List", "Look", "List", "List"]);
});

test("a late marked first List meets an already unknown Watch only once", async t => {
  const s = await session(t, useStoreActions);
  const [first, watch] = s.calls;
  await s.select(page);
  const missing = { ...snapshot(), sources_mark_missing: "not-known" };
  await watch.progress(missing);
  await watch.progress({ ...missing, updates: "off" });
  assert.equal(s.calls.length, 2);
  await first.answer({ ...available, sources_mark: "A" });
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "List"]);
  await s.calls.at(-1).answer({ ...available, sources_mark: "A" });
  await watch.progress(missing);
  assert.equal(s.current.store.page.isLookDeferred, true);
  assert.equal(s.calls.length, 3);
});

test("a missing sources mark during the first List needs one local check alongside the open builds", async t => {
  const s = await session(t, useStoreActions);
  const [first, watch] = s.calls;
  await s.select(page);
  const missing = { ...openWatch("old"), sources_mark_missing: "not-known" };
  await watch.progress({ ...openWatch("old"), sources_mark: "A" });
  await watch.progress(missing);
  assert.equal(s.calls.length, 2);
  await first.answer({ ...openList("old"), sources_mark: "A" });
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "List"]);
  const next = s.calls.at(-1);
  await watch.progress({ ...missing, open_mark: "next" });
  assert.equal(s.calls.at(-1), next);
  await next.answer({ ...openList("next", closedBuild), sources_mark_missing: "not-known" });
  assert.equal(s.current.needsRestart, false);
  assert.equal(s.current.store.page.isLookDeferred, true);
  await watch.progress({ ...missing, open_mark: "next", updates: "off" });
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "List", "Access"]);
});

test("a catalog choice cannot follow a new address even for the same offer and commit", async t => {
  const s = await session(t, useStoreActions);
  const selected = { ...page, sourceMark: source.mark };
  await s.select(selected);
  await s.calls[0].answer(available);
  await s.calls[1].progress(snapshot());
  await s.calls[2].answer(offered);
  const before = s.current.install;
  assert.ok(before);
  const replacement = { ...source, mark: "replacement", catalogue: { ...source.catalogue, source_mark: "replacement" } };
  await act(() => s.current.store.reload());
  await s.calls[3].answer({ ...available, sources: [replacement] });
  await act(() => before());
  assert.equal(s.current.install, undefined);
  assert.deepEqual(s.calls.map(call => call.method), ["List", "Watch", "Look", "List"]);
  await s.select({ ...selected, sourceMark: replacement.mark });
  assert.equal(s.calls[4].method, "Look");
  await s.calls[4].answer(offered);
  const current = s.current.install;
  assert.ok(current);
  await act(() => { before(); current(); current(); });
  assert.deepEqual(s.calls.filter(call => call.method === "Install").map(call => call.parameters), [{ id, ...offer }]);
});

test("an older Look can offer the build without proving the name, developer or version", async t => {
  const s = await session(t, useStoreInventory);
  await s.select(page);
  const legacy = { ...source, catalogue: { ...source.catalogue, source_mark: undefined } };
  await s.calls[0].answer({ ...available, sources: [legacy] });
  await s.calls[1].answer({ ...offered, developer: "Developer" });
  const reply = s.current.page.offered.value;
  assert.equal(reply.commit, offer.commit);
  assert.equal(reply.can, "yes");
  for (const label of [reply.name, reply.developer, reply.version]) {
    assert.deepEqual(label, { kind: "missing", reason: "not-known" });
  }
});

test("T851 an install that found no room offers Install again, looked up anew", async t => {
  const s = await installing(t);
  await act(s.current.install);
  await s.calls.at(-1).answer({ job: "ours" });
  await s.calls[1].progress(snapshot({ ...selectedJob, step: "failed", error: "NoRoom" }));
  await s.calls.at(-1).answer(available);
  assert.equal(s.current.job.error, "NoRoom");
  await s.calls.at(-1).answer(offered);
  await act(s.current.install);
  assert.deepEqual(s.calls.map(c => c.method), ["List", "Watch", "Look", "Install", "List", "Look", "Install"]);
  assert.deepEqual(s.calls.at(-1).parameters, { id, ...offer });
});
