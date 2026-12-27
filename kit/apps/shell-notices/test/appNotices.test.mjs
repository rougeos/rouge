// The one call that fetches the apps' notices (src/appNotices.ts), with answers and a clock of the test's.
// Run with Node's type stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { followAppNotices } from "../src/appNotices.ts";

/** Follows through `answers`, then waits for good. An answer is a number, up to which notices come, or the
 *  reason why none do. Gives what was done, in order. */
async function follow(answers, store = () => true, stored = undefined) {
  const done = [];
  await new Promise(over => {
    void followAppNotices({
      stored,
      take: async last => {
        done.push(["take", last?.stored]);
        const answer = answers.shift();
        if (answer === undefined) {
          over();
          return new Promise(() => undefined);
        }
        return typeof answer === "string" ? { kind: "notTaken", reason: answer } : { kind: "taken", entries: [answer], last: { run: "r", stored: answer } };
      },
      store: ([entry], last) => {
        assert.deepEqual(last, { run: "r", stored: entry });
        done.push(["store", entry]);
        return store(entry);
      },
      pause: async ms => void done.push(["pause", ms]),
      log: line => done.push(["log", line]),
    });
  });
  return done;
}

test("what is stored is said with the next call, which comes at once", async () => {
  assert.deepEqual(await follow([3, 7]), [["take", undefined], ["store", 3], ["take", 3], ["store", 7], ["take", 7]]);
});

test("the first call after a start says what was stored before it, also a second time", async () => {
  assert.deepEqual(await follow(["Busy", 9], undefined, { run: "r", stored: 8 }), [
    ["take", 8], ["log", "[notices] the apps' notices do not come (Busy); asked for again"], ["pause", 1000], ["take", 8], ["store", 9], ["take", 9],
  ]);
});

test("where nobody answers it is asked again, less and less often, and said once", async () => {
  const done = await follow([3, ...Array(7).fill("noService"), "closed", 4, "closed"]);
  const of = what => done.filter(([name]) => name === what).map(([, value]) => value);
  assert.deepEqual(of("pause"), [1000, 2000, 4000, 8000, 16_000, 30_000, 30_000, 30_000, 1000]);
  assert.equal(of("log").length, 3, "each reason once, and again after there was an answer");
  assert.deepEqual(of("take"), [undefined, ...Array(9).fill(3), 4, 4], "and what was stored is not forgotten");
});

test("what could not be judged is not said to be stored", async () => {
  let isKnown = false;
  const done = await follow([3, 3], () => {
    const was = isKnown;
    isKnown = true;
    return was;
  });
  assert.deepEqual(done.filter(([name]) => name !== "log"), [["take", undefined], ["store", 3], ["pause", 1000], ["take", undefined], ["store", 3], ["take", 3]]);
});
