// The battery's value from the helper's JSON (src/sources.ts): what is not known stays undefined,
// never 0, and no battery is a value of its own. Run with Node's type stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { mediaPositionAt, player, power } from "../src/index.ts";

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
    canPlay: true, canPause: true, canGoNext: false, canGoPrevious: true, length: 215.5, position: { seconds: 30.25, rate: 0 } };
  assert.deepEqual(player.current.read(json, 1234.5), { ...json, position: { seconds: 30.25, rate: 0, at: 1234.5 } });
  assert.deepEqual(player.current.read({ isPresent: true, player: 3, title: null, state: "rewinding" }, 0), {
    isPresent: true, player: 3, name: undefined, title: undefined, artist: undefined, state: undefined,
    canPlay: false, canPause: false, canGoNext: false, canGoPrevious: false, length: undefined, position: undefined,
  });
  assert.equal(player.current.read({ isPresent: false, player: null }, 0).player, undefined);
  // What cannot be is not passed on: a length of 0 or less, a position before the start, a rate
  // backwards, anything not a number.
  for (const [length, position] of [[0, { seconds: -1, rate: 1 }], [-3, { seconds: 1, rate: -1 }], ["215", { seconds: "1", rate: 1 }],
    [Number.NaN, { seconds: 1 }], [null, null], [undefined, 7]]) {
    const p = player.current.read({ isPresent: true, player: 1, length, position }, 0);
    assert.deepEqual([p.length, p.position], [undefined, undefined], JSON.stringify({ length, position }));
  }
  assert.deepEqual(player.current.write({ action: "next", player: 3 }), { action: "next", player: 3 });
});

test("a position advanced at its rate, from when its line came, within the track", () => {
  const playing = { seconds: 30, rate: 1, at: 1000 };
  assert.equal(mediaPositionAt(playing, 200, 1000), 30);
  assert.equal(mediaPositionAt(playing, 200, 3500), 32.5);
  assert.equal(mediaPositionAt({ ...playing, rate: 2 }, 200, 2000), 32);
  assert.equal(mediaPositionAt(playing, 31, 9000), 31, "no further than the length");
  assert.equal(mediaPositionAt(playing, undefined, 9000), 38, "a stream goes on");
  assert.equal(mediaPositionAt(playing, 200, 500), 30, "never before its line");
  assert.equal(mediaPositionAt({ ...playing, rate: 0 }, 200, 99_000), 30, "paused, it stays");
});
