// The rules of the dialog that links an app to a development environment (linkFlow.ts) where the card
// changes under a press that the compositor has not judged yet, with a made-up service, compositor and
// clock.
//
//     node --test ../desktop/apps/shell-questions/test/linkFlow.test.mjs
import assert from "node:assert/strict";
import test from "node:test";
import { IN_SIGHT, JUDGE_WAIT, linkFlow } from "../src/linkFlow.ts";
import { nextPress } from "../src/pressNumber.ts";

const EDITOR = "org.example.Editor";
const WORK = { id: "0123456789ab", name: "work" };
const HOME = { id: "ba9876543210", name: "home-server" };
const settled = () => new Promise((resolve) => setImmediate(resolve));

/** A dialog in sight, and what it asked of its surroundings. */
async function asking(environments) {
  const d = { calls: [], quits: [], said: [], logged: [], clock: 1000 };
  let tell;
  let feed;
  const done = (call) => (d.calls.push(call), Promise.resolve({ kind: "done" }));
  d.flow = linkFlow({
    service: {
      watchRequests: (listener) => ((tell = listener), () => {}),
      link: (app, environment) => done(["link", app, environment]),
      refuse: (app) => done(["refuse", app]),
      dismiss: (app) => done(["dismiss", app]),
    },
    watchFeed: (listener) => ((feed = listener), { now: { mayShow: true, hidden: 0 } }),
    watchKey: () => {},
    say: (line) => (d.said.push(line), true),
    isHeld: () => false,
    watchHeld: () => {},
    watchLinked: (listener) => (d.linkedElsewhere = listener),
    watchWindows: (listener) => listener(new Map([[EDITOR, 1]])),
    quit: (app) => d.quits.push(app),
    watchQuit: () => {},
    start: () => {},
    after: (ms, then) => ((ms === IN_SIGHT ? (d.arm = then) : ms === JUDGE_WAIT && (d.giveUp = then)), () => {}),
    now: () => d.clock,
    log: (text) => d.logged.push(text),
  });
  d.tell = async (told) => (tell({ apps: [EDITOR], environments: told }), await settled());
  /** The card is drawn and in sight long enough, and `button` pressed. The compositor has not said
   *  yet: what comes back is the number of the press. */
  d.press = async (button) => {
    d.flow.drawn(d.flow.view().drawing);
    d.arm();
    d.clock += IN_SIGHT;
    d.flow[button]({ at: d.clock, isRepeat: false });
    await settled();
    return d.said.findLast((line) => line.question === "answered")?.press;
  };
  /** The compositor says that the press counts. */
  d.counts = async (press, counts = true) => (feed({ mayShow: true, hidden: 0, up: d.number, judged: { press, counts } }), await settled());
  d.shows = async () => ((d.number = d.said.findLast((line) => line.question === "up").number), feed({ mayShow: true, hidden: 0, up: d.number }), await settled());
  await d.tell(environments);
  await d.shows();
  return d;
}

test("a press that is judged links the environment that was on the card", async () => {
  const d = await asking([WORK, HOME]);
  await d.counts(await d.press("link"));
  assert.deepEqual(d.calls, [["link", EDITOR, WORK.id]]);
});

test("the chosen environment goes before the compositor's word: nothing is linked, and what is left is shown", async () => {
  const d = await asking([WORK, HOME]);
  const press = await d.press("link");
  await d.tell([HOME]);
  await d.counts(press);
  assert.deepEqual(d.calls, []);
  assert.equal(d.flow.view().stage, "asking");
  assert.deepEqual(d.flow.view().chosen, HOME);
  // The card takes the next press as any other.
  await d.counts(await d.press("link"));
  assert.deepEqual(d.calls, [["link", EDITOR, HOME.id]]);
});

test("a rename before the compositor's word drops the press too", async () => {
  const d = await asking([WORK]);
  const press = await d.press("link");
  await d.tell([{ ...WORK, name: "office" }]);
  await d.counts(press);
  assert.deepEqual(d.calls, []);
  assert.equal(d.flow.view().chosen.name, "office");
});

test("on the linked card, a rename before the compositor's word drops the press", async () => {
  const d = await asking([WORK]);
  await d.counts(await d.press("link"));
  const press = await d.press("startAgain");
  await d.tell([{ ...WORK, name: "office" }]);
  await d.counts(press);
  assert.deepEqual(d.quits, []);
  assert.equal(d.flow.view().stage, "linked");
});

test("a press that is not taken, and one that does not count, each write a line with the reason and no name", async () => {
  const d = await asking([WORK]);
  d.flow.link({ at: d.clock, isRepeat: false });
  assert.deepEqual(d.logged, ["[links] a press was not taken: the card is not drawn yet"]);
  // The compositor says no.
  const first = await d.press("link");
  await d.counts(first, false);
  assert.equal(d.logged.at(-1), "[links] a press did not count: the compositor says that it does not count");
  // It says nothing.
  await d.press("link");
  d.giveUp();
  assert.equal(d.logged.at(-1), "[links] a press did not count: no word of the compositor on it in time");
  assert.equal(d.logged.length, 3);
  assert.deepEqual(d.calls, []);
});

test("the press is asked about by a number of the count that all the questions share", async () => {
  const d = await asking([WORK]);
  const press = await d.press("link");
  assert.equal(press, nextPress() - 1);
});

test("an app that the system's question linked is not asked about again", async () => {
  const d = await asking([WORK]);
  d.linkedElsewhere(EDITOR);
  assert.equal(d.flow.view(), undefined);
  await d.tell([WORK]);
  assert.equal(d.flow.isTaken(), false);
});
