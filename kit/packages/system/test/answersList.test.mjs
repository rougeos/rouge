// `answers.list` (src/answersList.ts) over the package's stand-in, which writes the revision's file as
// the service does: what makes it read again, what does not, and what a failed reading leaves. Run
// with Node's type stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { mkdirSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { answersAt } from "../src/answersService.ts";
import { current, watch } from "../src/family.ts";
import { testClock } from "../src/testClock.ts";
import { startFakeAnswers } from "../src/testing.ts";

const MAPS = "org.gnome.Maps";
const ON = [{ word: "notifications", yes: true }];
const pause = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
/** Long enough for a word of the file to be heard and a reading to be told. */
const QUIET_MS = 600;

async function until(isSo, what) {
  const giveUp = performance.now() + 5000;
  while (!isSo()) {
    assert.ok(performance.now() < giveUp, `not seen: ${what}`);
    await pause(10);
  }
}

/** `answersAt` on a test's clock, over a revision's file that is there from the start and holds what
 *  the stand-in's first reading would write: the watch hears it first and nothing of it later, so that
 *  no test has to wait for that. */
function timed(fake, clock) {
  writeFileSync(join(fake.folder, `${process.getuid()}.json`), '{"version":1,"revision":41}\n');
  return answersAt(fake.path, fake.folder, clock);
}

/** A stand-in and a watch of its list. `end`, when set, is how a reading ends. */
async function watched(t, answers = { [MAPS]: false }, at) {
  const state = { end: undefined };
  const fake = await startFakeAnswers(answers, (call, serve) => (call.method === "Read" && state.end ? state.end(call) : serve()));
  t.after(() => fake.stop());
  const list = at ? at(fake).list : fake.answers.list;
  const told = [];
  const stop = watch(list, () => {
    const now = current(list);
    told.push(now.kind === "value" ? now.value.revision : now.kind);
  });
  t.after(stop);
  const reads = () => fake.calls.filter((method) => method === "Read").length;
  const revisionFile = join(fake.folder, `${process.getuid()}.json`);
  /** The file replaced whole, as the service does it. */
  const write = (text) => {
    writeFileSync(`${revisionFile}.new`, text);
    renameSync(`${revisionFile}.new`, revisionFile);
  };
  const word = (revision) => write(`{"version":1,"revision":${revision}}\n`);
  /** The first value, and the file that its reading wrote heard: a file that is written and gone
   *  before it was ever looked at is one that never was. */
  const settled = async () => {
    await until(() => told.length > 0, "the first value");
    await pause(QUIET_MS);
  };
  return { fake, list, told, reads, state, write, word, revisionFile, settled, stop };
}

test("the first watch reads once: the file that the reading writes is no reason to read", async (t) => {
  const { list, told, reads } = await watched(t);
  await until(() => told.length > 0, "a value");
  await pause(QUIET_MS);
  assert.deepEqual(current(list), {
    kind: "value",
    value: { revision: 41, apps: [{ id: MAPS, words: [{ word: "notifications", state: "no", mayAsk: false }, { word: "reached", state: "unanswered", mayAsk: true }] }] },
  });
  assert.deepEqual([told, reads()], [[41], 1]);
});

test("a change made elsewhere is read: a save by another, and a removed app", async (t) => {
  const { fake, told, reads, list, settled } = await watched(t);
  await settled();
  // Another connection, which this list has no part in.
  await answersAt(fake.path, fake.folder).service.save(MAPS, ON, { revision: 41 });
  await until(() => told.at(-1) === 42, "the saved answer");
  assert.equal(current(list).value.apps[0].words[0].state, "yes");
  fake.forget(MAPS);
  await until(() => told.at(-1) === 43, "the removal");
  assert.deepEqual([current(list).value.apps, told, reads()], [[], [41, 42, 43], 3]);
});

