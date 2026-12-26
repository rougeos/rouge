// What a press on the Accessibility tile makes of the two aids (src/aids.ts). One program's life, in
// order: the memory is the module's.
import { test } from "node:test";
import assert from "node:assert/strict";
import { pressedAids } from "../src/aids.ts";

const aids = (isContrastHigh, isMotionReduced) => ({ isContrastHigh, isMotionReduced });

test("with nothing seen on before, a press turns on contrast", () => {
  assert.deepEqual(pressedAids(aids(false, false)), aids(true, false));
});

test("a press turns off what is on, and the next one turns the same back on, however long after", () => {
  assert.deepEqual(pressedAids(aids(false, true)), aids(false, false));
  assert.deepEqual(pressedAids(aids(false, false)), aids(false, true));
  assert.deepEqual(pressedAids(aids(true, true)), aids(false, false));
  assert.deepEqual(pressedAids(aids(false, false)), aids(true, true));
});
