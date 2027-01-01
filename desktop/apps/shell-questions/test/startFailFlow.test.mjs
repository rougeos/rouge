// The rules of the dialog of an app that did not open (startFailFlow.ts).
import { test } from "node:test";
import assert from "node:assert/strict";
import { startFailFlow, JUDGE_WAIT } from "../src/startFailFlow.ts";
import { nextPress } from "../src/pressNumber.ts";

const PHOTOS = { appId: "org.example.Photos", start: "a" };
const NOTES = { appId: "org.example.Notes", start: "b" };

/** The flow over a compositor and a list of this test's. */
function desk() {
  const d = { lines: [], started: [], dismissed: [], held: false, clock: 1000, timers: [], hidden: 0, logged: [] };
  let tellFeed, tellFailed, tellHeld;
  const flow = startFailFlow({
    watchFailed: (listener) => (tellFailed = listener),
    watchFeed: (listener) => {
      tellFeed = listener;
      return { now: { mayShow: true, hidden: 0, up: undefined, isAsked: false } };
    },
    say: (line) => (d.lines.push(line), true),
    isHeld: () => d.held,
    watchHeld: (listener) => (tellHeld = listener),
    dismiss: (app) => d.dismissed.push(app),
    start: (app) => d.started.push(app),
    after: (ms, run) => {
      const timer = { at: d.clock + ms, run };
      d.timers.push(timer);
      return () => d.timers.splice(d.timers.indexOf(timer), 1).length;
    },
    now: () => d.clock,
    log: (text) => d.logged.push(text),
  });
  d.flow = flow;
  d.failed = (...list) => tellFailed(list);
  d.feed = (more) => tellFeed({ mayShow: true, hidden: d.hidden, up: d.upSaid(), isAsked: false, ...more });
  d.upSaid = () => d.lines.filter((line) => line.question === "up" || line.question === "down").at(-1)?.number;
  d.hold = (is) => ((d.held = is), tellHeld());
  d.wait = (ms) => {
    d.clock += ms;
    for (const timer of [...d.timers].filter((one) => one.at <= d.clock)) {
      d.timers.splice(d.timers.indexOf(timer), 1);
      timer.run();
    }
  };
  /** Said up by the compositor, drawn and in sight long enough. */
  d.settle = () => {
    d.feed();
    d.flow.drawn(d.flow.view().drawing);
    d.wait(600);
  };
  /** The person presses, and the compositor says whether it counts. */
  d.press = (which, counts = true, at = d.clock + 1) => {
    d.clock = at;
    d.flow[which]({ at, isRepeat: false });
    const answered = d.lines.filter((line) => line.question === "answered").at(-1);
    if (answered) {
      d.feed({ judged: { press: answered.press, counts } });
    }
  };
  return d;
}

test("it is said up with the app's id and no token, and one half a second on is the answer", () => {
  const d = desk();
  d.failed(PHOTOS);
  assert.deepEqual(d.lines, [{ question: "up", number: "failed-1", app: PHOTOS.appId, token: undefined }]);
  d.feed();
  d.flow.drawn(d.flow.view().drawing);
  d.wait(100);
  d.press("tryAgain");
  assert.deepEqual(d.started, []);
  d.wait(600);
  d.press("tryAgain");
  assert.deepEqual([d.started, d.dismissed, d.flow.view()], [[PHOTOS.appId], [PHOTOS.appId], undefined]);
});

test("a press that the compositor does not count, or says nothing of, does nothing", () => {
  const d = desk();
  d.failed(PHOTOS);
  d.settle();
  d.press("tryAgain", false);
  d.flow.drawn(d.flow.view().drawing);
  d.wait(600);
  d.flow.close({ at: ++d.clock, isRepeat: false });
  d.wait(JUDGE_WAIT + 1);
  assert.deepEqual([d.started, d.dismissed, d.flow.view()?.app], [[], [], PHOTOS.appId]);
});

test("OK closes and starts nothing", () => {
  const d = desk();
  d.failed(PHOTOS);
  d.settle();
  d.press("close");
  assert.deepEqual([d.started, d.dismissed, d.flow.view()], [[], [PHOTOS.appId], undefined]);
});

test("two apps one after the other, and one that failed again takes its own place", () => {
  const d = desk();
  d.failed(PHOTOS, NOTES);
  d.settle();
  assert.equal(d.flow.view().app, PHOTOS.appId);
  const first = d.flow.view().number;
  d.failed({ ...PHOTOS, start: "c" }, NOTES);
  d.feed();
  assert.equal(d.flow.view().app, PHOTOS.appId);
  assert.notEqual(d.flow.view().number, first);
  // Its half second again.
  d.flow.drawn(d.flow.view().drawing);
  d.press("close");
  assert.deepEqual(d.dismissed, []);
  d.wait(600);
  d.press("close");
  d.settle();
  assert.equal(d.flow.view().app, NOTES.appId);
  // A list that still has the one that was answered does not bring it back.
  d.failed({ ...PHOTOS, start: "c" }, NOTES);
  assert.equal(d.flow.view().app, NOTES.appId);
});

test("it goes when its app is listed no more", () => {
  const d = desk();
  d.failed(PHOTOS);
  d.settle();
  d.failed();
  assert.deepEqual([d.flow.view(), d.lines.at(-1)], [undefined, { question: "down", number: "failed-1" }]);
});

test("it waits for another question, and comes once that is over", () => {
  const d = desk();
  d.held = true;
  d.failed(PHOTOS);
  assert.deepEqual([d.lines, d.flow.view()], [[], undefined]);
  d.hold(false);
  d.settle();
  assert.equal(d.flow.view().app, PHOTOS.appId);
  d.hold(true);
  assert.equal(d.flow.view(), undefined);
  d.hold(false);
  d.feed();
  assert.equal(d.flow.view().app, PHOTOS.appId);
});

test("it is not seen behind the lock, and has its half second again after", () => {
  const d = desk();
  d.failed(PHOTOS);
  d.settle();
  d.hidden = 1;
  d.feed({ mayShow: false });
  assert.equal(d.flow.view(), undefined);
  d.feed();
  d.press("close");
  assert.deepEqual(d.dismissed, []);
});

test("a button or a key that was down before the half second was over does nothing, whenever it comes up", () => {
  const d = desk();
  d.failed(PHOTOS);
  d.settle();
  d.flow.close({ at: d.clock - 400, isRepeat: false });
  d.flow.close({ at: d.clock + 1, isRepeat: true });
  assert.deepEqual(d.lines.filter((line) => line.question === "answered"), []);
});

test("the press is asked about by a number of the count that all the questions share", () => {
  const d = desk();
  d.failed(PHOTOS);
  d.settle();
  d.press("close");
  assert.equal(d.lines.findLast((line) => line.question === "answered").press, nextPress() - 1);
});

test("a press that is not taken, and one that does not count, each write a line with the reason", () => {
  const d = desk();
  d.failed(PHOTOS);
  d.feed();
  d.press("close");
  assert.deepEqual(d.logged, ["[start-failed] a press was not taken: the card is not drawn yet"]);
  d.settle();
  d.press("close", false);
  assert.equal(d.logged.at(-1), "[start-failed] a press did not count: the compositor says that it does not count");
});
