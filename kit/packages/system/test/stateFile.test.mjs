// The wait for a state file to be read again, which a call's end goes through (src/stateFile.ts). The
// follower itself is checked with what follows it (network.test.mjs, accountsList.test.mjs). Run with
// Node's type stripping.
import { mock, test } from "node:test";
import assert from "node:assert/strict";
import { followStateFile, reread } from "../src/stateFile.ts";

const turns = async () => {
  for (let n = 0; n < 20; n++) await new Promise(setImmediate);
};

function track(promise) {
  const it = { isOver: false };
  void promise.then(() => { it.isOver = true; });
  return it;
}

test("waits for every follower, and two seconds at the most", async (t) => {
  mock.timers.enable({ apis: ["setTimeout"] });
  t.after(() => mock.timers.reset());
  let read;
  const slow = { refresh: () => new Promise((resolve) => { read = resolve; }) };
  const quick = { refresh: () => Promise.resolve() };

  const both = track(reread([quick, slow]));
  await turns();
  assert.equal(both.isOver, false);
  read();
  await turns();
  assert.equal(both.isOver, true);

  const hung = track(reread([quick, slow]));
  await turns();
  mock.timers.tick(1999);
  await turns();
  assert.equal(hung.isOver, false);
  mock.timers.tick(1);
  await turns();
  assert.equal(hung.isOver, true);
});

test("with nothing that follows the file there is nothing to wait for", async () => {
  const none = track(reread(new Set()));
  await turns();
  assert.equal(none.isOver, true);
});

test("a watch that ends during a reading settles that reading's refresh", async (t) => {
  let isHeld = false;
  const { stat } = process.getBuiltinModule("node:fs/promises");
  const held = mock.method(process.getBuiltinModule("node:fs/promises"), "stat", (...args) => (isHeld ? new Promise(() => {}) : stat(...args)));
  t.after(() => held.mock.restore());
  const followed = followStateFile({ file: "/nonexistent/state", maxBytes: 10, read: (text) => text }, () => {}, () => {}, () => {});
  await followed.refresh();
  isHeld = true;
  const asked = track(followed.refresh());
  await turns();
  assert.equal(asked.isOver, false);
  followed.end();
  await turns();
  assert.equal(asked.isOver, true);
});
