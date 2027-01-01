// The rules of the question whether a web page's link may open an app (webLinkFlow.ts), with a made-up
// portal, compositor and clock.
//
//     node --test ../desktop/apps/shell-questions/test/webLinkFlow.test.mjs
import assert from "node:assert/strict";
import test from "node:test";
import { IN_SIGHT, JUDGE_WAIT, TELL_AGAIN, TOKEN_WAIT, webLinkFlow } from "../src/webLinkFlow.ts";
import { nextPress } from "../src/pressNumber.ts";

const app = (id, canOpen = true) => ({ id, name: id, source: "flathub", canOpen });
const ONE = { number: "weblink-a-1", browser: "org.example.Browser", scheme: "example", token: "press-token", apps: [app("org.example.Chat"), app("org.example.Other", false)] };
const TWO = { ...ONE, number: "weblink-a-2", token: "second-press", apps: [app("org.example.Second")] };
const settled = () => new Promise((resolve) => setImmediate(resolve));

function desktop({ isLocked = false, isHeld = false, result = { kind: "done" }, isScreenHeld = false, closes = [], token } = {}) {
  const d = { calls: [], said: [], screens: [], replies: [], waits: [], clock: 1000, isHeld, tokens: 0, logged: [] };
  let tell;
  let feed;
  let lock;
  let held;
  const call = (entry) => (d.calls.push(entry), Promise.resolve(result));
  d.flow = webLinkFlow({
    service: {
      watch: (listener) => ((tell = listener), () => {}),
      answer: (number, id, token) => call(["answer", number, id, token]),
      close: (number) => (d.calls.push(["close", number]), Promise.resolve(closes.shift() ?? result)),
      // Held: each call waits for `d.reply`.
      screen: (locked, check) => (d.screens.push([locked, check]), isScreenHeld ? new Promise((resolve) => d.replies.push(resolve)) : Promise.resolve({ kind: "done" })),
    },
    watchFeed: (listener) => ((feed = listener), { now: { mayShow: true, hidden: 0 } }),
    say: (line) => (d.said.push(line), true),
    isHeld: () => d.isHeld,
    watchHeld: (listener) => (held = listener),
    // (`null` here: not known.)
    watchLocked: (listener) => ((lock = listener), { now: isLocked ?? undefined }),
    token: () => (d.tokens++, token ? token() : Promise.resolve("answer-token")),
    after: (ms, then) => (d.waits.push({ ms, then }), () => {}),
    now: () => d.clock,
    log: (text) => d.logged.push(text),
  });
  d.reply = async (kind = "done") => (d.replies.shift()({ kind }), await settled());
  /** What waited this long is over. */
  d.after = async (ms) => (d.waits.splice(d.waits.findLastIndex((wait) => wait.ms === ms), 1)[0].then(), await settled());
  d.tell = async (question, check) => (tell(question === null ? undefined : { question, check }), await settled());
  d.feed = async (told) => (feed({ mayShow: true, hidden: 0, ...told }), await settled());
  d.lock = async (is) => (lock(is), await settled());
  d.unfeed = async () => (feed(undefined), await settled());
  d.hold = async (is) => ((d.isHeld = is), held(), await settled());
  d.up = () => d.said.filter((line) => line.question === "up");
  d.shows = () => d.feed({ up: d.up().at(-1).number });
  /** The dialog is painted and has been in sight for its half second. */
  d.arm = () => {
    d.flow.drawn(d.flow.view().drawing);
    d.waits.findLast((wait) => wait.ms === IN_SIGHT).then();
    d.clock += IN_SIGHT;
  };
  d.press = () => ({ at: d.clock, isRepeat: false });
  d.number = () => d.said.findLast((line) => line.question === "answered")?.press;
  d.judge = (counts = true) => d.feed({ up: d.up().at(-1).number, judged: { press: d.number(), counts } });
  return d;
}

async function asked(options) {
  const d = desktop(options);
  await d.tell(ONE);
  await d.shows();
  d.arm();
  return d;
}

test("it is said up with the browser and the browser's press, and seen once the compositor has it", async () => {
  const d = desktop();
  await d.tell(ONE);
  assert.deepEqual(d.up(), [{ question: "up", number: ONE.number, app: ONE.browser, token: ONE.token }]);
  assert.equal(d.flow.view(), undefined);
  await d.feed({ up: ONE.number, isAsked: true });
  assert.equal(d.flow.view().asked, ONE);
  assert.equal(d.flow.view().isAsked, true);
});

test("a yes is a counted press, and carries that press's token and the app's id", async () => {
  const d = await asked();
  d.flow.open(0, d.press());
  await settled();
  assert.deepEqual(d.calls, [], "nothing before the compositor's word");
  assert.equal(d.tokens, 0, "and no token is asked for a press that does not count");
  await d.judge();
  assert.deepEqual(d.calls, [["answer", ONE.number, "org.example.Chat", "answer-token"]]);
  assert.equal(d.flow.view(), undefined);
  assert.deepEqual(d.said.at(-1), { question: "down", number: ONE.number });
});

