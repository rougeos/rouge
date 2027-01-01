// Asking again after a growing pause, and the wait that a signal ends (src/retry.ts), on a clock
// that the test moves.
import { test } from "node:test";
import assert from "node:assert/strict";
import { pause, retries } from "../src/retry.ts";
import { testClock } from "../src/testClock.ts";

test("each pause is twice the last, 30 s at most; a reset starts over", () => {
  const clock = testClock();
  let runs = 0;
  const pauses = retries({ clock });
  for (const ms of [1000, 2000, 4000, 8000, 16_000, 30_000, 30_000]) {
    assert.equal(pauses.later(() => runs++), ms);
    assert.equal(pauses.isWaiting(), true);
    const before = runs;
    clock.advance(ms - 1);
    assert.equal(runs, before);
    clock.advance(1);
    assert.equal(runs, before + 1);
    assert.equal(pauses.isWaiting(), false);
  }
  pauses.reset();
  assert.equal(pauses.later(() => {}), 1000);
});

test("one waits at a time: a later one takes its place, and a cancelled one does not run", () => {
  const clock = testClock();
  const ran = [];
  const pauses = retries({ firstMs: 10, lastMs: 25, clock });
  pauses.later(() => ran.push("first"));
  pauses.later(() => ran.push("second"));
  assert.deepEqual(clock.waiting(), [20]);
  clock.advance(100);
  assert.deepEqual(ran, ["second"]);
  pauses.later(() => ran.push("third"));
  pauses.cancel();
  assert.deepEqual([pauses.isWaiting(), clock.waiting()], [false, []]);
  // A cancel leaves the pause as long as it was.
  assert.equal(pauses.later(() => {}), 25);
});

test("the signal's abort ends the wait and takes nothing more", () => {
  const clock = testClock();
  const over = new AbortController();
  let runs = 0;
  const pauses = retries({ signal: over.signal, clock });
  pauses.later(() => runs++);
  over.abort();
  assert.deepEqual([pauses.isWaiting(), clock.waiting()], [false, []]);
  pauses.later(() => runs++);
  clock.advance(3_600_000);
  assert.deepEqual([runs, clock.waiting()], [0, []]);
  const late = retries({ signal: over.signal, clock });
  late.later(() => runs++);
  clock.advance(3_600_000);
  assert.equal(runs, 0);
});

test("what runs may ask for the next from inside", () => {
  const clock = testClock();
  const at = [];
  const pauses = retries({ clock });
  const again = () => {
    at.push(clock.now());
    if (at.length < 4) pauses.later(again);
  };
  pauses.later(again);
  clock.advance(15_000);
  assert.deepEqual(at, [1000, 3000, 7000, 15_000]);
});

const isOver = async (promise) => {
  let is = false;
  void promise.then(() => (is = true));
  await new Promise((resolve) => setImmediate(resolve));
  return is;
};

test("pause ends at its time, or when its signal aborts, and leaves nothing waiting", async () => {
  const clock = testClock();
  const whole = pause(500, undefined, clock);
  clock.advance(499);
  assert.equal(await isOver(whole), false);
  clock.advance(1);
  assert.equal(await isOver(whole), true);
  const over = new AbortController();
  const cut = pause(500, over.signal, clock);
  over.abort();
  assert.equal(await isOver(cut), true);
  assert.equal(await isOver(pause(500, over.signal, clock)), true, "aborted before");
  assert.deepEqual(clock.waiting(), []);
});
