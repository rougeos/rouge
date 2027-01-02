// The system's question about an app that needs the computer's commands and is not linked to a dev
// environment (D585; questionFlow.ts), with a made-up service, environments, compositor and clock.
//
//     node --test ../desktop/apps/shell-questions/test/needsLinkFlow.test.mjs
import assert from "node:assert/strict";
import test from "node:test";
import { IN_SIGHT, JUDGE_WAIT, REPLY_WAIT, questionFlow } from "../src/questionFlow.ts";

const APP = "org.example.Editor";
const settled = () => new Promise((resolve) => setImmediate(resolve));
const environment = (id, setup = "ready") => ({ id, name: `env-${id}`, setup: { kind: setup } });
const question = (kind = "link", number = "1") => ({
  number, kind, id: APP, name: "Editor", nameFrom: "source", source: "Flathub", maker: "confirmed", risks: [], isRunning: false, token: "token", permissions: [],
});

/** The program's surroundings. `calls` holds what was asked of the two services, in order. */
function desktop() {
  const d = { calls: [], said: [], opened: [], linkedHere: [], watches: 0, clock: 1000, judges: true, feed: { mayShow: true, hidden: 0, up: undefined, isAsked: true } };
  const timers = new Set();
  const ends = [];
  const links = [];
  let watched;
  let heard;
  let environments;
  const call = (waiting, ...what) => {
    d.calls.push(what);
    return new Promise((resolve) => waiting.push(resolve));
  };
  d.flow = questionFlow({
    service: {
      watch: (on) => ((watched = on), () => {}),
      shown: (number) => call(ends, "shown", number),
      answer: (number, answers) => call(ends, "answer", number, answers.length),
      close: (number) => call(ends, "close", number),
    },
    watchFeed: (on) => ((heard = on), { now: d.feed }),
    watchKey: () => {},
    say: (line) => {
      d.said.push(`${line.question} ${line.number}${line.saved ? " saved" : ""}`);
      if (line.question === "up") d.hears({ up: line.number });
      else if (line.question === "answered") {
        d.press = line.press;
        // `undefined`: it says nothing yet.
        if (d.judges !== undefined) d.hears({ judged: { press: line.press, counts: d.judges } });
      } else if (d.feed.up === line.number) d.hears({ up: undefined });
      return true;
    },
    after: (ms, then) => {
      const timer = { ms, then };
      timers.add(timer);
      return () => timers.delete(timer);
    },
    now: () => d.clock,
    log: () => {},
    watchEnvironments: (listener) => {
      d.watches += 1;
      environments = listener;
      return () => (d.watches -= 1);
    },
    link: (app, id) => call(links, "link", app, id),
    linked: (app) => d.linkedHere.push(app),
    openSettings: (page, press) => d.opened.push([page, press]),
  });
  const pressed = () => ({ at: d.clock, isRepeat: false });
  d.asks = (next) => watched(next);
  d.hears = (part) => {
    d.feed = { ...d.feed, ...part };
    heard(d.feed);
  };
  d.has = (...list) => environments(list);
  d.end = async (kind = "done") => {
    ends.shift()({ kind });
    await settled();
  };
  d.linkEnds = async (end = { kind: "done" }) => {
    links.shift()(end);
    await settled();
  };
  d.later = (ms) => {
    d.clock += ms;
    [...timers].filter((timer) => timer.ms === ms).forEach((timer) => {
      timers.delete(timer);
      timer.then();
    });
  };
  /** The card as it is now, drawn and in sight long enough. */
  d.arm = async () => {
    d.flow.drawn(d.flow.view().drawing);
    if (ends.length) await d.end();
    d.later(IN_SIGHT);
  };
  d.answer = (input = pressed()) => d.flow.answer(input);
  d.close = () => d.flow.close(pressed());
  d.choose = (id) => d.flow.choose(id, pressed());
  d.showSettings = (press) => d.flow.showSettings(pressed(), press);
  return d;
}

