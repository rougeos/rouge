// The one rule of when a press on something that came by itself counts (src/inSight.ts).
import assert from "node:assert/strict";
import { test } from "node:test";
import { countsFrom, IN_SIGHT } from "../src/inSight.ts";

const down = (at, isRepeat = false) => ({ at, isRepeat });

test("a press counts from the moment on, by when it went down", () => {
  const from = 1000 + IN_SIGHT;
  assert.equal(IN_SIGHT, 500);
  assert.equal(countsFrom(down(from - 1), from), false);
  assert.equal(countsFrom(down(from), from), true);
});

test("nothing counts off the screen, with no time, or from a held key", () => {
  assert.equal(countsFrom(down(5000), undefined), false);
  assert.equal(countsFrom(undefined, 1000), false);
  assert.equal(countsFrom(down(5000, true), 1000), false);
});
