// When each follower that asks again does so (src/followAlways.ts, src/family.ts, src/menusReader.ts,
// src/environments.ts): the pauses, what makes them short again and what ends them. No test waits for
// a time: the timers are Node's mocked ones or a test's clock, and what the real processes and sockets
// do is waited for itself.
import { test } from "node:test";
import assert from "node:assert/strict";
import { chmodSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { followAlways } from "../src/followAlways.ts";
import { current, watch } from "../src/family.ts";
import { startMenusReader } from "../src/menusReader.ts";
import { environmentsAt } from "../src/environments.ts";
import { testClock } from "../src/testClock.ts";
import { startFakeEnvironments } from "../src/testing.ts";

// The real wait, taken before a test mocks the timers: between two looks of `until` alone.
const realDelay = delay;
/** What is ready goes on. */
const turn = () => new Promise((resolve) => setImmediate(resolve));
const childProcess = process.getBuiltinModule("node:child_process");

const folder = mkdtempSync(join(tmpdir(), "kit-retry-"));
const program = (name, text) => {
  writeFileSync(join(folder, name), `#!/bin/sh\n${text}\n`);
  chmodSync(join(folder, name), 0o755);
};
// A helper of the right protocol that ends at once, and a menus reader that does.
program("kit-system", `printf '{"protocol":1,"family":"%s"}\\n' "$1"`);
program("rouge-menus", "exit 0");
process.env.KIT_SYSTEM_HELPER = join(folder, "kit-system");

async function until(isSo, what) {
  const giveUp = process.hrtime.bigint() + 30_000_000_000n;
  while (!isSo()) {
    assert.ok(process.hrtime.bigint() < giveUp, `not seen: ${what}`);
    await realDelay(5);
  }
}

/** Mocked timers, and `performance.now` that moves with them. */
function mocked(t) {
  let now = 0;
  t.mock.timers.enable({ apis: ["setTimeout"] });
  t.mock.method(performance, "now", () => now);
  return (ms) => {
    now += ms;
    t.mock.timers.tick(ms);
  };
}

/** What is written to the log. */
function logged(t) {
  const lines = [];
  t.mock.method(process.stderr, "write", (line) => lines.push(String(line)) && true);
  return lines;
}

/** `count()`, which the timer itself raises, goes up at `ms` and not a moment before. */
function comesAfter(tick, ms, count, what) {
  const before = count();
  tick(ms - 1);
  assert.equal(count(), before, `${what}: before ${ms} ms`);
  tick(1);
  assert.equal(count(), before + 1, `${what}: after ${ms} ms`);
}

test("followAlways: 1 s, doubling to 30 s; 1 s again after one that held more than a minute", async (t) => {
  const tick = mocked(t);
  logged(t);
  const calls = [];
  const follow = () => new Promise((resolve) => calls.push(resolve));
  const lost = { kind: "failed", error: "a.Lost", parameters: {} };
  let isFinal = false;
  const stop = followAlways({}, { name: "x", onValue() {}, onLost() {}, onNoService() {}, onUnknown() {}, isFinal: () => isFinal, follow });
  const count = () => calls.length;
  const end = async (pause) => {
    calls.at(-1)(lost);
    await turn();
    comesAfter(tick, pause, count, "the next call");
  };
  for (const pause of [1000, 2000, 4000, 8000, 16_000, 30_000, 30_000]) await end(pause);
  tick(60_001);
  await end(1000);
  await end(2000);
  // Held for exactly a minute is not yet steady.
  tick(60_000);
  await end(4000);
  // Stopped while it waits.
  calls.at(-1)(lost);
  await turn();
  stop();
  const before = count();
  tick(3_600_000);
  assert.equal(count(), before);
  // A final end is not asked again.
  const other = followAlways({}, { name: "x", onValue() {}, onLost() {}, onNoService() {}, onUnknown() {}, isFinal: () => true, follow });
  calls.at(-1)(lost);
  await turn();
  const asked = count();
  tick(3_600_000);
  assert.equal(count(), asked);
  other();
});

test("a helper that ends is started after 1 s, then twice as long; the last watch's end starts over", async (t) => {
  const tick = mocked(t);
  const lines = logged(t);
  const source = { family: "ends", name: "ends.thing", read: (json) => json, write: (v) => v };
  const said = () => lines.filter((line) => line.includes("started again in")).map((line) => Number(/in (\d+) s/.exec(line)[1]));
  const ends = () => said().length;
  const spawn = t.mock.method(childProcess, "spawn");
  const starts = () => spawn.mock.callCount();
  let stop = watch(source, () => {});
  await until(() => ends() === 1, "the first end");
  for (const pause of [1000, 2000, 4000, 8000, 16_000, 30_000, 30_000]) {
    comesAfter(tick, pause, starts, "the next start");
    await until(() => ends() === starts(), "its end");
  }
  assert.deepEqual(said(), [1, 2, 4, 8, 16, 30, 30, 30]);
  // Left and watched again: at once, and the pauses are the first again.
  stop();
  tick(3_600_000);
  assert.equal(starts(), 8, "none while nothing watches");
  stop = watch(source, () => {});
  assert.equal(starts(), 9, "a start at once");
  await until(() => ends() === 9, "its end");
  assert.equal(said().at(-1), 1);
  stop();
  assert.deepEqual(current(source), { kind: "unknown" });
});

test("the menus' reader is started after 1 s, then twice as long, 30 s at most", async (t) => {
  const tick = mocked(t);
  const lines = logged(t);
  const spawn = t.mock.method(childProcess, "spawn");
  const starts = () => spawn.mock.callCount();
  let ends = 0;
  startMenusReader({ onStart() {}, onLine() {}, onRoom() {}, onEnd: () => ends++ });
  await until(() => ends === 1, "the first end");
  for (const pause of [1000, 2000, 4000, 8000, 16_000, 30_000, 30_000]) {
    comesAfter(tick, pause, starts, "the next start");
    await until(() => ends === starts(), "its end");
  }
  assert.deepEqual(lines.map((line) => Number(/in (\d+) s/.exec(line)[1])), [1, 2, 4, 8, 16, 30, 30, 30]);
});

test("the desktop's requests are asked for again after 1 s, then twice as long, until the watch ends", async (t) => {
  let isFailing = true;
  const fake = await startFakeEnvironments({}, (call, serve) => (isFailing && call.method === "Requests" ? call.fail("Failed") : serve()));
  t.after(() => fake.stop());
  const clock = testClock();
  const told = [];
  const asked = () => fake.calls.filter((method) => method === "Requests").length;
  const places = { file: fake.file, socket: { path: fake.path }, clock };
  const stop = environmentsAt(places).watchRequests((requests) => told.push(requests));
  /** A call has failed and the next one waits: for `ms`. */
  const waits = async (ms) => {
    await until(() => clock.waiting().length > 0, "a call that waits");
    assert.deepEqual(clock.waiting(), [ms]);
  };
  for (const ms of [1000, 2000, 4000]) {
    await waits(ms);
    clock.advance(ms);
  }
  await waits(8000);
  assert.equal(asked(), 4);
  // One that is understood: the next failure waits 1 s again.
  isFailing = false;
  clock.advance(8000);
  await until(() => told.length === 1, "told");
  // Asked again as the file is replaced, and lost: 1 s once more.
  isFailing = true;
  fake.set({ requests: [] });
  await waits(1000);
  stop();
  assert.deepEqual(clock.waiting(), [], "no call waits once the watch has ended");
});
