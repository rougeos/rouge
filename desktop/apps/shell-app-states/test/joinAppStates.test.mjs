// How each app is, from what the compositor and the service manager tell, in the orders they tell it.
import { test } from "node:test";
import assert from "node:assert/strict";
import { appStatesJoiner, WAITED_FOR_MS } from "../src/joinAppStates.ts";

const ID = "org.example.Photos";
const row = (more) => ({ id: ID, windows: 0, answers: true, opening: undefined, ...more });
const opening = (since, isLate = false) => row({ opening: { since, isLate } });
const run = (start, id = ID) => ({ id, start, state: "running" });
const fault = (start, id = ID) => ({ id, start, how: "fault", status: 11 });
const exited = (start, status = 0) => ({ id: ID, start, how: "exited", status });

/** Tells it one thing after the other, `[now, apps, runs, ends]`; what it says of the app each time. */
function told(...steps) {
  const joiner = appStatesJoiner();
  return steps.map(([now, apps, runs, ends = []]) => {
    const { states } = joiner.join({ apps, programs: [], focus: undefined }, runs && { runs, ends }, now);
    return states.find((s) => s.appId === ID)?.condition;
  });
}

test("an app opens, and is open", () => {
  assert.deepEqual(told([1000, [opening(1000)], []], [1100, [opening(1000)], [run("a")]], [1500, [row({ windows: 1 })], [run("a")]]), ["opening", "opening", "open"]);
});

test("one that takes long, one that does not answer", () => {
  assert.deepEqual(told([11_000, [opening(1000, true)], [run("a")]], [12_000, [row({ windows: 1, answers: false })], [run("a")]]), ["takingLong", "notAnswering"]);
});

test("a launch that starts nothing goes after 2 s, and says when to look", () => {
  assert.deepEqual(told([1000, [opening(1000)], []], [2999, [opening(1000)], []], [3000, [opening(1000)], []]), ["opening", "opening", undefined]);
  const { againInMs } = appStatesJoiner().join({ apps: [opening(1000)], programs: [], focus: undefined }, { runs: [], ends: [] }, 1400);
  assert.equal(againInMs, 1600);
  // With nobody to say what started, it is as the compositor has it.
  assert.deepEqual(told([9000, [opening(1000)], undefined]), ["opening"]);
});

test("a fault with a window: it quit unexpectedly, whichever is told first", () => {
  const open = [5000, [row({ windows: 1 })], [run("a")]];
  assert.deepEqual(told(open, [6000, [], [run("a")]], [6010, [], [], [fault("a")]]), ["open", undefined, "quitUnexpectedly"]);
  assert.deepEqual(told(open, [6000, [row({ windows: 1 })], [], [fault("a")]], [6010, [], [], [fault("a")]]), ["open", "open", "quitUnexpectedly"]);
});

test("an exit after a window says nothing, whatever its status", () => {
  assert.deepEqual(told([5000, [row({ windows: 1 })], [run("a")]], [6000, [], [], [exited("a", 1)]]), ["open", undefined]);
});

test("a kept app with no window that crashes says nothing", () => {
  const steps = [[5000, [row({ windows: 1 })], [run("a")]], [6000, [row()], [run("a")]], [9000, [], [], [fault("a")]]];
  assert.deepEqual(told(...steps), ["open", "open", undefined]);
});

test("asked for and gone with no window: it could not open", () => {
  const asked = [1100, [opening(1000)], [run("a")]];
  assert.deepEqual(told(asked, [1300, [opening(1000)], [], [exited("a", 1)]]), ["opening", "couldNotOpen"]);
  assert.deepEqual(told(asked, [1300, [], [], [fault("a")]]), ["opening", "couldNotOpen"]);
  // Its launch was given up before it went.
  assert.deepEqual(told(asked, [12_000, [row()], [run("a")]], [30_000, [], [], [exited("a", 1)]]), ["opening", "open", "couldNotOpen"]);
  // So short that its start was never told.
  assert.deepEqual(told([1000, [opening(1000)], []], [1100, [opening(1000)], [], [exited("a", 1)]]), ["opening", "couldNotOpen"]);
});

