// The rules of the system's question (questionFlow.ts), with a made-up service, feed and clock.
//
//     node --test apps/shell-questions/test/questionFlow.test.mjs
import assert from "node:assert/strict";
import test from "node:test";
import { IN_SIGHT, isAsking, questionFlow } from "../src/questionFlow.ts";

const question = (partial = {}) => ({
  number: "1", kind: "first", id: "org.example.Mail", name: "Mail", nameFrom: "source", source: "Flathub",
  maker: "confirmed", risks: [], isRunning: false, token: "secret-token",
  permissions: [{ word: "files", isOn: true }, { word: "notifications", isOn: false }, { word: "teleport", isOn: true }],
  ...partial,
});

/** The program's surroundings: what it asked of the service and said on the feed, and a clock. */
function desktop() {
  const d = { calls: [], said: [], logged: [], timers: new Set(), feed: { mayShow: true, up: undefined, isAsked: true } };
  let watched, heard;
  const ends = [];
  const call = (...what) => {
    d.calls.push(what);
    return new Promise((resolve) => ends.push(resolve));
  };
  d.flow = questionFlow({
    service: {
      watch: (on) => ((watched = on), () => {}),
      shown: (number) => call("shown", number),
      answer: (number, answers) => call("answer", number, answers.map((a) => `${a.word}=${a.isYes}`).join(" ")),
      close: (number) => call("close", number),
    },
    watchFeed: (on) => ((heard = on), { now: d.feed }),
    say: (line) => {
      d.said.push(line.question === "up" ? `up ${line.number} ${line.app} ${line.token}` : `${line.question} ${line.number}`);
      // The compositor's own reading of it.
      if (line.question === "up") d.hears({ up: line.number });
      else if (d.feed?.up === line.number) d.hears({ up: undefined });
    },
    after: (ms, then) => {
      const timer = { ms, then };
      d.timers.add(timer);
      return () => d.timers.delete(timer);
    },
    log: (text) => d.logged.push(text),
  });
  d.asks = (next) => watched(next);
  d.hears = (part) => {
    d.feed = part === undefined ? undefined : { ...d.feed, ...part };
    heard(d.feed);
  };
  d.end = async (kind = "done", reason) => {
    ends.shift()({ kind, reason });
    await new Promise(setImmediate);
  };
  d.draw = () => d.flow.drawn(d.flow.view().drawing);
  d.later = () => [...d.timers].forEach((timer) => {
    d.timers.delete(timer);
    timer.then();
  });
  /** Asked, drawn, told Shown and half a second on. */
  d.ready = async (partial) => {
    d.asks(question(partial));
    d.draw();
    await d.end();
    d.later();
  };
  return d;
}

const of = (d, name) => d.calls.filter(([what]) => what === name);

test("a question is said up, and drawn once the compositor has it as the one that is up", () => {
  const d = desktop();
  d.hears({ up: "0" });
  d.asks(question());
  assert.deepEqual(d.said, ["up 1 org.example.Mail secret-token"]);
  assert.equal(d.flow.view()?.question.number, "1");
  assert.deepEqual([...d.flow.view().allowed], ["files"]);
});

test("the service is told Shown once the card is drawn, and a press counts half a second on", async () => {
  const d = desktop();
  d.asks(question());
  assert.deepEqual(d.calls, []);
  d.draw();
  assert.deepEqual(d.calls, [["shown", "1"]]);
  assert.deepEqual([...d.timers].map((timer) => timer.ms), [IN_SIGHT]);
  await d.end();
  d.flow.answer();
  d.flow.close();
  d.flow.change("notifications", true);
  assert.equal(of(d, "answer").length + of(d, "close").length, 0);
  d.later();
  // What was pressed early was not kept.
  assert.equal(d.calls.length, 1);
  assert.deepEqual([...d.flow.view().allowed], ["files"]);
  d.flow.answer();
  assert.deepEqual(d.calls[1], ["answer", "1", "files=true notifications=false"]);
});

test("nothing is answered before the service has said that it knows the card is shown", async () => {
  const d = desktop();
  d.asks(question());
  d.draw();
  d.later();
  d.flow.answer();
  assert.equal(of(d, "answer").length, 0);
});

test("a yes is answered to the service first and then to the compositor", async () => {
  const d = desktop();
  await d.ready();
  d.flow.change("notifications", true);
  d.flow.answer();
  d.flow.answer();
  assert.deepEqual(of(d, "answer"), [["answer", "1", "files=true notifications=true"]]);
  assert.equal(d.said.length, 1);
  await d.end();
  assert.deepEqual(d.said.slice(1), ["answered 1", "down 1"]);
  assert.equal(d.flow.view(), undefined);
});

test("a close keeps nothing and is never an answer to the compositor", async () => {
  const d = desktop();
  await d.ready();
  d.flow.close();
  await d.end();
  assert.deepEqual(of(d, "close"), [["close", "1"]]);
  assert.deepEqual(d.said.slice(1), ["down 1"]);
});

