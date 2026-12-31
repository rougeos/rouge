// The dock's settled sizes, and what it does with more apps than fit (T780).
import assert from "node:assert/strict";
import test from "node:test";
import { EDGE, END_SEPARATOR, layoutDock, metricsFor, reservedHeight, SEPARATOR, surfaceHeight } from "../src/dockGeometry.ts";

const keys = count => ["launcher", SEPARATOR, ...Array.from({ length: count }, (_, i) => `app-${i}`)];

test("the two sizes are the settled ones", () => {
  assert.deepEqual(metricsFor("regular", keys(5), 1280), { tile: 48, gap: 12, inset: 12, radius: 23 });
  assert.deepEqual(metricsFor("small", keys(5), 1280), { tile: 40, gap: 10, inset: 10, radius: 19 });
  assert.deepEqual([reservedHeight("regular"), reservedHeight("small")], [81, 69]);
});

test("what is reserved ends a point over the dock's drawn edge, and the surface has room for a name over that edge", () => {
  for (const size of ["regular", "small"]) {
    const drawn = EDGE + layoutDock(keys(2), metricsFor(size, keys(2), 1280)).height;
    assert.equal(reservedHeight(size), drawn + 1, size);
    assert.ok(surfaceHeight(size) >= drawn + 34, size);
  }
});

test("each item is a gap after the one before, with the same room at both ends", () => {
  const { width, height, starts } = layoutDock(keys(2), metricsFor("regular", keys(2), 1280));
  assert.deepEqual([...starts.values()], [12, 72, 85, 145]);
  assert.deepEqual([width, height], [145 + 48 + 12, 72]);
});

test("with more than fit, the tiles are the largest that do, and the room kept is the same", () => {
  const many = keys(30);
  const metrics = metricsFor("regular", many, 1280);
  assert.ok(metrics.tile < 48);
  assert.ok(layoutDock(many, metrics).width <= 1280 - 2 * EDGE);
  const larger = { tile: metrics.tile + 1, gap: Math.round((metrics.tile + 1) / 4), inset: Math.round((metrics.tile + 1) / 4), radius: 0 };
  assert.ok(layoutDock(many, larger).width > 1280 - 2 * EDGE);
  assert.equal(metricsFor("regular", keys(500), 1280).tile, 16);
});

test("the folders and the minimized windows stand after a line of their own, with the same room (T774, T2390)", () => {
  const all = ["launcher", SEPARATOR, "app", END_SEPARATOR, "folder"];
  const { width, starts } = layoutDock(all, metricsFor("regular", all, 1280));
  assert.deepEqual([...starts.values()], [12, 72, 85, 145, 158]);
  assert.equal(width, 158 + 48 + 12);
});
