// The battery's history, its charge limit and the last sleeps as an app gets them (src/batteryValues.ts,
// src/sleepHistory.ts), with the stand-in of the testing entry. What the helper makes of the power
// service is desktop/system/tests/power.py's.
import { test } from "node:test";
import assert from "node:assert/strict";
import { setTimeout as sleep } from "node:timers/promises";

const { current, watch, write } = await import("../src/family.ts");
const { power } = await import("../src/sources.ts");
const { batteryHistoryOver, readBatteryHistory, readChargeLimit } = await import("../src/batteryValues.ts");
const { readSleepHistory } = await import("../src/sleepHistory.ts");
const { startFakeBattery, fakeBatteryHistory, fakeSleeps } = await import("../src/testing.ts");

async function until(condition) {
  const end = Date.now() + 60_000;
  while (!condition() && Date.now() < end) await sleep(10);
  assert.ok(condition(), "it did not come");
}

const kind = (source) => current(source).kind;
const value = (source) => current(source).value;

/** Watches the sources of a stand-in that starts as `start` says, for `then`. */
async function withBattery(start, sources, then) {
  const fake = await startFakeBattery(start);
  const stops = sources.map((source) => watch(source, () => {}));
  try {
    await then(fake);
  } finally {
    for (const stop of stops) stop();
    // The helper has gone before the next stand-in's is started.
    await sleep(500);
    await fake.stop();
  }
}

const NOW = 1_800_000_000_000;
const point = (secondsAgo, level, isAfterGap = false) => ({ at: NOW - secondsAgo * 1000, level, state: "discharging", isAfterGap });

test("a span and a number of points: the last real point of each part, and no made one", () => {
  const history = { isPresent: true, points: [point(4000, 90), point(3500, 80), point(3400, 79), point(100, 50)] };
  assert.deepEqual(batteryHistoryOver(history, { seconds: 3600, points: 4, now: NOW }), [point(3400, 79), point(100, 50)]);
  assert.deepEqual(batteryHistoryOver(history, { seconds: 7200, points: 1000, now: NOW }), history.points);
  assert.deepEqual(batteryHistoryOver(history, { seconds: 3600, points: 0, now: NOW }), []);
  assert.deepEqual(batteryHistoryOver({ isPresent: true, points: [] }, { seconds: 3600, points: 4, now: NOW }), []);
});

test("a gap before a point that is passed over is still there", () => {
  const history = { isPresent: true, points: [point(1000, 80), point(500, 70, true), point(400, 69)] };
  assert.deepEqual(batteryHistoryOver(history, { seconds: 3600, points: 1, now: NOW }), [point(400, 69, true)]);
});

test("a row of the helper's that cannot be read is left out, and the others stand", () => {
  const read = readBatteryHistory({ isPresent: true, points: [[100, 50, "discharging", 0], ["x", 1, null, 0], [200, 120, null, 0], null, [300, 40, "odd", 1]] });
  assert.deepEqual(read.points, [
    { at: 100_000, level: 50, state: "discharging", isAfterGap: false },
    { at: 300_000, level: 40, state: undefined, isAfterGap: true },
  ]);
  assert.deepEqual(readChargeLimit({ isPresent: true, isOn: false, start: null, end: 80 }), { isPresent: true, isOn: false, start: undefined, end: 80 });
});

const line = (from, to, more = "end=woke level=81,79 energy_uwh=1,2 mains=0,0 by=i8042 why=") => `v=1 from=${from} to=${to} ${more}\n`;
const slept = { from: 1000_000, to: 2000_000, end: "woke", levelBefore: 81, levelAfter: 79, isOnMainsBefore: false, isOnMainsAfter: false };

test("the record: a malformed line is left out, a key that is not known is passed over", () => {
  const text = [
    line(1000, 2000, "end=woke level=81,79 mains=0,0 new=thing"),
    "garbage\n",
    "v=2 from=3000 to=4000 end=woke\n",
    "v=1 from= to=4000 end=woke\n",
    "v=1 from=3000 to=4000 end=odd\n",
    "v=1 from=5000 to= end=lost level=64, energy_uwh=31000000, mains=0, by=\n",
    "v=1 from=6000 to=7000 end=failed level=x,101 mains=,\n",
    "v=1 fr",
  ].join("");
  assert.deepEqual(readSleepHistory(text, NOW), [
    slept,
    { from: 5000_000, to: undefined, end: "lost", levelBefore: 64, levelAfter: undefined, isOnMainsBefore: false, isOnMainsAfter: undefined },
    { from: 6000_000, to: 7000_000, end: "failed", levelBefore: undefined, levelAfter: undefined, isOnMainsBefore: undefined, isOnMainsAfter: undefined },
  ]);
  assert.deepEqual(readSleepHistory("", NOW), []);
});