test("a watch that moves on while a yes is under way waits for its end", async () => {
  const d = desktop();
  await d.ready();
  d.flow.answer();
  d.asks(undefined);
  assert.equal(d.said.length, 1);
  await d.end();
  assert.deepEqual(d.said.slice(1), ["answered 1", "down 1"]);
});

test("a yes that was not saved leaves the question, which says so; one that is gone takes it away", async () => {
  const d = desktop();
  await d.ready();
  d.flow.answer();
  await d.end("notDone", "Failed");
  assert.equal(d.flow.view().isFailed, true);
  assert.equal(d.said.length, 1);
  d.flow.answer();
  await d.end("gone");
  assert.equal(d.flow.view(), undefined);
  assert.deepEqual(d.said.slice(1), ["down 1"]);
});

test("the card goes with the watch, and nothing is answered", async () => {
  const d = desktop();
  await d.ready();
  d.asks(undefined);
  d.flow.answer();
  assert.equal(d.flow.view(), undefined);
  assert.deepEqual(d.said.slice(1), ["down 1"]);
  assert.equal(of(d, "answer").length, 0);
});

test("another question takes its place, and waits its own half second", async () => {
  const d = desktop();
  await d.ready();
  d.asks(question({ number: "2", id: "org.example.Other" }));
  d.flow.answer();
  assert.equal(of(d, "answer").length, 0);
  assert.deepEqual(d.said.slice(1), ["down 1", "up 2 org.example.Other secret-token"]);
});

test("the half second starts again when what the card asks changes", async () => {
  const d = desktop();
  await d.ready();
  d.flow.change("notifications", true);
  d.asks(question({ permissions: [{ word: "files", isOn: true, reason: "To attach" }, { word: "notifications", isOn: false }] }));
  d.flow.answer();
  assert.equal(of(d, "answer").length, 0);
  d.draw();
  d.later();
  d.flow.answer();
  // The person's own switch stays.
  assert.deepEqual(of(d, "answer"), [["answer", "1", "files=true notifications=true"]]);
  assert.equal(of(d, "shown").length, 1);
});

test("behind the lock there is no card, and after it the half second runs again", async () => {
  const d = desktop();
  await d.ready();
  d.hears({ mayShow: false, isAsked: false });
  assert.equal(d.flow.view(), undefined);
  d.hears({ mayShow: true });
  assert.equal(d.flow.view().isAsked, false);
  d.flow.answer();
  assert.equal(of(d, "answer").length, 0);
  d.draw();
  d.flow.answer();
  assert.equal(of(d, "answer").length, 0);
  d.later();
  d.flow.answer();
  assert.equal(of(d, "answer").length, 1);
});

test("a question that may not be seen is not told Shown", () => {
  const d = desktop();
  d.hears({ mayShow: false });
  d.asks(question());
  assert.equal(d.flow.view(), undefined);
  assert.deepEqual(d.calls, []);
});

test("Return answers only a confirmed maker with nothing to warn of, at the person's own start", () => {
  for (const [partial, isAsked, expected] of [
    [{}, true, true],
    [{ maker: "ours" }, true, true],
    [{}, false, false],
    [{ maker: "not_confirmed" }, true, false],
    [{ risks: ["unknown-source"] }, true, false],
    [{ risks: ["something-to-come"] }, true, false],
  ]) {
    const d = desktop();
    d.hears({ isAsked });
    d.asks(question(partial));
    assert.equal(d.flow.view().isDefault, expected, JSON.stringify({ partial, isAsked }));
  }
});

test("a kind that is not known is left alone: nothing is said and nothing is told", () => {
  const d = desktop();
  d.asks(question({ kind: "not-known" }));
  assert.equal(d.flow.view(), undefined);
  assert.deepEqual([d.said, d.calls], [[], []]);
});

test("one thing asked alone takes no keyboard by itself, and both buttons keep the person's word", async () => {
  const alone = { kind: "alone", token: undefined, permissions: [{ word: "microphone", isOn: false }] };
  for (const [press, sent] of [["answer", "microphone=true"], ["refuse", "microphone=false"]]) {
    const d = desktop();
    await d.ready(alone);
    assert.deepEqual([d.flow.view().isAsked, d.flow.view().isDefault], [false, false]);
    d.flow[press]();
    assert.deepEqual(of(d, "answer"), [["answer", "1", sent]]);
  }
});

test("the other button of a first start keeps nothing", async () => {
  const d = desktop();
  await d.ready();
  d.flow.refuse();
  assert.deepEqual(of(d, "close"), [["close", "1"]]);
});

test("a feed that comes back is told again what is up", () => {
  const d = desktop();
  d.asks(question());
  d.hears(undefined);
  assert.equal(d.flow.view(), undefined);
  d.feed = { mayShow: true, up: undefined, isAsked: false };
  d.hears({});
  assert.equal(d.said.length, 2);
  assert.equal(d.flow.view()?.question.number, "1");
});

test("an image whose ceiling asks nothing has no question", () => {
  assert.equal(isAsking(undefined), false);
  assert.equal(isAsking("rouge-flatpak-ceiling 1\nshared network\n# ask files\n#ask files\nshared ask\n"), false);
  assert.equal(isAsking("rouge-flatpak-ceiling 1\nask files\n"), true);
});
