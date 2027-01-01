// The battery's value from the helper's JSON (src/sources.ts): what is not known stays undefined,
// never 0, and no battery is a value of its own. Run with Node's type stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { apps, folders, mediaPositionAt, notices, player, power, sound, statusIcons } from "../src/index.ts";

test("a battery, read as the helper writes it", () => {
  assert.deepEqual(
    power.battery.read({ isPresent: true, percentage: 57, state: "discharging", timeToEmpty: 5400, timeToFull: null, health: 91.3, chargeCycles: null, warning: "low" }),
    { isPresent: true, percentage: 57, state: "discharging", timeToEmpty: 5400, timeToFull: undefined, health: 91.3, chargeCycles: undefined, warning: "low" },
  );
});

test("no battery, and a value it cannot read", () => {
  assert.equal(power.battery.read({ isPresent: false }).isPresent, false);
  assert.deepEqual(power.battery.read({ isPresent: true, state: "sideways", percentage: "57" }), {
    isPresent: true, percentage: undefined, state: undefined, timeToEmpty: undefined, timeToFull: undefined, health: undefined, chargeCycles: undefined, warning: undefined,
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
  assert.deepEqual(player.current.write({ action: "pauseAll" }), { action: "pauseAll" });
  assert.deepEqual(player.current.write({ action: "seek", player: 3, track: 8, seconds: 90.5 }), { action: "seek", player: 3, track: 8, seconds: 90.5 });
});

test("how each start of an app goes and ended, read as the helper writes it, and the word that ends one", () => {
  const json = {
    runs: [
      { id: "org.example.Photos", start: "a1", state: "running", unit: "app-flatpak-org.example.Photos-77.scope", isSandboxed: true },
      // The desktop's own unit of the same launch, and one whose name is not told.
      { id: "org.example.Photos", start: "a2", state: "running", unit: "app-org.example.Photos@77.service", isSandboxed: false },
      { id: "org.example.Notes", start: "a3", state: "running", isSandboxed: false },
    ],
    ends: [{ id: "org.example.Notes", start: "b2", how: "fault", status: 11 }, { id: "org.example.Office", start: "c3", how: "exited", status: 0 }],
  };
  // (`isSandboxed` is no word of the helper's: it goes by the unit's name.)
  assert.deepEqual(apps.runs.read({ ...json, runs: json.runs.map((run) => ({ ...run, isSandboxed: !run.isSandboxed })) }, 0), json);
  assert.deepEqual(apps.runs.read({ runs: [null, 3, { id: "a", start: "b", state: "sideways" }, { id: 3, start: "b", state: "running" }], ends: [null, { id: "a", start: "b" }] }, 0),
    { runs: [], ends: [] });
  assert.deepEqual(apps.runs.read(null, 0), { runs: [], ends: [] });
  // The helper's `waits` is for `apps.copies` and `apps.running`.
  const waiting = { id: "org.example.Photos", start: "a4", state: "starting" };
  assert.deepEqual(apps.runs.read({ runs: [{ ...waiting, waits: true }], ends: [] }, 0).runs, [{ ...waiting, isSandboxed: false, isWaiting: true }]);
  assert.deepEqual(apps.runs.write("a1"), { end: "a1" });
});

test("the status icons of apps, read as the helper writes them", () => {
  const read = (json) => statusIcons.items.read(json, 0);
  const icon = { id: 4, app: "org.example.Chat", title: "3 new", state: "attention", picture: { side: 1, pixels: "AQID/w==" } };
  assert.deepEqual(read({ icons: [icon, { ...icon, id: 5, title: null, state: "passive", picture: null }], isWhole: true }), { isWhole: true, icons: [
    { id: 4, appId: "org.example.Chat", title: "3 new", state: "attention", picture: { width: 1, height: 1, rgba: Buffer.from([1, 2, 3, 255]) } },
    { id: 5, appId: "org.example.Chat", title: undefined, state: "passive", picture: undefined },
  ] });
  // One with no app, no number or no state is none; one with pixels that are not its size has no picture.
  assert.deepEqual(read({ icons: [null, 7, { ...icon, app: null }, { ...icon, id: "4" }, { ...icon, state: "sideways" }] }).icons, []);
  assert.equal(read({ icons: [{ ...icon, picture: { side: 2, pixels: "AQID/w==" } }] }).icons[0].picture, undefined);
  // Nothing is decided by an icon that is not there unless the helper says that they are all here.
  assert.deepEqual([read({}), read(null), read({ icons: [], isWhole: 1 })], Array(3).fill({ icons: [], isWhole: false }));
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

test("the apps installed, by their ids, whatever the id", () => {
  const read = (json) => apps.names.read(json === undefined ? undefined : JSON.parse(JSON.stringify(json)), 0);
  const iconFolders = ["/usr/share/icons/hicolor/scalable/apps", "/home/u/icons"];
  const { apps: installed, names, icons } = read({ iconFolders, apps: [
    ["org.example.Notes", "Notes", 3, 0, "notes.svg", "a-1"], ["notes-window", "Notes", 0, 0, "notes.svg", "a-1"],
    ["__proto__", "Odd", 5], ["constructor", "C", 9, 1, "c.png", "b-2"], ["bad", 7, 7], [7, "Bad", 7], null, "x",
  ] });
  assert.deepEqual([...names], [["org.example.Notes", "Notes"], ["notes-window", "Notes"], ["__proto__", "Odd"], ["constructor", "C"]]);
  assert.deepEqual([...installed], [
    ["org.example.Notes", { isSystem: true, isUnlisted: false, staysWithoutWindow: false }],
    ["__proto__", { isSystem: false, isUnlisted: true, staysWithoutWindow: false }],
    ["constructor", { isSystem: false, isUnlisted: false, staysWithoutWindow: true }],
  ], "a window's other id is no app");
  const notes = { folder: "/usr/share/icons/hicolor/scalable/apps", file: "notes.svg", stamp: "a-1" };
  assert.deepEqual([...icons], [["org.example.Notes", notes], ["notes-window", notes], ["constructor", { folder: "/home/u/icons", file: "c.png", stamp: "b-2" }]]);
  for (const id of ["toString", "bad", ""]) assert.equal(names.get(id), undefined, id);
  for (const icon of [[], [2, "a.svg", "1"], [-1, "a.svg", "1"], ["0", "a.svg", "1"], ["length", "a.svg", "1"], [0, 7, "1"], [0, "a.svg"]]) {
    const got = read({ iconFolders, apps: [["a", "A", 7, ...icon]] });
    assert.deepEqual([got.names.size, got.icons.size], [1, 0], JSON.stringify(icon));
  }
  for (const json of [null, undefined, 7, {}, { apps: null }, { apps: "x" }]) assert.equal(read(json).names.size, 0);
  assert.deepEqual([{}, { isWhole: false }, { isWhole: 1 }, { isWhole: true }].map((json) => read(json).isWhole), [false, false, false, true]);
});

test("the sound devices, read as the helper writes them, and a choice", () => {
  const speakers = { id: 29, name: "Speakers 2", kind: "speakers", number: 2, isDefault: true };
  const nameless = { id: 30, name: undefined, kind: undefined, number: undefined, isDefault: false };
  assert.deepEqual(sound.devices.read({ outputs: [speakers, { id: 30, name: null, kind: 7, number: "2", isDefault: "yes" }, { name: "no id" }, null], inputs: 7 }, 0), {
    outputs: [speakers, nameless],
    inputs: [],
  });
  assert.deepEqual(sound.devices.read(null, 0), { outputs: [], inputs: [] });
  // What has nothing connected, by the same words; a helper that does not name it leaves no list.
  const screen = { id: 90, name: "Screen", kind: "screen", number: 2, isDefault: false };
  assert.deepEqual(sound.devices.read({ outputs: [speakers], inputs: [], disconnectedOutputs: [screen], disconnectedInputs: [] }, 0), {
    outputs: [speakers],
    inputs: [],
    disconnectedOutputs: [screen],
    disconnectedInputs: [],
  });
  assert.deepEqual(Object.keys(sound.devices.read({ outputs: [], inputs: [], disconnectedOutputs: 7 }, 0)), ["outputs", "inputs"]);
  assert.deepEqual(sound.devices.write({ output: 30 }), { output: 30 });
  assert.deepEqual(sound.devices.write({ input: 61 }), { input: 61 });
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

test("what is said to a session", () => {
  assert.deepEqual(notices.session.read({ lastChangesLost: true, stamp: "1.2" }, 0), { lastChangesLost: true, stamp: "1.2" });
  assert.deepEqual(notices.session.read({ lastChangesLost: "yes" }, 0), { lastChangesLost: false, stamp: "" });
});
