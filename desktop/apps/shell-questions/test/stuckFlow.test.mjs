// The rules of the message on a window that does not answer (stuckFlow.ts).
import { test } from "node:test";
import assert from "node:assert/strict";
import { stuckFlow, JUDGE_WAIT } from "../src/stuckFlow.ts";
import { nextPress } from "../src/pressNumber.ts";

const PHOTOS = { appId: "org.example.Photos", program: undefined, condition: "notAnswering" };
const PROGRAM = { appId: undefined, program: 7, condition: "notAnswering" };
const CLICK = { number: 1, appId: PHOTOS.appId, program: undefined, start: undefined };

/** The flow over a compositor and apps of this test's. */
function desk() {
  const d = { lines: [], ended: [], starts: [], held: false, clock: 1000, timers: [], stuck: undefined, states: [PHOTOS], logged: [] };
  let tellFeed, tellApps, tellHeld;
  const flow = stuckFlow({
    watchApps: (listener) => ((tellApps = listener), listener(d.states)),
    watchFeed: (listener) => ((tellFeed = listener), { now: { mayShow: true, hidden: 0, up: undefined, isAsked: false } }),
    say: (line) => (d.lines.push(line), true),
    isHeld: () => d.held,
    watchHeld: (listener) => (tellHeld = listener),
    end: (app, start) => (d.ended.push(app), d.starts.push(start), Promise.resolve(true)),
    after: (ms, run) => {
      const timer = { at: d.clock + ms, run };
      d.timers.push(timer);
      return () => d.timers.splice(d.timers.indexOf(timer), 1).length;
    },
    now: () => d.clock,
    log: (text) => d.logged.push(text),
  });
  d.flow = flow;
  d.upSaid = () => {
    const line = d.lines.filter(({ question }) => ["stuck", "down", "closed"].includes(question)).at(-1);
    return line?.question === "stuck" ? line.number : undefined;
  };
  d.feed = (more) => tellFeed({ mayShow: true, hidden: 0, up: d.upSaid(), isAsked: true, stuck: d.stuck, ...more });
  d.click = (stuck = CLICK) => ((d.stuck = stuck), d.feed(), d.feed());
  d.apps = (...states) => ((d.states = states), tellApps(states));
  d.hold = (is) => ((d.held = is), tellHeld());
  d.wait = (ms) => {
    d.clock += ms;
    for (const timer of [...d.timers].filter((one) => one.at <= d.clock)) {
      d.timers.splice(d.timers.indexOf(timer), 1);
      timer.run();
    }
  };
  /** Drawn and in sight long enough. */
  d.settle = () => (d.flow.drawn(d.flow.view().drawing), d.wait(600));
  /** The person presses, and the compositor says whether it counts. */
  d.press = (which, counts = true, at = d.clock + 1) => {
    d.clock = at;
    d.flow[which]({ at, isRepeat: false });
    const answered = d.lines.filter(({ question }) => question === "answered").at(-1);
    if (answered && which === "forceQuit") {
      d.feed({ judged: { press: answered.press, counts } });
    }
  };
  return d;
}

test("a click that the compositor tells is said up and shown, with its app", () => {
  const d = desk();
  d.click();
  assert.deepEqual(d.lines, [{ question: "stuck", number: "stuck-1", of: 1 }]);
  assert.equal(d.flow.view().app, PHOTOS);
  assert.equal(d.flow.view().isAsked, true);
});

test("a program that is no app is found by its number", () => {
  const d = desk();
  d.apps(PHOTOS, PROGRAM);
  d.click({ number: 2, appId: undefined, program: 7 });
  assert.equal(d.flow.view().app, PROGRAM);
});

test("nothing is said of an app that the desktop does not have as not answering", () => {
  const d = desk();
  d.apps({ ...PHOTOS, condition: "open" });
  d.click();
  assert.deepEqual(d.lines, []);
  d.apps(PHOTOS);
  assert.equal(d.upSaid(), "stuck-1");
});

test("neither button counts at once, and both after half a second", () => {
  const d = desk();
  d.click();
  d.flow.drawn(d.flow.view().drawing);
  d.press("wait");
  d.press("forceQuit");
  assert.equal(d.lines.length, 1);
  d.wait(600);
  d.press("wait");
  assert.deepEqual(d.lines.at(-1), { question: "closed", number: "stuck-1" });
  assert.equal(d.flow.view(), undefined);
  assert.deepEqual(d.ended, []);
});

test("an answered click is not shown again by a state that still names it", () => {
  const d = desk();
  d.click();
  d.settle();
  d.press("wait");
  d.feed();
  d.feed();
  assert.equal(d.flow.view(), undefined);
  assert.deepEqual(d.lines.at(-1), { question: "closed", number: "stuck-1" });
  d.click({ ...CLICK, number: 2 });
  assert.equal(d.flow.view().number, "stuck-2");
});

test("Force Quit ends that app, once the compositor counts the press", () => {
  const d = desk();
  d.apps(PHOTOS, PROGRAM);
  d.click();
  d.settle();
  d.press("forceQuit", false);
  assert.deepEqual(d.ended, []);
  assert.ok(d.flow.view());
  d.settle();
  d.press("forceQuit");
  assert.deepEqual(d.ended, [PHOTOS]);
  assert.deepEqual(d.lines.at(-1), { question: "closed", number: "stuck-1" });
});

test("no word from the compositor is no", () => {
  const d = desk();
  d.click();
  d.settle();
  d.flow.forceQuit({ at: (d.clock += 1), isRepeat: false });
  d.wait(JUDGE_WAIT);
  assert.deepEqual(d.ended, []);
  assert.ok(d.flow.view());
});

test("it goes when the compositor takes the click back, and when the app answers", () => {
  const d = desk();
  d.click();
  d.stuck = undefined;
  d.feed();
  assert.equal(d.flow.view(), undefined);
  d.click({ ...CLICK, number: 2 });
  d.apps({ ...PHOTOS, condition: "open" });
  assert.equal(d.flow.view(), undefined);
  assert.deepEqual(d.lines.at(-1), { question: "down", number: "stuck-2" });
});

test("it waits while another question stands", () => {
  const d = desk();
  d.hold(true);
  d.click();
  assert.equal(d.flow.view(), undefined);
  assert.deepEqual(d.lines, []);
  d.hold(false);
  d.feed();
  assert.ok(d.flow.view());
  d.hold(true);
  assert.equal(d.flow.view(), undefined);
  assert.deepEqual(d.lines.at(-1), { question: "down", number: "stuck-1" });
});

test("Force Quit ends the copy that the compositor told, and with none the app", () => {
  for (const start of ["a".repeat(32), undefined]) {
    const d = desk();
    d.click({ ...CLICK, start });
    d.settle();
    d.press("forceQuit");
    assert.deepEqual(d.starts, [start]);
    assert.deepEqual(d.ended, [PHOTOS]);
  }
});

test("the press is asked about by a number of the count that all the questions share", () => {
  const d = desk();
  d.click();
  d.settle();
  d.press("forceQuit");
  assert.equal(d.lines.findLast((line) => line.question === "answered").press, nextPress() - 1);
});

test("a press that is not taken, and one that does not count, each write a line with the reason", () => {
  const d = desk();
  d.click();
  d.press("forceQuit");
  assert.deepEqual(d.logged, ["[stuck] a press was not taken: the card is not drawn yet"]);
  d.settle();
  d.press("forceQuit", false);
  assert.equal(d.logged.at(-1), "[stuck] a press did not count: the compositor says that it does not count");
});
