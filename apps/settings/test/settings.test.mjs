import assert from "node:assert/strict";
import childProcess from "node:child_process";
import { EventEmitter } from "node:events";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { PassThrough } from "node:stream";
import { after, test } from "node:test";
import { setTimeout as sleep } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";
import { serviceFiles } from "../../../kit/packages/cli/node/service-files.mjs";
import { readDeclaration } from "../../../kit/packages/cli/node/declaration.mjs";
import { startFakeService } from "@rouge-kit/system/testing";
import { build } from "esbuild";
import { act, createElement } from "react";

const app = fileURLToPath(new URL("..", import.meta.url));
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "settings-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "controllers.mjs");
await build({
  stdin: {
    contents: `export { useBatteryStatus } from "./useBatteryStatus.ts";
      export { useSleepTimes } from "./useSleepTimes.ts";
      export { useSoundOutput } from "./useSoundOutput.ts";
      export { openWindowState, useSettingsWindow } from "./useSettingsWindow.ts";
      export { LiveDb } from "@rouge-kit/live-query";
      export { sound } from "@rouge-kit/system";
      export { runLaunch } from "../../../kit/packages/react/src/launch.ts";
      export { render } from "@rouge-kit/react";`,
    resolveDir: join(app, "src"),
  },
  outfile: bundle,
  platform: "node",
  format: "esm",
  bundle: true,
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
});

globalThis.__kitHost = {
  connect() {},
  apply() {},
  request(json) {
    assert.equal(JSON.parse(json).op, "language");
    return "null";
  },
  dropBytes() {},
};
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const { LiveDb, useBatteryStatus, useSleepTimes, useSoundOutput, openWindowState, useSettingsWindow, sound, render, runLaunch } =
  await import(pathToFileURL(bundle).href);

let page;
async function mount(t, usePage) {
  function Read() {
    page = usePage();
    return null;
  }
  await act(async () => render(createElement(Read)));
  t.after(async () => act(async () => render(null)));
}

async function until(condition) {
  const end = performance.now() + 5000;
  while (!condition()) {
    assert.ok(performance.now() < end, String(condition));
    await act(async () => sleep(5));
  }
}

// Exercise Kit's actual family subscriptions and write protocol, with no hardware.
async function helper(t, family, source, usePage) {
  t.mock.property(process, "env", { ...process.env, KIT_SYSTEM_HELPER: fileURLToPath(import.meta.url) });
  const stdin = new PassThrough();
  const stdout = new PassThrough();
  const writes = [];
  stdin.on("data", bytes => writes.push(JSON.parse(bytes.toString())));
  const spawn = t.mock.method(childProcess, "spawn", (path, args) => {
    assert.equal(path, process.env.KIT_SYSTEM_HELPER);
    assert.deepEqual(args, [family]);
    return Object.assign(new EventEmitter(), { stdin, stdout, pid: 1 });
  });
  await mount(t, usePage);
  assert.equal(spawn.mock.callCount(), 1);
  const send = data => act(async () => { stdout.write(JSON.stringify(data) + "\n"); });
  await send({ family, protocol: 1 });
  return {
    writes,
    report: (state, value) => send({ source, state, value }),
    answer: result => send({ write: writes.at(-1).id, result }),
  };
}

test("battery absence, lost service, missing readings and a measured zero stay separate", async t => {
  const { report, writes } = await helper(t, "power", "power.battery", useBatteryStatus);
  assert.deepEqual(page, { status: "unknown" });
  await report("value", { isPresent: false });
  assert.deepEqual(page, { status: "noBattery" });
  await report("noService");
  assert.deepEqual(page, { status: "noService" });
  await report("value", { isPresent: true, state: "charging", percentage: 0, timeToFull: 3600, chargeCycles: 0 });
  assert.deepEqual(page, {
    status: "battery", level: 0, state: "charging", timeToEmpty: undefined, timeToFull: 3600, health: undefined, chargeCycles: 0,
  });
  await report("value", { isPresent: true, health: 93, state: "discharging", timeToEmpty: 37 });
  assert.deepEqual(page, {
    status: "battery", level: undefined, state: "discharging", timeToEmpty: 37, timeToFull: undefined,
    health: 93, chargeCycles: undefined,
  });
  await report("unknown");
  assert.deepEqual(page, { status: "unknown" });
  assert.deepEqual(writes, []);
});

