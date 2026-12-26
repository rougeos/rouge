// Where a key takes the selection in the sheet of shortcuts (src/sheetKeys.ts): two parts, the
// app's and the desktop's, each in two columns.
import { test } from "node:test";
import assert from "node:assert/strict";
import { moveInSheet, sheetOf } from "../src/sheetKeys.ts";

const command = (id, menu, isDisabled = false) => ({ id, name: id, place: menu ? [menu] : [], shortcut: "Mod+K", isChecked: undefined, isDisabled });

// The left column: File, f1, f2 (off), f3. The right one: Edit, e1. The desktop's: d1, d2 | d3.
const SHEET = sheetOf(
  [command("f1", "File"), command("f2", "File", true), command("f3", "File"), command("e1", "Edit")],
  [command("d1"), command("d2"), command("d3")],
);

const walk = (from, key) => {
  const seen = [];
  for (let at = from, next = moveInSheet(SHEET, at, key); next !== at; at = next, next = moveInSheet(SHEET, at, key)) seen.push(next);
  return seen;
};

test("with nothing selected, a key selects the first row that can run, and Up nothing", () => {
  for (const key of ["ArrowDown", "ArrowLeft", "ArrowRight"]) assert.equal(moveInSheet(SHEET, undefined, key), "f1");
  assert.equal(moveInSheet(SHEET, undefined, "ArrowUp"), undefined);
});

test("Down and Up keep the column, over what cannot run and on into the next part", () => {
  assert.deepEqual(walk("f1", "ArrowDown"), ["f3", "d1", "d2"]);
  assert.deepEqual(walk("e1", "ArrowDown"), ["d3"]);
  assert.deepEqual(walk("d2", "ArrowUp"), ["d1", "f3", "f1"]);
  assert.deepEqual(walk("d3", "ArrowUp"), ["e1"]);
});

test("Left and Right go to the same height in the other column, or the nearest", () => {
  assert.equal(moveInSheet(SHEET, "f1", "ArrowRight"), "e1");
  // f3 is two rows below e1: the right column has nothing lower.
  assert.equal(moveInSheet(SHEET, "f3", "ArrowRight"), "e1");
  assert.equal(moveInSheet(SHEET, "e1", "ArrowLeft"), "f1");
  assert.equal(moveInSheet(SHEET, "d2", "ArrowRight"), "d3");
  assert.equal(moveInSheet(SHEET, "e1", "ArrowRight"), "e1");
  assert.equal(moveInSheet(SHEET, "f1", "ArrowLeft"), "f1");
});

test("a part with one column: Up from the other column goes into it", () => {
  const sheet = sheetOf([command("a", "File"), command("b", "File")], [command("d1"), command("d2")]);
  assert.equal(moveInSheet(sheet, "d2", "ArrowUp"), "b");
  assert.equal(moveInSheet(sheet, "a", "ArrowRight"), "a");
});
