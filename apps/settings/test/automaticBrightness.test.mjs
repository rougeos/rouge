import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { setTimeout as sleep } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";
import { startFakePower, startFakeService } from "@rouge-kit/system/testing";
import { build } from "esbuild";
import { act, createElement } from "react";

const app = fileURLToPath(new URL("..", import.meta.url));
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "settings-brightness-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "read.mjs");
await build({
  stdin: {
    contents: `export { useAutomaticBrightness } from "./useAutomaticBrightness.ts";
      export { brightness, watch } from "@rouge-kit/system";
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
const { useAutomaticBrightness, render, brightness, watch } = await import(pathToFileURL(bundle).href);

let page;
function Read() {
  page = useAutomaticBrightness();
  return null;
}

const open = () => act(async () => render(createElement(Read)));
const close = () => act(async () => render(null));
const saved = isOn => ({ kind: "value", value: { isPresent: true, isOn } });

async function mount(t, fake) {
  process.env.XDG_RUNTIME_DIR = fake.folder;
  t.after(async () => {
    await close();
    await fake.stop();
    delete process.env.XDG_RUNTIME_DIR;
  });
  await open();
}

async function until(condition) {
  const end = performance.now() + 5000;
  while (!condition()) {
    assert.ok(performance.now() < end, String(condition));
    await act(async () => sleep(5));
  }
}

test("support, service loss and a saved Off are distinct, including after reconnect", async t => {
  const power = await startFakePower({ isCapable: null, isOn: false });
  await mount(t, power);
  await until(() => power.followers() === 1);
  assert.deepEqual(page.value, { kind: "unknown" });
  assert.equal(page.onChange, undefined);
  power.set({ isCapable: false });
  await until(() => page.value.kind === "value");
  assert.deepEqual(page.value.value, { isPresent: false, isOn: false });
  assert.equal(page.onChange, undefined);
  power.set({ isCapable: true });
  await until(() => page.onChange);
  assert.deepEqual(page.value, saved(false));
  power.set({ isOn: true });
  await until(() => page.value.value.isOn);
  const old = page.onChange;
  await act(async () => power.end());
  await until(() => page.value.kind === "unknown");
  assert.equal(page.onChange, undefined);
  await until(() => page.value.kind === "noService");
  assert.equal(page.onChange, undefined);
  await power.start();
  await until(() => page.onChange);
  await act(async () => old(false));
  assert.deepEqual(page.value, saved(true));
  assert.equal(page.isPending, false);
});

test("a failed save keeps the reading and can be tried again", async t => {
  const power = await startFakePower({ canSave: false });
  await mount(t, power);
  await until(() => page.onChange);
  await act(async () => page.onChange(false));
  await until(() => !page.isPending);
  assert.equal(page.refusal.kind, "refused");
  assert.deepEqual(page.value, saved(true));
  power.set({ canSave: true });
  await act(async () => page.onChange(false));
  await until(() => !page.isPending);
  assert.equal(page.refusal, undefined);
  assert.deepEqual(page.value, saved(false));
});

test("an acknowledgement alone cannot change the reading or revive a closed page", async t => {
  // Control the two channels independently, including a late answer after a reopen.
  let subscription;
  const changes = [];
  const fake = await startFakeService({
    interface: "com.rougeos.Power", socket: { perPerson: "rouge-power/power" },
  }, call => {
    if (call.method === "Subscribe") {
      subscription = call;
      call.progress({ auto_brightness_capable: true, prefs: { auto_brightness: true } });
    } else {
      assert.equal(call.method, "SetPreferences");
      assert.deepEqual(call.parameters, { auto_brightness: false });
      changes.push(call);
    }
  });
  await mount(t, fake);
  await until(() => page.onChange);
  const first = page.onChange;
  await act(async () => { first(false); first(false); });
  await until(() => changes.length === 1);
  assert.equal(page.isPending, true);
  assert.equal(page.onChange, undefined);
  assert.deepEqual(page.value, saved(true));
  changes[0].answer({ prefs: { auto_brightness: false } });
  subscription.progress({ auto_brightness_capable: true, prefs: { auto_brightness: true } });
  await until(() => !page.isPending);
  assert.deepEqual(page.value, saved(true));
  assert.equal(changes.length, 1);

  // A second reader keeps the same snapshot even when Settings goes away.
  let prior;
  const stop = watch(brightness.automatic, () => prior?.(false));
  t.after(stop);
  const same = page.value;
  await act(async () => page.onChange(false));
  await until(() => changes.length === 2);
  await close();
  await open();
  await until(() => page.onChange);
  changes[1].fail("Failed");
  await changes[1].left;
  assert.equal(page.refusal, undefined);
  const old = page.onChange;
  await close();
  await open();
  await until(() => page.onChange);
  assert.equal(page.value, same);
  await act(async () => old(false));
  assert.equal(page.isPending, false);
  assert.deepEqual(page.value, saved(true));

  // The service can withdraw support before React commits the new reading.
  prior = page.onChange;
  subscription.progress({ auto_brightness_capable: false, prefs: { auto_brightness: true } });
  await until(() => !page.value.value.isPresent);
  stop();
  assert.equal(page.onChange, undefined);
  assert.equal(page.isPending, false);
  assert.equal(changes.length, 2);

  // Drain the serial writer with one fresh change. Neither stale callback may precede it.
  subscription.progress({ auto_brightness_capable: true, prefs: { auto_brightness: true } });
  await until(() => page.onChange);
  await act(async () => page.onChange(false));
  await until(() => changes.length === 3);
  changes[2].fail("Failed");
  await until(() => !page.isPending);
  assert.equal(page.refusal.kind, "refused");
  assert.equal(changes.length, 3);
});