test("a file that goes means one reading; back with the number held, none; with another, one", async (t) => {
  const { fake, told, reads, word, revisionFile, settled } = await watched(t);
  await settled();
  fake.restart();
  await until(() => reads() === 2, "a reading for the file that went");
  await pause(QUIET_MS);
  assert.equal(reads(), 2, "the reading wrote the file again, with the number held");
  word(41);
  rmSync(revisionFile);
  word(41);
  await pause(QUIET_MS);
  const after = reads();
  word(41);
  await pause(QUIET_MS);
  assert.equal(reads(), after, "the number held");
  word(50);
  await until(() => reads() === after + 1, "another number");
  // Lower than the file said, and no matter: the service's word is what is held.
  await pause(QUIET_MS);
  assert.deepEqual([reads(), told], [after + 1, [41]]);
});

test("a file that is still not there after a reading says nothing", async (t) => {
  const { told, reads, state, revisionFile, settled } = await watched(t);
  await settled();
  // A service that cannot write it: it takes the old one away and writes none.
  state.end = (call) => call.answer({ apps: [], revision: 41 });
  rmSync(revisionFile);
  await until(() => reads() === 2, "one reading");
  await pause(QUIET_MS);
  assert.equal(reads(), 2);
});

test("a file that cannot be read means a reading, at each thing it says", async (t) => {
  const { told, reads, state, write, settled } = await watched(t);
  await settled();
  // A service that leaves the file as it is: the real one would write it anew at the next reading.
  state.end = (call) => call.answer({ apps: [], revision: 41 });
  write("not the file\n");
  await until(() => reads() === 2, "a reading");
  await pause(QUIET_MS);
  write('{"version":2,"revision":41}\n');
  await until(() => reads() === 3, "one more");
  await pause(QUIET_MS);
  assert.equal(reads(), 3);
});

test("one reading at a time, and what changes meanwhile is one more after it", async (t) => {
  const { fake, told, reads, state, settled } = await watched(t);
  await settled();
  let go;
  const gate = new Promise((resolve) => (go = resolve));
  // The next reading waits, and will say what was so when it was asked.
  state.end = (call) => void gate.then(() => call.answer({ apps: [], revision: 42 }));
  const other = answersAt(fake.path, fake.folder).service;
  await other.save(MAPS, ON, { revision: 41 });
  await until(() => reads() === 2, "a reading");
  fake.forget(MAPS);
  fake.forget(MAPS);
  await pause(QUIET_MS);
  assert.equal(reads(), 2, "none beside the one that waits");
  state.end = undefined;
  go();
  await until(() => told.at(-1) === 44, "the last");
  await pause(QUIET_MS);
  assert.deepEqual([told, reads()], [[41, 44], 3], "what was passed on its way is not told");
});

test("an answer that the file has passed is not told, whatever number the file says", async (t) => {
  const { list, told, reads, state, word, settled } = await watched(t);
  await settled();
  let go;
  const gate = new Promise((resolve) => (go = resolve));
  state.end = (call) => void gate.then(() => call.answer({ apps: [], revision: 42 }));
  word(50);
  await until(() => reads() === 2, "a reading");
  // Back at the number held, while that answer is on its way.
  word(41);
  await pause(QUIET_MS);
  state.end = undefined;
  go();
  await until(() => reads() === 3, "one more");
  await pause(QUIET_MS);
  assert.deepEqual([told, current(list).value.revision], [[41], 41]);
});

test("with a service that changes at every reading, the third answer is told all the same", async (t) => {
  const { told, state, word, settled } = await watched(t);
  await settled();
  let n = 0;
  state.end = (call) => {
    const nth = ++n;
    word(50 + nth);
    setTimeout(() => call.answer({ apps: [], revision: 100 + nth }), QUIET_MS);
  };
  word(50);
  await until(() => told.length === 2, "an answer");
  assert.equal(told[1], 103);
  await until(() => n === 4, "and one more after it, for what the file said meanwhile");
  state.end = undefined;
});

test("a file that goes while a reading is on its way means one more reading", async (t) => {
  const { reads, state, word, revisionFile, settled } = await watched(t);
  await settled();
  let go;
  state.end = (call) => void (go = () => call.answer({ apps: [], revision: 42 }));
  word(42);
  await until(() => go !== undefined, "a reading");
  rmSync(revisionFile);
  await pause(QUIET_MS);
  state.end = undefined;
  go();
  await until(() => reads() === 3, "one more");
  await pause(QUIET_MS);
  assert.equal(reads(), 3);
});

