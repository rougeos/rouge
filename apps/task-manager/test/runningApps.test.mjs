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

test("running apps keep their own readings through late labels, exit and restart", async t => {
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
        export { appWindow } from "@rouge-kit/icons";
        export { useRunningApps } from "./src/useRunningApps.ts";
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
  const { apps, current, appWindow, observeRunningApps, useRunningApps } = await import(pathToFileURL(bundle).href);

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

  // Keep Kit’s reader. Only the installed-app helper’s messages are generated.
  const readNames = apps.names.read;
  let announce, unavailable;
  let ended = 0;
  t.mock.property(apps, "names", {
    family: apps.names.family, name: apps.names.name,
    observe(read, none) {
      announce = read;
      unavailable = none;
      return () => { ended++; };
    },
  });
  const labels = (entries, isWhole) => act(() => announce(readNames({ apps: entries, iconFolders: [], isWhole }, 0)));

  let root;
  let state;
  function Probe() {
    state = useRunningApps();
    return null;
  }
  const rows = () => state.activity.value;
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

  await act(() => { root = create(createElement(Probe)); });
  t.after(async () => { if (root) await act(() => root.unmount()); });
  assert.equal(current(apps.names).kind, "unknown");
  assert.equal(state.isSample, false);
  assert.equal(state.activity.kind, "unknown");
  await until(() => state.activity.kind === "noService", "missing session folder");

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
  assert.deepEqual(row(studio), { app: { id: studio, name: studio, icon: appWindow }, cpu: undefined, memoryBytes: 1000 });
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
    assert.deepEqual(row(studio), { app: { id: studio, name: studioName, icon: appWindow }, cpu: busy, memoryBytes: 1000 });
    assert.deepEqual(row(notes), { app: { id: notes, name: notesName, icon: appWindow }, cpu: undefined, memoryBytes: 120 });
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
  await act(unavailable);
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
  await until(() => state.activity.kind === "noService", "service interrupted");
  assert.equal(rows(), undefined);
  mkdirSync(slice);
  await until(() => state.activity.kind === "value", "empty session");
  assert.deepEqual(rows(), []);
  await act(() => root.unmount());
  root = undefined;
  assert.equal(ended, 1);
  assert.equal(current(apps.names).kind, "unknown");
  assert.equal(stops, 1);
  assert.equal(current(apps.running).kind, "unknown");
});
