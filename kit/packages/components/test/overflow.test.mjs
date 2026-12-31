// The picture checks' rule for a declared viewport (checks.mjs, VIEWPORT_PREFIX: the desktop
// prototypes' ScreenMask showing a strip of a taller screen, T313), in its two uses. overflow():
// a node that reaches outside the stage is reported, except what a scroll view holds beyond its
// edges and what a declared viewport hides; what a viewport cuts is judged by its drawn part.
// nodes(), the controls measured: one a declared viewport hides is skipped and counted, one it
// cuts is measured. An ordinary box that clips its content declares nothing, so a label it cuts
// off at the stage's edge is still caught and its controls are still measured.
import { test } from "node:test";
import assert from "node:assert/strict";
import { VIEWPORT_PREFIX, coveredRows, nodes, overflow, rowCentring } from "./checks.mjs";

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

// The measurement of controls (nodes()) follows the same rule: a control wholly outside the
// declared viewport it lies in is not measured, and counted; one the viewport cuts is measured.

/** A stage holding a box at [20, 20, 360, 120] with `id`, a screen in it, and in the screen a
 *  button under the box (y 300), one cut by its edge (y 130) and one inside it (y 40). */
const controls = (id) => ({
  role: "group",
  bounds: STAGE,
  children: [{
    id,
    role: "group",
    bounds: [20, 20, 360, 120],
    children: [{
      id: "screen-bezel",
      role: "group",
      bounds: [20, 20, 360, 800],
      children: [
        { id: "under", role: "button", bounds: [40, 300, 24, 24] },
        { id: "cut", role: "button", bounds: [80, 130, 24, 24] },
        { id: "inside", role: "button", bounds: [120, 40, 24, 24] },
      ],
    }],
  }],
});

test("a control wholly hidden by a declared viewport is not measured, and counted", () => {
  const measured = nodes(controls(`${VIEWPORT_PREFIX}screen`));
  assert.deepEqual(measured.map((n) => n.id), ["cut", "inside"]);
  assert.equal(measured.hidden, 1);
});

test("a control an ordinary clipping box hides is measured as before", () => {
  const measured = nodes(controls("box"));
  assert.deepEqual(measured.map((n) => n.id), ["under", "cut", "inside"]);
  assert.equal(measured.hidden, 0);
});

test("a label wholly hidden by a declared viewport is not held to its control's center line", () => {
  const row = (id) => ({ role: "row", bounds: [0, 0, 200, 24], children: [
    { role: "group", id, bounds: [0, 4, 120, 16], children: [
      { role: "text", label: "Unavailable", bounds: [0, 20, 60, 16] },
      { role: "button", label: "Remove", bounds: [80, 4, 16, 16] },
    ] },
  ] });
  assert.equal(rowCentring(row(`${VIEWPORT_PREFIX}word`)).length, 0);
  assert.equal(rowCentring(row("box")).length, 1);
});

test("a label is held to a control in its own row, not to one in another", () => {
  const panel = (y) => ({ role: "group", bounds: STAGE, children: [
    { role: "text", label: "Garden plan", bounds: [120, y, 80, 16] },
    { role: "group", label: "Thumbnails", bounds: [0, 38, 100, 160], children: [{ role: "button", bounds: [10, 50, 80, 100] }] },
  ] });
  assert.equal(rowCentring(panel(11)).length, 0);
  assert.equal(rowCentring(panel(60)).length, 1);
});

test("a list row under a panel drawn after it is told apart, and one beside it is not", () => {
  const row = (id, y) => ({ id, role: "option", bounds: [0, y, 200, 24] });
  const panel = { role: "group", label: "Quick Look", bounds: [150, 30, 200, 100], children: [row("inside", 40)] };
  const list = { role: "listbox", bounds: [0, 0, 200, 150], children: [row("above", 0), row("under", 24), row("below", 130)] };
  const covered = (...children) => [...coveredRows({ role: "group", bounds: STAGE, children })].map((n) => n.id);
  assert.deepEqual(covered(list, panel), ["under"]);
  assert.deepEqual(covered(panel, list), []);
});