test("sound edits just a known field on the current device, and follows the value reported back", async t => {
  const { report, writes, answer } = await helper(t, "sound", "sound.output", () => useSoundOutput(sound.output));
  assert.equal(page.value.kind, "unknown");
  await report("noService");
  assert.equal(page.value.kind, "noService");
  await report("value", { isPresent: false });
  assert.equal(page.value.value.isPresent, false);
  assert.equal(page.onVolume, undefined);
  assert.equal(page.onMute, undefined);
  await report("value", { isPresent: true, volume: 0 });
  assert.equal(page.value.value.volume, 0);
  assert.equal(page.onMute, undefined);
  const oldVolume = page.onVolume;
  await report("value", { isPresent: true, name: "Speakers", volume: 1.1, isMuted: false });
  assert.equal(page.value.value.volume, 1.1);
  await act(async () => {
    oldVolume(0.6);
    page.onVolume(-0.1);
    page.onVolume(1.1);
    page.onMute(false);
    page.onVolume(0.4);
    page.onMute(true);
  });
  assert.equal(writes.length, 1);
  assert.equal(writes[0].write, "sound.output");
  assert.deepEqual(writes[0].value, { volume: 0.4 });
  assert.equal(page.isPending, true);
  assert.equal(page.onMute, undefined);
  await answer("done");
  assert.equal(page.value.value.volume, 1.1);
  await report("value", { isPresent: true, volume: 0.39, isMuted: false });
  assert.equal(page.value.value.volume, 0.39);
  await act(async () => page.onMute(true));
  assert.deepEqual(writes[1].value, { isMuted: true });
  await answer("refused");
  assert.equal(page.refusal.kind, "refused");
  assert.equal(page.value.value.isMuted, false);
  await act(async () => page.onMute(true));
  await answer("unknown");
  assert.equal(page.refusal.kind, "unknown");
  await report("unknown");
  assert.equal(page.onMute, undefined);
  await report("value", { isPresent: true, isMuted: true });
  assert.equal(page.onVolume, undefined);
  assert.equal(page.value.value.isMuted, true);
  assert.equal(writes.length, 3);
});

async function sleepService(t) {
  const calls = [];
  const service = { interface: "com.rougeos.Sleep", socket: { path: "" } };
  const fake = await startFakeService(service, call => calls.push(call));
  const address = fake.at({ service }).service;
  await mount(t, () => useSleepTimes(address));
  t.after(fake.stop);
  await until(() => calls.length === 1);
  assert.equal(calls[0].method, "Watch");
  assert.equal(calls[0].isFollowed, true);
  return calls;
}

test("sleep accepts the image’s wider range, blocks edits without permission or usable data and discards stale menu actions", async t => {
  const calls = await sleepService(t);
  assert.equal(page.change, undefined);
  calls[0].progress({ battery: 5, plugged: 604800, may_set: false });
  await until(() => page.state.status === "ready");
  assert.deepEqual(page.state.times, { battery: 5, plugged: 604800, canEdit: false });
  assert.equal(page.change, undefined);
  calls[0].progress({ battery: 0, plugged: 0, may_set: true });
  await until(() => page.state.times.plugged === 0);
  assert.equal(page.change, undefined);
  calls[0].progress({ battery: 600, plugged: 1800, may_set: true });
  await until(() => page.change);
  const stale = page.change;
  calls[0].progress({ battery: 900, plugged: 1800, may_set: true });
  await until(() => page.state.times.battery === 900);
  await act(async () => {
    stale("battery", 300);
    page.change("battery", 0);
    page.change("battery", 179);
    page.change("plugged", 86401);
    page.change("battery", 900);
    page.change("plugged", 0);
    page.change("battery", 300);
  });
  await until(() => calls.length === 2);
  assert.equal(page.state.status, "pending");
  assert.equal(page.change, undefined);
  assert.equal(page.state.times.plugged, 1800);
  assert.equal(calls[1].method, "SetTimes");
  assert.deepEqual(calls[1].parameters, { plugged: 0 });
  calls[1].answer({});
  await until(() => calls.length === 3);
  assert.equal(page.state.status, "checking");
  assert.equal(calls[2].method, "Watch");
  calls[2].progress({ battery: 300, plugged: 0, may_set: true });
  await until(() => page.change);
  assert.deepEqual(page.state.times, { battery: 300, plugged: 0, canEdit: true });
});

