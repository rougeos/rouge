// The rows of an app's menu as a reader's line has them (src/appMenuRows.ts).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readAppMenuRows } from "../src/appMenuRows.ts";

const NOTHING = { title: "", isSeparator: false, isDisabled: false, mark: undefined, isMarked: undefined, shortcut: undefined, isMenu: false, items: undefined };

test("a row with all that it can say, and one with nothing", () => {
  const full = { id: 5, title: "Save", isDisabled: true, mark: "radio", isMarked: true, shortcut: ["Control", "S"], isMenu: true, items: [{ id: 6, isSeparator: true }] };
  assert.deepEqual(readAppMenuRows([full, { id: 7 }]), [{ ...full, isSeparator: false, items: [{ ...NOTHING, id: 6, isSeparator: true }] }, { ...NOTHING, id: 7 }]);
});

test("what is no row is left out, and what is no such value is not said", () => {
  for (const none of [undefined, null, {}, "rows", 4]) assert.deepEqual(readAppMenuRows(none), []);
  assert.deepEqual(readAppMenuRows([null, 3, "x", [], {}, { id: "5" }, { title: "No number" }]), []);
  // An item's number is one of 32 bits.
  assert.deepEqual(readAppMenuRows([{ id: 1.5 }, { id: 2 ** 31 }, { id: -(2 ** 31) - 1 }, { id: 1e300 }]), []);
  assert.deepEqual(readAppMenuRows([{ id: 2 ** 31 - 1 }, { id: -(2 ** 31) }]).map((row) => row.id), [2 ** 31 - 1, -(2 ** 31)]);
  assert.deepEqual(readAppMenuRows([{ id: 1, title: 4, isDisabled: "yes", mark: "star", isMarked: 1, shortcut: ["Control", 4], isMenu: 1, items: "x" }]), [{ ...NOTHING, id: 1 }]);
});

test("a number that another row has, wherever that is: the first one has it", () => {
  const rows = readAppMenuRows([{ id: 1, title: "File", isMenu: true, items: [{ id: 2, title: "New" }, { id: 1, title: "Again" }] }, { id: 2, title: "Twice" }, { id: 3, title: "Help" }]);
  assert.deepEqual(rows.map(({ title, items }) => [title, items?.map((item) => item.title)]), [["File", ["New"]], ["Help", undefined]]);
  // Another line begins anew.
  assert.equal(readAppMenuRows([{ id: 1 }]).length, 1);
});
