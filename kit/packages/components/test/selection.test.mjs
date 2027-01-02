// The list and table selection (src/selection.ts) against the sequences measured on AppKit's
// NSTableView (macOS 27, the test VM): each step's expected selection is what AppKit showed.
import { test } from "node:test";
import assert from "node:assert/strict";
import { EMPTY, hold, key, press, prune, take, swept, tell, typeSelect } from "../src/selection.ts";

const rows = { order: Array.from({ length: 20 }, (_, i) => String(i)) };
const sel = (st) => [...st.selected].map(Number).sort((a, b) => a - b);
const span = (a, b) => Array.from({ length: b - a + 1 }, (_, i) => a + i);
const M = "multiple";

test("arrows and Shift-arrows from the anchor, as AppKit", () => {
  let st = press(EMPTY, rows, "5", {}, M);
  const steps = [
    ["ArrowDown", {}, [6]],
    ["ArrowDown", { shift: true }, [6, 7]],
    ["ArrowDown", { shift: true }, [6, 7, 8]],
    ["ArrowUp", { shift: true }, [6, 7]],
    ["ArrowUp", {}, [6]],
    ["ArrowUp", { shift: true }, [5, 6]],
    ["ArrowUp", { shift: true }, [4, 5, 6]],
    ["ArrowDown", { shift: true }, [5, 6]],
    ["ArrowDown", { shift: true }, [6]],
    ["ArrowDown", { shift: true }, [6, 7]],
    ["ArrowDown", {}, [8]],
  ];
  for (const [k, mods, want] of steps) {
    st = key(st, rows, k, mods, M) ?? st;
    assert.deepEqual(sel(st), want, `${k} ${JSON.stringify(mods)}`);
  }
  st = key(st, rows, "SelectAll", {}, M);
  assert.deepEqual(sel(st), span(0, 19));
  st = key(st, rows, "ArrowDown", { alt: true }, M);
  assert.deepEqual(sel(st), [19]);
  st = key(st, rows, "ArrowUp", { alt: true }, M);
  assert.deepEqual(sel(st), [0]);
  st = press(st, rows, "5", {}, M);
  st = key(st, rows, "ArrowDown", { alt: true, shift: true }, M);
  assert.deepEqual(sel(st), span(5, 19));
});

test("clicks: Cmd toggles and moves the anchor, Shift replaces the last range", () => {
  let st = EMPTY;
  const steps = [
    ["1", {}, [1]],
    ["4", { cmd: true }, [1, 4]],
    ["7", { shift: true }, [1, 4, 5, 6, 7]],
    ["9", { cmd: true }, [1, 4, 5, 6, 7, 9]],
    ["11", { shift: true }, [1, 4, 5, 6, 7, 9, 10, 11]],
    ["2", { shift: true }, span(1, 9)],
    ["4", { cmd: true }, [1, 2, 3, 5, 6, 7, 8, 9]],
    ["3", {}, [3]],
    ["0", { shift: true }, [0, 1, 2, 3]],
    ["5", { shift: true }, [3, 4, 5]],
    ["8", { cmd: true, shift: true }, [3, 4, 5, 8]],
  ];
  for (const [k, mods, want] of steps) {
    st = press(st, rows, k, mods, M);
    assert.deepEqual(sel(st), want, `click ${k} ${JSON.stringify(mods)}`);
  }
});

test("single selection ignores the modifiers; disabled rows are skipped and left out of ranges", () => {
  let st = press(EMPTY, rows, "2", {}, "single");
  st = press(st, rows, "6", { shift: true }, "single");
  assert.deepEqual(sel(st), [6]);
  assert.equal(key(st, rows, "SelectAll", {}, "single"), null);
  const r = { order: rows.order, disabled: new Set(["3", "4"]) };
  st = press(EMPTY, r, "2", {}, M);
  st = key(st, r, "ArrowDown", {}, M);
  assert.deepEqual(sel(st), [5]);
  st = press(st, r, "1", { shift: true }, M);
  assert.deepEqual(sel(st), [1, 2, 5]);
  assert.equal(press(st, r, "3", {}, M), st, "a disabled row does not take a click");
});

test("at an end, a plain arrow collapses a multiple selection and is otherwise unused", () => {
  let st = press(EMPTY, rows, "19", {}, M);
  assert.equal(key(st, rows, "ArrowDown", {}, M), null);
  st = press(st, rows, "17", { shift: true }, M);
  st = key(st, rows, "ArrowUp", { alt: true, shift: true }, M);
  assert.deepEqual(sel(st), span(0, 19));
  assert.deepEqual(sel(key(st, rows, "ArrowUp", {}, M)), [0]);
});

test("prune drops rows that went away; type-select finds by prefix from the cursor", () => {
  const st = press(press(EMPTY, rows, "3", {}, M), rows, "5", { shift: true }, M);
  const p = prune(st, { order: ["3", "5", "9"] });
  assert.deepEqual(sel(p), [3, 5]);
  assert.equal(p.cursor, "5");
  const names = { a: "Apple", b: "Banana", c: "Cherry", d: "Charlie", e: "Date" };
  const r = { order: Object.keys(names) };
  const text = (k) => names[k];
  assert.equal(typeSelect(r, text, "a", "c"), "c");
  assert.equal(typeSelect(r, text, "c", "c"), "d", "the same letter again goes to the next match");
  assert.equal(typeSelect(r, text, "c", "ch"), "c", "a longer prefix may stay");
  assert.equal(typeSelect(r, text, "c", "cha"), "d");
  assert.equal(typeSelect(r, text, "a", "z"), null);
});