test("the record: a clock set back", () => {
  const froms = (text, now = NOW) => readSleepHistory(text, now).map((s) => s.from / 1000);
  assert.deepEqual(froms(line(1000, 1100) + line(5000, 5100) + line(3000, 3100) + line(4000, 4100)), [1000, 3000, 4000]);
  assert.deepEqual(froms(line(1000, 1100) + line(9000, 9100), 2000_000), [1000]);
  // Set back while it slept: when it woke is not known.
  assert.equal(readSleepHistory(line(5000, 100), NOW)[0].to, undefined);
});

test("a computer with a battery: the history only while watched, and the limit turned on", async () => {
  await withBattery({}, [power.chargeLimit], async (fake) => {
    await until(() => kind(power.chargeLimit) === "value");
    assert.equal(kind(power.history), "unknown");
    const stop = watch(power.history, () => {});
    await until(() => kind(power.history) === "value");
    assert.equal(value(power.history).points.length, fakeBatteryHistory(0).points.length);
    stop();
    assert.equal(kind(power.history), "unknown");
    assert.deepEqual(await write(power.chargeLimit, { isOn: true }), { kind: "done" });
    await until(() => value(power.chargeLimit).isOn);
    assert.deepEqual(fake.writes(), [{ isOn: true }]);
  });
});

test("a write refused leaves the limit as it was", async () => {
  await withBattery({ result: "refused" }, [power.chargeLimit], async () => {
    await until(() => kind(power.chargeLimit) === "value");
    assert.deepEqual(await write(power.chargeLimit, { isOn: true }), { kind: "refused", detail: "Operation is not allowed" });
    assert.equal(value(power.chargeLimit).isOn, false);
  });
});

test("no battery, no limit, an empty history and no sleep yet are values", async () => {
  await withBattery({
    history: { kind: "value", value: { isPresent: false, points: [] } },
    chargeLimit: { kind: "value", value: { isPresent: false, isOn: false, start: undefined, end: undefined } },
    sleeps: { kind: "value", value: [] },
  }, [power.history, power.chargeLimit, power.sleeps], async () => {
    await until(() => [power.history, power.chargeLimit, power.sleeps].every((s) => kind(s) === "value"));
    assert.deepEqual(value(power.history), { isPresent: false, points: [] });
    assert.equal(value(power.chargeLimit).isPresent, false);
    assert.deepEqual(value(power.sleeps), []);
    assert.deepEqual(await write(power.chargeLimit, { isOn: true }), { kind: "unavailable" });
  });
});

test("no service, and not known; each follows a change, and a service that goes away", async () => {
  const all = [power.history, power.chargeLimit, power.sleeps];
  const none = { kind: "noService" };
  await withBattery({ history: none, chargeLimit: none, sleeps: none }, all, async (fake) => {
    await until(() => all.every((s) => kind(s) === "noService"));
    const unknown = { kind: "unknown" };
    await fake.set({ history: unknown, chargeLimit: unknown, sleeps: unknown });
    await until(() => all.every((s) => kind(s) === "unknown"));
    const sleeps = fakeSleeps(Date.now());
    await fake.set({ history: { kind: "value", value: fakeBatteryHistory(Date.now()) }, sleeps: { kind: "value", value: sleeps } });
    await until(() => kind(power.sleeps) === "value" && kind(power.history) === "value");
    assert.equal(value(power.sleeps).length, sleeps.length);
    assert.equal(value(power.sleeps)[2].from, Math.floor(sleeps[2].from / 1000) * 1000);
    await fake.set({ history: none, sleeps: none });
    await until(() => kind(power.sleeps) === "noService" && kind(power.history) === "noService");
  });
});

test("a record that is not there is no sleep yet, and the first one is seen", async () => {
  await withBattery({ sleeps: { kind: "value", value: [] } }, [power.sleeps], async (fake) => {
    await until(() => kind(power.sleeps) === "value");
    await fake.set({ sleeps: { kind: "value", value: fakeSleeps(Date.now()) } });
    await until(() => value(power.sleeps)?.length === 3);
  });
});
