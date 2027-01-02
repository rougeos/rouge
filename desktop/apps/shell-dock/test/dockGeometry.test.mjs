// The dock's settled sizes, and what it does with more apps than fit (T780).
import assert from "node:assert/strict";
import test from "node:test";
import { EDGE, END_SEPARATOR, layoutDock, metricsFor, metricsOf, reservedHeight, SEPARATOR, surfaceHeight } from "../src/dockGeometry.ts";

const keys = count => ["launcher", SEPARATOR, ...Array.from({ length: count }, (_, i) => `app-${i}`)];

test("at 48 and at 40 the sizes are the settled ones, and each point between the ends has its own", () => {
  assert.deepEqual(metricsFor(48, keys(5), 1280), { tile: 48, gap: 12, inset: 12, radius: 23 });
  assert.deepEqual(metricsFor(40, keys(5), 1280), { tile: 40, gap: 10, inset: 10, radius: 19 });
  assert.deepEqual([32, 40, 48, 72].map(reservedHeight), [57, 69, 81, 117]);
  for (let size = 33; size <= 72; size++) {
    assert.ok(reservedHeight(size) > reservedHeight(size - 1), `${size}`);
  }
});

test("what is reserved ends a point over the dock's drawn edge, and the one surface has room for a name over the largest", () => {
  assert.equal(surfaceHeight(), 152);
  for (const size of [32, 40, 48, 72]) {
    const drawn = EDGE + layoutDock(keys(2), metricsFor(size, keys(2), 1280)).height;
    assert.equal(reservedHeight(size), drawn + 1, `${size}`);
    assert.ok(surfaceHeight() >= drawn + 34, `${size}`);
  }
});

test("each item is a gap after the one before, with the same room at both ends", () => {
  const { width, height, starts } = layoutDock(keys(2), metricsFor(48, keys(2), 1280));
  assert.deepEqual([...starts.values()], [12, 72, 85, 145]);
  assert.deepEqual([width, height], [145 + 48 + 12, 72]);
});

test("with more than fit, the tiles are the largest that do, and the room follows them", () => {
  const many = keys(30);
  const metrics = metricsFor(48, many, 1280);
  assert.ok(metrics.tile < 48);
  assert.ok(layoutDock(many, metrics).width <= 1280 - 2 * EDGE);
  assert.ok(layoutDock(many, metricsOf(metrics.tile + 1)).width > 1280 - 2 * EDGE);
  assert.equal(reservedHeight(metrics.tile), EDGE + layoutDock(many, metrics).height + 1);
});

test("none leaves the screen, however many there are", () => {
  for (const width of [1280, 1440]) {
    for (const count of [15, 25, 40, 80, 200]) {
      for (const size of [32, 48, 72]) {
        const row = keys(count);
        assert.ok(layoutDock(row, metricsFor(size, row, width)).width <= width - 2 * EDGE, `${count} at ${size} on ${width}`);
      }
    }
  }
});

test("the folders and the minimized windows stand after a line of their own, with the same room (T774, T2390)", () => {
  const all = ["launcher", SEPARATOR, "app", END_SEPARATOR, "folder"];
  const { width, starts } = layoutDock(all, metricsFor(48, all, 1280));
  assert.deepEqual([...starts.values()], [12, 72, 85, 145, 158]);
  assert.equal(width, 158 + 48 + 12);
});
