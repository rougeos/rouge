// Automatic brightness (src/powerService.ts) and the general piece under it, a source fed by a
// service's subscription (src/serviceSource.ts), over the socket of the package's stand-in.
import { test } from "node:test";
import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { setTimeout as sleep } from "node:timers/promises";
import { current, watch, write } from "../src/family.ts";
import { powerService } from "../src/powerService.ts";
import { followService } from "../src/serviceCall.ts";
import { brightness } from "../src/sources.ts";
import { startFakePower, startFakeService } from "../src/testing.ts";
import { readInterface } from "./interfaceFile.mjs";

const source = brightness.automatic;
const value = (isPresent, isOn) => ({ kind: "value", value: { isPresent, isOn } });

/** Watches the source with the runtime folder at `folder`: each value it had, in order. */
function watching(t, folder) {
  process.env.XDG_RUNTIME_DIR = folder;
  const seen = [];
  const end = watch(source, () => seen.push(current(source)));
  t.after(end);
  return { seen, end };
}

async function until(holds, ms = 5000) {
  const start = performance.now();
  while (!holds()) {
    assert.ok(performance.now() - start < ms, `not so in ${ms} ms: ${holds}`);
    await sleep(2);
  }
  return performance.now() - start;
}

async function power(t, state) {
  const fake = await startFakePower(state);
  t.after(() => fake.stop());
  return fake;
}

test("not known, then the saved choice, then a change made elsewhere", async (t) => {
  const fake = await power(t, { isOn: false });
  const { seen } = watching(t, fake.folder);
  assert.deepEqual(current(source), { kind: "unknown" });
  await until(() => seen.length === 1);
  fake.set({ isOn: true });
  await until(() => seen.length === 2);
  assert.deepEqual(seen, [value(true, false), value(true, true)]);
});

test("a change that is not of the switch gives no new value", async (t) => {
  const fake = await power(t);
  const { seen } = watching(t, fake.folder);
  await until(() => seen.length === 1);
  const first = current(source);
  for (let i = 0; i < 5; i++) fake.set({}); // as a fade's steps do
  fake.set({ isOn: false });
  await until(() => current(source) !== first);
  assert.deepEqual(seen, [value(true, true), value(true, false)]);
});

test("a computer that cannot, one the service does not know yet, and an answer that cannot be read", async (t) => {
  const fake = await power(t, { isCapable: null });
  const { seen } = watching(t, fake.folder);
  await until(() => seen.length === 1);
  fake.set({ isCapable: false });
  await until(() => seen.length === 2);
  assert.deepEqual(seen, [{ kind: "unknown" }, value(false, true)]);
  // A service that never says, then one whose word is no yes or no: neither is "off", or "it cannot".
  for (const [i, isCapable] of [undefined, "yes"].entries()) {
    fake.set({ isCapable: true });
    await until(() => seen.length === 3 + 2 * i);
    fake.set({ isCapable });
    await until(() => seen.length === 4 + 2 * i);
    assert.deepEqual(current(source), { kind: "unknown" });
  }
});

test("a write is done once its value is shown, and the confirmed one stays until then", async (t) => {
  const fake = await power(t);
  const { seen } = watching(t, fake.folder);
  await until(() => seen.length === 1);
  const result = write(source, { isOn: false });
  assert.deepEqual(current(source), value(true, true));
  assert.deepEqual(await result, { kind: "done" });
  assert.deepEqual(current(source), value(true, false));
});

test("a refused write leaves the confirmed value, and the next one may do", async (t) => {
  const fake = await power(t, { canSave: false });
  const { seen } = watching(t, fake.folder);
  await until(() => seen.length === 1);
  assert.deepEqual(await write(source, { isOn: false }), { kind: "refused", detail: "com.rougeos.Power.Failed" });
  assert.deepEqual(current(source), value(true, true));
  fake.set({ canSave: true });
  assert.deepEqual(await write(source, { isOn: false }), { kind: "done" });
});

test("writes go one at a time: the last wins, those that waited are superseded", async (t) => {
  const fake = await power(t);
  const { seen } = watching(t, fake.folder);
  await until(() => seen.length === 1);
  const results = await Promise.all([false, true, false].map((isOn) => write(source, { isOn })));
  assert.deepEqual(results.map((r) => r.kind), ["done", "superseded", "done"]);
  assert.deepEqual(current(source), value(true, false));
});

test("the service goes and comes back: not known at once, not there after a second, then its value", async (t) => {
  const fake = await power(t);
  const { seen } = watching(t, fake.folder);
  await until(() => seen.length === 1);
  await fake.end();
  await until(() => seen.length === 2);
  assert.deepEqual(current(source), { kind: "unknown" });
  assert.equal((await write(source, { isOn: false })).kind, "unavailable");
  const waited = await until(() => seen.length === 3);
  assert.deepEqual(current(source), { kind: "noService" });
  assert.ok(waited > 700, `not there after ${waited} ms`);
  await fake.start();
  await until(() => seen.length === 4);
  assert.deepEqual(current(source), value(true, true));
});

