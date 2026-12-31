import assert from "node:assert/strict";
import { test } from "node:test";
import { finishPersonalSetup } from "../src/finishPersonalSetup.ts";

const due = { id: "first", revision: 7, isSignedIn: true, isPersonalSetupDue: true, may: ["change"] };
const finished = { ...due, revision: 8, isPersonalSetupDue: false };
const value = own => ({ kind: "value", value: { own } });
const unknown = { kind: "unknown" };
const lost = async () => { throw new Error("Connection closed"); };

async function finish({ shown = due, before = value(due), after = value(finished), answer = { kind: "done", revision: 8 } } = {}) {
  const call = new AbortController();
  const steps = [];
  const readings = [before, after];
  const accounts = {
    read: async () => {
      steps.push("read");
      const next = readings.shift();
      return typeof next === "function" ? next(call) : next;
    },
  };
  const service = {
    change: async (edit, options) => {
      steps.push({ edit, hasSignal: options?.signal === call.signal });
      return typeof answer === "function" ? answer(call) : answer;
    },
  };
  const result = await finishPersonalSetup(shown, accounts, service, call.signal);
  return { result, steps };
}

const once = ["read", { edit: { revision: 7, isPersonalSetupDue: false }, hasSignal: true }, "read"];

test("Finish clears just the flag, then checks the same person's account", async () => {
  assert.deepEqual(await finish(), { result: "done", steps: once });
  assert.deepEqual(await finish({ after: value({ ...finished, revision: 9 }) }), { result: "done", steps: once });
  assert.deepEqual(await finish({ before: value(finished) }), { result: "done", steps: ["read"] });
  assert.deepEqual(await finish({ shown: finished, before: value(finished) }), { result: "done", steps: ["read"] });
});

test("a stale confirmation, lost permission or unreadable account cannot send a change", async () => {
  for (const [before, result] of [
    [value({ ...due, id: "another" }), "changed"],
    [value({ ...due, isSignedIn: false }), "changed"],
    [value({ ...due, revision: 8 }), "changed"],
    [value({ ...due, may: [] }), "refused"],
    [value({ ...finished, revision: 7 }), "unknown"],
    [unknown, "unknown"],
    [lost, "unknown"],
  ]) {
    assert.deepEqual(await finish({ before }), { result, steps: ["read"] });
  }
  assert.deepEqual(await finish({ shown: { ...due, may: [] } }), { result: "refused", steps: ["read"] });
  assert.deepEqual(await finish({ shown: finished }), { result: "changed", steps: ["read"] });
});

test("a success reply alone cannot end setup", async () => {
  for (const after of [
    unknown, lost, value(due), value({ ...finished, id: "another" }), value({ ...finished, isSignedIn: undefined }),
    value({ ...finished, revision: 7 }), value({ ...due, revision: 9 }),
  ]) {
    assert.deepEqual(await finish({ after }), { result: "unknown", steps: once });
  }
  assert.deepEqual(await finish({ answer: { kind: "done", revision: 9 } }), { result: "unknown", steps: once });
});

test("a lost reply needs a newer confirmed row and never repeats the change", async () => {
  for (const answer of [lost, { kind: "notKnown" }]) {
    assert.deepEqual(await finish({ answer }), { result: "done", steps: once });
    for (const after of [unknown, value(due), value({ ...finished, revision: 6 })]) {
      assert.deepEqual(await finish({ answer, after }), { result: "unknown", steps: once });
    }
  }
});

test("refusals leave setup open unless another change already finished it", async () => {
  const answer = { kind: "refused", reason: "changed" };
  assert.deepEqual(await finish({ answer }), { result: "done", steps: once });
  assert.deepEqual(await finish({ answer, after: value({ ...due, revision: 8 }) }), { result: "changed", steps: once });
  const older = { kind: "refused", reason: "notYet" };
  assert.deepEqual(await finish({ answer: older, after: value(due) }), { result: "refused", steps: once });
});

test("closing during a read prevents dispatch or discards a late confirmation", async () => {
  const cancel = reading => call => {
    call.abort();
    return reading;
  };
  assert.deepEqual(await finish({ before: cancel(value(due)) }), { result: "unknown", steps: ["read"] });
  assert.deepEqual(await finish({ answer: cancel({ kind: "done", revision: 8 }) }), { result: "unknown", steps: once.slice(0, 2) });
  assert.deepEqual(await finish({ after: cancel(value(finished)) }), { result: "unknown", steps: once });
});
