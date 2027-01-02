// The rules of the system's question (questionFlow.ts), with a made-up service, feed and clock.
//
//     node --test ../desktop/apps/shell-questions/test/questionFlow.test.mjs
import assert from "node:assert/strict";
import test from "node:test";
import { IN_SIGHT, JUDGE_WAIT, REPLY_WAIT, isAsking, questionFlow } from "../src/questionFlow.ts";
import { folderWord } from "../src/folderChoice.ts";
import { nextPress } from "../src/pressNumber.ts";

const question = (partial = {}) => ({
  number: "1", kind: "first", id: "org.example.Mail", name: "Mail", nameFrom: "source", source: "Flathub",
  maker: "confirmed", risks: [], isRunning: false, token: "secret-token",
  permissions: [{ word: "files", isOn: true }, { word: "notifications", isOn: false }, { word: "teleport", isOn: true }],
  ...partial,
});

/** The program's surroundings: what it asked of the service and said on the feed, and a clock. */
function desktop() {
  // As the compositor starts: none is up.
  const d = { calls: [], said: [], logged: [], timers: new Set(), clock: 1000, feed: { mayShow: true, hidden: 0, up: undefined, isAsked: true }, isDeaf: false, judges: true };
  let watched, heard, led;
  const ends = [];
  const call = (...what) => {
    d.calls.push(what);
    return new Promise((resolve) => ends.push(resolve));
  };
  d.raw = questionFlow({
    service: {
      watch: (on) => ((watched = on), () => {}),
      shown: (number) => call("shown", number),
      answer: (number, answers) => {
        d.answers = answers;
        return call("answer", number, answers.map((a) => `${a.word}=${a.isYes}`).join(" "));
      },
      close: (number) => call("close", number),
    },
    watchFeed: (on) => ((heard = on), { now: d.feed }),
    watchKey: (on) => (led = on),
    say: (line) => {
      if (d.isDeaf) return false;
      d.said.push(line.question === "up" ? `up ${line.number} ${line.app} ${line.token}` : `${line.question} ${line.number}${line.saved ? " saved" : ""}`);
      // The compositor's own reading of it: a new `up` takes the place of the one that stands, and
      // the end of another number changes nothing.
      if (line.question === "up") d.hears({ up: line.number });
      else if (line.question === "answered") {
        d.asked = line.press;
        // `undefined`: it says nothing.
        if (d.judges !== undefined) d.hears({ judged: { press: line.press, counts: d.judges } });
      } else if (d.feed?.up === line.number) d.hears({ up: undefined });
      return true;
    },
    after: (ms, then) => {
      const timer = { ms, then };
      d.timers.add(timer);
      return () => d.timers.delete(timer);
    },
    now: () => d.clock,
    log: (text) => d.logged.push(text),
  });
  // Each press goes down as it is made, unless the test says when.
  const pressed = () => ({ at: d.clock, isRepeat: false });
  d.flow = {
    ...d.raw,
    change: (word, isAllowed, input = pressed()) => d.raw.change(word, isAllowed, input),
    answer: (input = pressed()) => d.raw.answer(input),
    refuse: (input = pressed()) => d.raw.refuse(input),
    close: (input = pressed()) => d.raw.close(input),
  };
  d.asks = (next) => watched(next);
  d.leads = (place) => led(place);
  d.hears = (part) => {
    d.feed = part === undefined ? undefined : { ...d.feed, ...part };
    heard(d.feed);
  };
  d.end = async (kind = "done", reason) => {
    ends.shift()({ kind, reason });
    await new Promise(setImmediate);
  };
  d.draw = () => d.flow.drawn(d.flow.view().drawing);
  d.later = (ms = IN_SIGHT) => {
    d.clock += ms;
    [...d.timers].filter((timer) => timer.ms === ms).forEach((timer) => {
      d.timers.delete(timer);
      timer.then();
    });
  };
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
  assert.deepEqual([...d.timers].map((timer) => timer.ms), [500]);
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

test("the compositor is asked whether a press counts before the service hears of it, and told of a yes that is kept", async () => {
  const d = desktop();
  await d.ready();
  d.flow.change("notifications", true);
  d.flow.answer();
  d.flow.answer();
  assert.deepEqual(of(d, "answer"), [["answer", "1", "files=true notifications=true"]]);
  assert.deepEqual(d.said.slice(1), ["answered 1"]);
  await d.end();
  assert.deepEqual(d.said.slice(1), ["answered 1", "down 1 saved"]);
  assert.equal(d.flow.view(), undefined);
});

test("a press that the compositor does not count, or says nothing of for a second, sends nothing and arms the card anew", async () => {
  for (const judges of [false, undefined]) {
    for (const press of ["answer", "refuse", "close"]) {
      const d = desktop();
      await d.ready();
      d.judges = judges;
      d.flow[press]();
      if (judges === undefined) {
        assert.deepEqual([...d.timers].map((timer) => timer.ms), [1000]);
        // A word on another press is none on this one.
        d.hears({ judged: { press: d.asked - 1, counts: true } });
        d.later(JUDGE_WAIT);
        // Nor is its own that comes too late.
        d.hears({ judged: { press: d.asked, counts: true } });
      }
      assert.deepEqual(d.calls.map(([what]) => what), ["shown"], press);
      assert.equal(d.flow.view().question.number, "1");
      d.judges = true;
      d.draw();
      d.flow[press]();
      assert.equal(d.calls.length, 1, "armed anew");
      d.later();
      d.flow[press]();
      assert.equal(d.calls.length, 2);
    }
  }
});

test("a close keeps nothing and is never an answer to the compositor", async () => {
  const d = desktop();
  await d.ready();
  d.flow.close();
  await d.end();
  assert.deepEqual(of(d, "close"), [["close", "1"]]);
  assert.deepEqual(d.said.slice(1), ["answered 1", "down 1"]);
});

test("a watch that moves on while a yes is under way takes the card away at once, and the compositor is told of the yes with the reply", async () => {
  const d = desktop();
  await d.ready();
  d.flow.answer();
  d.asks(undefined);
  assert.equal(d.flow.view(), undefined);
  assert.equal(d.said.length, 2);
  await d.end();
  assert.deepEqual(d.said.slice(1), ["answered 1", "down 1 saved"]);
});

test("the next question waits for the reply, two seconds at most", async () => {
  for (const isReplied of [true, false]) {
    const d = desktop();
    await d.ready();
    d.flow.answer();
    d.asks(question({ number: "2" }));
    assert.equal(d.flow.view(), undefined);
    assert.equal(d.said.length, 2);
    if (isReplied) {
      await d.end();
      assert.deepEqual(d.said.slice(1), ["answered 1", "down 1 saved", "up 2 org.example.Mail secret-token"]);
    } else {
      assert.deepEqual([...d.timers].map((timer) => timer.ms).filter((ms) => ms !== IN_SIGHT), [2000]);
      d.later(REPLY_WAIT);
      assert.deepEqual(d.said.slice(1), ["answered 1", "down 1", "up 2 org.example.Mail secret-token"]);
      // The reply that comes after all says nothing.
      await d.end();
      assert.equal(d.said.length, 4);
    }
    assert.equal(d.flow.view().question.number, "2");
  }
});

test("a yes that was not saved leaves the question, which says so; one that is gone takes it away", async () => {
  const d = desktop();
  await d.ready();
  d.flow.answer();
  await d.end("notDone", "Failed");
  assert.equal(d.flow.view().isFailed, true);
  assert.equal(d.said.length, 2);
  d.flow.answer();
  await d.end("gone");
  assert.equal(d.flow.view(), undefined);
  assert.deepEqual(d.said.slice(1), ["answered 1", "answered 1", "down 1"]);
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

test("a permission that comes in before the compositor's word on a press: nothing is sent, and the next press counts", async () => {
  const d = desktop();
  await d.ready();
  d.judges = undefined;
  d.flow.answer();
  const old = d.asked;
  d.asks(question({ permissions: [...question().permissions, { word: "camera", isOn: true }] }));
  d.hears({ judged: { press: old, counts: true } });
  d.later(JUDGE_WAIT);
  assert.equal(of(d, "answer").length, 0);
  assert.deepEqual(d.said.slice(1), ["answered 1"]);
  d.judges = true;
  d.draw();
  d.flow.answer();
  assert.equal(of(d, "answer").length, 0, "half a second again");
  d.later();
  d.flow.answer();
  assert.deepEqual(of(d, "answer"), [["answer", "1", "files=true notifications=false camera=true"]]);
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
  d.hears({ mayShow: false, hidden: 1, isAsked: false });
  assert.equal(d.flow.view(), undefined);
  d.draw = () => d.flow.drawn(d.flow.view().drawing);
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

test("one that came by itself is said, one that loses the keyboard is not, and each is again as it comes back", () => {
  const d = desktop();
  const is = () => [d.flow.view().isAsked, d.flow.view().isSaid];
  d.asks(question());
  assert.deepEqual(is(), [true, false]);
  d.hears({ isAsked: false });
  assert.deepEqual(is(), [false, false]);
  d.hears({ mayShow: false });
  d.hears({ mayShow: true });
  assert.deepEqual(is(), [false, true]);
  // The next, at the person's own press, right after it.
  d.hears({ isAsked: true });
  assert.deepEqual(is(), [true, true]);
  d.asks(question({ number: "2" }));
  assert.deepEqual(is(), [true, false]);
});

test("the key that goes to what waits is counted while its question is seen, and anew for each showing", () => {
  const d = desktop();
  const reached = () => d.flow.view()?.reached;
  d.leads("question");
  d.asks(question());
  assert.equal(reached(), 0);
  d.leads("question");
  d.leads("banner");
  d.leads("nothing");
  d.leads("question");
  assert.equal(reached(), 2);
  d.hears({ mayShow: false });
  d.hears({ mayShow: true });
  assert.equal(reached(), 0);
  d.leads("question");
  d.asks(question({ number: "2" }));
  assert.deepEqual([d.flow.view().question.number, reached()], ["2", 0]);
});

test("a question that may not be seen is not told Shown, also when a card of before is said to be drawn", () => {
  const d = desktop();
  d.hears({ mayShow: false });
  d.asks(question());
  assert.equal(d.flow.view(), undefined);
  for (let drawing = 0; drawing < 4; drawing += 1) d.flow.drawn(drawing);
  assert.deepEqual(d.calls, []);
});

test("a time out of sight that was over before the line came starts the half second again", async () => {
  const d = desktop();
  await d.ready();
  d.hears({ hidden: 1 });
  d.flow.answer();
  assert.equal(of(d, "answer").length, 0);
  d.draw();
  d.later();
  d.flow.answer();
  assert.equal(of(d, "answer").length, 1);
});

test("a Shown that does not go through leaves the question to the watch, which draws and tells it again", async () => {
  for (const kind of ["gone", "notDone", "notKnown"]) {
    const d = desktop();
    d.asks(question());
    d.draw();
    await d.end(kind, "Failed");
    assert.equal(d.flow.view(), undefined, kind);
    d.asks(question());
    assert.equal(d.flow.view().question.number, "1", kind);
    d.draw();
    assert.equal(of(d, "shown").length, 2, kind);
    await d.end();
    d.later();
    d.flow.answer();
    assert.equal(of(d, "answer").length, 1, kind);
  }
});

test("the end of an older Shown changes nothing", async () => {
  const d = desktop();
  d.asks(question());
  d.draw();
  d.asks(question({ number: "2" }));
  d.draw();
  // The first call ends well: the second card is not known to the service yet.
  await d.end();
  d.later();
  d.flow.answer();
  assert.equal(of(d, "answer").length, 0);
  await d.end();
  d.flow.answer();
  assert.equal(of(d, "answer").length, 1);
});

test("a line that could not be written is said with the next state", async () => {
  const d = desktop();
  d.isDeaf = true;
  d.asks(question());
  assert.deepEqual(d.said, []);
  d.isDeaf = false;
  d.hears({});
  assert.deepEqual(d.said, ["up 1 org.example.Mail secret-token"]);
  await d.ready();
  d.isDeaf = true;
  d.flow.answer();
  assert.equal(of(d, "answer").length, 0, "nobody was asked");
  d.isDeaf = false;
  d.draw();
  d.later();
  d.flow.answer();
  d.isDeaf = true;
  await d.end();
  d.isDeaf = false;
  assert.equal(d.said.length, 2);
  d.hears({});
  assert.deepEqual(d.said.slice(1), ["answered 1", "down 1 saved"]);
});

test("confirming that it is you is on by default, sent as the person left it, and a word with no row is left out", async () => {
  const permissions = ["files", "notifications", "microphone", "reauthentication", "word-to-come"].map((word) => ({ word, isOn: true }));
  for (const isOn of [true, false]) {
    const d = desktop();
    await d.ready({ permissions });
    assert.ok(d.flow.view().allowed.has("reauthentication"));
    if (!isOn) d.flow.change("reauthentication", false);
    d.later();
    d.flow.answer();
    assert.deepEqual(of(d, "answer").map(([, , answers]) => answers),
      [`files=true notifications=true microphone=true reauthentication=${isOn}`]);
  }
});

test("one thing asked alone is drawn only for one word that the card has a title for", () => {
  for (const permissions of [[], [{ word: "camera", isOn: false }], [{ word: "microphone", isOn: false }, { word: "camera", isOn: false }]]) {
    const d = desktop();
    d.asks(question({ kind: "alone", token: undefined, permissions }));
    assert.equal(d.flow.view(), undefined);
    assert.deepEqual([d.said, d.calls], [[], []]);
  }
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
    // Its app runs already: the compositor is not told that a start goes on (T2572).
    await d.end();
    assert.deepEqual(d.said.slice(1), ["answered 1", "down 1"]);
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

test("a press counts by when it went down: not one from before the half second, a held key that comes again, or one with no time", async () => {
  const d = desktop();
  d.asks(question());
  d.draw();
  await d.end();
  const held = { at: d.clock + IN_SIGHT - 1, isRepeat: false };
  d.later();
  const before = [...d.flow.view().allowed];
  for (const input of [held, { at: d.clock + 1000, isRepeat: true }, undefined]) {
    d.raw.change("files", false, input);
    d.raw.answer(input);
    d.raw.refuse(input);
    d.raw.close(input);
  }
  assert.deepEqual([...d.flow.view().allowed], before);
  assert.deepEqual(d.calls.map(([what]) => what), ["shown"]);
  d.flow.answer({ at: d.clock, isRepeat: false });
  assert.equal(of(d, "answer").length, 1);
});

test("a watch that moves on before the compositor's word sends nothing, and the next question is said at once", async () => {
  const d = desktop();
  await d.ready();
  d.judges = undefined;
  d.flow.answer();
  d.asks(question({ number: "2" }));
  assert.deepEqual(d.said.slice(1), ["answered 1", "down 1", "up 2 org.example.Mail secret-token"]);
  d.hears({ judged: { press: d.asked, counts: true } });
  assert.deepEqual(d.calls.map(([what]) => what), ["shown"]);
});

test("the press is asked about by a number of the count that all the questions share", async () => {
  const d = desktop();
  await d.ready();
  d.judges = undefined;
  d.flow.answer();
  assert.equal(d.asked, nextPress() - 1);
});

test("a press that is not taken, and one that does not count, each write a line with the reason", async () => {
  const d = desktop();
  d.asks(question());
  d.flow.answer();
  assert.deepEqual(d.logged, ["[questions] a press was not taken: the card is not drawn yet"]);
  d.draw();
  await d.end();
  d.later();
  d.judges = false;
  d.flow.answer();
  assert.equal(d.logged.at(-1), "[questions] a press did not count: the compositor says that it does not count");
});

// A choice for each folder (T2891, T3235).
const ASKED = [{ name: "xdg-download", level: "write" }, { name: "xdg-videos", level: "write", willBeMade: true }];
const asksFolders = (more = {}) => ({ permissions: [{ word: "files", isOn: true, folders: ASKED, ...more }] });
const each = (...yes) => ASKED.map(({ name }, at) => ({ name, isYes: yes[at] }));

async function answerTo(partial, turn = []) {
  const d = desktop();
  await d.ready(partial);
  turn.forEach(([word, isAllowed]) => d.flow.change(word, isAllowed));
  d.flow.answer();
  return d.answers;
}

test("a service that says nothing of each folder, or no, is told of files alone", async () => {
  for (const takesEachFolder of [undefined, false]) {
    const partial = asksFolders(takesEachFolder === undefined ? {} : { takesEachFolder });
    assert.deepEqual(await answerTo(partial), [{ word: "files", isYes: true }]);
    assert.deepEqual(await answerTo(partial, [["files", false]]), [{ word: "files", isYes: false }]);
    // A folder's own switch, which is not drawn, changes nothing.
    assert.deepEqual(await answerTo(partial, [[folderWord("xdg-videos"), false]]), [{ word: "files", isYes: true }]);
  }
});

test("a service that takes each folder is told of every one, and of files as a yes to any", async () => {
  const partial = asksFolders({ takesEachFolder: true });
  assert.deepEqual(await answerTo(partial), [{ word: "files", isYes: true, folders: each(true, true) }]);
  assert.deepEqual(await answerTo(partial, [[folderWord("xdg-videos"), false]]), [{ word: "files", isYes: true, folders: each(true, false) }]);
  assert.deepEqual(await answerTo(partial, ASKED.map(({ name }) => [folderWord(name), false])), [{ word: "files", isYes: false, folders: each(false, false) }]);
});

test("a folder's switch starts as its row does", async () => {
  const d = desktop();
  await d.ready(asksFolders({ isOn: false, takesEachFolder: true }));
  assert.deepEqual([...d.flow.view().allowed], []);
  d.flow.answer();
  assert.deepEqual(d.answers, [{ word: "files", isYes: false, folders: each(false, false) }]);
});

test("all the folders as one row, where all are asked for, say what its switch says of each", async () => {
  const folders = [{ name: "xdg-download", level: "write" }, { name: "files", level: "read" }];
  const partial = { permissions: [{ word: "files", isOn: true, folders, takesEachFolder: true }] };
  assert.deepEqual(await answerTo(partial, [["files", false]]), [{ word: "files", isYes: false, folders: [{ name: "xdg-download", isYes: false }, { name: "files", isYes: false }] }]);
});

test("what the folders' switches said at the press is the answer, and a press is dropped when the question changes", async () => {
  const d = desktop();
  d.judges = undefined;
  await d.ready(asksFolders({ takesEachFolder: true }));
  d.flow.change(folderWord("xdg-videos"), false);
  d.flow.answer();
  d.flow.change(folderWord("xdg-download"), false);
  d.hears({ judged: { press: d.asked, counts: true } });
  assert.deepEqual(d.answers, [{ word: "files", isYes: true, folders: each(true, false) }]);

  const other = desktop();
  other.judges = undefined;
  await other.ready(asksFolders({ takesEachFolder: true }));
  other.flow.change(folderWord("xdg-videos"), false);
  other.flow.answer();
  const press = other.asked;
  other.asks(question(asksFolders({ takesEachFolder: true, reason: "New" })));
  other.hears({ judged: { press, counts: true } });
  assert.equal(of(other, "answer").length, 0);
  // The switch stays as the person left it.
  assert.equal(other.flow.view().allowed.has(folderWord("xdg-videos")), false);
});
