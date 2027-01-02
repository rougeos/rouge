import assert from "node:assert/strict";
import { mkdir } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { createElement } from "react";
import { act, create } from "react-test-renderer";
import { bundleControllers } from "./bundleControllers.mjs";

// The whole page over a fake service, while a job runs and once it has ended (T3051, T3052, T3074).
const { folder, controllers } = await bundleControllers("after-job", `
  export { LiveDb, setDb } from "@rouge-kit/live-query";
  export { appsService } from "@rouge-kit/system";
  export { fake, realOf, Fakes, SurfaceContext } from "@rouge-kit/react";
  export { createStoreIndex } from "./src/useStoreIndex.ts";
  export { AppStore } from "./src/appStore.tsx";
  export { AppTile } from "./src/appTile.tsx";
  export { useMarket, marketSession } from "./src/useMarket.ts";
`, [styleCompilerEsbuild()]);
const { LiveDb, setDb, appsService, fake, realOf, Fakes, SurfaceContext, createStoreIndex,
  AppStore, AppTile, useMarket, marketSession } = controllers;
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const id = "org.example.Map";
const source = { name: "primary", title: "Primary", ours: true, state: "on", branch: "stable", mark: "first",
  catalogue: { path: "/generated/catalog", asked: 50, mark: "edition", source_mark: "first" } };
const copy = { id, name: "Maps", source: "primary", branch: "stable", commit: "c1", place: "account",
  installation: "first", disk: 32, in_image: false, running: false, update: false, others: [] };
const offer = { id, source: "primary", branch: "stable", commit: "c1", name: "Maps", version: "1", can: "yes",
  disk: 400, download: 120, brings: [] };

async function open(t, name, props, rows = [{ bundle: `app/${id}/ARCH/stable`, name: "Maps" }]) {
  const db = await LiveDb.open(join(folder, name));
  createStoreIndex(db);
  setDb(db);
  const calls = [];
  function call(method, args, { signal, onProgress }) {
    const { promise, resolve } = Promise.withResolvers();
    calls.push({ method, args, signal, onProgress, resolve });
    return promise;
  }
  const read = async (_, arch) => rows.map(row => ({ ...row, bundle: row.bundle.replace("ARCH", arch) }));
  const services = marketSession("manage", call, call, read);
  await mkdir(folder, { recursive: true });
  let screen;
  await act(() => {
    screen = create(createElement(SurfaceContext.Provider, { value: {} },
      createElement(Fakes, { fakes: [fake(useMarket, route => realOf(useMarket)(route, services))] },
        createElement(AppStore, { testID: "software", ...props }))));
  });
  t.after(async () => {
    await act(() => screen.unmount());
    db.raw.close();
  });
  const pending = method => calls.filter(c => c.method === method && !c.done && !c.signal.aborted);
  async function answer(method, fields) {
    const next = pending(method)[0];
    assert.ok(next, "expected a pending call");
    next.done = true;
    await act(async () => next.resolve({ kind: "done", value: method.read(fields) }));
  }
  const [watcher] = calls.filter(c => c.method === appsService.watch);
  const watch = (...jobs) => act(() => watcher.onProgress(
    appsService.watch.read({ jobs, updates: "on", sources_mark: "v1" })));
  const list = (apps, sources = [source]) =>
    answer(appsService.list, { apps, sources, image_apps: "known", sources_mark: "v1" });
  const textOf = node => typeof node === "string" ? node : node.children.map(textOf).join("");
  // The innermost: what a press on the screen reaches.
  const button = label => screen.root.findAll(n => typeof n.type !== "string" && n.props.onPress && textOf(n) === label).at(-1);
  const press = async label => {
    assert.ok(button(label), `a button ${label}`);
    await act(() => button(label).props.onPress());
  };
  const says = text => textOf(screen.root).includes(text);
  /** Opens the app's page from its tile, and removes the app by the page's own button. */
  async function remove(sources) {
    await act(() => screen.root.findAllByType(AppTile)[0].props.onPress());
    while (pending(appsService.list).length) await list([copy], sources);
    await press("Remove…");
    await act(() => screen.root.find(n => n.props.confirmLabel && n.props.onConfirm).props.onConfirm());
    await answer(appsService.remove, { job: "r1" });
    const done = { job: "r1", kind: "remove", id, source: "primary", by: "person", step: "done", changed: true, restart: false };
    await watch(done);
    while (pending(appsService.list).length) await list([], sources);
    await watch(done);
    while (pending(appsService.list).length) await list([], sources);
  }
  const said = () => textOf(screen.root);
  return { screen, calls, pending, answer, watch, list, button, press, says, said, textOf, remove };
}

