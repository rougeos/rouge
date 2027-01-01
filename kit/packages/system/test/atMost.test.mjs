// At most so many at once (src/atMost.ts): the order of the turns, and what a signal takes out.
import { test } from "node:test";
import assert from "node:assert/strict";
import { atMost } from "../src/atMost.ts";

const settled = () => new Promise((resolve) => setImmediate(resolve));

/** Asks for a place; what it got is in `got` under `name`. */
const asker = (places, got) => (name, signal) => void places.take(signal).then((done) => got.set(name, done));

test("two at once, and the rest in the order they asked", async () => {
  const got = new Map();
  const ask = asker(atMost(2), got);
  for (const name of ["a", "b", "c", "d"]) ask(name);
  await settled();
  assert.deepEqual([...got.keys()], ["a", "b"]);
  got.get("b")();
  await settled();
  assert.deepEqual([...got.keys()], ["a", "b", "c"]);
  got.get("a")();
  await settled();
  assert.deepEqual([...got.keys()], ["a", "b", "c", "d"]);
});

test("a place given back twice is one place", async () => {
  const got = new Map();
  const ask = asker(atMost(1), got);
  for (const name of ["a", "b", "c"]) ask(name);
  await settled();
  got.get("a")();
  got.get("a")();
  await settled();
  assert.deepEqual([...got.keys()], ["a", "b"]);
});

test("one that waits leaves when its signal aborts, and the next has its turn", async () => {
  const got = new Map();
  const ask = asker(atMost(1), got);
  const leaving = new AbortController();
  ask("a");
  ask("b", leaving.signal);
  ask("c");
  leaving.abort();
  await settled();
  assert.deepEqual([got.has("b"), got.get("b"), got.has("c")], [true, undefined, false]);
  got.get("a")();
  await settled();
  assert.equal(typeof got.get("c"), "function");
});

test("an abort after the turn keeps the place until it is given back", async () => {
  const got = new Map();
  const ask = asker(atMost(1), got);
  const over = new AbortController();
  ask("a", over.signal);
  await settled();
  over.abort();
  ask("b");
  await settled();
  assert.equal(got.has("b"), false);
  got.get("a")();
  await settled();
  assert.equal(got.has("b"), true);
});

test("one that has aborted takes no place, and a place given back with none waiting is free", async () => {
  const places = atMost(1);
  assert.equal(await places.take(AbortSignal.abort()), undefined);
  const done = await places.take();
  done();
  assert.equal(typeof (await places.take()), "function");
});

test("a limit is a whole number from 1", () => {
  for (const limit of [0, -1, 1.5, Number.NaN]) assert.throws(() => atMost(limit), RangeError);
});
