// Where the person and the field stand on displays of different heights (T1618).
import assert from "node:assert/strict";
import { test } from "node:test";
import { barInset, clockTop, PROMPT, promptTop } from "../src/places.ts";

const BLOCK = PROMPT.person + PROMPT.gap + PROMPT.field + PROMPT.message;

test("the line under the field ends as far above the lower edge as the time starts below the upper", () => {
  for (const h of [900, 1080, 1440, 1692]) {
    assert.equal(h - (promptTop(h, BLOCK) + BLOCK), clockTop(h), `on ${h}`);
  }
});

test("on a low screen the block starts below the time", () => {
  assert.equal(promptTop(430, BLOCK), clockTop(430) + 144);
});

test("lower still, it stays on the screen", () => {
  assert.equal(promptTop(380, BLOCK) + BLOCK, 380);
});

test("the bar keeps clear of rounded corners", () => {
  assert.deepEqual([0, 16, 22].map(barInset), [24, 34, 37]);
});