for (const section of ["library", "discover"]) {
  test(`T3051 Install is offered once the app is removed, from ${section}`, async t => {
    const s = await open(t, section, { defaultSection: section });
    await s.watch();
    await s.list([copy]);
    await s.remove();
    assert.ok(s.pending(appsService.look).length, "the page asks the source for its offer");
    await s.answer(appsService.look, offer);
    assert.ok(s.button("Install"), "Install");
    assert.ok(!s.button("Remove…"), "no Remove");
  });
}

// The page a search leads to has its source chosen before the app is installed, so a removal there
// changes nothing it was chosen by. Seen on an installed image, where the tests above passed.
for (const isReplyLate of [false, true]) test(`T3051 Install is offered once the app is removed from the page that installed it${isReplyLate ? ", the job ending before the reply" : ""}`, async t => {
  const s = await open(t, `same-page-${isReplyLate}`, { defaultSection: "discover" });
  await s.watch();
  await s.list([]);
  await act(() => s.screen.root.findAllByType(AppTile)[0].props.onPress());
  while (s.pending(appsService.list).length) await s.list([]);
  await s.answer(appsService.look, offer);
  await s.press("Install");
  await s.answer(appsService.install, { job: "i1" });
  const job = { job: "i1", kind: "install", id, source: "primary", by: "person", step: "done", changed: true, restart: false };
  await s.watch(job);
  while (s.pending(appsService.list).length) await s.list([copy]);
  await s.watch(job);
  while (s.pending(appsService.list).length) await s.list([copy]);
  await s.press("Remove…");
  await act(() => s.screen.root.find(n => n.props.confirmLabel && n.props.onConfirm).props.onConfirm());
  const removed = { ...job, job: "r1", kind: "remove" };
  if (!isReplyLate) await s.answer(appsService.remove, { job: "r1" });
  await s.watch(removed, job);
  if (isReplyLate) await s.answer(appsService.remove, { job: "r1" });
  while (s.pending(appsService.list).length) await s.list([]);
  await s.watch(removed, job);
  while (s.pending(appsService.list).length) await s.list([]);
  assert.ok(!s.button("Install"), "no Install before the permissions are read anew");
  assert.ok(!s.says("Reload this page"), "nothing to do by hand");
  assert.equal(s.pending(appsService.look).length, 1, "the page asks the source again");
  await s.answer(appsService.look, offer);
  assert.ok(s.button("Install"), "Install");
});

test("T3051 a removed app that no source has: the page says so", async t => {
  const other = [{ bundle: "app/org.example.Other/ARCH/stable", name: "Other" }];
  const s = await open(t, "gone", { defaultSection: "library" }, other);
  await s.watch();
  await s.list([copy]);
  await s.remove();
  assert.ok(s.says("No source currently offers this app."));
  assert.ok(!s.button("Install"));
});

const ACCEPTED = "Job accepted. Its current status is unavailable.";
const UNCONFIRMED = "Software couldn’t confirm the result. Reload to check before trying again.";
const group = { job: "group", kind: "update_all", id_missing: "many", by: "itself", step: "waiting" };
const done = { ...group, step: "done", changed: true, restart: false };
const behind = { ...copy, update: true };

async function updating(t, name) {
  const s = await open(t, name, { defaultSection: "updates" });
  await s.watch(group);
  await s.list([behind]);
  await s.press("Update All");
  return s;
}

/** The job is over: its List, and the one more Watch that is asked for a lost row. */
async function settle(s, apps, ...jobs) {
  await s.watch(...jobs);
  while (s.pending(appsService.list).length) await s.list(apps);
  for (const check of s.pending(appsService.watch).slice(1)) {
    await act(async () => check.resolve({ kind: "done",
      value: appsService.watch.read({ jobs, updates: "on", sources_mark: "v1" }) }));
  }
  while (s.pending(appsService.list).length) await s.list(apps);
}

test("T3052 a press that joins the automatic update says nothing about an unknown job", async t => {
  const s = await updating(t, "joined");
  await s.answer(appsService.updateAll, { job: "group" });
  assert.ok(!s.says(ACCEPTED) && !s.says(UNCONFIRMED), "while it is at work");
  await settle(s, [copy], done);
  assert.ok(!s.says(ACCEPTED) && !s.says(UNCONFIRMED), "once it has ended");
});

test("T3052 a job that is not seen again, and the app up to date: no line", async t => {
  const s = await updating(t, "lost-current");
  await s.answer(appsService.updateAll, { job: "another" });
  await settle(s, [copy]);
  assert.ok(!s.says(ACCEPTED) && !s.says(UNCONFIRMED));
});

