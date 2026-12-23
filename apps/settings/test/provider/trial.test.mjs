// From a workspace with installed dependencies, run node --test apps/settings/test/provider/trial.test.mjs
import assert from "node:assert/strict";
import { test } from "node:test";
import { openSession } from "./session.mjs";

async function start(t, scenario) {
  const states = [];
  let next = Promise.withResolvers();
  const session = openSession(state => {
    states.push(state);
    next.resolve(state);
    next = Promise.withResolvers();
  }, scenario, scenario === "stall" ? 80 : 2000);
  t.after(session.close);
  assert.equal(states[0].status, "loading");
  assert.deepEqual(await next.promise, { revision: 0, isChecked: false, status: "off" });
  return {
    states, close: session.close,
    change(value, revision) {
      session.change(value);
      assert.deepEqual(states.at(-1), { revision, isChecked: value, status: "pending" });
      const count = states.length;
      session.change(value);
      assert.equal(states.length, count);
      return next.promise;
    },
  };
}

test("one mounted root delivers the switch and status in one snapshot per edit", async t => {
  const page = await start(t, "confirm");
  assert.deepEqual(await page.change(true, 0), { revision: 1, isChecked: true, status: "on" });
  assert.deepEqual(await page.change(false, 1), { revision: 2, isChecked: false, status: "off" });
  assert.equal(page.states.length, 6);
});

test("two refusals retain the confirmed value and each advance the revision", async t => {
  const page = await start(t, "refuse");
  assert.deepEqual(await page.change(true, 0), { revision: 1, isChecked: false, status: "refused" });
  assert.deepEqual(await page.change(true, 1), { revision: 2, isChecked: false, status: "refused" });
});

for (const scenario of ["crash", "stall", "invalid", "incompatible", "inconsistent", "stale", "oversize"]) {
  test(scenario + " leaves the last confirmed snapshot intact", async t => {
    const page = await start(t, scenario);
    assert.deepEqual(await page.change(true, 0), { revision: 0, isChecked: false, status: "unavailable" });
  });
}

test("closing during a change isolates a replacement page", async t => {
  const old = await start(t, "confirm");
  old.change(true, 0);
  old.close();
  const current = await start(t, "confirm");
  assert.equal((await current.change(true, 0)).status, "on");
  assert.equal(old.states.length, 3);
});