test("asked for and gone before its launch is told: it could not open all the same", () => {
  const gone = [1400, [], [], [exited("a", 194)]];
  const late = [1410, [opening(1000)], [], [exited("a", 194)]];
  assert.deepEqual(told(gone, late), [undefined, "couldNotAsk"]);
  assert.deepEqual(told([1100, [], [run("a")]], gone, late, [3100, [], [], [exited("a", 194)]]), [undefined, undefined, "couldNotAsk", "couldNotAsk"]);
  // A press after its end is for another start.
  assert.deepEqual(told(gone, [1500, [opening(1450)], [], [exited("a", 194)]]), [undefined, "opening"]);
  // The person closed the question: nothing is said of it.
  assert.deepEqual(told([1400, [], [], [exited("a", 193)]], [1410, [opening(1000)], [], [exited("a", 193)]], [3100, [], [], [exited("a", 193)]]), [undefined, "opening", undefined]);
});

test("asked for and not started: it could not open, until its next start or launch, or its dismissal", () => {
  const told = (...steps) => {
    const joiner = appStatesJoiner();
    return steps.map((step) => {
      if (typeof step === "function") {
        return step(joiner);
      }
      const [now, apps, runs, ends = []] = step;
      return joiner.join({ apps, programs: [], focus: undefined }, runs && { runs, ends }, now).states.find((s) => s.appId === ID)?.condition;
    });
  };
  const notStarted = (at) => (joiner) => void joiner.notStarted(ID, at);
  const failed = [[1000, [opening(1000)], []], notStarted(1200), [1200, [opening(1000)], []], [4000, [], []]];
  const says = ["opening", undefined, "couldNotOpen", "couldNotOpen"];
  assert.deepEqual(told(...failed, [9000, [], [run("a")]], [9100, [], []]), [...says, undefined, undefined]);
  assert.deepEqual(told(...failed, [9000, [opening(8990)], []]), [...says, "opening"]);
  assert.deepEqual(told(...failed, (joiner) => void joiner.dismiss(ID), [9000, [], []]), [...says, undefined, undefined]);
  // With nobody to say what started, and with no launch that the compositor knows of.
  assert.deepEqual(told(notStarted(1200), [1200, [], undefined]), [undefined, "couldNotOpen"]);
  // Its unit's end is told after the answer, and is the same mark.
  assert.deepEqual(told([1100, [opening(1000)], [run("a")]], notStarted(1200), [1200, [], [], [exited("a", 1)]], [1300, [], [], [exited("a", 1)]]), ["opening", undefined, "couldNotOpen", "couldNotOpen"]);
  // It runs: it would not come forward, and is there.
  assert.deepEqual(told([1000, [row({ windows: 1 })], [run("a")]], notStarted(1200), [1200, [row({ windows: 1 })], [run("a")]], [2000, [], []]), ["open", undefined, "open", undefined]);
});

test("the question of its first start kept it closed: why, and nothing where the person closed it", () => {
  const ends = (status, how = "exited") => told([1100, [opening(1000)], [run("a")]], [4000, [row()], [run("a")]], [9000, [], [], [{ ...exited("a", status), how }]])[2];
  assert.deepEqual([193, 194, 195, 196].map((status) => ends(status)), [undefined, "couldNotAsk", "changedMeanwhile", "couldNotOpen"]);
  // The status is a signal's number there.
  assert.equal(ends(194, "fault"), "couldNotOpen");
  // With no press nothing is said, and after a window the status is the app's own.
  for (const status of [193, 194, 195]) {
    assert.deepEqual(told([1100, [row()], [run("a")]], [1300, [], [], [exited("a", status)]]), ["open", undefined]);
    assert.deepEqual(told([1100, [opening(1000)], [run("a")]], [5000, [row({ windows: 1 })], [run("a")]], [6000, [], [], [exited("a", status)]]), ["opening", "open", undefined]);
  }
});

test("a start that nobody asked for may go with no window", () => {
  assert.deepEqual(told([1100, [row()], [run("a")]], [1300, [], [], [fault("a")]]), ["open", undefined]);
});