test("T3052 a result that is truly not known says what to do", async t => {
  const s = await updating(t, "lost-behind");
  await s.answer(appsService.updateAll, { job: "another" });
  await settle(s, [behind]);
  assert.ok(!s.says(ACCEPTED));
  assert.ok(s.says(UNCONFIRMED));
});

test("T3052 the joined update that failed is said to have failed", async t => {
  const s = await updating(t, "joined-failed");
  await s.answer(appsService.updateAll, { job: "group" });
  await settle(s, [behind], { ...group, step: "failed", error: "Offline" });
  assert.ok(s.says("You’re offline. Try again when you’re connected."));
});

const install = { job: "i1", kind: "install", id, source: "primary", by: "person", step: "preparing" };

/** The page of an app that is not installed, with Install pressed and its job at work. */
async function installing(t, name) {
  const now = { at: 1000 };
  t.mock.method(Date, "now", () => now.at);
  const s = await open(t, name, { defaultSection: "discover" });
  await s.watch();
  await s.list([]);
  await act(() => s.screen.root.findAllByType(AppTile)[0].props.onPress());
  while (s.pending(appsService.list).length) await s.list([]);
  await s.answer(appsService.look, offer);
  await s.press("Install");
  await s.answer(appsService.install, { job: "i1" });
  await s.watch(install);
  const sent = method => s.calls.filter(c => c.method === method).length;
  /** The job is over without the app: the List and the Look that the page asks for then. */
  async function end(step, fields) {
    const job = { ...install, step, changed: false, restart: false, ...fields };
    await s.watch(job);
    while (s.pending(appsService.list).length) await s.list([]);
    if (s.pending(appsService.look).length) await s.answer(appsService.look, offer);
  }
  return { ...s, now, sent, end };
}

test("T3074 a press that follows Install at once does not cancel it; one made later does", async t => {
  const s = await installing(t, "twice");
  await s.press("Cancel");
  s.now.at += 900;
  await s.press("Cancel");
  assert.equal(s.sent(appsService.cancel), 0);
  s.now.at += 200;
  await s.press("Cancel");
  assert.equal(s.sent(appsService.cancel), 1);
});

for (const [step, fields] of [["cancelled", {}], ["failed", { error: "Offline" }], ["failed", { error: "Failed" }]]) {
  const how = fields.error ?? step;
  test(`T3074 Install is offered again after a job that ended as ${how}, without Reload`, async t => {
    const s = await installing(t, `again-${how}`);
    await s.end(step, fields);
    assert.ok(s.button("Install"), "Install");
  });
}

test("T3074 Install that comes back in Cancel's place takes no press at once", async t => {
  const s = await installing(t, "back");
  s.now.at += 2000;
  await s.press("Cancel");
  await s.answer(appsService.cancel, {});
  await s.end("cancelled");
  await s.press("Install");
  assert.equal(s.sent(appsService.install), 1);
  s.now.at += 1100;
  await s.press("Install");
  assert.equal(s.sent(appsService.install), 2);
});

test("T3074 Update All: a press that follows it at once does not cancel, and back after Cancel it waits too", async t => {
  const now = { at: 1000 };
  t.mock.method(Date, "now", () => now.at);
  const s = await open(t, "all", { defaultSection: "updates" });
  await s.watch();
  await s.list([behind]);
  await s.press("Update All");
  await s.answer(appsService.updateAll, { job: "group" });
  const own = { ...group, by: "person" };
  await s.watch(own);
  const sent = method => s.calls.filter(c => c.method === method).length;
  await s.press("Cancel");
  assert.equal(sent(appsService.cancel), 0);
  now.at += 1100;
  await s.press("Cancel");
  assert.equal(sent(appsService.cancel), 1);
  await s.answer(appsService.cancel, {});
  await settle(s, [behind], { ...own, step: "cancelled", changed: false, restart: false });
  await s.press("Update All");
  assert.equal(sent(appsService.updateAll), 1);
  now.at += 1100;
  await s.press("Update All");
  assert.equal(sent(appsService.updateAll), 2);
});

// What the service can answer for a job that failed (T3094). The three that say the person has a
// copy are left to what List shows.
const ERRORS = ["Offline", "SourceDown", "BadSignature", "UnknownSource", "SourceOff", "UnknownApp", "NoCatalogue",
  "NoRoom", "NotInstalled", "Changed", "Busy", "UnknownJob", "TooLate", "NoRuntime", "NoFramework", "Interrupted",
  "BadRequest", "NotAllowed", "Failed", "SomethingNewer"];
const FAILURE = /Software couldn’t|You’re offline|enough space/;

