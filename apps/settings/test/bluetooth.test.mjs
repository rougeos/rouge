// The Settings page and its real controller, with Kit's in-memory service and a host that draws nothing.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { pathToFileURL } from "node:url";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { build } from "esbuild";
import { act, createElement } from "react";

const app = join(import.meta.dirname, "..");
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "settings-bluetooth-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "page.mjs");
await build({
  stdin: {
    contents: `export { BluetoothPage } from "./bluetoothPage.tsx";
      export { useBluetoothPage } from "./useBluetoothPage.ts";
      export { fakeBluetooth } from "@rouge-kit/system/bluetooth/testing";
      export { watch } from "@rouge-kit/system";
      export { fake, Fakes, realOf, render, Window } from "@rouge-kit/react";`,
    resolveDir: join(app, "src"),
  },
  outfile: bundle, platform: "node", format: "esm", bundle: true,
  jsx: "automatic", jsxImportSource: "@rouge-kit/react",
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  plugins: [styleCompilerEsbuild({ css: join(app, "src/app.css") })],
});

let send;
const ops = [];
globalThis.__kitHost = {
  connect(listener) { send = event => listener(JSON.stringify(event)); },
  apply(batch) { ops.push(...JSON.parse(batch).ops); },
  request() { return "null"; },
  dropBytes() {},
};
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const { BluetoothPage, useBluetoothPage, fakeBluetooth, watch, fake, Fakes, realOf, render, Window } =
  await import(pathToFileURL(bundle).href);

function control(name) {
  return ops.findLast(op => op[0] === "c" && op[3].id === "settings-bluetooth-" + name);
}

function press(name, early) {
  const button = control(name);
  assert.ok(button, name);
  send({ t: "press", id: button[1], early });
}

async function open(t, service) {
  ops.length = 0;
  const page = {};
  const fakes = [fake(useBluetoothPage, bluetooth => {
    page.state = realOf(useBluetoothPage)(bluetooth);
    return page.state;
  })];
  await act(async () => render(createElement(Fakes, { fakes },
    createElement(Window, { onClose() {} }, createElement(BluetoothPage, { bluetooth: service })))));
  t.after(async () => act(async () => render(null)));
  return page;
}

test("a missing service is distinct from a missing adapter or an empty list", async t => {
  const radio = fakeBluetooth();
  radio.end();
  const page = await open(t, radio.bluetooth);
  assert.equal(page.state.value.kind, "noService");
  assert.equal(page.state.onPower, undefined);
  assert.equal(control("power"), undefined);
  assert.equal(control("empty"), undefined);
});

test("only known, switchable power has a writer, and opening the page never starts discovery", async t => {
  const radio = fakeBluetooth({ hasAdapter: false });
  const page = await open(t, radio.bluetooth);
  assert.equal(page.state.value.value.power, "noAdapter");
  assert.equal(page.state.isOn, undefined);
  assert.equal(page.state.onPower, undefined);
  await act(async () => { radio.setAdapter(true); radio.setPower("off_by_switch"); });
  assert.equal(page.state.isOn, false);
  assert.equal(page.state.onPower, undefined);
  await act(async () => radio.setPower("off"));
  await act(async () => press("power"));
  assert.equal(page.state.isOn, true);
  const stale = page.state.onPower;
  await act(async () => radio.end());
  assert.equal(page.state.value.kind, "unknown");
  assert.equal(page.state.onPower, undefined);
  await act(async () => stale(false));
  assert.deepEqual(radio.calls(), ["Watch", "SetPower"]);
});

test("turning off can take every keyboard and pointer even when neither keyboard is the last", async t => {
  const radio = fakeBluetooth({ devices: [
    { kind: "keyboard", link: "connected" }, { kind: "keyboard", link: "connected" }, { kind: "mouse", link: "connected" },
  ] });
  const page = await open(t, radio.bluetooth);
  assert.ok(page.state.value.value.devices.every(d => !d.isLastKeyboard));
  await act(async () => press("power"));
  assert.ok(page.state.warning.losesKeyboard && page.state.warning.losesPointer);
  // A loss nobody asked for: no button is the default, Cancel least of all.
  assert.ok(!control("warning-cancel")[3].default_action);
  assert.ok(!control("warning-confirm")[3].default_action);
  await act(async () => press("warning-confirm", "repeat"));
  await act(async () => press("warning-cancel"));
  assert.equal(page.state.warning, undefined);
  assert.deepEqual(radio.calls(), ["Watch"]);

  const release = radio.holdWatch();
  await act(async () => press("power"));
  await act(async () => { press("warning-confirm"); press("warning-confirm"); });
  assert.deepEqual(radio.calls(), ["Watch", "SetPower"]);
  assert.equal(page.state.isOn, true);
  assert.equal(page.state.onPower, undefined);
  await act(async () => release());
  assert.equal(page.state.isOn, false);
  assert.equal(page.state.pending, undefined);
});

test("a changed device list invalidates the warning even before React redraws it", async t => {
  const radio = fakeBluetooth({ power: "on_for_keyboard", devices: [
    { kind: "keyboard", link: "connected" }, { kind: "mouse", link: "connected" },
  ] });
  const page = await open(t, radio.bluetooth);
  assert.equal(page.state.isOn, true);
  const original = page.state.value.value.devices[0];
  await act(async () => press("action-0"));
  assert.ok(page.state.warning.losesKeyboard && !page.state.warning.losesPointer);
  const stop = watch(radio.bluetooth.details, () => press("warning-confirm"));
  await act(async () => radio.setLink(undefined, "not_connected"));
  stop();
  assert.equal(page.state.warning, undefined);
  await act(async () => page.state.onDevice(original));
  assert.deepEqual(radio.calls(), ["Watch"]);
  await act(async () => press("action-1"));
  assert.ok(!page.state.warning.losesKeyboard && page.state.warning.losesPointer);
  await act(async () => press("warning-confirm"));
  assert.deepEqual(radio.calls(), ["Watch", "Disconnect"]);
  assert.equal(page.state.value.value.devices[1].link, "notConnected");
});

test("same-name devices keep separate permissions and targets, and a lost answer is never retried", async t => {
  const radio = fakeBluetooth({ devices: [
    { kind: "speaker", name: "Desk", mayNot: ["connect"] }, { kind: "speaker", name: "Desk", battery: 0 },
    { kind: "phone", link: "connecting" },
  ] });
  const page = await open(t, radio.bluetooth);
  const [blocked, target, busy] = page.state.value.value.devices;
  assert.equal(control("action-0"), undefined);
  assert.equal(control("action-2"), undefined);
  await act(async () => { page.state.onDevice(blocked); page.state.onDevice(busy); });
  radio.loseReply("Connect");
  await act(async () => { page.state.onDevice(target); page.state.onDevice(target); });
  assert.equal(page.state.failure.kind, "notKnown");
  assert.deepEqual(page.state.value.value.devices.map(d => d.link), ["notConnected", "connected", "connecting"]);
  await act(async () => radio.setLocked(true));
  await act(async () => press("action-1"));
  assert.equal(page.state.failure.kind, "refused");
  assert.equal(page.state.value.value.devices[1].link, "connected");
  assert.deepEqual(radio.calls(), ["Watch", "Connect", "Disconnect"]);
});