test("after a disconnect one replacement watch refreshes the pair and the permission", async t => {
  const calls = await sleepService(t);
  calls[0].progress({ battery: 600, plugged: 1800, may_set: true });
  await until(() => page.change);
  const old = page.change;
  calls[0].close();
  await until(() => page.check);
  assert.equal(page.change, undefined);
  await until(() => calls.length === 2);
  calls[1].progress({ battery: 1200, plugged: 0, may_set: false });
  await until(() => page.state.status === "ready");
  assert.deepEqual(page.state.times, { battery: 1200, plugged: 0, canEdit: false });
  await act(async () => { old("battery", 180); });
  assert.equal(page.change, undefined);
  assert.deepEqual(calls.map(call => call.method), ["Watch", "Watch"]);
});

test("a lost save and a refusal both trigger a reread, never a second write", async t => {
  const calls = await sleepService(t);
  const reading = { battery: 600, plugged: 1800, may_set: true };
  calls[0].progress(reading);
  await until(() => page.change);
  await act(async () => { page.change("battery", 300); });
  await until(() => calls.length === 2);
  assert.deepEqual(calls[1].parameters, { battery: 300 });
  calls[1].close();
  await until(() => calls.length === 3);
  assert.equal(calls[2].method, "Watch");
  calls[2].progress({ ...reading, battery: 999999 });
  await until(() => page.check);
  assert.equal(page.state.problem, "unknown");
  assert.equal(page.change, undefined);
  await act(async () => page.check());
  await until(() => calls.length === 4);
  calls[3].progress(reading);
  await until(() => page.change);
  assert.equal(page.state.problem, "unknown");
  await act(async () => { page.change("battery", 300); });
  await until(() => calls.length === 5);
  calls[4].fail("NotAllowed");
  await until(() => calls.length === 6);
  calls[5].progress({ ...reading, may_set: false });
  await until(() => page.state.status === "ready");
  assert.equal(page.state.problem, "failed");
  assert.equal(page.change, undefined);
  assert.equal(page.state.times.battery, 600);
  assert.deepEqual(calls.map(call => call.method), ["Watch", "SetTimes", "Watch", "Watch", "SetTimes", "Watch"]);
});

test("the window restores only a selected page and size, and works without a state folder", async t => {
  // The headless app check uses the reserved folder. Exercise the same
  // schema, reads and writes here without Kit's native WAL extension.
  const opened = t.mock.method(LiveDb, "openState", async (name, options) => {
    const db = await LiveDb.open(join(dir, name), options);
    return "reason" in db ? db : { db };
  });
  let saved = await openWindowState();
  assert.equal(saved.area, "battery");
  for (const area of ["sound", "password"]) {
    await mount(t, () => useSettingsWindow(saved));
    assert.equal(page.area, saved.area);
    await act(async () => {
      page.open(area);
      page.keep({ width: 840, height: 550 });
    });
    saved.db.raw.close();
    saved = await openWindowState();
    assert.equal(saved.area, area);
    assert.deepEqual(saved.size, { width: 840, height: 550 });
    assert.deepEqual({ ...saved.db.get("SELECT * FROM windows") }, { id: 1, area, width: 840, height: 550 });
  }
  saved.db.raw.exec("PRAGMA user_version = 2");
  saved.db.raw.close();
  assert.equal(await openWindowState(), undefined);
  opened.mock.restore();
  t.mock.property(process, "env", { ...process.env, ROUGE_RESERVED_DIR: "", XDG_DATA_HOME: "" });
  assert.equal(await openWindowState(), undefined);
});

test("a link to a page opens it, in a Settings that starts and in one that runs", async t => {
  // The launch that started the app waits for the window's handler.
  runLaunch({ kind: "link", uri: "rouge-settings:sound" });
  await mount(t, () => useSettingsWindow(undefined));
  assert.equal(page.area, "sound");
  await act(async () => { runLaunch({ kind: "link", uri: "rouge-settings:battery" }); });
  assert.equal(page.area, "battery");
  // A page that is not one of the window's, and words that are no link of ours: nothing moves.
  for (const uri of ["rouge-settings:apps.defaults", "rouge-settings:accounts", "https:sound"]) {
    await act(async () => { runLaunch({ kind: "link", uri }); });
    assert.equal(page.area, "battery", uri);
  }
  await act(async () => { runLaunch({ kind: "link", uri: "rouge-settings:sound" }); });
  assert.equal(page.area, "sound");
});

test("the app's desktop entry takes the links to its pages", () => {
  const entry = serviceFiles(readDeclaration(app), { installed: "/usr/lib/rouge/apps/settings" })["applications/com.rougeos.Settings.desktop"];
  assert.match(entry, /^MimeType=x-scheme-handler\/rouge-settings;$/m);
  assert.match(entry, /^X-Rouge-OnBus=true$/m);
});