/** A question of `kind` with these environments, ready to be pressed. */
async function ready(kind, ...list) {
  const d = desktop();
  d.asks(question(kind));
  if (kind === "link") d.has(...list);
  await d.arm();
  d.calls.length = 0;
  return d;
}

test("link: not seen until the environments are known, then the link first and the answer after it says done", async () => {
  const d = desktop();
  d.asks(question());
  assert.equal(d.flow.view(), undefined);
  assert.equal(d.flow.isTaken(), true);
  d.has(environment("a"));
  assert.equal(d.flow.view().link.stage, "needed");
  assert.equal(d.flow.view().isDefault, false);
  assert.equal(d.flow.view().isAsked, true);
  await d.arm();
  assert.deepEqual(d.calls, [["shown", "1"]]);
  d.answer();
  assert.deepEqual(d.calls.at(-1), ["link", APP, "a"]);
  assert.equal(d.calls.length, 2);
  await d.linkEnds();
  assert.deepEqual(d.calls.at(-1), ["answer", "1", 0]);
  assert.deepEqual(d.linkedHere, [APP]);
  await d.end();
  assert.deepEqual(d.said.slice(-1), ["down 1 saved"]);
  assert.equal(d.watches, 0);
});

test("link: a press that is early, held or not counted by the compositor links nothing", async () => {
  const d = desktop();
  d.asks(question());
  d.has(environment("a"));
  d.flow.drawn(d.flow.view().drawing);
  await d.end();
  d.answer();
  d.later(IN_SIGHT);
  d.answer({ at: d.clock, isRepeat: true });
  d.answer({ at: d.clock - IN_SIGHT - 1, isRepeat: false });
  d.judges = false;
  d.answer();
  await d.arm();
  d.judges = undefined;
  d.answer();
  d.later(JUDGE_WAIT);
  assert.deepEqual(d.calls, [["shown", "1"]]);
});

test("link: the one chosen is linked, and only one that is ready is offered", async () => {
  const d = await ready("link", environment("a"), environment("b", "waiting"), environment("c"));
  assert.deepEqual(d.flow.view().link.environments.map(({ id }) => id), ["a", "c"]);
  d.choose("b");
  assert.equal(d.flow.view().link.chosen.id, "a");
  d.choose("c");
  d.answer();
  assert.deepEqual(d.calls, [["link", APP, "c"]]);
});

test("link: a link that fails leaves the question up, says why, and answers nothing", async () => {
  for (const [end, failure] of [
    [{ kind: "refused", reason: "failed" }, "notSaved"],
    [{ kind: "refused", reason: "notInDevMode" }, "notLinked"],
    [{ kind: "notKnown" }, "notKnown"],
  ]) {
    const d = await ready("link", environment("a"));
    d.answer();
    await d.linkEnds(end);
    assert.equal(d.flow.view().link.failure, failure);
    assert.deepEqual(d.calls, [["link", APP, "a"]]);
    assert.deepEqual(d.linkedHere, []);
    // The half second starts again, and the next press tries again.
    d.answer();
    assert.equal(d.calls.length, 1);
    await d.arm();
    d.answer();
    assert.equal(d.calls.length, 2);
    assert.equal(d.flow.view().link.failure, undefined);
  }
});

test("link: an environment that the link finds gone is not offered again", async () => {
  const d = await ready("link", environment("a"), environment("b"));
  d.answer();
  await d.linkEnds({ kind: "refused", reason: "noEnvironment" });
  assert.deepEqual([d.flow.view().link.chosen.id, d.flow.view().link.failure], ["b", "noEnvironment"]);
});

test("link: environments that change drop a press that is not judged yet", async () => {
  const d = await ready("link", environment("a"), environment("b"));
  d.judges = undefined;
  d.answer();
  d.has(environment("b"));
  d.hears({ judged: { press: d.press, counts: true } });
  assert.deepEqual(d.calls, []);
  assert.equal(d.flow.view().link.chosen.id, "b");
  // The card is armed anew.
  d.judges = true;
  d.answer();
  assert.deepEqual(d.calls, []);
  await d.arm();
  d.answer();
  assert.deepEqual(d.calls, [["link", APP, "b"]]);
});

