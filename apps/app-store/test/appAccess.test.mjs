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
const folder = mkdtempSync(join(scratch, "store-access-"));
after(() => rmSync(folder, { recursive: true, force: true }));
const bundle = join(folder, "controller.mjs");
await build({
  stdin: {
    contents: `
      export { appsService } from "@rouge-kit/system";
      export { useAppAccess } from "./src/useAppAccess.ts";
      export { useStoreInventory } from "./src/useStoreInventory.ts";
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
const { appsService, useAppAccess, useStoreInventory } = await import(pathToFileURL(bundle).href);
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const id = "org.example.Studio";
const offer = { source: "store", commit: "new" };
const installed = { id, source: "previous", branch: "stable", commit: "old", place: "account" };
const selected = { id, offer, installed };
const listing = { id, ...offer, branch: "beta", name: "Studio", version: "1", can: "OtherSource", disk: 400, download: 120, brings: [] };

// Kit decodes every generated reply. This stand-in only schedules delivery,
// including answers already on their way when a request is retired.
async function session(t, useController = useAppAccess) {
  const calls = [];
  function call(method, parameters, { signal }) {
    assert.ok(method === appsService.list || method === appsService.look || method === appsService.access);
    const { promise, resolve } = Promise.withResolvers();
    calls.push({
      method: method.method, parameters, signal,
      finish: async result => act(async () => resolve(result)),
      answer: async fields => act(async () => resolve({ kind: "done", value: method.read(fields) })),
    });
    return promise;
  }
  const views = [];
  function Probe({ selection }) {
    views.push(useController(selection, call));
    return null;
  }
  let root;
  await act(() => { root = create(createElement(Probe)); });
  t.after(() => act(() => root.unmount()));
  assert.deepEqual(calls.map(c => c.method), useController === useStoreInventory ? ["List"] : []);
  return {
    calls,
    get current() { return views.at(-1); },
    async select(selection) {
      const first = views.length;
      await act(() => root.update(createElement(Probe, { selection })));
      return views[first];
    },
  };
}

const network = { kind: "share", name: "network" };
const wayland = { kind: "socket", name: "wayland" };
const dri = { kind: "device", name: "dri" };
const allDevices = { kind: "device", name: "all" };
const baseline = { what: { kind: "folder", name: "~/user", level: "write" }, from: "image", asked: false };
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
    assert.deepEqual(app.permissions.value.gets.map(g => [g.what.name, g.from, g.isAsked]),
      permissions.gets.map(g => [g.what.name, g.from, g.asked]));
    assert.deepEqual(app.permissions.value.refused.map(r => [r.what.kind, r.what.name, r.what.level, r.part.map(p => p.name)]),
      permissions.refused.map(r => [r.what.kind, r.what.name, r.what.level, r.part.map(p => p.name)]));
  }
});

test("the installed grant is independent of the offered build and late replies", async t => {
  const s = await session(t);
  await s.select(selected);
  const [look, access] = s.calls;
  assert.deepEqual(s.calls.map(c => [c.method, c.parameters]), [["Look", { id, source: "store" }], ["Access", { id }]]);
  await access.answer({ ...installed, access: { gets: [{ what: allDevices, from: "account", asked: true }], refused: [] } });
  const current = s.current.installed;
  assert.equal(current.value.access.value.gets[0].from, "account");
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
  catalogue: { path: "/generated/apps", asked: 50 } };
const active = { id, source: "previous", commit: "old", place: "account", disk: 425,
  in_image: true, running: true, update_missing: "unknown-source" };
const inventory = { apps: [active], sources: [source], shared_disk_missing: "not-measured" };
const page = { id, offer };
const offline = { kind: "failed", error: "io.rouge.Apps.Offline", parameters: {} };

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
