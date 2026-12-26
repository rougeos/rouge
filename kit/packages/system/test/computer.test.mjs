// What the computer remembers as an app gets it (src/sources.ts), with the stand-in of the testing
// entry: the values as they are read, and how a write ends. What the helper makes of the services
// and the base's list is kit/system/tests/computer.py's.
import { test } from "node:test";
import assert from "node:assert/strict";
import { setTimeout as sleep } from "node:timers/promises";

const { current, watch, write } = await import("../src/family.ts");
const { computer } = await import("../src/sources.ts");
const { startFakeComputer } = await import("../src/testing.ts");

async function until(condition) {
  const end = Date.now() + 60_000;
  while (!condition() && Date.now() < end) await sleep(10);
  assert.ok(condition(), "it did not come");
}

const swiss = { layout: "ch", variant: "fr" };
const plain = { layout: "ch", variant: "" };
const kept = (value) => ({ inForce: value, kept: { kind: "answered", value } });

/** Watches the keyboard of a stand-in that starts as `start` says, for `then`. */
async function withKeyboard(start, then) {
  const fake = await startFakeComputer(start);
  const stop = watch(computer.keyboard, () => {});
  try {
    await until(() => current(computer.keyboard).kind === "value");
    await then(fake);
  } finally {
    stop();
    // The helper has gone before the next stand-in's is started.
    await sleep(500);
    await fake.stop();
  }
}

test("a choice that is kept shows in both", async () => {
  await withKeyboard({ keyboard: kept(swiss) }, async (fake) => {
    assert.deepEqual(current(computer.keyboard).value, kept(swiss));
    assert.deepEqual(await write(computer.keyboard, plain), { kind: "done" });
    await until(() => current(computer.keyboard).value.kept.value?.variant === "");
    assert.deepEqual(current(computer.keyboard).value, kept(plain));
    assert.deepEqual(fake.writes(), [{ question: "keyboard", value: plain }]);
  });
});

test("one that is not kept is in force and not on the disk", async () => {
  await withKeyboard({ keyboard: kept(swiss), result: "notKept" }, async () => {
    assert.deepEqual(await write(computer.keyboard, plain), { kind: "notKept" });
    assert.deepEqual(current(computer.keyboard).value, { inForce: plain, kept: { kind: "answered", value: swiss } });
  });
});

test("the three cases of what is kept stay apart", async () => {
  for (const given of [{ kind: "unknown" }, { kind: "unanswered" }, { kind: "answered" }]) {
    await withKeyboard({ keyboard: { kept: given } }, async () => {
      const value = current(computer.keyboard).value;
      assert.equal(value.inForce, undefined);
      assert.deepEqual(value.kept, given.kind === "answered" ? { kind: "answered", value: undefined } : given);
    });
  }
});
