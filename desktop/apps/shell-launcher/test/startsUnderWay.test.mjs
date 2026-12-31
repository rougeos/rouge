// What the launcher has asked to start and not been answered on (startsUnderWay.ts).
import assert from "node:assert/strict";
import test from "node:test";
import { noteStart, startUnderWay, watchFailedStarts } from "../src/startsUnderWay.ts";

test("a start is under way until it is answered, also by an error", async () => {
  for (const settle of ["resolve", "reject"]) {
    const handles = {};
    const asked = new Promise((resolve, reject) => Object.assign(handles, { resolve, reject }));
    asked.catch(() => {});
    noteStart("org.example.A", asked);
    assert.equal(startUnderWay("org.example.A"), asked);
    assert.equal(startUnderWay("org.example.B"), undefined);
    handles[settle]({ kind: "started" });
    await new Promise(setImmediate);
    assert.equal(startUnderWay("org.example.A"), undefined);
  }
});

test("the answer to an earlier press leaves a later one under way", async () => {
  let first;
  noteStart("org.example.A", new Promise(resolve => (first = resolve)));
  const second = new Promise(() => {});
  noteStart("org.example.A", second);
  first({ kind: "started" });
  await new Promise(setImmediate);
  assert.equal(startUnderWay("org.example.A"), second);
});

test("a press that started nothing is told on, and one that may still have is not", async () => {
  const failed = [];
  const stop = watchFailedStarts(id => failed.push(id));
  for (const kind of ["started", "activated", "canceled", "noAnswer", "appMissing", "refused", "startFailed"]) {
    noteStart(`org.example.${kind}`, Promise.resolve({ kind }));
  }
  noteStart("org.example.error", Promise.reject(new Error("no answer at all")));
  await new Promise(setImmediate);
  assert.deepEqual(failed, ["org.example.refused", "org.example.startFailed", "org.example.error"]);

  // Of two presses the later one's answer counts.
  let first;
  noteStart("org.example.A", new Promise(resolve => (first = resolve)));
  noteStart("org.example.A", Promise.resolve({ kind: "started" }));
  first({ kind: "startFailed" });
  await new Promise(setImmediate);
  stop();
  noteStart("org.example.B", Promise.resolve({ kind: "startFailed" }));
  await new Promise(setImmediate);
  assert.equal(failed.length, 3);
});