test("nothing is said while another copy runs", () => {
  assert.deepEqual(told([1100, [opening(1000)], [run("a"), run("b")]], [1300, [opening(1000)], [run("a")], [exited("b")]]), ["opening", "opening"]);
});

test("the mark goes at the next start, at the next launch, and when it is dismissed", () => {
  const ended = [[5000, [row({ windows: 1 })], [run("a")]], [6000, [], [], [fault("a")]]];
  assert.deepEqual(told(...ended, [9000, [], [run("b")]]), ["open", "quitUnexpectedly", undefined]);
  assert.deepEqual(told(...ended, [9000, [opening(8990)], [], [fault("a")]]), ["open", "quitUnexpectedly", "opening"]);
  const joiner = appStatesJoiner();
  const join = ([now, apps, runs, ends = []]) => joiner.join({ apps, programs: [], focus: undefined }, { runs, ends }, now).states.length;
  assert.deepEqual(ended.map(join), [1, 1]);
  joiner.dismiss(ID);
  assert.equal(join([7000, [], [], [fault("a")]]), 0);
});

test("a program is a row of its own, and the focus is found among all", () => {
  const claimed = { appId: ID, title: "Not Photos" };
  const programs = [{ program: 3, claimed, windows: 1, answers: false }];
  const { states, focused } = appStatesJoiner().join({ apps: [row({ windows: 1 })], programs, focus: { program: 3 } }, undefined, 0);
  assert.deepEqual(states.map((s) => [s.appId, s.program, s.condition]), [[ID, undefined, "open"], [undefined, 3, "notAnswering"]]);
  assert.equal(states.find((s) => s.key === focused).claimed, claimed);
});

// A start from a desktop entry of a sandboxed app whose windows are told under another id (T2545): Flathub's
// Calc is started as `….LibreOffice.calc` and its windows are `….LibreOffice`'s.
const BOX = "org.example.Office";
const CALC = `${BOX}.calc`;
const box = (windows) => ({ id: BOX, windows, answers: true, opening: undefined });
const calcRun = { id: CALC, start: "c", state: "running", sandbox: BOX };
const writerRun = { id: `${BOX}.writer`, start: "w", state: "running", sandbox: BOX };
const scope = { id: BOX, start: "s", state: "running" };
const calcEnd = (how, status = 0) => ({ id: CALC, start: "c", how, status, sandbox: BOX });
const pressed = [1000, [{ id: CALC, windows: 0, answers: true, opening: { since: 1000, isLate: false } }], [calcRun]];

/** What it says of the entry that was pressed, at the last step. */
function ofCalc(...steps) {
  const joiner = appStatesJoiner();
  return steps.map(([now, apps, runs, ends = []]) =>
    joiner.join({ apps, programs: [], focus: undefined }, { runs, ends }, now).states.find((s) => s.appId === CALC)?.condition).at(-1);
}

test("a window of the start's sandbox is its window: no mark at a normal end, also with a status that is not 0", () => {
  for (const status of [0, 1]) {
    assert.equal(ofCalc(pressed, [2000, [box(1)], [calcRun, scope]], [9000, [], [calcRun, scope]], [9500, [], [], [calcEnd("exited", status)]]), undefined);
  }
});

test("a start of one entry handed to the running start of another leaves no mark, also before that has a window", () => {
  for (const windows of [[box(1)], []]) {
    assert.equal(ofCalc([900, windows, [writerRun]], [1000, [...pressed[1], ...windows], [writerRun, calcRun]], [1500, windows, [writerRun], [calcEnd("exited")]]), undefined);
  }
});

test("a crash keeps its mark, with another start of the sandbox or without", () => {
  assert.equal(ofCalc(pressed, [2000, [box(1)], [calcRun]], [2500, [], [], [calcEnd("fault", 11)]]), "quitUnexpectedly");
  assert.equal(ofCalc([1000, [...pressed[1], box(1)], [writerRun, calcRun]], [1500, [box(1)], [writerRun], [calcEnd("fault", 11)]]), "quitUnexpectedly");
});

