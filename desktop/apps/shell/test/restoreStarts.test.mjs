// The rules of starting the last session's apps (restoreStarts.ts), with a made-up feed, made-up
// runs and a clock of the test's own.
//
//     node --test ../desktop/apps/shell/test/restoreStarts.test.mjs
import assert from "node:assert/strict";
import test from "node:test";
import { restoreStarts } from "../src/restoreStarts.ts";

const [A, B, C] = ["org.example.A", "org.example.B", "org.example.C"];
const run = (id, start = `${id}-1`, state = "running") => ({ id, start, state });

/** The program's surroundings: what it started and said, and the runs as the test has them. */
function desktop(first = { runs: [], ends: [] }) {
  const d = { started: [], asked: [], said: [], logged: [], isWatched: false, timers: new Set() };
  let value = first === "unknown" ? { kind: "unknown" } : first === "noService" ? { kind: "noService" } : { kind: "value", value: first };
  let changed = () => {};
  const answers = new Map();
  d.listed = restoreStarts({
    start: (id, isRunning) => {
      (isRunning ? d.asked : d.started).push(id);
      return new Promise((resolve, reject) => answers.set(id, { resolve, reject }));
    },
    say: (word, id) => d.said.push(`${word} ${id.slice(-1)}`),
    log: text => d.logged.push(text),
    watchRuns: onChange => {
      assert.equal(d.isWatched, false, "watched twice");
      d.isWatched = true;
      changed = onChange;
      return { now: () => value, stop: () => (d.isWatched = false) };
    },
    after: (ms, then) => {
      const timer = { ms, then };
      d.timers.add(timer);
      return () => d.timers.delete(timer);
    },
  });
  d.lose = kind => {
    value = { kind };
    if (d.isWatched) changed();
  };
  d.runs = (runs, ends = []) => {
    value = { kind: "value", value: { runs, ends } };
    if (d.isWatched) changed();
  };
  d.answer = async (id, kind) => {
    answers.get(id).resolve(kind);
    await new Promise(setImmediate);
  };
  d.refuse = async id => {
    answers.get(id).reject(new Error("no"));
    await new Promise(setImmediate);
  };
  d.later = () => [...d.timers].forEach(timer => {
    d.timers.delete(timer);
    timer.then();
  });
  return d;
}

test("what is listed is started in the list's order, each once", () => {
  const d = desktop();
  d.listed([B, A]);
  d.listed([B, A]);
  d.listed([B, A, C]);
  assert.deepEqual(d.started, [B, A, C]);
  assert.deepEqual(d.said, []);
});

test("started is said as the unit runs, before the start answers, and once", async () => {
  const d = desktop();
  d.listed([A]);
  d.runs([run(A, "1", "starting")]);
  assert.deepEqual(d.said, ["started A"]);
  await d.answer(A, "started");
  d.runs([run(A, "1")]);
  assert.deepEqual(d.said, ["started A"]);
});

test("with no unit to see, started is said as the start answers, also when nobody knows", async () => {
  const d = desktop("noService");
  d.listed([A, B]);
  await d.answer(A, "started");
  await d.answer(B, "noAnswer");
  assert.deepEqual(d.said, ["started A", "started B"]);
});

test("one that runs already is said to be started, asked as one that runs, and no more is said of it", async () => {
  const d = desktop({ runs: [run(A)], ends: [] });
  d.listed([A, B]);
  assert.deepEqual(d.started, [B]);
  assert.deepEqual(d.asked, [A]);
  assert.deepEqual(d.said, ["started A"]);
  await d.answer(A, "startFailed");
  d.runs([], [{ id: A, start: `${A}-1` }]);
  assert.deepEqual(d.said, ["started A"]);
  assert.deepEqual(d.logged, []);
});

test("one that is still ending is started", () => {
  const d = desktop({ runs: [run(A, "old", "ending")], ends: [] });
  d.listed([A]);
  assert.deepEqual(d.started, [A]);
  d.runs([], [{ id: A, start: "old" }]);
  assert.deepEqual(d.said, []);
});

test("nothing is started before the runs are known", () => {
  const d = desktop("unknown");
  d.listed([A, B]);
  assert.deepEqual(d.started, []);
  d.runs([run(B)]);
  assert.deepEqual(d.started, [A]);
  assert.deepEqual(d.asked, [B]);
  assert.deepEqual(d.said, ["started B"]);
});

test("one that cannot be started is failed, with one line that names no app", async () => {
  for (const kind of ["appMissing", "refused", "startFailed"]) {
    const d = desktop();
    d.listed([A]);
    await d.answer(A, kind);
    assert.deepEqual(d.said, ["failed A"]);
    assert.equal(d.logged.length, 1);
    assert.match(d.logged[0], new RegExp(kind));
    assert.doesNotMatch(d.logged[0], /example/);
  }
  const d = desktop();
  d.listed([A]);
  await d.refuse(A);
  assert.deepEqual(d.said, ["failed A"]);
});

test("one that ends, seen running or only seen to have ended, is failed", async () => {
  const d = desktop();
  d.listed([A, B]);
  d.runs([run(A)]);
  d.runs([], [{ id: B, start: "gone-at-once" }]);
  assert.deepEqual(d.said, ["started A", "failed A", "failed B"]);
  await d.answer(A, "started");
  await d.answer(B, "started");
  assert.deepEqual(d.said, ["started A", "failed A", "failed B"]);
});

test("an end of an earlier start says nothing of this one", () => {
  const d = desktop({ runs: [], ends: [{ id: A, start: "before" }] });
  d.listed([A]);
  d.runs([], [{ id: A, start: "before" }]);
  assert.deepEqual(d.said, []);
});

test("an app is not judged ended by a reading that is not there", async () => {
  for (const kind of ["noService", "unknown"]) {
    const d = desktop();
    d.listed([A]);
    d.runs([run(A)]);
    d.lose(kind);
    assert.deepEqual(d.said, ["started A"], kind);
    await d.answer(A, "started");
    assert.deepEqual(d.said, ["started A"], kind);
  }
});

test("listed again after it was left out, it is started again", async () => {
  const d = desktop();
  d.listed([A]);
  await d.answer(A, "appMissing");
  d.listed([]);
  d.listed([A]);
  assert.deepEqual(d.started, [A, A]);
});

test("the runs are watched only while an app is to be started or may still end", async () => {
  const d = desktop();
  d.listed([]);
  assert.equal(d.isWatched, false);
  d.listed([A]);
  d.runs([run(A)]);
  d.listed([]);
  assert.equal(d.isWatched, true);
  assert.deepEqual([...d.timers].map(t => t.ms), [60_000]);
  d.later();
  assert.equal(d.isWatched, false);
  assert.equal(d.timers.size, 0);
});
