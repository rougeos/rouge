// The rules by which an app left with neither a window nor an icon is asked to go (letGoOfLeft.ts), with a
// clock of the test's own. Run with Node's type stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { letGoOfLeft } from "../src/letGoOfLeft.ts";

const ID = "org.example.Chat";
const run = (more) => ({ id: ID, start: "a1", state: "running", isSandboxed: true, ...more });
const told = (windows) => ({ apps: [{ id: ID, windows, answers: true, opening: undefined, waitingSince: undefined }], programs: [], focus: undefined });

/** What the rules see and do. `work`: which apps have work under way, once somebody listens. */
function desktop(work) {
  const d = { seen: { told: told(1), runs: { runs: [run()], ends: [] }, icons: { icons: [], isWhole: true } }, now: 0, gone: [], back: [], isWatched: false };
  let timer, listener;
  const look = letGoOfLeft({
    seen: () => d.seen,
    now: () => d.now,
    after: (ms, then) => {
      const mine = (timer = { at: d.now + ms, then });
      return () => (timer = timer === mine ? undefined : timer);
    },
    watchWork: (next) => {
      assert.equal(d.isWatched, false, "watched twice");
      [d.isWatched, listener] = [true, next];
      next(work && new Set(work));
      return () => (d.isWatched = false);
    },
    letGo: ({ start }) => d.gone.push(`${start} at ${d.now}`),
    isBack: ({ start }, ms) => d.back.push(`${start} after ${ms}`),
  });
  d.says = (more) => {
    d.seen = { ...d.seen, ...more };
    look();
  };
  d.works = (...apps) => listener(new Set(apps));
  /** The clock goes on, and what was to be called is. */
  d.until = (at) => {
    while (timer !== undefined && timer.at <= at) {
      const { at: due, then } = timer;
      [timer, d.now] = [undefined, due];
      then();
    }
    d.now = at;
  };
  look();
  return d;
}

test("it is asked to go once, ten seconds after its last window", () => {
  const d = desktop([]);
  d.until(1000);
  d.says({ told: told(0) });
  d.until(10_999);
  assert.deepEqual([d.gone, d.isWatched], [[], false]);
  d.until(60_000);
  d.says({});
  assert.deepEqual([d.gone, d.back, d.isWatched], [["a1 at 11000"], [], false]);
});

test("one with work under way is waited for, however long, and nothing is done while that is not known", () => {
  const d = desktop([ID]);
  d.says({ told: told(0) });
  d.until(500_000);
  assert.deepEqual([d.gone, d.isWatched], [[], true]);
  d.works("org.example.Other");
  assert.deepEqual([d.gone, d.isWatched], [["a1 at 500000"], false]);

  const unknown = desktop(undefined);
  unknown.says({ told: told(0) });
  unknown.until(500_000);
  assert.deepEqual([unknown.gone, unknown.isWatched], [[], true]);
  unknown.works();
  assert.deepEqual(unknown.gone, ["a1 at 500000"]);
});

test("a window meanwhile, and it is not asked", () => {
  const d = desktop([ID]);
  d.says({ told: told(0) });
  d.until(20_000);
  d.says({ told: told(1) });
  assert.deepEqual([d.gone, d.back, d.isWatched], [[], ["a1 after 20000"], false]);
});

test("how long one was without is told as it is seen again, and not as it ends or as nothing is known", () => {
  const d = desktop([]);
  for (const [from, to, more] of [[1000, 4500, { told: told(1) }], [10_000, 12_000, { told: undefined }], [20_000, 23_000, { runs: { runs: [], ends: [] } }]]) {
    d.until(from);
    d.says({ told: told(0), runs: { runs: [run()], ends: [] } });
    d.until(to);
    d.says(more);
    d.says({ told: told(1) });
  }
  assert.deepEqual([d.back, d.gone], [["a1 after 3500"], []]);
});

test("one that was asked, stayed and was seen again is asked again", () => {
  const d = desktop([]);
  d.says({ told: told(0) });
  d.until(30_000);
  d.says({ told: told(1) });
  d.until(40_000);
  d.says({ told: told(0) });
  d.until(90_000);
  assert.deepEqual([d.gone, d.back], [["a1 at 10000", "a1 at 50000"], ["a1 after 30000"]]);
});
