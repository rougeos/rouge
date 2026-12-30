// Which battery notice stands, over the base's words.
import assert from "node:assert/strict";
import { test } from "node:test";
import { batteryWarning } from "../src/batteryWarning.ts";

const words = (changed = {}) => ({ isOnBattery: true, percent: 50, minutes: 200, isLow: false, offPercent: 3, ...changed });
const low = changed => words({ percent: 10, minutes: 15, isLow: true, ...changed });

/** What stands after each of `said`, in turn. */
function after(said, told) {
  return said.map(one => (told = batteryWarning(told, one)));
}

test("low, then nearly empty in its place", () => {
  assert.deepEqual(after([words(), low(), low({ percent: 6 }), low({ percent: 5 }), low({ percent: 4 })]), [undefined, "battery", "battery", "batteryOut", "batteryOut"]);
});

test("none on mains, however low", () => {
  assert.deepEqual(after([low({ isOnBattery: false }), words({ isOnBattery: false, percent: 2 })]), [undefined, undefined]);
});

test("the charger takes it away, and the next time on battery warns anew", () => {
  assert.deepEqual(after([low(), low({ percent: 4 }), low({ isOnBattery: false }), low({ percent: 9 })]), ["battery", "batteryOut", undefined, "battery"]);
});

test("a charge that goes up and down around a limit says nothing twice", () => {
  assert.deepEqual(after([low(), words({ percent: 11 }), low()]), ["battery", "battery", "battery"]);
  assert.deepEqual(after([low({ percent: 5 }), low({ percent: 6 }), words({ percent: 11 }), low({ percent: 5 })]), ["batteryOut", "batteryOut", "batteryOut", "batteryOut"]);
});

test("a desktop that starts with a charge that is already low", () => {
  assert.equal(batteryWarning(undefined, low({ percent: 8 })), "battery");
  assert.equal(batteryWarning(undefined, low({ percent: 4 })), "batteryOut", "the low one is passed over");
});

test("a percent that is not known", () => {
  assert.equal(batteryWarning(undefined, words({ percent: undefined, minutes: undefined })), undefined);
  assert.equal(batteryWarning("battery", words({ percent: undefined })), "battery");
  assert.equal(batteryWarning("batteryOut", words({ percent: undefined })), "batteryOut");
  assert.equal(batteryWarning(undefined, low({ percent: undefined })), "battery");
});

test("low by the minutes left alone", () => {
  assert.equal(batteryWarning(undefined, low({ percent: 24, minutes: 14 })), "battery");
});
