// The split view's widths as arithmetic (src/split-widths.ts): the room there is, who gives way in a
// window too narrow, and a pane's limits. That the layout draws these is a behaviour check.
import { test } from "node:test";
import assert from "node:assert/strict";
import { drawnWidths, widthLimits } from "../src/split-widths.ts";

const side = { width: 300, minWidth: 160 }, list = { width: 300, minWidth: 220, maxWidth: 480 }, rest = { minWidth: 320 };

test("with room, the preferred widths; without, the pane beside the rest gives way first", () => {
  assert.deepEqual(drawnWidths([side, rest], 900), [300, 600]);
  assert.deepEqual(drawnWidths([side, rest], 560), [240, 320]);
  assert.deepEqual(drawnWidths([side, rest], 400), [160, 320]);
  assert.deepEqual(drawnWidths([side, list, rest], 1000), [300, 300, 400]);
  assert.deepEqual(drawnWidths([side, list, rest], 870), [300, 250, 320]);
  assert.deepEqual(drawnWidths([side, list, rest], 800), [260, 220, 320]);
  assert.deepEqual(drawnWidths([{ ...side, isCollapsed: true }, list, rest], 900), [0, 300, 600]);
});

test("a pane grows by what the rest can spare, and never past its own limit", () => {
  assert.deepEqual(widthLimits([side, rest], 0, 900), { width: 300, min: 160, max: 580 });
  assert.deepEqual(widthLimits([side, rest], 0, 560), { width: 240, min: 160, max: 240 });
  assert.deepEqual(widthLimits([side, list, rest], 1, 2000), { width: 300, min: 220, max: 480 });
  assert.deepEqual(widthLimits([side, rest], 0, Infinity), { width: 300, min: 160, max: Infinity });
});
