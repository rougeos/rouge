// Where a key takes the selection in the launcher's grid (src/gridKeys.ts): pages of 5 by 4.
import { test } from "node:test";
import assert from "node:assert/strict";
import { moveInGrid, pageCount } from "../src/gridKeys.ts";

test("with nothing selected, a key selects the page's first cell, and Up nothing", () => {
  for (const key of ["ArrowDown", "ArrowLeft", "ArrowRight"]) assert.equal(moveInGrid(-1, key, 45, 1), 20);
  assert.equal(moveInGrid(-1, "ArrowUp", 45, 1), -1);
  assert.equal(moveInGrid(-1, "Home", 45, 1), 0);
  assert.equal(moveInGrid(-1, "End", 45, 1), 44);
  assert.equal(moveInGrid(-1, "ArrowDown", 0, 0), -1);
});

test("Left and Right walk on over the rows and the pages", () => {
  assert.equal(moveInGrid(4, "ArrowRight", 45, 0), 5);
  assert.equal(moveInGrid(19, "ArrowRight", 45, 0), 20);
  assert.equal(moveInGrid(20, "ArrowLeft", 45, 1), 19);
  assert.equal(moveInGrid(0, "ArrowLeft", 45, 0), 0);
  assert.equal(moveInGrid(44, "ArrowRight", 45, 2), 44);
});

test("Up and Down keep the column on the page; Up leaves the first row for the field", () => {
  assert.equal(moveInGrid(7, "ArrowDown", 45, 0), 12);
  assert.equal(moveInGrid(17, "ArrowDown", 45, 0), 17);
  assert.equal(moveInGrid(12, "ArrowUp", 45, 0), 7);
  assert.equal(moveInGrid(3, "ArrowUp", 45, 0), -1);
  assert.equal(moveInGrid(22, "ArrowUp", 45, 1), -1);
  // A shorter last row: its last cell. From it, no further.
  assert.equal(moveInGrid(4, "ArrowDown", 8, 0), 7);
  assert.equal(moveInGrid(7, "ArrowDown", 8, 0), 7);
});

test("Page Up and Page Down keep the place on the page", () => {
  assert.equal(moveInGrid(7, "PageDown", 45, 0), 27);
  assert.equal(moveInGrid(38, "PageDown", 45, 1), 44);
  assert.equal(moveInGrid(27, "PageUp", 45, 1), 7);
  assert.equal(moveInGrid(7, "PageUp", 45, 0), 0);
  assert.deepEqual([0, 20, 21, 45].map(pageCount), [1, 1, 2, 3]);
});