test("no service at all, one that refuses this app, and one that is full", async (t) => {
  const folder = "/nowhere";
  const none = watching(t, folder);
  await until(() => none.seen.length === 1);
  assert.deepEqual(current(source), { kind: "noService" });
  none.end();
  for (const [error, kind] of [["NotAllowed", "noService"], ["TooManySubscribers", "unknown"]]) {
    const fake = await startFakeService(powerService, (call) => call.fail(error));
    t.after(() => fake.stop());
    const { seen, end } = watching(t, fake.folder);
    await until(() => seen.length === 1);
    assert.deepEqual(current(source), { kind }, error);
    end();
  }
});

test("one subscription for all who read it, closed with the last", async (t) => {
  const fake = await power(t);
  const a = watching(t, fake.folder), b = watching(t, fake.folder);
  await until(() => a.seen.length === 1 && b.seen.length === 1);
  assert.equal(fake.followers(), 1);
  a.end();
  fake.set({ isOn: false });
  await until(() => b.seen.length === 2);
  assert.equal(a.seen.length, 1);
  b.end();
  await until(() => fake.followers() === 0);
  assert.deepEqual(current(source), { kind: "unknown" });
});

test("a subscription waits for its first answer only", async (t) => {
  let isSilent = false;
  const fake = await startFakeService(powerService, (call) => {
    if (isSilent) return;
    call.progress({ n: 1 });
    setTimeout(() => call.answer({ n: 2 }), 150);
  });
  t.after(() => fake.stop());
  const method = fake.at({ service: powerService, method: "Subscribe", read: ({ n }) => n, isSubscription: true, timeoutMs: 50 });
  const told = [];
  assert.deepEqual(await followService(method, {}, { onProgress: (n) => told.push(n) }), { kind: "done", value: 2 });
  assert.deepEqual(told, [1]);
  isSilent = true;
  assert.deepEqual(await followService(method, {}, { onProgress: () => {} }), { kind: "unknown", reason: "timeout" });
});

// The service comes with T601: until its folder is there, there is no file to hold this to.
const SERVICE = new URL("../../../../os/services/power/", import.meta.url);

test("what is read, what is asked and the stand-in are as the service's interface file says", { skip: !existsSync(SERVICE) && "no power service here yet" }, async (t) => {
  const { name, types, methods, errors } = readInterface(readFileSync(new URL(`${powerService.interface}.varlink`, SERVICE), "utf8"));
  assert.equal(name, powerService.interface);
  const { Subscribe, SetPreferences } = methods;
  const typeOf = ({ optional, name }) => (optional ? `?${optional.name}` : name);
  assert.equal(typeOf(Subscribe.answer.fields.auto_brightness_capable), "?bool");
  assert.equal(typeOf(Subscribe.answer.fields.prefs), "Preferences");
  assert.equal(typeOf(types.Preferences.fields.auto_brightness), "bool");
  assert.equal(typeOf(SetPreferences.parameters.fields.auto_brightness), "?bool");
  // The keys' step (T1262).
  const { StepBrightness, GetState } = methods;
  assert.deepEqual(Object.keys(StepBrightness.parameters.fields).sort(), ["delta_bps", "target"]);
  assert.equal(typeOf(StepBrightness.answer.fields.effective_bps), "int");
  assert.equal(typeOf(GetState.answer.fields.display), "ChannelState");
  assert.equal(typeOf(GetState.answer.fields.keyboard), "ChannelState");
  assert.equal(typeOf(types.ChannelState.fields.available), "bool");
  for (const error of ["NotAllowed", "InvalidParameter", "TooManySubscribers", "Failed"]) assert.ok(errors.includes(error), error);

  const fake = await power(t);
  process.env.XDG_RUNTIME_DIR = fake.folder;
  const over = new AbortController();
  let told;
  await followService({ service: powerService, method: "Subscribe", read: (p) => p }, {}, { signal: over.signal, onProgress: (p) => { told = p; over.abort(); } });
  const fields = (type) => Object.keys(type.fields).sort();
  assert.deepEqual(Object.keys(told).sort(), fields(Subscribe.answer));
  assert.deepEqual(Object.keys(told.prefs).sort(), fields(types.Preferences));
  assert.deepEqual(Object.keys(told.display).sort(), fields(types.ChannelState));
});

test("a write whose answer is lost is not known, never unsent", async (t) => {
  const fake = await startFakeService(powerService, (call) => {
    if (call.method === "Subscribe") return call.progress({ auto_brightness_capable: true, prefs: { auto_brightness: true } });
    call.close();
  });
  t.after(() => fake.stop());
  const { seen } = watching(t, fake.folder);
  await until(() => seen.length === 1);
  assert.deepEqual(await write(source, { isOn: false }), { kind: "unknown" });
});