// A grid of 20 items, 6 a line: 0 to 5, 6 to 11, 12 to 17, then 18 and 19.
const walk = (st, steps, r = rows) => {
  for (const [k, mods, want] of steps) {
    st = key(st, r, k, mods, M, 6) ?? st;
    assert.deepEqual(sel(st), want, `${k} ${JSON.stringify(mods)}`);
  }
  return st;
};

test("a grid: left and right in reading order, up and down in the same place of the next line", () => {
  walk(press(EMPTY, rows, "4", {}, M), [
    ["ArrowRight", {}, [5]],
    ["ArrowRight", {}, [6]],
    ["ArrowLeft", {}, [5]],
    ["ArrowDown", {}, [11]],
    ["ArrowDown", {}, [17]],
    ["ArrowDown", {}, [19]],
    ["ArrowDown", {}, [19]],
    ["ArrowUp", {}, [13]],
    ["ArrowUp", {}, [7]],
    ["ArrowUp", {}, [1]],
    ["ArrowUp", {}, [1]],
    ["ArrowLeft", {}, [0]],
    ["ArrowLeft", {}, [0]],
  ]);
});

test("a grid: Shift extends in reading order from the anchor, and back", () => {
  walk(press(EMPTY, rows, "8", {}, M), [
    ["ArrowDown", { shift: true }, span(8, 14)],
    ["ArrowRight", { shift: true }, span(8, 15)],
    ["ArrowUp", { shift: true }, span(8, 9)],
    ["ArrowUp", { shift: true }, span(3, 8)],
  ]);
});

test("a grid: a disabled item is passed over, in its line and in its column", () => {
  const some = { ...rows, disabled: new Set(["9", "14"]) };
  walk(press(EMPTY, some, "8", {}, M), [
    ["ArrowRight", {}, [10]],
    ["ArrowLeft", {}, [8]],
    ["ArrowUp", {}, [2]],
    ["ArrowDown", {}, [8]],
    // 14 is disabled, and the last line has no third item: the last item.
    ["ArrowDown", {}, [19]],
  ], some);
});

// A list whose app gives the selection, as useSelectable keeps it: a key moves the state and is
// told to the app; `take` is each selection the app gives.
const down = (h, mods = {}) => { const st = key(h.state, rows, "ArrowDown", mods, M); return tell(h, st, [...st.selected]); };

test("a selection the app gives: the arrows go on from its last row", () => {
  assert.deepEqual(sel(key(hold(["7"]).state, rows, "ArrowDown", {}, M)), [8]);
  assert.deepEqual(sel(key(hold(["7"]).state, rows, "ArrowUp", {}, M)), [6]);
  assert.deepEqual(sel(key(hold(["3", "4", "5"]).state, rows, "ArrowDown", {}, M)), [6]);
  assert.deepEqual(sel(key(hold(["3", "4", "5"]).state, rows, "ArrowDown", { shift: true }, M)), [3, 4, 5, 6]);
  assert.deepEqual(sel(key(hold([]).state, rows, "ArrowDown", {}, M)), [0], "nothing selected: the first row");
});

test("a selection the app changes moves the cursor, unless its row is still selected", () => {
  const h = take(down(hold(["7"])), ["8"]);
  assert.equal(take(h, ["8"]), h, "the same keys again, in a new array, change nothing");
  assert.equal(take(h, ["15"]).state.cursor, "15");
  assert.equal(take(h, ["2", "8", "12"]).state.cursor, "8");
  assert.equal(take(h, []).state.cursor, null);
  assert.equal(take(take(h, ["7"]), ["8"]).state.cursor, "8", "back to a row chosen before");
});

test("what the list told comes back late: the cursor stays where the keys went on to", () => {
  let h = down(down(down(hold(["7"]))));
  for (const late of ["8", "9", "10"]) {
    h = take(h, [late]);
    assert.equal(h.state.cursor, "10");
  }
  assert.deepEqual(h.told, []);
  assert.equal(take(h, ["8"]).state.cursor, "8", "the app's own now");
  let refused = hold(["7"]);
  for (let i = 0; i < 100; i++) refused = tell(refused, refused.state, [String(i)]);
  assert.ok(refused.told.length <= 32, "an app that gives nothing back");
});

test("typing goes to a name that comes inside isolates, as an app's does", () => {
  const names = { a: "\u2068Books\u2069", b: "\u2068Browser\u2069", c: "\u200f\u2068Player\u2069" };
  const r = { order: ["a", "b", "c"] };
  assert.equal(typeSelect(r, (k) => names[k], null, "br"), "b");
  assert.equal(typeSelect(r, (k) => names[k], "a", "p"), "c");
});

test("a sweep takes its hits alone, Shift adds them, Command turns them, and the cursor is at its end", () => {
  const rows = { order: ["a", "b", "c", "d"] };
  const before = { selected: new Set(["a", "c"]), anchor: "a", cursor: "c" };
  const of = (s) => [[...s.selected].sort().join(""), s.anchor, s.cursor];
  assert.deepEqual(of(swept(before, rows, ["b", "c"], {}, false)), ["bc", "b", "c"]);
  assert.deepEqual(of(swept(before, rows, ["b", "c"], { shift: true }, false)), ["abc", "b", "c"]);
  assert.deepEqual(of(swept(before, rows, ["c", "d"], { cmd: true }, true)), ["ad", "d", "c"]);
  assert.deepEqual(of(swept(before, rows, [], {}, false)), ["", "a", "c"]);
});
