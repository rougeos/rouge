// What the Wi-Fi item, its tile and their menu show (src/wifiModel.ts). Made-up names.
import { test } from "node:test";
import assert from "node:assert/strict";
import { canJoin, isWifiHeldOff, looksAround, needsPassword, wifiCable, wifiRows, wifiShown } from "../src/wifiModel.ts";

const name = (text) => ({ text, bytes: Buffer.from(text).toString("base64") });
const seen = (text, more = {}) => ({ name: name(text), security: "open", bars: 2, savedId: undefined, hasWrongPassword: false, ...more });
const joined = (text, more = {}) => ({ name: name(text), security: "open", bars: 2, savedId: undefined, ...more });
const value = (wifi, more = {}) => ({ kind: "value", value: { internet: "unknown", cable: "none", wifi, ...more } });
const on = (more = {}) => ({ isOn: true, heldOffBy: undefined, joined: undefined, joining: undefined, ...more });
const texts = (rows) => rows.map((row) => row.name.text);

test("a menu opens with the joined one, the saved ones, then the others, each by strength", () => {
  const rows = wifiRows([], [
    seen("far", { bars: 1 }), seen("near", { bars: 3 }), seen("kept far", { bars: 1, savedId: "a" }),
    seen("mine", { bars: 1 }), seen("kept near", { bars: 3, savedId: "b" }),
  ], joined("mine", { bars: 1 }));
  assert.deepEqual(texts(rows), ["mine", "kept near", "kept far", "near", "far"]);
  assert.deepEqual(rows.map((row) => row.isJoined), [true, false, false, false, false]);
});

test("no row moves while the menu is open: the new ones come last, the gone ones stay and take no press", () => {
  const first = wifiRows([], [seen("a", { bars: 2 }), seen("b", { bars: 1 })], undefined);
  const next = wifiRows(first, [seen("c", { bars: 3, savedId: "c" }), seen("b", { bars: 3 })], undefined);
  assert.deepEqual(texts(next), ["a", "b", "c"]);
  assert.deepEqual(next.map((row) => row.isGone), [true, false, false]);
  assert.deepEqual(next.map(canJoin), [false, true, true]);
  assert.equal(next[1].bars, 3);
  const back = wifiRows(next, [seen("a")], joined("b"));
  assert.deepEqual(texts(back), ["a", "b", "c"]);
  assert.deepEqual(back.map((row) => [row.isGone, row.isJoined]), [[false, false], [false, true], [true, false]]);
});

test("at most fifteen rows, the joined one among them", () => {
  const many = Array.from({ length: 30 }, (_, i) => seen(`n${i}`, { bars: 3 }));
  const rows = wifiRows([], many, joined("mine", { bars: 1 }));
  assert.equal(rows.length, 15);
  assert.equal(rows[0].name.text, "mine");
  assert.equal(wifiRows(rows, [seen("late", { bars: 3 })], undefined).length, 15);
  // One that is joined while the menu is full has the last place, and no other row moves.
  const next = wifiRows(rows, many, joined("late"));
  assert.deepEqual([texts(next).slice(0, 14), next[14].name.text, next[14].isJoined, next.length], [texts(rows).slice(0, 14), "late", true, 15]);
});

test("one name with two kinds of security is two rows", () => {
  assert.equal(wifiRows([], [seen("a"), seen("a", { security: "password" })], undefined).length, 2);
});

test("a press joins, or asks for the password, and does nothing where neither can be", () => {
  const rows = wifiRows([], [
    seen("open"), seen("locked", { security: "password" }), seen("kept", { security: "password", savedId: "a" }),
    seen("stale", { security: "password", savedId: "b", hasWrongPassword: true }),
    seen("work", { security: "enterprise" }), seen("old", { security: "other" }),
  ], undefined);
  assert.deepEqual(Object.fromEntries(rows.map((row) => [row.name.text, canJoin(row)])), {
    open: true, locked: true, kept: true, stale: true, work: false, old: false,
  });
  assert.deepEqual(rows.filter(needsPassword).map((row) => row.name.text).sort(), ["locked", "stale"]);
});

test("what is shown for each state", () => {
  const home = joined("home", { bars: 3 });
  for (const [read, wasThere, expected] of [
    [{ kind: "unknown" }, false, { kind: "absent" }],
    [{ kind: "unknown" }, true, { kind: "unknown" }],
    [{ kind: "noService" }, true, { kind: "absent" }],
    [value(undefined), true, { kind: "absent" }],
    [value(undefined, { cable: "joined" }), false, { kind: "absent" }],
    [value(on(), { cable: "joined" }), false, { kind: "cable" }],
    [value(on({ isOn: false }), { cable: "joined" }), false, { kind: "cable" }],
    [value(on({ joined: home }), { cable: "joined" }), false, { kind: "joined", name: "home", bars: 3, internet: "usual" }],
    [value(on({ isOn: false, heldOffBy: "switch" })), false, { kind: "heldOff" }],
    [value(on({ isOn: false })), false, { kind: "off" }],
    [value(on()), false, { kind: "notJoined" }],
    [value(on({ joining: { name: name("cafe") } })), false, { kind: "joining", name: "cafe" }],
    [value(on({ joined: home, joining: { name: name("cafe") } })), false, { kind: "joined", name: "home", bars: 3, internet: "usual" }],
    [value(on({ joined: home }), { internet: "noInternet" }), false, { kind: "joined", name: "home", bars: 3, internet: "none" }],
    [value(on({ joined: home }), { internet: "signIn" }), false, { kind: "joined", name: "home", bars: 3, internet: "signIn" }],
  ]) {
    assert.deepEqual(wifiShown(read, wasThere), expected, JSON.stringify([read.value?.wifi, read.kind, wasThere]));
  }
});

test("the computer looks around only for an open menu with Wi-Fi on", () => {
  assert.equal(looksAround(value(on()), true), true);
  assert.equal(looksAround(value(on()), false), false);
  assert.equal(looksAround(value(on({ isOn: false })), true), false);
  assert.equal(looksAround(value(on({ heldOffBy: "switch" })), true), false);
  assert.equal(looksAround(value(undefined), true), false);
  assert.equal(looksAround({ kind: "unknown" }, true), false);
});

test("the cable and a switch that holds Wi-Fi off are told apart from what is shown", () => {
  const both = value(on({ joined: joined("home") }), { cable: "joined", internet: "signIn" });
  assert.deepEqual([wifiCable(both), wifiShown(both, true).kind], [{ internet: "signIn" }, "joined"]);
  const held = value(on({ heldOffBy: "switch" }), { cable: "joined" });
  assert.deepEqual([wifiCable(held), isWifiHeldOff(held), wifiShown(held, true).kind], [{ internet: "usual" }, true, "cable"]);
  assert.deepEqual([wifiCable(value(on())), isWifiHeldOff(value(on()))], [undefined, false]);
  assert.deepEqual([wifiCable({ kind: "unknown" }), isWifiHeldOff({ kind: "unknown" })], [undefined, false]);
});
