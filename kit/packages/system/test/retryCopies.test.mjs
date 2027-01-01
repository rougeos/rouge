// When each follower that asks again does so (src/followAlways.ts, src/family.ts, src/menusReader.ts,
// src/environments.ts): the pauses, what makes them short again and what ends them. The timers are
// Node's mocked ones, so that no test waits; the processes and sockets are real.
import { test } from "node:test";
import assert from "node:assert/strict";
import { chmodSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { followAlways } from "../src/followAlways.ts";
import { current, watch } from "../src/family.ts";
import { startMenusReader } from "../src/menusReader.ts";
import { startFakeEnvironments } from "../src/testing.ts";

// The real wait, taken before a test mocks the timers.
const realDelay = delay;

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

/** `count()` goes up after exactly `ms` more, and not a moment before. */
async function after(tick, ms, count, what) {
  const before = count();
  tick(ms - 1);
  await realDelay(0);
  assert.equal(count(), before, `${what}: before ${ms} ms`);
  tick(1);
  await until(() => count() === before + 1, `${what}: after ${ms} ms`);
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
    await realDelay(0);
    await after(tick, pause, count, "the next call");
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
  await realDelay(0);
  stop();
  const before = count();
  tick(3_600_000);
  assert.equal(count(), before);
  // A final end is not asked again.
  const other = followAlways({}, { name: "x", onValue() {}, onLost() {}, onNoService() {}, onUnknown() {}, isFinal: () => true, follow });
  calls.at(-1)(lost);
  await realDelay(0);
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
  const starts = () => said().length;
  let stop = watch(source, () => {});
  await until(() => starts() === 1, "the first end");
  for (const pause of [1000, 2000, 4000, 8000, 16_000, 30_000, 30_000]) await after(tick, pause, starts, "the next start");
  assert.deepEqual(said(), [1, 2, 4, 8, 16, 30, 30, 30]);
  // Left and watched again: at once, and the pauses are the first again.
  stop();
  tick(3_600_000);
  await realDelay(50);
  assert.equal(starts(), 8, "none while nothing watches");
  stop = watch(source, () => {});
  await until(() => starts() === 9, "a start at once");
  assert.equal(said().at(-1), 1);
  stop();
  assert.deepEqual(current(source), { kind: "unknown" });
});

test("the menus' reader is started after 1 s, then twice as long, 30 s at most", async (t) => {
  const tick = mocked(t);
  const lines = logged(t);
  let ends = 0;
  startMenusReader({ onStart() {}, onLine() {}, onRoom() {}, onEnd: () => ends++ });
  await until(() => ends === 1, "the first end");
  for (const pause of [1000, 2000, 4000, 8000, 16_000, 30_000, 30_000]) await after(tick, pause, () => ends, "the next start");
  assert.deepEqual(lines.map((line) => Number(/in (\d+) s/.exec(line)[1])), [1, 2, 4, 8, 16, 30, 30, 30]);
});

test("the desktop's requests are asked for again after 1 s, then twice as long, until the watch ends", async (t) => {
  let isFailing = true;
  const fake = await startFakeEnvironments({}, (call, serve) => (isFailing && call.method === "Requests" ? call.fail("Failed") : serve()));
  t.after(() => fake.stop());
  const tick = mocked(t);
  const told = [];
  const asked = () => fake.calls.filter((method) => method === "Requests").length;
  const stop = fake.environments.watchRequests((requests) => told.push(requests));
  await until(() => asked() === 1, "the first call");
  await realDelay(50);
  for (const pause of [1000, 2000, 4000]) {
    await after(tick, pause, asked, "the next call");
    await realDelay(50);
  }
  // One that is understood: the next failure waits 1 s again.
  isFailing = false;
  tick(8000);
  await until(() => told.length === 1, "told");
  // Asked again as the file is replaced, and lost: 1 s once more.
  isFailing = true;
  const understood = asked();
  fake.set({ requests: [] });
  await realDelay(50);
  tick(50);
  await until(() => asked() === understood + 1, "a call at the file's word");
  await realDelay(50);
  await after(tick, 1000, asked, "the next call");
  await realDelay(50);
  stop();
  const before = asked();
  tick(3_600_000);
  await realDelay(50);
  assert.equal(asked(), before);
});