test("link: the mode changes meanwhile: the new number is asked, and a link that comes late answers nothing of it", async () => {
  const d = await ready("link", environment("a"));
  d.answer();
  d.asks(question("no_dev_mode", "2"));
  assert.equal(d.watches, 0);
  await d.linkEnds({ kind: "refused", reason: "notInDevMode" });
  assert.deepEqual(d.calls, [["link", APP, "a"]]);
  assert.equal(d.flow.view().question.number, "2");
  assert.equal(d.flow.view().link, undefined);
  assert.equal(d.said.includes("down 1 saved"), false);
});

test("link: the question ends by itself once the link is there: the answer is Gone, and the start goes on", async () => {
  const d = await ready("link", environment("a"));
  d.answer();
  d.asks(question("first", "2"));
  await d.linkEnds();
  assert.deepEqual(d.calls.at(-1), ["answer", "1", 0]);
  await d.end("gone");
  assert.deepEqual(d.said.slice(-2), ["down 1 saved", "up 2"]);
});

test("link: linked elsewhere meanwhile: the question goes, and a press that waited is dropped", async () => {
  const d = await ready("link", environment("a"));
  d.judges = undefined;
  d.answer();
  d.asks(undefined);
  d.hears({ judged: { press: d.press, counts: true } });
  d.later(REPLY_WAIT);
  assert.deepEqual(d.calls, []);
  assert.deepEqual(d.said.slice(-1), ["down 1"]);
  assert.equal(d.watches, 0);
});

test("link: Don't Open and Escape close it, and nothing is linked", async () => {
  const d = await ready("link", environment("a"));
  d.close();
  assert.deepEqual(d.calls, [["close", "1"]]);
  await d.end();
  assert.deepEqual(d.said.slice(-1), ["down 1"]);
});

test("link with none ready: says which, cannot be answered, and Settings closes it", async () => {
  for (const [list, stage] of [
    [[], "noEnvironment"],
    [[environment("a", "fetching"), environment("b", "failed")], "preparing"],
    [[environment("a", "waiting")], "unready"],
  ]) {
    const d = await ready("link", ...list);
    assert.equal(d.flow.view().link.stage, stage);
    d.answer();
    assert.deepEqual(d.calls, []);
    d.showSettings("the press");
    assert.deepEqual(d.opened, [["environments", "the press"]]);
    assert.deepEqual(d.calls, [["close", "1"]]);
  }
});

test("link with one ready does not lead to Settings, and a press that does not count opens nothing", async () => {
  const d = await ready("link", environment("a"));
  d.showSettings("the press");
  assert.deepEqual([d.opened, d.calls], [[], []]);
  const none = await ready("link");
  none.judges = false;
  none.showSettings("the press");
  assert.deepEqual([none.opened, none.calls], [[], []]);
});

test("link with none ready: one that becomes ready is offered, once the card is armed anew", async () => {
  const d = await ready("link", environment("a", "fetching"));
  d.has(environment("a"));
  assert.equal(d.flow.view().link.stage, "needed");
  d.answer();
  assert.deepEqual(d.calls, []);
});

test("no_dev_mode: no yes of any kind, no environments are watched, Close and Settings' Account close it", async () => {
  const d = await ready("no_dev_mode");
  assert.equal(d.watches, 0);
  assert.equal(d.flow.view().isDefault, false);
  d.answer();
  assert.deepEqual(d.calls, []);
  d.close();
  assert.deepEqual(d.calls, [["close", "1"]]);

  const other = await ready("no_dev_mode");
  other.showSettings("the press");
  assert.deepEqual(other.opened, [["account", "the press"]]);
  assert.deepEqual(other.calls, [["close", "1"]]);
});
