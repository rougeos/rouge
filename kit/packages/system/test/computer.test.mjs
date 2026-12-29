// What the computer remembers as an app gets it (src/sources.ts), with the stand-in of the testing
// entry: the values as they are read, and how a write ends. What the helper makes of the services
// and the base's list is desktop/system/tests/computer.py's.
import { test } from "node:test";
import assert from "node:assert/strict";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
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

// After `unknown` (README, "After unknown"): the reading and a new choice say where things stand.
const german = { layout: "de", variant: "" };
const keptNow = () => current(computer.keyboard).value.kept.value;
const isSaved = (chosen) => JSON.stringify(keptNow()) === JSON.stringify(chosen);

test("after unknown, a late value that is the chosen one is saved, also for a new helper", async () => {
  await withKeyboard({ keyboard: kept(swiss), result: "unknown" }, async (fake) => {
    assert.deepEqual(await write(computer.keyboard, plain), { kind: "unknown" });
    assert.equal(isSaved(plain), false);
    await fake.set({ keyboard: kept(plain) });
    await until(() => isSaved(plain));
  });
  // Another helper reads it from the disk's list, with no memory of the call.
  await withKeyboard({ keyboard: kept(plain) }, async () => assert.equal(isSaved(plain), true));
});

test("after unknown, another choice is a write of its own, with its own end", async () => {
  await withKeyboard({ keyboard: kept(swiss), result: "unknown" }, async (fake) => {
    assert.deepEqual(await write(computer.keyboard, plain), { kind: "unknown" });
    await fake.set({ result: "done" });
    assert.deepEqual(await write(computer.keyboard, german), { kind: "done" });
    await until(() => isSaved(german));
    assert.deepEqual(fake.writes().map((w) => w.value), [plain, german]);
  });
});

test("after unknown, one comparison at the end finds a call that came late", async () => {
  await withKeyboard({ keyboard: kept(swiss), result: "unknown" }, async (fake) => {
    assert.deepEqual(await write(computer.keyboard, plain), { kind: "unknown" });
    await fake.set({ result: "done" });
    assert.deepEqual(await write(computer.keyboard, german), { kind: "done" });
    await until(() => isSaved(german));
    // The first call takes effect after all.
    await fake.set({ keyboard: kept(plain) });
    await until(() => !isSaved(german));
    assert.deepEqual(keptNow(), plain);
  });
});

/** Writes `plain` to a helper that reads it and does not answer, and gives the write's end.
 *  `isGone`: the helper ends by itself; else its last watcher leaves. */
async function endOfLostWrite(isGone) {
  const dir = mkdtempSync(join(tmpdir(), "kit-computer-test-"));
  const log = join(dir, "log.txt");
  writeFileSync(log, "");
  writeFileSync(join(dir, "plan.json"), JSON.stringify({ computer: {
    lines: [{ protocol: 1, family: "computer" }, { source: "computer.keyboard", state: "value", value: kept(swiss) }],
    then: "wait", isGoneAtWrite: isGone, answerWhen: join(dir, "never"),
  } }));
  const before = process.env.KIT_SYSTEM_HELPER;
  process.env.KIT_SYSTEM_HELPER = join(dirname(fileURLToPath(import.meta.url)), "fakeHelper.mjs");
  process.env.FAKE_HELPER_PLAN = join(dir, "plan.json");
  process.env.FAKE_HELPER_LOG = log;
  const stop = watch(computer.keyboard, () => {});
  try {
    await until(() => current(computer.keyboard).kind === "value");
    const end = write(computer.keyboard, plain);
    await until(() => readFileSync(log, "utf8").includes("computer write"));
    if (!isGone) stop();
    return await end;
  } finally {
    stop();
    await sleep(500);
    if (before === undefined) delete process.env.KIT_SYSTEM_HELPER;
    else process.env.KIT_SYSTEM_HELPER = before;
    rmSync(dir, { recursive: true, force: true });
  }
}

test("a write that the helper took with it is not known, never unsent", async () => {
  assert.deepEqual(await endOfLostWrite(true), { kind: "unknown" });
});

test("nor is one under way as its last watcher leaves", async () => {
  assert.deepEqual(await endOfLostWrite(false), { kind: "unknown" });
});
