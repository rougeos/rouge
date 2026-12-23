// The battery's value from the helper's JSON (src/sources.ts): what is not known stays undefined,
// never 0, and no battery is a value of its own. Run with Node's type stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { player, power } from "../src/index.ts";

test("a battery, read as the helper writes it", () => {
  assert.deepEqual(
    power.battery.read({ isPresent: true, percentage: 57, state: "discharging", timeToEmpty: 5400, timeToFull: null, health: 91.3, chargeCycles: null }),
    { isPresent: true, percentage: 57, state: "discharging", timeToEmpty: 5400, timeToFull: undefined, health: 91.3, chargeCycles: undefined },
  );
});

test("no battery, and a value it cannot read", () => {
  assert.equal(power.battery.read({ isPresent: false }).isPresent, false);
  assert.deepEqual(power.battery.read({ isPresent: true, state: "sideways", percentage: "57" }), {
    isPresent: true, percentage: undefined, state: undefined, timeToEmpty: undefined, timeToFull: undefined, health: undefined, chargeCycles: undefined,
  });
  assert.equal(power.battery.read(null).isPresent, false);
});

test("the player shown, read as the helper writes it, and a press on it", () => {
  const json = { isPresent: true, player: 3, name: "Music", title: "Song", artist: "One, Two", state: "paused",
    canPlay: true, canPause: true, canGoNext: false, canGoPrevious: true };
  assert.deepEqual(player.current.read(json), json);
  assert.deepEqual(player.current.read({ isPresent: true, player: 3, title: null, state: "rewinding" }), {
    isPresent: true, player: 3, name: undefined, title: undefined, artist: undefined, state: undefined,
    canPlay: false, canPause: false, canGoNext: false, canGoPrevious: false,
  });
  assert.equal(player.current.read({ isPresent: false, player: null }).player, undefined);
  assert.deepEqual(player.current.write({ action: "next", player: 3 }), { action: "next", player: 3 });
});
