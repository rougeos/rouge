// Which starts of apps are left with neither a window nor an icon. Run with Node's type stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { leftStartsFinder } from "../src/leftStarts.ts";

const ID = "org.example.Chat";
const app = (more) => ({ id: ID, windows: 0, answers: true, opening: undefined, waitingSince: undefined, ...more });
const told = (...apps) => ({ apps, programs: [], focus: undefined });
const run = (more) => ({ id: ID, start: "a1", state: "running", isSandboxed: true, ...more });
const runs = (...runs) => ({ runs, ends: [] });
const icon = (more) => ({ id: 1, appId: ID, title: undefined, state: "active", picture: undefined, ...more });
const icons = (...icons) => ({ icons, isWhole: true });

/** Takes steps of `[at, what changed]`, and gives which starts were left at each. */
function left(...steps) {
  const find = leftStartsFinder();
  let seen = { told: told(), runs: runs(run()), icons: icons() };
  return steps.map(([at, changed]) => {
    seen = { ...seen, ...changed };
    return find(seen, at).unseen.filter((one) => one.isLeft).map((one) => one.run.start);
  });
}

const WINDOW = { told: told(app({ windows: 1 })) };
const NONE = { told: told(app()) };

test("an app is left ten seconds after its last window, and says when to look again", () => {
  assert.deepEqual(left([0, WINDOW], [1000, NONE], [10_999, {}], [11_000, {}]), [[], [], [], ["a1"]]);
  const find = leftStartsFinder();
  find({ ...WINDOW, runs: runs(run()), icons: icons() }, 0);
  assert.deepEqual(find({ ...NONE, runs: runs(run()), icons: icons() }, 1000), { isKnown: true, unseen: [{ run: run(), since: 1000, isLeft: false }], againInMs: 10_000 });
  assert.equal(find({ ...NONE, runs: runs(run()), icons: icons() }, 4000).againInMs, 7000);
});

test("nor does it need a connection to the compositor any more", () => {
  assert.deepEqual(left([0, WINDOW], [1000, { told: told() }], [11_000, {}]), [[], [], ["a1"]]);
});

test("a window counts wherever it is: all that is asked is how many there are", () => {
  // (On another desktop, covered or minimized it is among the compositor's `windows`: headless-check.py, T2301.)
  assert.deepEqual(left([0, { told: told(app({ windows: 3 })) }], [1000, WINDOW], [100_000, {}]), [[], [], []]);
});

test("a window that is back in time begins the time anew", () => {
  assert.deepEqual(left([0, WINDOW], [1000, NONE], [9000, WINDOW], [10_000, NONE], [19_999, {}], [20_000, {}]), [[], [], [], [], [], ["a1"]]);
});

test("one that is on its way counts for a minute, and one that is being opened for as long as that is told", () => {
  const waits = { told: told(app({ waitingSince: 900 })) };
  assert.deepEqual(left([0, WINDOW], [1000, waits], [60_899, {}], [60_900, {}], [70_900, {}]), [[], [], [], [], ["a1"]]);
  const opens = { told: told(app({ opening: { since: 900, isLate: false } })) };
  assert.deepEqual(left([0, WINDOW], [1000, opens], [100_000, {}], [100_001, NONE], [110_001, {}]), [[], [], [], [], ["a1"]]);
  const find = leftStartsFinder();
  find({ ...WINDOW, runs: runs(run()), icons: icons() }, 0);
  assert.deepEqual(find({ ...waits, runs: runs(run()), icons: icons() }, 1000), { isKnown: true, unseen: [], againInMs: 59_900 });
});

test("an icon keeps it, one with nothing to show or of another app does not", () => {
  assert.deepEqual(left([0, WINDOW], [1000, { ...NONE, icons: icons(icon()) }], [100_000, {}]), [[], [], []]);
  assert.deepEqual(left([0, WINDOW], [1000, { ...NONE, icons: icons(icon({ state: "attention" })) }], [100_000, {}]), [[], [], []]);
  assert.deepEqual(left([0, WINDOW], [1000, { ...NONE, icons: icons(icon({ state: "passive" })) }], [11_000, {}]), [[], [], ["a1"]]);
  assert.deepEqual(left([0, WINDOW], [1000, { ...NONE, icons: icons(icon({ appId: "org.example.Other" })) }], [11_000, {}]), [[], [], ["a1"]]);
  // Ten seconds from when it went.
  assert.deepEqual(left([0, WINDOW], [1000, { ...NONE, icons: icons(icon()) }], [50_000, { icons: icons() }], [59_999, {}], [60_000, {}]), [[], [], [], [], ["a1"]]);
});