test("`refresh` does not end with an answer that was passed on its way", async (t) => {
  const { fake, list, reads, state, word, settled } = await watched(t);
  await settled();
  const gates = [];
  state.end = (call) => {
    const revision = 41 + gates.length + 1;
    gates.push(() => call.answer({ apps: [], revision }));
  };
  let isOver = false;
  let answered;
  const refreshed = fake.answers.refresh().then((answer) => {
    isOver = true;
    answered = answer;
  });
  await until(() => gates.length === 1, "a reading");
  word(43);
  await pause(QUIET_MS);
  gates[0]();
  await until(() => reads() === 3, "the next reading");
  await pause(100);
  assert.equal(isOver, false);
  state.end = undefined;
  gates[1]();
  assert.deepEqual(await refreshed.then(() => answered), { isCurrent: true });
  assert.equal(current(list).value.revision, 43);
});

test("`refresh` says whether the list shows a reading that began after it", async (t) => {
  const { fake, list, state, stop, settled } = await watched(t);
  await settled();
  state.end = (call) => call.fail("Failed");
  assert.deepEqual(await fake.answers.refresh(), { isCurrent: true }, "a reading that failed is one");
  assert.equal(current(list).kind, "unknown");
  state.end = () => {};
  assert.deepEqual(await fake.answers.refresh(), { isCurrent: false }, "no answer within two seconds");
  stop();
  assert.deepEqual(await fake.answers.refresh(), { isCurrent: false }, "nothing watches");
});

test("a watch that ends while `refresh` waits was not read for", async (t) => {
  const { fake, reads, state, stop, settled } = await watched(t);
  await settled();
  state.end = () => {};
  const refreshed = fake.answers.refresh();
  await until(() => reads() === 2, "a reading");
  stop();
  assert.deepEqual(await refreshed, { isCurrent: false });
});

test("a watch that ends while `refresh` waits for the next reading was not read for, and it ends at once", async (t) => {
  const { fake, reads, state, stop, word, settled } = await watched(t);
  await settled();
  state.end = () => {};
  word(50);
  await until(() => reads() === 2, "a reading that the file began");
  const from = performance.now();
  const refreshed = fake.answers.refresh();
  stop();
  assert.deepEqual(await refreshed, { isCurrent: false });
  assert.ok(performance.now() - from < 1000, "not after its two seconds");
});

test("a revision lower than the one held is held: a restore", async (t) => {
  const { told, state, word, settled } = await watched(t);
  await settled();
  state.end = (call) => call.answer({ apps: [], revision: 7 });
  word(7);
  await until(() => told.at(-1) === 7, "the lower one");
});

test("a save ends with the list already read again, also where nothing tells of changes", async (t) => {
  let here;
  const { fake, list, told, settled } = await watched(t, {}, (fake) => (here = answersAt(fake.path, join(fake.folder, "not-there"))));
  await settled();
  await here.service.save(MAPS, ON, { revision: 41 });
  assert.equal(current(list).value.revision, 42);
  // A refused one too: what it was refused for is shown.
  fake.forget(MAPS);
  assert.deepEqual(await here.service.save(MAPS, ON, { revision: 42 }), { kind: "refused", reason: "changed" });
  assert.equal(current(list).value.revision, 43);
});

test("where there is no folder: a reading at the first watch, after a save and at a refresh", async (t) => {
  let here;
  const { fake, list, told, reads, settled } = await watched(t, {}, (fake) => (here = answersAt(fake.path, join(fake.folder, "not-there"))));
  await settled();
  fake.forget(MAPS);
  await pause(QUIET_MS);
  assert.deepEqual([reads(), current(list).value.revision], [1, 41], "at the first watch, and not at another's change");
  await here.service.save(MAPS, ON, { revision: 42 });
  assert.deepEqual([reads(), current(list).value.revision], [2, 43], "after its own save");
  await here.refresh();
  await pause(QUIET_MS);
  assert.deepEqual([reads(), current(list).value.revision], [3, 43], "at a refresh, and no more");
});

