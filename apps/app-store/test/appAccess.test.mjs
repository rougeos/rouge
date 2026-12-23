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
const { appsService, useAppAccess } = await import(pathToFileURL(bundle).href);
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const id = "org.example.Studio";
const offer = { source: "store", commit: "new" };
const installed = { id, source: "previous", branch: "stable", commit: "old", place: "account" };
const selected = { id, offer, installed };
const listing = { id, ...offer, branch: "beta", name: "Studio", version: "1", can: "OtherSource", disk: 400, download: 120, brings: [] };

// Kit decodes every generated reply. This stand-in only schedules delivery,
// including answers already on their way when a request is retired.
async function session(t) {
  const calls = [];
  function call(method, parameters, { signal }) {
    assert.ok(method === appsService.look || method === appsService.access);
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
    views.push(useAppAccess(selection, call));
    return null;
  }
  let root;
  await act(() => { root = create(createElement(Probe)); });
  t.after(() => act(() => root.unmount()));
  assert.equal(calls.length, 0);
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
