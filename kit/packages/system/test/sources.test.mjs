// The battery's value from the helper's JSON (src/sources.ts): what is not known stays undefined,
// never 0, and no battery is a value of its own. Run with Node's type stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { apps, folders, mediaPositionAt, player, power, sound } from "../src/index.ts";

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
  const json = { isPresent: true, player: 3, track: 8, appId: "com.example.Music", title: "Song", artist: "One, Two", state: "paused",
    canPlay: true, canPause: true, canGoNext: false, canGoPrevious: true, canSeek: true, length: 215.5, position: { seconds: 30.25, rate: 0 } };
  assert.deepEqual(player.current.read(json, 1234.5), { ...json, position: { seconds: 30.25, rate: 0, at: 1234.5 } });
  assert.deepEqual(player.current.read({ isPresent: true, player: 3, title: null, state: "rewinding" }, 0), {
    isPresent: true, player: 3, track: undefined, appId: undefined, title: undefined, artist: undefined, state: undefined,
    canPlay: false, canPause: false, canGoNext: false, canGoPrevious: false, canSeek: false, length: undefined, position: undefined,
  });
  assert.equal(player.current.read({ isPresent: false, player: null }, 0).player, undefined);
  // A name the player gives itself is no app's, whoever wrote it on the line.
  assert.equal("name" in player.current.read({ isPresent: true, player: 1, name: "Files" }, 0), false);
  // What cannot be is not passed on: a length of 0 or less, a position before the start, a rate
  // backwards, anything not a number.
  for (const [length, position] of [[0, { seconds: -1, rate: 1 }], [-3, { seconds: 1, rate: -1 }], ["215", { seconds: "1", rate: 1 }],
    [Number.NaN, { seconds: 1 }], [null, null], [undefined, 7]]) {
    const p = player.current.read({ isPresent: true, player: 1, length, position }, 0);
    assert.deepEqual([p.length, p.position], [undefined, undefined], JSON.stringify({ length, position }));
  }
  assert.deepEqual(player.current.write({ action: "next", player: 3 }), { action: "next", player: 3 });
  assert.deepEqual(player.current.write({ action: "seek", player: 3, track: 8, seconds: 90.5 }), { action: "seek", player: 3, track: 8, seconds: 90.5 });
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

test("the song's picture, whole or none", () => {
  const read = (json) => player.artwork.read(json, 0);
  const rgba = Uint8Array.from({ length: 2 * 2 * 4 }, (_, i) => i * 16);
  const pixels = Buffer.from(rgba).toString("base64");
  const whole = read({ player: 3, track: 8, side: 2, pixels });
  assert.deepEqual([whole.player, whole.track, whole.pixels.width, whole.pixels.height], [3, 8, 2, 2]);
  assert.deepEqual([...whole.pixels.rgba], [...rgba]);
  assert.deepEqual(read({ player: 3, track: 8, side: 2, pixels: null }), { player: 3, track: 8, pixels: undefined });
  assert.deepEqual(read(null), { player: undefined, track: undefined, pixels: undefined });
  for (const [side, text] of [[3, pixels], [1, pixels], [0, ""], [-2, pixels], [1.5, pixels], ["2", pixels], [2, pixels.slice(4)], [2, "!"], [2, 7], [1024, pixels]]) {
    assert.equal(read({ player: 3, track: 8, side, pixels: text }).pixels, undefined, JSON.stringify({ side, text }));
  }
});

test("the names of the apps installed, by their ids, whatever the id", () => {
  const read = (json) => apps.names.read(json, 0).names;
  const names = read(JSON.parse('{"names":{"org.example.Notes":"Notes","__proto__":"Odd","bad":7,"none":null}}'));
  assert.deepEqual([...names], [["org.example.Notes", "Notes"], ["__proto__", "Odd"]]);
  for (const id of ["constructor", "toString", "bad", ""]) assert.equal(names.get(id), undefined, id);
  for (const json of [null, undefined, 7, {}, { names: null }, { names: "x" }]) assert.equal(read(json).size, 0);
});

test("a source read in the app's own process shares its family with no other", () => {
  // One family is one helper, or one such source: the second to be watched would never start.
  const all = [apps, folders, player, power, sound].flatMap((group) => Object.values(group));
  const own = all.filter((source) => "observe" in source);
  assert.ok(own.length > 0);
  for (const source of own) {
    assert.deepEqual(all.filter((other) => other.family === source.family), [source], source.name);
  }
});