test("a sandboxed start that never shows a window keeps its mark", () => {
  assert.equal(ofCalc(pressed, [2000, [], [], [calcEnd("exited", 1)]]), "couldNotOpen");
});

test("a package's own icon goes by its own windows", () => {
  const box = "org.example.Office";
  const part = { id: `${box}.calc`, windows: 1, answers: true, opening: undefined, of: box };
  const whole = (more) => ({ id: box, windows: 1, answers: true, opening: undefined, ...more });
  const joiner = appStatesJoiner();
  const shown = (apps) => joiner.join({ apps, programs: [], focus: undefined }, undefined, 1000).states.map((s) => `${s.appId} ${s.windows}`);
  assert.deepEqual(shown([whole({ ownWindows: 0 }), part]), [`${part.id} 1`]);
  // Between the last window and the program's end.
  assert.deepEqual(shown([whole({ windows: 0 })]), []);
  // One that is asked for itself shows until its window comes, and one with a window of its own.
  assert.deepEqual(shown([whole({ ownWindows: 0, opening: { since: 900, isLate: false } }), part]), [`${box} 0`, `${part.id} 1`]);
  assert.deepEqual(shown([whole({ windows: 3, ownWindows: 2 }), part]), [`${box} 2`, `${part.id} 1`]);
  // Its parts gone, and its own windows still there.
  assert.deepEqual(shown([whole({ windows: 1 })]), [`${box} 1`]);
  assert.deepEqual(shown([whole({ windows: 0 })]), [`${box} 0`]);
});

test("a mark on a package does not say that it is open for its entries' windows", () => {
  const box = "org.example.Office";
  const joiner = appStatesJoiner();
  joiner.notStarted(box, 1000);
  const apps = [{ id: box, windows: 2, ownWindows: 0, answers: true, opening: undefined }];
  const state = joiner.join({ apps, programs: [], focus: undefined }, undefined, 1100).states[0];
  assert.deepEqual([state.condition, state.windows], ["couldNotOpen", 0]);
});

//
// What the dialog of an app that did not open is told, and what the notices are (T2794).
//

/** Tells it one thing after the other, `[now, apps, runs, ends, programs]`; of each, the starts that
 *  the dialog has and those the notices may say. */
function said(...steps) {
  const joiner = appStatesJoiner();
  return steps.map(([now, apps, runs, ends = [], programs = []]) => {
    const { failed, quits } = joiner.join({ apps, programs, focus: undefined }, { runs, ends }, now);
    return { failed: failed.map((one) => one.start), quits: quits.map((end) => end.start) };
  });
}
const last = (...steps) => said(...steps).at(-1);
const NONE = { failed: [], quits: [] };
const asked = [1100, [opening(1000)], [run("a")]];

test("opened by the person, ended by a fault or with a status that is not 0 before a window: the dialog, and no notice", () => {
  for (const end of [fault("a"), exited("a", 1), exited("a", 127)]) {
    assert.deepEqual(last(asked, [1400, [], [], [end]]), { failed: ["a"], quits: [] });
  }
  // A sandboxed one, whose own units are listed after its start: they are no copy that ran before.
  const boxed = { ...run("a"), sandbox: ID };
  const scopes = [run("s1"), run("s2")];
  assert.deepEqual(last([1100, [opening(1000)], [boxed]], [1200, [opening(1000)], [boxed, ...scopes]], [7000, [row()], scopes, [{ ...exited("a", 1), sandbox: ID }]]),
    { failed: ["a"], quits: [] });
});

test("it has worked for two minutes without a window and then fails: still the dialog; after the limit, none", () => {
  assert.deepEqual(last(asked, [20_000, [row()], [run("a")]], [121_000, [], [], [exited("a", 1)]]), { failed: ["a"], quits: [] });
  assert.deepEqual(last(asked, [1100 + WAITED_FOR_MS + 1, [], [], [exited("a", 1)]]), NONE);
  // The time a question of the system held it is not the app's.
  const waits = { ...run("a"), isWaiting: true };
  assert.deepEqual(last([1100, [opening(1000)], [waits]], [WAITED_FOR_MS, [row()], [waits]], [WAITED_FOR_MS + 5000, [row()], [run("a")]], [WAITED_FOR_MS + 60_000, [], [], [exited("a", 1)]]),
    { failed: ["a"], quits: [] });
});