test("a no is a counted press too", async () => {
  const d = await asked();
  d.flow.cancel(d.press());
  await d.judge();
  assert.deepEqual(d.calls, [["close", ONE.number]]);
  assert.equal(d.tokens, 0);
});

test("no answer from a press that began before the dialog had been in sight, a held key or none", async () => {
  const d = desktop();
  await d.tell(ONE);
  const before = { at: d.clock, isRepeat: false };
  await d.shows();
  for (const input of [before, undefined]) {
    d.flow.open(0, input);
    d.flow.cancel(input);
  }
  d.flow.drawn(d.flow.view().drawing);
  // Painted, and not yet half a second in sight.
  d.flow.open(0, d.press());
  d.clock += IN_SIGHT;
  d.waits.findLast((wait) => wait.ms === IN_SIGHT).then();
  d.flow.open(0, before);
  d.flow.open(0, { at: d.clock, isRepeat: true });
  d.flow.open(0, undefined);
  assert.equal(d.number(), undefined);
  d.flow.open(0, d.press());
  assert.notEqual(d.number(), undefined);
});

test("a press that the compositor does not count, or says nothing of, answers nothing", async () => {
  const d = await asked();
  d.flow.open(0, d.press());
  await d.judge(false);
  assert.deepEqual(d.calls, []);
  d.arm();
  d.flow.open(0, d.press());
  d.waits.findLast((wait) => wait.ms === JUDGE_WAIT).then();
  await d.judge();
  assert.deepEqual(d.calls, []);
});

test("an app that cannot open, and one that is not there, cannot be answered", async () => {
  const d = await asked();
  d.flow.open(1, d.press());
  d.flow.open(2, d.press());
  d.flow.open(-1, d.press());
  assert.equal(d.number(), undefined);
});

test("a lock closes it, and it does not come back with the unlock", async () => {
  const d = await asked();
  await d.lock(true);
  assert.deepEqual(d.calls, [["close", ONE.number]]);
  assert.equal(d.flow.view(), undefined);
  assert.equal(d.flow.stands(), false);
  await d.lock(false);
  await d.tell(ONE);
  assert.equal(d.flow.stands(), false);
  assert.equal(d.up().length, 1);
});

test("a press under way when the screen locks answers nothing", async () => {
  const d = await asked();
  d.flow.open(0, d.press());
  await d.lock(true);
  await d.judge();
  assert.deepEqual(d.calls, [["close", ONE.number]]);
});

test("one that arrives behind the lock is closed and never drawn", async () => {
  const d = desktop({ isLocked: true });
  await d.tell(ONE);
  assert.deepEqual(d.calls, [["close", ONE.number]]);
  assert.deepEqual(d.up(), []);
});

test("a request that ended takes its dialog away, and the press under way with it; the next is another", async () => {
  const d = await asked();
  d.flow.open(0, d.press());
  const press = d.number();
  await d.tell(TWO);
  await d.feed({ up: TWO.number, judged: { press, counts: true } });
  assert.deepEqual(d.calls, [], "the answer is not for the next one");
  assert.equal(d.flow.view().asked, TWO);
  // Which starts its own half second.
  d.flow.open(0, d.press());
  assert.equal(d.number(), press);
  await d.tell(undefined);
  assert.equal(d.flow.view(), undefined);
  assert.equal(d.flow.stands(), false);
});

test("a request that ends before the dialog is on the screen is never drawn", async () => {
  const d = desktop();
  await d.tell(ONE);
  await d.tell(undefined);
  await d.shows();
  assert.equal(d.flow.view(), undefined);
  assert.deepEqual(d.said.at(-1), { question: "down", number: ONE.number });
});

test("it waits while another question stands, and gives way to one that comes", async () => {
  const d = desktop({ isHeld: true });
  await d.tell(ONE);
  assert.deepEqual(d.up(), []);
  await d.hold(false);
  await d.shows();
  assert.equal(d.flow.view().asked, ONE);
  await d.hold(true);
  assert.equal(d.flow.view(), undefined);
  assert.deepEqual(d.said.at(-1), { question: "down", number: ONE.number });
});

test("the portal is told how the screen is, at each change and at each asking", async () => {
  const d = desktop();
  await d.tell(null);
  await d.tell(undefined);
  assert.deepEqual(d.screens.at(-1), [false, undefined]);
  await d.tell(undefined, 7);
  assert.deepEqual(d.screens.at(-1), [false, 7]);
  await d.lock(true);
  assert.deepEqual(d.screens.at(-1), [true, undefined]);
  await d.tell(undefined, 8);
  assert.deepEqual(d.screens.at(-1), [true, 8]);
});

test("an answer that did not go through leaves the dialog, to be pressed again", async () => {
  const d = await asked({ result: { kind: "notDone", reason: "gone away" } });
  d.flow.open(0, d.press());
  await d.judge();
  assert.equal(d.flow.view().asked, ONE);
});

const notDone = { kind: "notDone", reason: "busy" };

