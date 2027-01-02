// The system's question about an app that needs the computer's commands and is not linked to a dev
// environment (D585; questionFlow.ts), with a made-up service, environments, compositor and clock.
//
//     node --test ../desktop/apps/shell-questions/test/needsLinkFlow.test.mjs
import assert from "node:assert/strict";
import test from "node:test";
import { IN_SIGHT, JUDGE_WAIT, REPLY_WAIT, questionFlow } from "../src/questionFlow.ts";

const APP = "org.example.Editor";
const settled = () => new Promise((resolve) => setImmediate(resolve));
const environment = (id, setup = "ready", more = {}) => ({ id, name: `env-${id}`, setup: { kind: setup, ...more } });
const question = (kind = "link", number = "1") => ({
  number, kind, id: APP, name: "Editor", nameFrom: "source", source: "Flathub", maker: "confirmed", risks: [], isRunning: false, token: "token", permissions: [],
});

/** The program's surroundings. `calls` holds what was asked of the two services, in order. */
function desktop() {
  const d = { calls: [], said: [], opened: [], linkedHere: [], watches: 0, meteredWatches: 0, logged: [], fetched: { kind: "done" }, clock: 1000, judges: true, feed: { mayShow: true, hidden: 0, up: undefined, isAsked: true } };
  const timers = new Set();
  const ends = [];
  const links = [];
  let watched;
  let heard;
  let environments;
  let metered;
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
    log: (text) => d.logged.push(text),
    fetch: async (id) => {
      d.calls.push(["fetch", id]);
      return d.fetched;
    },
    watchMetered: (listener) => {
      d.meteredWatches += 1;
      metered = listener;
      return () => (d.meteredWatches -= 1);
    },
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
  d.isMetered = (is) => metered(is);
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

test("link: the one chosen is linked, and one that is not there cannot be chosen", async () => {
  const d = await ready("link", environment("a"), environment("b", "waiting"), environment("c"));
  d.choose("z");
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

test("link with no environment: says so, cannot be answered, and Settings closes it", async () => {
  const d = await ready("link");
  assert.equal(d.flow.view().link.stage, "noEnvironment");
  d.answer();
  assert.deepEqual(d.calls, []);
  d.showSettings("the press");
  assert.deepEqual(d.opened, [["environments", "the press"]]);
  assert.deepEqual(d.calls, [["close", "1"]]);
});

test("link with an environment does not lead to Settings, and a press that does not count opens nothing", async () => {
  const d = await ready("link", environment("a"));
  d.showSettings("the press");
  assert.deepEqual([d.opened, d.calls], [[], []]);
  const none = await ready("link");
  none.judges = false;
  none.showSettings("the press");
  assert.deepEqual([none.opened, none.calls], [[], []]);
});

test("link: every environment is offered, and a ready one is the one chosen at first", async () => {
  const d = await ready("link", environment("a", "waiting"), environment("b", "fetching"), environment("c"), environment("d", "failed", { reason: "broken" }));
  const { stage, environments, chosen, download } = d.flow.view().link;
  assert.equal(stage, "needed");
  assert.deepEqual(environments.map(({ id }) => id), ["a", "b", "c", "d"]);
  assert.equal(chosen.id, "c");
  assert.equal(download, undefined);
});

test("link: the card says of the chosen one that its image is not there, and changes with the choice", async () => {
  const d = await ready("link", environment("a", "waiting"), environment("b", "fetching"), environment("c", "failed", { reason: "diskFull" }), environment("d", "waiting", { isMetered: true }));
  const says = (id) => {
    d.choose(id);
    return d.flow.view().link.download;
  };
  assert.equal(d.flow.view().link.chosen.id, "a");
  assert.deepEqual(says("a"), { state: "waiting", isMetered: false });
  assert.deepEqual(says("b"), { state: "fetching", isMetered: false });
  assert.deepEqual(says("c"), { state: "failed", reason: "diskFull", isMetered: false });
  assert.deepEqual(says("d"), { state: "waiting", isMetered: true });
  d.isMetered(true);
  assert.deepEqual(d.flow.view().link.download, { state: "waiting", isMetered: true });
  await d.arm();
  assert.equal(says("b").isMetered, true);
});

test("link: the one chosen at first stays, whatever another comes to be", async () => {
  const d = await ready("link", environment("a", "fetching"), environment("b", "waiting"));
  d.has(environment("a", "fetching"), environment("b"));
  assert.equal(d.flow.view().link.chosen.id, "a");
});

test("link: a download's progress changes nothing of the card and drops no press", async () => {
  const d = await ready("link", environment("a", "fetching", { received: 1, total: 10 }));
  const { drawing } = d.flow.view();
  d.judges = undefined;
  d.answer();
  d.has(environment("a", "fetching", { received: 5, total: 20 }));
  d.has(environment("a", "fetching", { received: 5, total: 20, isWaitingForNetwork: true }));
  assert.equal(d.flow.view().drawing, drawing);
  d.hears({ judged: { press: d.press, counts: true } });
  assert.deepEqual(d.calls, [["link", APP, "a"]]);
});

test("link: a state that changes what the card says drops the press and starts the half second again", async () => {
  for (const change of [(d) => d.has(environment("a", "fetching")), (d) => d.has(environment("a")), (d) => d.has(environment("a", "failed", { reason: "failed" })), (d) => d.isMetered(true)]) {
    const d = await ready("link", environment("a", "waiting"));
    d.judges = undefined;
    d.answer();
    change(d);
    d.hears({ judged: { press: d.press, counts: true } });
    d.judges = true;
    d.answer();
    assert.deepEqual(d.calls, []);
    await d.arm();
    d.answer();
    assert.deepEqual(d.calls, [["link", APP, "a"]]);
  }
  // A ready one has no sentence that a metered line would change.
  const d = await ready("link", environment("a"));
  const { drawing } = d.flow.view();
  d.isMetered(true);
  assert.equal(d.flow.view().drawing, drawing);
});

test("link: once linked, the download of an image that is not there is started, before the answer", async () => {
  for (const setup of ["waiting", "fetching", "failed"]) {
    const d = await ready("link", environment("a", setup));
    d.answer();
    assert.deepEqual(d.calls, [["link", APP, "a"]]);
    await d.linkEnds();
    assert.deepEqual(d.calls.slice(1), [["fetch", "a"], ["answer", "1", 0]]);
    await d.end();
    assert.deepEqual(d.said.slice(-1), ["down 1 saved"]);
    assert.equal(d.meteredWatches, 0);
  }
});

test("link: no download is started for a ready one, after a link that fails, or after Don't Open", async () => {
  const there = await ready("link", environment("a"));
  there.answer();
  await there.linkEnds();
  assert.deepEqual(there.calls, [["link", APP, "a"], ["answer", "1", 0]]);

  const fails = await ready("link", environment("a", "waiting"));
  fails.answer();
  await fails.linkEnds({ kind: "notDone", reason: "failed" });
  assert.deepEqual(fails.calls, [["link", APP, "a"]]);

  const refused = await ready("link", environment("a", "waiting"));
  refused.close();
  await refused.end();
  assert.deepEqual(refused.calls, [["close", "1"]]);
});

test("link: a download that cannot be started is logged, and the link stands", async () => {
  const d = await ready("link", environment("a", "waiting"));
  d.fetched = { kind: "refused", reason: "notInDevMode" };
  d.answer();
  await d.linkEnds();
  await d.end();
  assert.deepEqual(d.said.slice(-1), ["down 1 saved"]);
  assert.ok(d.logged.some((line) => line.includes("the download was not started: notInDevMode")));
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