test("not told: a status of 0, and no mark either", () => {
  assert.deepEqual(last(asked, [1400, [], [], [exited("a", 0)]]), NONE);
  assert.deepEqual(told(asked, [1400, [], [], [exited("a", 0)]]), ["opening", undefined]);
});

test("not told: one that handed its launch to a copy that ran before it", () => {
  assert.deepEqual(last([900, [row()], [run("old")]], [1100, [opening(1000)], [run("old"), run("a")]], [1400, [row()], [run("old")], [exited("a", 1)]]), NONE);
  // So short that it was never told as running.
  assert.deepEqual(last([900, [row()], [run("old")]], [1400, [opening(1000)], [run("old")], [exited("a", 1)]]), NONE);
});

test("not told: an end that somebody asked for, which the service manager does not tell", () => {
  // Quit, Force Quit, sign-out, restart, an update: the start goes and no end comes (units.rs, `how`).
  assert.deepEqual(last(asked, [1400, [], []]), NONE);
});

test("not told: an end after a window, also one long gone; a fault is then the notice's", () => {
  const open = [asked, [2000, [row({ windows: 1 })], [run("a")]], [3000, [row()], [run("a")]]];
  assert.deepEqual(last(...open, [30_000, [], [], [exited("a", 1)]]), NONE);
  assert.deepEqual(last(...open, [30_000, [], [], [fault("a")]]), { failed: [], quits: ["a"] });
  // A window that the compositor names by no app, of the start's unit.
  const its = { program: 3, unit: ID, claimed: {}, windows: 1, answers: true };
  assert.deepEqual(last(asked, [2000, [row()], [run("a")], [], [its]], [9000, [], [], [exited("a", 1)]]), NONE);
});

test("not told: a start that nobody asked for; a fault is the notice's, a moment later", () => {
  const background = [1100, [row()], [run("a")]];
  assert.deepEqual(last(background, [5000, [], [], [exited("a", 1)]]), NONE);
  assert.deepEqual(said(background, [5000, [], [], [fault("a")]], [5999, [], [], [fault("a")]], [6000, [], [], [fault("a")]]).map((step) => step.quits), [[], [], [], ["a"]]);
  const joiner = appStatesJoiner();
  joiner.join({ apps: [row()], programs: [], focus: undefined }, { runs: [run("a")], ends: [] }, 1100);
  assert.equal(joiner.join({ apps: [], programs: [], focus: undefined }, { runs: [], ends: [fault("a")] }, 5000).againInMs, 1000);
});

test("a fault whose launch is told after its end is the dialog's, and the notices never had it", () => {
  const end = [fault("a")];
  assert.deepEqual(said([1400, [], [], end], [1450, [opening(1000)], [], end], [9000, [], [], end]), [NONE, { failed: ["a"], quits: [] }, { failed: ["a"], quits: [] }]);
});

test("the question of its first start was closed: nothing", () => {
  assert.deepEqual(last(asked, [1400, [], [], [exited("a", 193)]]), NONE);
});

test("one for an app, the newest, and gone with its mark", () => {
  const joiner = appStatesJoiner();
  const join = (now, apps, runs, ends = []) => joiner.join({ apps, programs: [], focus: undefined }, { runs, ends }, now).failed.map((one) => one.start);
  join(1100, [opening(1000)], [run("a")]);
  assert.deepEqual(join(1400, [], [], [exited("a", 1)]), ["a"]);
  // Asked for once more.
  assert.deepEqual(join(3100, [opening(3000)], [run("b")]), []);
  assert.deepEqual(join(3400, [], [], [exited("b", 1)]), ["b"]);
  joiner.dismiss(ID);
  assert.deepEqual(join(4000, [], [], [exited("b", 1)]), []);
});