test("one that never had a window is left alone", () => {
  assert.deepEqual(left([0, NONE], [100_000, {}]), [[], []]);
  // Another start of the app since then: the one that had the window is left, and not the other.
  assert.deepEqual(left([0, WINDOW], [1000, { ...NONE, runs: runs(run(), run({ start: "b2" })) }], [11_000, {}]), [[], [], ["a1"]]);
});

test("nor is what is in no sandbox, or is ending", () => {
  assert.deepEqual(left([0, { ...WINDOW, runs: runs(run({ isSandboxed: false })) }], [1000, NONE], [100_000, {}]), [[], [], []]);
  assert.deepEqual(left([0, WINDOW], [1000, { ...NONE, runs: runs(run({ state: "ending" })) }], [100_000, {}]), [[], [], []]);
});

test("nothing is judged by what is not known, and the time begins anew", () => {
  for (const unknown of [{ told: undefined }, { runs: undefined }, { icons: undefined }, { icons: { icons: [], isWhole: false } }]) {
    const back = { told: NONE.told, runs: runs(run()), icons: icons() };
    assert.deepEqual(left([0, WINDOW], [1000, NONE], [5000, unknown], [50_000, {}], [51_000, back], [60_999, {}], [61_000, {}]), [[], [], [], [], [], [], ["a1"]], Object.keys(unknown)[0]);
  }
  // A window that was there while the icons were not known yet is one that it had.
  assert.deepEqual(left([0, { ...WINDOW, icons: { icons: [], isWhole: false } }], [1000, NONE], [10_000, { icons: icons() }], [20_000, {}]), [[], [], [], ["a1"]]);
});

test("a start that is over is forgotten", () => {
  assert.deepEqual(left([0, WINDOW], [1000, { told: told(), runs: runs() }], [2000, { runs: runs(run({ start: "b2" })) }], [100_000, {}]), [[], [], [], []]);
});

test("Calc closed with a Writer window open, each started from its own icon: Writer goes on", () => {
  const box = "org.example.Office";
  const calc = run({ id: `${box}.calc`, start: "c", sandbox: box });
  const writer = run({ id: `${box}.writer`, start: "w", sandbox: box });
  const whole = (windows) => app({ id: box, windows, hasOnlyParts: true });
  const part = (name) => app({ id: `${box}.${name}`, windows: 1, of: box });
  const both = { told: told(whole(2), part("calc"), part("writer")), runs: runs(calc, writer) };
  assert.deepEqual(left([0, both], [1000, { told: told(whole(1), part("writer")) }], [100_000, {}]), [[], [], []]);
  // With the last window of the program gone, both are left.
  assert.deepEqual(left([0, both], [1000, { told: told(app({ id: box })) }], [11_000, {}]), [[], [], ["c", "w"]]);
  // And an icon of the program keeps both.
  assert.deepEqual(left([0, both], [1000, { told: told(app({ id: box })), icons: icons(icon({ appId: box })) }], [100_000, {}]), [[], [], []]);
});

test("no start of a package is left while any row of it has a window or one on its way", () => {
  const box = "org.example.Office";
  const calc = run({ id: `${box}.calc`, start: "c", sandbox: box });
  const whole = (more) => app({ id: box, ...more });
  const open = { told: told(whole({ windows: 1 }), app({ id: `${box}.calc`, windows: 1, of: box })), runs: runs(calc) };
  // A part that no start here is of; a launch of an entry with a start; the package's window on its way.
  const writer = app({ id: `${box}.writer`, windows: 1, of: box });
  assert.deepEqual(left([0, open], [1000, { told: told(writer) }], [100_000, {}]), [[], [], []]);
  const draw = run({ id: `${box}.draw`, start: "d", sandbox: box });
  const opening = app({ id: `${box}.draw`, opening: { since: 900, isLate: false } });
  assert.deepEqual(left([0, open], [1000, { told: told(whole(), opening), runs: runs(calc, draw) }], [100_000, {}]), [[], [], []]);
  assert.deepEqual(left([0, open], [1000, { told: told(whole({ waitingSince: 900 })) }], [30_000, {}]), [[], [], []]);
  // Where the service manager does not say the sandbox, the row of the start does.
  const unsaid = { ...open, runs: runs(run({ id: `${box}.calc`, start: "c" })) };
  assert.deepEqual(left([0, unsaid], [1000, { told: told(writer) }], [100_000, {}]), [[], [], []]);
});