test("a folder that comes later is watched", async (t) => {
  let folder;
  const { told, reads, settled } = await watched(t, {}, (fake) => answersAt(fake.path, (folder = join(fake.folder, "later"))));
  await settled();
  mkdirSync(folder);
  await pause(QUIET_MS);
  writeFileSync(join(folder, `${process.getuid()}.json`), '{"version":1,"revision":90}\n');
  await until(() => reads() >= 2, "a reading for its word");
});

test("another person's file is not heeded", async (t) => {
  const { fake, told, reads, settled } = await watched(t);
  await settled();
  writeFileSync(join(fake.folder, `${process.getuid() + 1}.json`), '{"version":1,"revision":99}\n');
  await pause(QUIET_MS);
  assert.equal(reads(), 1);
});

test("a reading that the service fails leaves unknown, is not tried again, and the file or `refresh` ends it", async (t) => {
  const clock = testClock();
  let answers;
  const { fake, list, told, reads, state, word } = await watched(t, undefined, (fake) => (answers = timed(fake, clock)));
  await until(() => told.length > 0, "the first value");
  // The service starts again: the file goes, and the one reading fails.
  state.end = (call) => call.fail("Failed");
  const lines = [];
  t.mock.method(process.stderr, "write", (line) => lines.push(line) && true);
  fake.restart();
  await until(() => told.at(-1) === "unknown", "unknown");
  assert.deepEqual([reads(), clock.waiting()], [2, []], "no try waits");
  state.end = undefined;
  word(41);
  await until(() => told.at(-1) === 41, "back at the file's word, with the number that was held");
  state.end = (call) => call.fail("Failed");
  await answers.refresh();
  assert.equal(current(list).kind, "unknown");
  state.end = undefined;
  await answers.refresh();
  assert.equal(current(list).value.revision, 41);
  assert.ok(lines.length > 0 && lines.every((line) => !line.includes(MAPS)), "no app's name in a log");
});

test("a reading that is closed with no answer comes back by itself, after 1, 2 and 4 s", async (t) => {
  const clock = testClock();
  let answers;
  const { list, told, reads, state } = await watched(t, undefined, (fake) => (answers = timed(fake, clock)));
  await until(() => told.length > 0, "the first value");
  let closed = 3;
  state.end = (call) => {
    if (closed-- > 0) return call.close();
    state.end = undefined;
    call.answer({ apps: [], revision: 50 });
  };
  t.mock.method(process.stderr, "write", () => true);
  await answers.refresh();
  assert.equal(current(list).kind, "unknown");
  // Nothing more is said by the file.
  for (const ms of [1000, 2000, 4000]) {
    await until(() => clock.waiting().length > 0, "a try that waits");
    assert.deepEqual(clock.waiting(), [ms]);
    clock.advance(ms);
  }
  await until(() => current(list).kind === "value", "the list by itself");
  assert.equal(current(list).value.revision, 50);
  assert.equal(reads(), 5);
  // It was read: the next one that is closed waits 1 s again.
  state.end = (call) => call.close();
  await answers.refresh();
  await until(() => clock.waiting().length > 0, "a try that waits");
  assert.deepEqual(clock.waiting(), [1000]);
});

test("no service at all is `noService`, never an empty list", async (t) => {
  const { told } = await watched(t, {}, (fake) => answersAt(`${fake.path}-not-there`, fake.folder));
  await until(() => told.length === 1, "a word");
  assert.deepEqual(told, ["noService"]);
});

test("after the end nothing is read or told", async (t) => {
  const { fake, told, reads, stop, settled } = await watched(t);
  await settled();
  stop();
  fake.forget(MAPS);
  await fake.answers.refresh();
  await pause(QUIET_MS);
  assert.deepEqual([told, reads()], [[41], 1]);
});

test("a watch that ends during a reading settles that reading's refresh", async (t) => {
  const { fake, state, reads, settled, stop } = await watched(t);
  await settled();
  // Held open: the call is never answered.
  state.end = () => {};
  const before = reads();
  let isOver = false;
  void fake.answers.refresh().then(() => { isOver = true; });
  await until(() => reads() > before, "the reading");
  stop();
  await pause(500);
  assert.equal(isOver, true);
});
