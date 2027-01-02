// `display.settings`: what is read of the helper's value, and the stand-in's writes. What the helper
// does is desktop/system/tests/displays.py's.
import { test } from "node:test";
import assert from "node:assert/strict";
import { setTimeout as sleep } from "node:timers/promises";

const { current, watch, write } = await import("../src/family.ts");
const { display } = await import("../src/sources.ts");
const { fakeDisplays, startFakeComputer } = await import("../src/testing.ts");

async function until(is) {
  const end = Date.now() + 60_000;
  while (!is() && Date.now() < end) await sleep(10);
  assert.ok(is());
}

test("a screen is read as it is told, and what is no screen is passed over", () => {
  const size = { width: 1440, height: 900 };
  const read = display.settings.read({ screens: [
    { id: "a", isBuiltIn: true, sizes: [size, { width: 0, height: 1 }], default: size, now: size, problem: "a later word" },
    { id: "b", default: size },
    null,
  ] });
  assert.deepEqual(read, { screens: [
    { id: "a", name: undefined, isBuiltIn: true, sizes: [size], default: size, now: size, chosen: undefined, problem: undefined },
  ] });
  assert.deepEqual(display.settings.read(undefined), { screens: [] });
});

test("a size is chosen and taken back", async (t) => {
  const fake = await startFakeComputer({ displays: fakeDisplays });
  t.after(() => fake.stop());
  const stop = watch(display.settings, () => {});
  t.after(stop);
  await until(() => current(display.settings).kind === "value");
  const built = () => current(display.settings).value.screens[0];
  assert.deepEqual(current(display.settings).value, fakeDisplays);
  const size = { width: 1680, height: 1050 };
  assert.deepEqual(await write(display.settings, { screen: built().id, size }), { kind: "done" });
  await until(() => built().now.width === 1680);
  assert.deepEqual(built().chosen, size);
  assert.deepEqual(await write(display.settings, { screen: built().id, isDefault: true }), { kind: "done" });
  await until(() => built().chosen === undefined);
  assert.deepEqual(built().now, built().default);
  // One that the screen is not offered: refused with the word, and nothing is kept.
  assert.deepEqual(await write(display.settings, { screen: built().id, size: { width: 1470, height: 956 } }), { kind: "refused", detail: "not_offered" });
  assert.equal(built().chosen, undefined);
  // A screen that is not there is no error.
  assert.deepEqual(await write(display.settings, { screen: "ffffffffffffffff", size }), { kind: "done" });
  assert.deepEqual(fake.writes().map((w) => w.question), ["display", "display", "display", "display"]);
});
