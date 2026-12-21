// The picture checks' overflow rule (checks.mjs, overflow()): a node that reaches outside the
// stage is reported, except what a scroll view or a declared viewport (VIEWPORT_PREFIX, the
// desktop prototypes' ScreenMask showing a strip of a taller screen, T313) holds beyond its own
// edges. An ordinary box that clips its content declares nothing, so a label it cuts off at the
// stage's edge is still caught.
import { test } from "node:test";
import assert from "node:assert/strict";
import { VIEWPORT_PREFIX, overflow } from "./checks.mjs";

const STAGE = [0, 0, 400, 200];

/** A stage holding one box at [20, 20, 360, 120] with `id`, and in it a 360 by 800 screen whose
 *  label sits at y 300, under the box's edge and the stage's. */
const strip = (id, role = "group") => ({
  role: "group",
  bounds: STAGE,
  children: [{
    id,
    role,
    bounds: [20, 20, 360, 120],
    children: [{
      id: "screen-bezel",
      role: "group",
      bounds: [20, 20, 360, 800],
      children: [{ role: "text", label: "Under the strip", bounds: [40, 300, 120, 16] }],
    }],
  }],
});

test("a declared viewport clips what it holds, like a scroll view", () => {
  assert.deepEqual(overflow(strip(`${VIEWPORT_PREFIX}screen`)), []);
  assert.deepEqual(overflow(strip("list", "scroll")), []);
});

test("an ordinary box that clips its content declares nothing: what it cuts off is reported", () => {
  const out = overflow(strip("box"));
  assert.deepEqual(out.map((n) => n.id ?? n.label), ["screen-bezel", "Under the strip"]);
});

test("a label cut off by the stage inside an ordinary box is reported", () => {
  const tree = {
    role: "group",
    bounds: STAGE,
    children: [{ id: "box", role: "group", bounds: [300, 20, 100, 40], children: [{ role: "text", label: "A long label", bounds: [310, 30, 140, 16] }] }],
  };
  assert.deepEqual(overflow(tree).map((n) => n.label), ["A long label"]);
});

test("a declared viewport is itself judged against the stage", () => {
  const tree = { role: "group", bounds: STAGE, children: [{ id: `${VIEWPORT_PREFIX}screen`, role: "group", bounds: [20, 20, 360, 400], children: [] }] };
  assert.deepEqual(overflow(tree).map((n) => n.id), [`${VIEWPORT_PREFIX}screen`]);
});