for (const error of ERRORS) {
  test(`T3094 after an install that failed with ${error}: the line, and Install again`, async t => {
    const s = await installing(t, `failed-${error}`);
    const fields = error === "NoFramework" ? { error, too_old: "framework" } : { error };
    await s.watch({ ...install, step: "failed", ...fields });
    // The page stays while the apps are listed again, and says it at once.
    assert.match(s.said(), FAILURE, "at once");
    assert.ok(s.says("Maps") && s.says("Permission Requests"), "the app's page");
    assert.ok(!s.says("Loading the Catalog"), "not an empty window");
    assert.ok(!s.button("Install"), "no Install on a reading that is over");
    while (s.pending(appsService.list).length) await s.list([]);
    assert.match(s.said(), FAILURE, "before the source answered");
    if (s.pending(appsService.look).length) await s.answer(appsService.look, offer);
    assert.match(s.said(), FAILURE, "and after");
    assert.ok(s.button("Install"), "Install");
    assert.ok(!s.says("Reload this page"), "nothing to do by hand");
    s.now.at += 2000;
    await s.press("Install");
    assert.equal(s.sent(appsService.install), 2);
    assert.doesNotMatch(s.said(), FAILURE, "gone at the next press");
  });
}

for (const isAway of [false, true]) {
  test(`T3094 the failure is still there on coming back${isAway ? ", also when it came while away" : ""}`, async t => {
    const s = await installing(t, `kept-${isAway}`);
    const failed = { ...install, step: "failed", error: "Failed" };
    const leave = () => act(() => s.screen.root.find(n => n.props.onPress && String(n.props.label) === "Back").props.onPress());
    const back = async () => {
      await act(() => s.screen.root.findAllByType(AppTile)[0].props.onPress());
      while (s.pending(appsService.list).length) await s.list([]);
      if (s.pending(appsService.look).length) await s.answer(appsService.look, offer);
    };
    if (isAway) await leave();
    await s.watch(failed);
    while (s.pending(appsService.list).length) await s.list([]);
    if (s.pending(appsService.look).length) await s.answer(appsService.look, offer);
    if (!isAway) {
      await act(() => new Promise(resolve => setTimeout(resolve, 1100)));
      await leave();
    }
    // The service no longer names the job.
    await s.watch();
    await back();
    assert.match(s.said(), FAILURE);
    assert.ok(s.button("Install"), "Install");
    const line = s.screen.root.findAll(n => typeof n.type !== "string" && n.props.role === "status")
      .filter(n => FAILURE.test(s.textOf(n)));
    assert.equal(line.length === 0, !isAway, "announced once");
  });
}

// Without the network the source cannot be asked again, and nothing would ask once it is back: the
// offer read before stays (T3188).
for (const error of ["Offline", "SourceDown"]) {
  test(`T3188 after an install that failed with ${error}, Install stays and works once the source answers`, async t => {
    const s = await installing(t, `unreached-${error}`);
    await s.watch({ ...install, step: "failed", error });
    while (s.pending(appsService.list).length) await s.list([]);
    // A question to the source now would fail as the install did.
    for (const look of s.pending(appsService.look)) {
      look.done = true;
      await act(async () => look.resolve({ kind: "failed", error: `com.rougeos.Apps.${error}`, parameters: {} }));
    }
    assert.ok(s.button("Install"), "Install");
    assert.match(s.said(), FAILURE);
    assert.equal(s.sent(appsService.look), 1, "the offer read before");
    s.now.at += 2000;
    await s.press("Install");
    await s.answer(appsService.install, { job: "i2" });
    await s.watch({ ...install, job: "i2" });
    assert.equal(s.sent(appsService.install), 2);
    assert.ok(s.button("Cancel"), "the second install is at work");
  });
}

test("T3188 after an install that reached the source and failed, it is asked again", async t => {
  const s = await installing(t, "reached");
  await s.watch({ ...install, step: "failed", error: "Failed" });
  while (s.pending(appsService.list).length) await s.list([]);
  assert.equal(s.pending(appsService.look).length, 1);
});

for (const error of ["Offline", "SourceDown"]) {
  test(`T3188 a start that is refused with ${error} leaves Install`, async t => {
    const s = await installing(t, `first-${error}`);
    await s.end("cancelled");
    s.now.at += 2000;
    await s.press("Install");
    const [start] = s.pending(appsService.install);
    start.done = true;
    await act(async () => start.resolve({ kind: "failed", error: `com.rougeos.Apps.${error}`, parameters: {} }));
    while (s.pending(appsService.list).length) await s.list([]);
    assert.ok(s.button("Install"), "Install");
    assert.equal(s.sent(appsService.look), 2, "no question beyond the one after Cancel");
  });
}
