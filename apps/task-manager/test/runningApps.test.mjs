// Only generated app.slice files. Keep Kit’s reader, aggregation, subscription
// lifetime and controller together, with no access to the session's own units.
import assert from "node:assert/strict";
import { closeSync, mkdirSync, mkdtempSync, openSync, renameSync, rmSync, writeFileSync, writeSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { setTimeout as sleep } from "node:timers/promises";
import { pathToFileURL } from "node:url";
import { build } from "esbuild";
import { createElement } from "react";
import { act, create } from "react-test-renderer";

globalThis.IS_REACT_ACT_ENVIRONMENT = true;

async function loadController(t) {
  const app = join(import.meta.dirname, "..");
  const scratch = join(app, "../../build");
  mkdirSync(scratch, { recursive: true });
  const folder = mkdtempSync(join(scratch, "running-apps-"));
  t.after(() => rmSync(folder, { recursive: true, force: true }));

  const bundle = join(folder, "controller.mjs");
  await build({
    stdin: {
      contents: `
        export { apps, current } from "@rouge-kit/system";
        export { observeRunningApps } from "@rouge-kit/system/testing";
        export { useTaskManager } from "./src/useTaskManager.ts";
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
  const { apps, current, observeRunningApps, useTaskManager } = await import(pathToFileURL(bundle).href);

  // Mock all three sources before mounting. Only the first test starts Kit's
  // worker, and only in a generated tree, never on the current account.
  const sources = {};
  const readNames = apps.names.read;
  for (const key of ["running", "names", "copies"]) {
    const { family, name } = apps[key];
    t.mock.property(apps, key, {
      family, name,
      observe(read, none, unknown) {
        sources[key] = { read, none, unknown };
        return () => { delete sources[key]; };
      },
    });
  }

  let root;
  let state;
  function Probe() {
    state = useTaskManager();
    return null;
  }
  const close = () => act(() => {
    root?.unmount();
    root = undefined;
  });
  t.after(close);
  return {
    apps, current, folder, observeRunningApps, sources,
    mount: () => act(() => { root = create(createElement(Probe)); }),
    close,
    get state() { return state; },
    labels: (entries, isWhole = true) => act(() => sources.names.read(readNames({ apps: entries, iconFolders: [folder], isWhole }, 0))),
    copies: (...copies) => act(() => sources.copies.read({ copies })),
    totals: (...totals) => act(() => sources.running.read(totals)),
  };
}

test("running apps keep their own readings through late labels, exit and restart", async t => {
  const manager = await loadController(t);
  const { apps, current, folder, observeRunningApps, sources, labels } = manager;

  // Deliver each reading in order, even if the worker already has the next
  // one. In particular a new baseline and an idle interval must stay distinct.
  const slice = join(folder, "app.slice");
  const pending = [];
  let starts = 0;
  let stops = 0;
  t.mock.method(apps.running, "observe", (read, unavailable) => {
    starts++;
    const stop = observeRunningApps(rows => pending.push(() => read(rows)), () => pending.push(unavailable), { folder: slice, interval: 40 });
    return () => { stops++; stop(); };
  });

  const rows = () => manager.state.activity.value;
  const studio = "org.example.Studio";
  const notes = "org.example.Note-Book";
  const row = id => rows()?.find(entry => entry.app.id === id);
  async function until(condition, label) {
    const end = Date.now() + 10_000;
    while (!condition()) {
      if (Date.now() > end) assert.fail(label + ": " + JSON.stringify(current(apps.running)));
      if (pending.length) await act(pending.shift());
      else await sleep(5);
    }
  }

  await manager.mount();
  assert.equal(current(apps.names).kind, "unknown");
  assert.equal(manager.state.isSample, false);
  assert.equal(manager.state.activity.kind, "unknown");
  await until(() => manager.state.activity.kind === "noService", "missing session folder");

  // Publish both instances at once so a reader never sees half the fixture.
  const initial = join(folder, "incoming");
  const first = "app-org.example.Studio.service";
  const second = "app-org.example.Studio@2.service";
  const flatpak = String.raw`app-flatpak-org.example.Note\x2dBook-7.scope`;
  const memory = (path, bytes) => writeFileSync(join(path, "memory.stat"), `anon ${bytes - 30}\nkernel 20\nshmem 10\nfile 1000\n`);
  const cpu = (path, usec) => writeFileSync(join(path, "cpu.stat"), `usage_usec ${usec}\n`);
  mkdirSync(initial);
  for (const unit of [first, second, flatpak, "unrelated.service"]) mkdirSync(join(initial, unit));
  cpu(join(initial, first), 5000);
  cpu(join(initial, second), 6000);
  memory(join(initial, first), 640);
  memory(join(initial, second), 360);
  memory(join(initial, flatpak), 120);
  renameSync(initial, slice);

  await until(() => rows()?.length === 2, "two desktop IDs");
  assert.deepEqual(row(studio), { app: { id: studio, name: studio, icon: undefined }, cpu: undefined, memoryBytes: 1000 });
  assert.equal(row(notes).memoryBytes, 120);
  await until(() => row(studio)?.cpu === 0, "idle after a baseline");
  assert.equal(row(notes).cpu, undefined);
  // The worker keeps descriptors open. Update a fixed-width counter in
  // place, without an intervening empty file that would reset the baseline.
  const file = openSync(join(slice, first, "cpu.stat"), "r+");
  try {
    writeSync(file, "usage_usec 9000\n");
  } finally {
    closeSync(file);
  }
  await until(() => row(studio)?.cpu > 0, "busy interval");
  const reading = current(apps.running);
  const busy = reading.value.find(app => app.id === studio).cpu;
  function checkReading(studioName, notesName) {
    assert.equal(current(apps.running), reading);
    assert.equal(rows().length, 2);
    assert.deepEqual(row(studio), { app: { id: studio, name: studioName, icon: undefined }, cpu: busy, memoryBytes: 1000 });
    assert.deepEqual(row(notes), { app: { id: notes, name: notesName, icon: undefined }, cpu: undefined, memoryBytes: 120 });
  }

  // The image alone at first. Even a whole list without Notes says nothing about its exit.
  const image = [[studio, "Studio", 3]];
  const installed = [[studio, "Atelier", 3], [notes, "Atelier", 1]];
  await labels(image, false);
  assert.equal(current(apps.names).value.isWhole, false);
  checkReading("Studio", notes);
  await labels(installed, true);
  assert.equal(current(apps.names).value.isWhole, true);
  checkReading("Atelier", "Atelier");
  await labels([[studio, "Studio", 3], [notes, "Carnet", 1]], true);
  checkReading("Studio", "Carnet");
  await labels(image, true);
  checkReading("Studio", notes);
  await act(sources.names.none);
  checkReading(studio, notes);
  assert.equal(starts, 1);
  await until(() => row(studio)?.cpu === 0, "idle after work");

  renameSync(join(slice, second), join(folder, "ended"));
  await until(() => row(studio)?.memoryBytes === 640, "remaining instance");
  assert.equal(row(studio).cpu, 0);
  renameSync(join(slice, first), join(folder, "exited"));
  await until(() => !row(studio), "exit");
  await labels(installed, true);
  assert.deepEqual(rows().map(entry => entry.app.id), [notes]);
  assert.equal(row(notes).app.name, "Atelier");
  assert.equal(row(notes).memoryBytes, 120);

  const fresh = join(folder, "new");
  mkdirSync(fresh);
  cpu(fresh, 2_000_000);
  renameSync(fresh, join(slice, first));
  await until(() => row(studio), "same ID restarts");
  assert.equal(row(studio).app.name, "Atelier");
  assert.equal(row(studio).cpu, undefined);
  assert.equal(row(studio).memoryBytes, undefined);
  await until(() => row(studio)?.cpu === 0, "idle with no memory reading");
  assert.equal(row(studio).memoryBytes, undefined);
  memory(join(slice, first), 2048);
  await until(() => row(studio)?.memoryBytes === 2048, "memory recovers");

  renameSync(slice, join(folder, "disconnected"));
  await until(() => manager.state.activity.kind === "noService", "service interrupted");
  assert.equal(rows(), undefined);
  mkdirSync(slice);
  await until(() => manager.state.activity.kind === "value", "empty session");
  assert.deepEqual(rows(), []);
  await manager.close();
  assert.deepEqual(sources, {});
  assert.equal(current(apps.copies).kind, "unknown");
  assert.equal(current(apps.names).kind, "unknown");
  assert.equal(stops, 1);
  assert.equal(current(apps.running).kind, "unknown");
});

test("launch IDs survive unit changes, equal times and replacement under the same app ID", async t => {
  const manager = await loadController(t);
  const { copies, totals, labels, folder, sources } = manager;
  await manager.mount();
  const id = "org.example.Studio";
  const row = () => manager.state.activity.value[0];
  const original = {
    id, start: "first", starts: ["first", "sandbox"], name: "Studio", isInstalled: true,
    startedAt: 0, cpu: 0, memory: undefined,
  };
  const second = { ...original, start: "second", starts: ["second"], cpu: undefined, memory: 0 };
  const icon = { folder, file: "studio.png", stamp: "one" };

  await copies(original, second);
  await labels([[id, "Studio", 1, 0, icon.file, icon.stamp]]);
  assert.equal(manager.state.activity.kind, "unknown");
  await totals({ id, cpu: 1.25, memory: 1000 });
  assert.equal(manager.state.isSample, false);
  assert.equal(manager.state.onQuit, undefined);
  assert.deepEqual(row(), {
    app: { id, name: "Studio", icon }, cpu: 1.25, memoryBytes: 1000,
    launches: [
      { id: "first", starts: ["first", "sandbox"], name: "Studio", startedAt: 0, cpu: 0, memoryBytes: undefined },
      { id: "second", starts: ["second"], name: "Studio", startedAt: 0, cpu: undefined, memoryBytes: 0 },
    ],
  });

  // The desktop service ended before its sandbox. A new installation and a
  // new launch can arrive without any change to the app's total (T2233).
  const remaining = { ...original, starts: ["sandbox"], isInstalled: false };
  await copies(remaining);
  await labels([[id, "New Studio", 1, 0, icon.file, "two"]]);
  assert.deepEqual(row().app, { id, name: "Studio", icon: undefined });
  assert.deepEqual(row().launches.map(copy => copy.id), ["first"]);
  const replacement = { ...second, start: "third", starts: ["third"], name: undefined, startedAt: undefined };
  await copies(remaining, replacement);
  assert.deepEqual(row().app, { id, name: "New Studio", icon: { ...icon, stamp: "two" } });
  assert.deepEqual(row().launches, [
    { id: "first", starts: ["sandbox"], name: "Studio", startedAt: 0, cpu: 0, memoryBytes: undefined },
    { id: "third", starts: ["third"], name: id, startedAt: undefined, cpu: undefined, memoryBytes: 0 },
  ]);
  await copies(replacement);
  assert.equal(row().app.name, id);
  await totals();
  await copies(original);
  assert.deepEqual(manager.state.activity.value, []);
  await act(sources.running.none);
  assert.equal(manager.state.activity.kind, "noService");
  await manager.close();
  assert.deepEqual(sources, {});
});

test("missing copies preserve totals and uncertain groups keep their unit IDs for group actions", async t => {
  const manager = await loadController(t);
  const { copies, totals, labels, sources } = manager;
  await manager.mount();
  const first = { id: "org.example.One", cpu: 0, memory: undefined };
  const second = { id: "org.example.Two", cpu: undefined, memory: 0 };
  const a = { id: first.id, start: "a", starts: ["a"], name: "Studio", cpu: 2, memory: 500 };
  const b = { ...a, start: "b", starts: ["b"] };
  const other = { ...a, id: second.id, start: "c", starts: ["c"] };
  const rows = () => manager.state.activity.value;
  await totals(first, second);
  await labels([[first.id, "Studio", 1], [second.id, "Studio", 1]]);
  const groups = rows();
  assert.deepEqual(groups.map(row => [row.app.id, row.cpu, row.memoryBytes, row.launches]), [
    [first.id, 0, undefined, undefined],
    [second.id, undefined, 0, undefined],
  ]);

  for (const partial of [[], [a, a], [a, { ...b, starts: ["a"] }], [a, { ...b, starts: [] }], [{ ...a, starts: [""] }]]) {
    await copies(...partial, other);
    assert.deepEqual(rows()[0], groups[0]);
    assert.deepEqual(rows()[1].launches.map(copy => copy.id), ["c"]);
  }
  for (const partial of [
    [a, { ...b, isLaunchUnsure: true }],
    [{ ...a, isLaunchUnsure: true }, b],
    [{ ...a, start: "original" }, { ...b, start: "original" }],
  ]) {
    await copies(...partial, other);
    const { launches, isLaunchUnsure, ...total } = rows()[0];
    assert.deepEqual(total, groups[0]);
    assert.equal(isLaunchUnsure, true);
    assert.deepEqual(launches.flatMap(copy => copy.starts), ["a", "b"]);
    assert.deepEqual(rows()[1].launches.map(copy => copy.id), ["c"]);
  }
  await copies(a, other, b);
  assert.deepEqual(rows()[0].launches.map(copy => copy.id), ["a", "b"]);
  assert.equal(rows()[0].cpu, 0);
  assert.equal(rows()[0].memoryBytes, undefined);
  await act(sources.copies.unknown);
  assert.deepEqual(rows(), groups);
  await copies(a, b);
  await act(sources.copies.none);
  assert.deepEqual(rows(), groups);
  await copies();
  assert.deepEqual(rows(), groups);
});
