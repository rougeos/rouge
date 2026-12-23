// The resize areas entry's window manager (resize-areas/windows.ts; T448): a press in each of the
// eight areas, as the rule names it, resizes the edges it names and no other, the window keeping
// its least size; a press 5 points outside an edge starts nothing; the bar moves the window. As
// the entry's window does it (resizableWindow.tsx): the rule at the press, then the travel.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { BOTTOM, DEFAULT_GRIPS, LEFT, RIGHT, TOP, grip } from "../resize-areas/grips.ts";
import { MIN_H, MIN_W, WINDOW_RADIUS, moved, resized } from "../resize-areas/windows.ts";

const RECT = { x: 100, y: 100, w: 340, h: 240 };
// A point of the desk: the window's part there, as the entry asks it (from the window's corner).
const partAt = (x, y) => grip(DEFAULT_GRIPS, { x: 0, y: 0, w: RECT.w, h: RECT.h }, WINDOW_RADIUS, undefined, true, { x: x - RECT.x, y: y - RECT.y });
const { x: X0, y: Y0 } = RECT;
const [X1, Y1] = [X0 + RECT.w, Y0 + RECT.h];
const [MX, MY] = [X0 + RECT.w / 2, Y0 + RECT.h / 2];

// Each area and points in it: 2 points outside an edge's middle and 1 inside; at a corner, its
// notch (inside the rectangle, outside the curve), 2 points outside an edge 12 along it from the
// corner, and 9 in on the diagonal (5.8 points inside the curve, just inside `corner_inside`).
const AREAS = [
  ["top", TOP, [[MX, Y0 - 2], [MX, Y0 + 1]]],
  ["bottom", BOTTOM, [[MX, Y1 + 2], [MX, Y1 - 1]]],
  ["left", LEFT, [[X0 - 2, MY], [X0 + 1, MY]]],
  ["right", RIGHT, [[X1 + 2, MY], [X1 - 1, MY]]],
  ["top left", TOP | LEFT, [[X0 + 1, Y0 + 1], [X0 + 12, Y0 - 2], [X0 + 9, Y0 + 9]]],
  ["top right", TOP | RIGHT, [[X1 - 1, Y0 + 1], [X1 - 12, Y0 - 2], [X1 - 9, Y0 + 9]]],
  ["bottom left", BOTTOM | LEFT, [[X0 + 1, Y1 - 1], [X0 + 12, Y1 + 2], [X0 + 9, Y1 - 9]]],
  ["bottom right", BOTTOM | RIGHT, [[X1 - 1, Y1 - 1], [X1 - 12, Y1 + 2], [X1 - 9, Y1 - 9]]],
];

test("a drag from each of the eight areas moves the edges it names, and only those", () => {
  for (const [name, edges, points] of AREAS) {
    for (const [x, y] of points) {
      const part = partAt(x, y);
      assert.deepEqual(part, { kind: "edges", edges }, `${name} at ${x},${y}`);
      const r = resized(RECT, part.edges, 30, 20);
      const at = { left: r.x, top: r.y, right: r.x + r.w, bottom: r.y + r.h };
      assert.equal(at.left, (edges & LEFT) ? X0 + 30 : X0, `${name}: the left edge`);
      assert.equal(at.right, (edges & RIGHT) ? X1 + 30 : X1, `${name}: the right edge`);
      assert.equal(at.top, (edges & TOP) ? Y0 + 20 : Y0, `${name}: the top edge`);
      assert.equal(at.bottom, (edges & BOTTOM) ? Y1 + 20 : Y1, `${name}: the bottom edge`);
    }
  }
});

test("a press 5 points outside, anywhere round the window, starts nothing", () => {
  for (let t = 0; t <= 40; t++) {
    const f = t / 40;
    for (const [x, y] of [[X0 - 5, Y0 + f * RECT.h], [X1 + 5, Y0 + f * RECT.h], [X0 + f * RECT.w, Y0 - 5], [X0 + f * RECT.w, Y1 + 5]]) {
      assert.equal(partAt(x, y), undefined, `${x},${y}`);
    }
  }
});

test("a resize keeps the least size, the edge across from it still", () => {
  assert.deepEqual(resized(RECT, LEFT, 1000, 0), { x: X1 - MIN_W, y: Y0, w: MIN_W, h: RECT.h });
  assert.deepEqual(resized(RECT, TOP | RIGHT, -1000, 1000), { x: X0, y: Y1 - MIN_H, w: MIN_W, h: MIN_H });
  assert.deepEqual(resized(RECT, BOTTOM, 0, 10.6), { ...RECT, h: RECT.h + 11 }, "in whole points");
});

test("the bar moves the window, which stays on the desk", () => {
  assert.deepEqual(moved(RECT, 40.4, -30), { ...RECT, x: X0 + 40, y: Y0 - 30 });
  assert.equal(moved(RECT, 0, -1000).y, 0);
});

test("the windows' radius is the frame's", () => {
  const context = readFileSync(new URL("../../../packages/components/src/window-context.ts", import.meta.url), "utf8");
  assert.equal(Number(context.match(/export const WINDOW_RADIUS = ([0-9.]+);/)?.[1]), WINDOW_RADIUS);
});