test("the screen is told one call at a time, in order, and a lock that was not taken is told again, first", async () => {
  const d = desktop({ isScreenHeld: true });
  await d.tell(undefined);
  await d.lock(true);
  await d.lock(false);
  assert.deepEqual(d.screens, [[false, undefined]], "nothing while one is under way");
  await d.reply();
  assert.deepEqual(d.screens.slice(1), [[true, undefined]], "the lock, though the screen is open again");
  await d.reply("notDone");
  assert.equal(d.screens.length, 2);
  await d.after(TELL_AGAIN);
  assert.deepEqual(d.screens.slice(2), [[true, undefined]], "again");
  await d.reply();
  assert.deepEqual(d.screens.slice(3), [[false, undefined]]);
  await d.reply();
  assert.equal(d.screens.length, 4);
});

test("an asking is not answered by a lock that is over, and one that the portal did not take is answered again", async () => {
  const d = desktop({ isScreenHeld: true });
  await d.tell(undefined);
  await d.lock(true);
  await d.lock(false);
  await d.tell(undefined, 7);
  await d.reply();
  assert.deepEqual(d.screens.at(-1), [true, undefined]);
  await d.reply();
  assert.deepEqual(d.screens.at(-1), [false, 7]);
  await d.reply("notDone");
  await d.after(TELL_AGAIN);
  assert.deepEqual(d.screens.slice(-2), [[false, 7], [false, 7]]);
});

test("a no is said again until the portal has taken it", async () => {
  const d = await asked({ closes: [notDone, notDone] });
  d.flow.cancel(d.press());
  await d.judge();
  await d.after(TELL_AGAIN);
  await d.after(TELL_AGAIN);
  assert.deepEqual(d.calls, [["close", ONE.number], ["close", ONE.number], ["close", ONE.number]]);
  assert.equal(d.waits.filter((wait) => wait.ms === TELL_AGAIN).length, 0, "and no more once it has");
});

test("a closing for a lock is said again too, also of one that arrived behind it", async () => {
  for (const isBehind of [false, true]) {
    const d = isBehind ? desktop({ isLocked: true, closes: [notDone] }) : await asked({ closes: [notDone] });
    await (isBehind ? d.tell(ONE) : d.lock(true));
    await d.after(TELL_AGAIN);
    assert.deepEqual(d.calls, [["close", ONE.number], ["close", ONE.number]]);
  }
});

test("a closing is not said again to a portal that cannot be reached", async () => {
  const d = await asked({ closes: [notDone] });
  d.flow.cancel(d.press());
  await d.judge();
  await d.tell(null);
  await d.after(TELL_AGAIN);
  assert.deepEqual(d.calls, [["close", ONE.number]]);
});

test("a question is raised only once the screen is known to be open", async () => {
  const d = desktop({ isLocked: null });
  await d.tell(ONE);
  assert.deepEqual(d.up(), []);
  assert.equal(d.flow.stands(), false);
  await d.lock(false);
  assert.equal(d.up().length, 1);
});

test("the yes waits only so long for its token, and then goes without one", async () => {
  const d = await asked({ token: () => new Promise(() => {}) });
  d.flow.open(0, d.press());
  await d.judge();
  assert.deepEqual(d.calls, []);
  await d.after(TOKEN_WAIT);
  assert.deepEqual(d.calls, [["answer", ONE.number, "org.example.Chat", undefined]]);
  assert.equal(d.flow.view(), undefined);
});

test("without the compositor's feed the screen is told as locked, and as it is once the feed is back", async () => {
  const d = desktop();
  await d.tell(undefined);
  await d.unfeed();
  assert.deepEqual(d.screens.at(-1), [true, undefined]);
  await d.tell(undefined, 4);
  assert.deepEqual(d.screens.at(-1), [true, 4]);
  await d.feed({});
  assert.deepEqual(d.screens.at(-1), [false, undefined]);
});

test("the feed going drops an answer under way", async () => {
  let give;
  const d = await asked({ token: () => new Promise((resolve) => (give = resolve)) });
  d.flow.open(0, d.press());
  await d.judge();
  await d.unfeed();
  give("answer-token");
  await settled();
  assert.deepEqual(d.calls, []);
});

test("a lock between the counted press and the token answers nothing", async () => {
  let give;
  const d = await asked({ token: () => new Promise((resolve) => (give = resolve)) });
  d.flow.open(0, d.press());
  await d.judge();
  await d.lock(true);
  give("answer-token");
  await settled();
  assert.deepEqual(d.calls, [["close", ONE.number]]);
});

test("the press is asked about by a number of the count that all the questions share", async () => {
  const d = await asked();
  d.flow.cancel(d.press());
  assert.equal(d.number(), nextPress() - 1);
});

test("a press that is not taken, and one that does not count, each write a line with the reason", async () => {
  const d = desktop();
  await d.tell(ONE);
  await d.shows();
  d.flow.cancel(d.press());
  assert.deepEqual(d.logged, ["[links] a press was not taken: the card is not drawn yet"]);
  d.arm();
  d.flow.cancel(d.press());
  await d.judge(false);
  assert.equal(d.logged.at(-1), "[links] a press did not count: the compositor says that it does not count");
});
