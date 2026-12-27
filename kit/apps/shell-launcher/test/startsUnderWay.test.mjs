// What the launcher has asked to start and not been answered on (startsUnderWay.ts).
import assert from "node:assert/strict";
import test from "node:test";
import { noteStart, startUnderWay } from "../src/startsUnderWay.ts";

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