test("the answer that it was not started, after its end was judged, leaves the dialog", () => {
  const joiner = appStatesJoiner();
  const join = (now, apps, runs, ends = []) => joiner.join({ apps, programs: [], focus: undefined }, { runs, ends }, now).failed.length;
  join(1100, [opening(1000)], [run("a")]);
  assert.equal(join(1400, [], [], [exited("a", 1)]), 1);
  joiner.notStarted(ID, 1500);
  assert.equal(join(1600, [], [], [exited("a", 1)]), 1);
});

test("one whose program could not begin has its mark, and no dialog or notice", () => {
  const joiner = appStatesJoiner();
  const join = (now, apps, runs, ends = []) => joiner.join({ apps, programs: [], focus: undefined }, { runs, ends }, now);
  join(1100, [opening(1000)], [run("a")]);
  const ended = join(1400, [], [], [exited("a", 203)]);
  assert.deepEqual([ended.failed, ended.quits, ended.states.map((state) => state.condition)], [[], [], ["couldNotOpen"]]);
});

//
// An app that closed, or was asked to (T2883). `closed`: what the compositor says of it.
//

/** As `said`, with `closed` as each step's last: of each, the app's condition and the notices' starts. */
function ended(...steps) {
  const joiner = appStatesJoiner();
  return steps.map(([now, apps, runs, ends = [], closed = []]) => {
    const { states, quits, failed } = joiner.join({ apps, programs: [], focus: undefined, closed }, { runs, ends }, now);
    return [states.find((s) => s.appId === ID)?.condition, ...quits.map((end) => `notice ${end.start}`), ...failed.map(() => "dialog")];
  });
}
const shown = [2000, [row({ windows: 1 })], [run("a")]];

test("a crash as it goes, after it closed its last window: no mark and no notice, at once or long after", () => {
  for (const after of [2100, 60_000]) {
    assert.deepEqual(ended(shown, [2050, [], [run("a")], [], [ID]], [after, [], [], [fault("a")], [ID]], [after + 2000, [], [], [fault("a")], [ID]]).slice(-2), [[undefined], [undefined]]);
  }
  // Its end is told before the windows are gone: it waits for how they went.
  assert.deepEqual(ended(shown, [2010, [row({ windows: 1 })], [], [fault("a")]], [2030, [], [], [fault("a")], [ID]], [9000, [], [], [fault("a")], [ID]]).slice(1),
    [["open"], [undefined], [undefined]]);
});

test("a crash with its window open is told, whichever is told first", () => {
  assert.deepEqual(ended(shown, [2500, [], [], [fault("a")]]).at(-1), ["quitUnexpectedly", "notice a"]);
  assert.deepEqual(ended(shown, [2500, [row({ windows: 1 })], [], [fault("a")]], [2600, [], [], [fault("a")]]).at(-1), ["quitUnexpectedly", "notice a"]);
});

test("a crash before its first window is told, also of an app that closed last time", () => {
  assert.deepEqual(ended([1100, [opening(1000)], [run("a")], [], [ID]], [1400, [], [], [fault("a")], [ID]]).at(-1), ["couldNotOpen", "dialog"]);
});

test("pressed again as it goes, and then a status that is not 0 or a crash: it had opened, so no mark that it could not", () => {
  for (const [end, notices] of [[exited("a", 1), []], [fault("a"), ["notice a"]]]) {
    const steps = [shown, [3000, [row()], [run("a")]], [3100, [opening(3100)], [run("a")]], [9000, [], [], [end]]];
    assert.deepEqual(ended(...steps).at(-1), [undefined, ...notices]);
    assert.deepEqual(ended(...steps.map(([now, apps, runs, ends]) => [now, apps, runs, ends, [ID]])).at(-1), [undefined]);
  }
});

test("a mark does not come back once a window of the app has shown again, however that was started", () => {
  const crashed = [shown, [2500, [], [], [fault("a")]]];
  assert.deepEqual(ended(...crashed, [9000, [row({ windows: 1 })], [], [fault("a")]], [9500, [], [], [fault("a")]]).slice(-2),
    [["open", "notice a"], [undefined, "notice a"]]);
});
