// The one call that fetches the apps' notices (src/appNotices.ts), with answers and a clock of the test's.
// Run with Node's type stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { followAppNotices, followApps } from "../src/appNotices.ts";
import { createNotices } from "../src/rules.ts";
import { store as openStore } from "../../shell-db/test/sqlite.mjs";
import { NOTICE_TABLES } from "../src/rules.ts";

/** A clock on which each wait is over at once; `hear` is told how long it was. */
const clock = hear => ({
  now: () => 0,
  after: (ms, run) => {
    hear(ms);
    queueMicrotask(run);
    return () => {};
  },
});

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
      clock: clock(ms => done.push(["pause", ms])),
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

/** Follows through batches of names, each given until it is stored; `store` says what is done with them. Gives
 *  what was stored, how each time, the pauses and the log. */
async function followBatches(batches, store) {
  const seen = { stored: [], pauses: [], log: [] };
  let calls = 0;
  await new Promise(over => {
    void followAppNotices({
      stored: undefined,
      take: async last => {
        const at = last?.stored ?? 0;
        if (at === batches.length || seen.pauses.length === 8 || ++calls === 50) {
          over();
          return new Promise(() => undefined);
        }
        return { kind: "taken", entries: batches[at], last: { run: "r", stored: at + 1 } };
      },
      store: (entries, last) => {
        store(entries, last);
        seen.stored.push([entries.join(""), last?.stored]);
        return true;
      },
      clock: clock(ms => seen.pauses.push(ms)),
      log: line => seen.log.push(line),
    });
  });
  return seen;
}

test("what could not be stored once or twice comes again whole", async () => {
  let fails = 2;
  const seen = await followBatches([["a", "b"], ["c"]], () => {
    if (fails-- === 2) {
      throw Object.assign(new Error("SECRET"), { errcode: 13 });
    }
  });
  assert.deepEqual(seen, {
    stored: [["ab", 1], ["c", 2]], pauses: [1000], log: ["[notices] the apps' notices do not come (they could not be stored: Error 13); asked for again"],
  });
});

test("after two failures each is stored by itself, and one that cannot be is left out", async () => {
  const seen = await followBatches([["a", "bad", "b"], ["c", "bad"], ["d"]], entries => {
    if (entries.includes("bad")) {
      throw new TypeError("SECRET");
    }
  });
  assert.deepEqual(seen.stored, [["a", undefined], ["b", undefined], ["", 1], ["c", undefined], ["", 2], ["d", 3]]);
  assert.deepEqual(seen.pauses, [1000, 2000, 1000, 2000], "the next batch has its two tries as well");
  const [come, left] = ["[notices] the apps' notices do not come (they could not be stored: TypeError); asked for again", "[notices] 1 of the apps' notices could not be stored and are left out"];
  assert.deepEqual(seen.log, [come, left, come, left]);
});

test("where nothing at all can be stored, none is left out and none is said to be stored", async () => {
  const seen = await followBatches([["a", "b"]], () => {
    // Not even an error.
    throw undefined;
  });
  assert.deepEqual([seen.stored, seen.pauses, seen.log.length], [[], [1000, 2000, 4000, 8000, 16_000, 30_000, 30_000, 30_000], 1]);
});

/** The desktop's own rules over a store, and `followApps` over a receiver and a list of apps of the test's. */
async function desktop() {
  const { store, shown } = await openStore(":memory:", { tables: NOTICE_TABLES });
  const notices = createNotices(store, () => 1000);
  const made = { notices, shown, installed: undefined, held: [], log: [], waits: [], taken: 0, rows: () => store.all("notices").map(row => row.title) };
  let wake;
  const calls = { read: undefined };
  followApps({
    notices,
    installed: () => made.installed,
    watchInstalled: read => {
      calls.read = read;
    },
    take: async stored => {
      made.taken += 1;
      made.held = made.held.filter(([number]) => number > (stored?.stored ?? 0));
      while (made.held.length === 0 || made.taken > 50) {
        await new Promise(resolve => {
          wake = resolve;
        });
      }
      return { kind: "taken", entries: made.held.map(([, entry]) => entry), last: { run: "r", stored: made.held.at(-1)[0] } };
    },
    later: (run, ms) => {
      const wait = { ms, run, isOff: false };
      made.waits.push(wait);
      return () => {
        wait.isOff = true;
      };
    },
    log: line => made.log.push(line),
  });
  const settle = () => new Promise(resolve => setImmediate(resolve));
  made.appsAre = async ids => {
    made.installed = ids && new Set(ids);
    calls.read();
    await settle();
  };
  let number = 0;
  made.send = async (...titles) => {
    made.held.push(...titles.map(title => [(number += 1), { app: "org.example.Chat", id: title, notice: { title, body: "", posted: 1, isTransient: false, isQuiet: false } }]));
    wake?.();
    await settle();
  };
  /** Lets the pause that was asked for last be over. */
  made.wait = async () => {
    made.waits.at(-1).run();
    await settle();
  };
  return made;
}

test("one notice that the table does not take holds up no other", async () => {
  const made = await desktop();
  await made.appsAre(["org.example.Chat"]);
  const { run } = made.shown;
  made.shown.run = (sql, params) => {
    if (params.includes("bad")) {
      throw new Error("SECRET");
    }
    return run(sql, params);
  };
  await made.send("a", "bad", "b");
  assert.deepEqual([made.rows(), made.notices.banners()], [[], []]);
  await made.wait();
  assert.deepEqual(made.rows(), []);
  await made.wait();
  assert.deepEqual([made.rows(), made.notices.storedOfApps()], [["a", "b"], { run: "r", stored: 3 }]);
  await made.send("c");
  assert.deepEqual([made.rows(), made.notices.banners().length], [["a", "b", "c"], 1]);
  assert.ok(!made.log.join().includes("SECRET"));
});

test("no app's notice is asked for before the list of apps is whole, and after half a minute the log says so", async () => {
  const made = await desktop();
  await made.appsAre(undefined);
  await made.send("a");
  assert.deepEqual([made.taken, made.log, made.waits.map(wait => wait.ms)], [0, [], [30_000]]);
  await made.wait();
  assert.deepEqual(made.log, ["[notices] the apps' notices are not asked for yet: the list of installed apps is not whole"]);
  await made.appsAre(["org.example.Chat"]);
  assert.deepEqual([made.rows(), made.log.length], [["a"], 1], "and they come once it is");
  await made.appsAre(["org.example.Chat", "org.example.Mail"]);
  assert.equal(made.taken, 2, "one call at a time, whatever changes");
  await made.appsAre(undefined);
  await made.send("b");
  assert.deepEqual(made.rows(), ["a"], "none can be judged while the list is gone");
  await made.appsAre(["org.example.Chat"]);
  await made.wait();
  assert.deepEqual(made.rows(), ["a", "b"], "and it comes again once it is back");
  await made.appsAre([]);
  assert.deepEqual(made.rows(), [], "an app's go as it is removed");

  const quick = await desktop();
  await quick.appsAre(["org.example.Chat"]);
  assert.deepEqual([quick.waits.map(wait => wait.isOff), quick.log], [[true], []], "nothing to say where it is whole in time");
});
