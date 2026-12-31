// The order Left and Right go in along a row of menus (menu-row.ts): as each stop is seen.
import assert from "node:assert/strict";
import test from "node:test";
import { menuRowWalk, placeText } from "../src/menu-row.ts";

const WIDTH = 1000;

/** A row of `[name, left, width]`, and what is open in it as the keys go: `null` is a stop that is not drawn. */
function row(items, { isMirrored = false } = {}) {
  const rects = new Map(items.filter(([, x]) => x !== null).map(([name, x, w = 20]) => [name, [isMirrored ? WIDTH - x - w : x, 0, w, 24]]));
  const walk = menuRowWalk((node) => rects.get(node.name) ?? null);
  const said = [];
  const stops = Object.fromEntries(items.map(([name]) => {
    const node = { name };
    return [name, { node: () => (rects.has(name) || name === "unplaced" ? node : null), open: () => said.push(`+${name}`), close: () => said.push(`-${name}`) }];
  }));
  const ways = items.map(([name]) => walk.add(stops[name]));
  const go = (name, side) => {
    walk.step(stops[name], side);
    return said.splice(0).join(" ");
  };
  return { go, takeOut: (name) => ways[items.findIndex(([n]) => n === name)](), place: (name) => walk.placeOf(stops[name]) };
}

// Told to the row in another order than they stand in: the sound came late.
const BAR = [["system", 8], ["clock", 900, 90], ["wifi", 800], ["sound", 850]];

test("to the next one as it is seen, and round at the ends", () => {
  const { go } = row(BAR);
  assert.deepEqual(["system", "wifi", "sound", "clock"].map((from) => go(from, 1)), ["-system +wifi", "-wifi +sound", "-sound +clock", "-clock +system"]);
  assert.deepEqual(["system", "clock", "sound", "wifi"].map((from) => go(from, -1)), ["-system +clock", "-clock +sound", "-sound +wifi", "-wifi +system"]);
});

test("mirrored, right is still what is seen to the right", () => {
  const { go } = row(BAR, { isMirrored: true });
  assert.deepEqual(["system", "clock", "sound", "wifi"].map((from) => go(from, 1)), ["-system +clock", "-clock +sound", "-sound +wifi", "-wifi +system"]);
});

test("what is not drawn, or is gone, is no stop", () => {
  const { go, takeOut, place } = row([["system", 8], ["bluetooth", null], ["unplaced", null], ["wifi", 800], ["clock", 900]]);
  assert.equal(go("system", 1), "-system +wifi");
  takeOut("wifi");
  assert.equal(go("system", 1), "-system +clock");
  // One that went while it was open: on from the end.
  assert.equal(go("wifi", 1), "-wifi +system");
  assert.equal(go("wifi", -1), "-wifi +clock");
  assert.deepEqual([place("system"), place("clock"), place("wifi")], [{ at: 1, of: 2 }, { at: 2, of: 2 }, undefined]);
});

test("alone, it stays open", () => {
  assert.equal(row([["system", 8]]).go("system", 1), "");
});

test("its place is said in words", () => {
  assert.equal(String(placeText({ at: 3, of: 6 })), "3 of 6");
  assert.equal(placeText(undefined), undefined);
});
