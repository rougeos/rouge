// The computer's networks (src/network.ts, src/networkState.ts): the service's own examples, the state
// file and the folders above it, each end of each request, and the one look around, over the stand-in's
// real socket. Run with Node's type stripping.
import { mock, test } from "node:test";
import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { mkdir, mkdtemp, rename, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import * as React from "react";
import { act, create as render } from "react-test-renderer";
import { Password } from "../../react/src/password.ts";
import { current, watch } from "../src/family.ts";
import { networkAt } from "../src/network.ts";
import { followNetworkState, readNetworkState } from "../src/networkState.ts";
import { startFakeNetwork } from "../src/testing.ts";
import { useNearbyNetworks } from "../src/useNearbyNetworks.ts";

globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const OWN = new URL("../../../../os/services/network/examples.jsonl", import.meta.url);
const COPY = new URL("network-examples.jsonl", import.meta.url);
const EXAMPLES = Object.fromEntries(readFileSync(COPY, "utf8").trim().split("\n").map((line) => {
  const { name, ...rest } = JSON.parse(line);
  return [name, rest];
}));

const HOME = EXAMPLES["look-first"].answer.parameters.networks[0];
const [, CAFE, WORK, SCHOOL, PRINTER] = EXAMPLES["look-next"].answer.parameters.networks;
const target = (seen) => ({
  name: seen.name, security: seen.security, savedId: seen.network, hasWrongPassword: seen.wrong_password === true,
});
const stateOf = (name) => EXAMPLES[name].state;

/** Waits for `isSo` without a clock: the tests that mock the timers wait here too. */
async function until(isSo, what = "it") {
  const end = performance.now() + 5000;
  while (!isSo()) {
    assert.ok(performance.now() < end, `waited for ${what}`);
    await new Promise(setImmediate);
  }
}

/** A stand-in, and whatever of it is watched, ended with the test. */
async function start(t, options) {
  const fake = await startFakeNetwork(options);
  t.after(fake.stop);
  return fake;
}

/** Watches the state, and keeps what it has been. */
function follow(t, network) {
  const seen = [];
  t.after(watch(network.state, () => seen.push(current(network.state))));
  const now = () => current(network.state);
  return { seen, now, kind: () => now().kind };
}

/** A view of the list. */
function view(t, network) {
  const told = [];
  const leave = network.nearby.subscribe(() => told.push(network.nearby.current()));
  t.after(leave);
  return { told, leave, now: () => network.nearby.current() };
}

const fails = (error, reason) => (call) => call.fail(error, reason === undefined ? {} : { reason });

test("the copy of the examples is the base's", { skip: !existsSync(OWN) }, () => {
  assert.equal(readFileSync(COPY, "utf8"), readFileSync(OWN, "utf8"));
});

test("every state of the examples is read", () => {
  const states = Object.keys(EXAMPLES).filter((name) => name.startsWith("state-"));
  assert.ok(states.length >= 19);
  for (const name of states) readNetworkState(JSON.stringify(stateOf(name)));
  assert.deepEqual(readNetworkState(JSON.stringify(stateOf("state-no-devices"))), {
    internet: "offline", signInPage: undefined, isKept: true, isMetered: undefined, savedRevision: 41, cable: "none", wifi: undefined,
  });
  assert.deepEqual(readNetworkState(JSON.stringify(stateOf("state-wifi-joined-joining-another"))).wifi, {
    isOn: true, heldOffBy: undefined,
    joined: { name: { text: "Home", bytes: "SG9tZQ==" }, security: "password", bars: 3, savedId: "7f3a90c2", addresses: [] },
    joining: { name: { text: "Work", bytes: "V29yaw==" }, security: "password", savedId: "c41d07be", isAsked: true },
  });
  assert.equal(readNetworkState(JSON.stringify(stateOf("state-wifi-held-off"))).wifi.heldOffBy, "switch");
  assert.equal(readNetworkState(JSON.stringify(stateOf("state-sign-in"))).internet, "signIn");
  assert.equal(readNetworkState(JSON.stringify({ ...stateOf("state-sign-in"), sign_in_open: "http://203.0.113.7/" })).signInPage, "http://203.0.113.7/");
  assert.equal(readNetworkState(JSON.stringify(stateOf("state-no-internet"))).internet, "noInternet");
  assert.equal(readNetworkState(JSON.stringify(stateOf("state-metered"))).isMetered, true);
  assert.equal(readNetworkState(JSON.stringify(stateOf("state-not-kept"))).isKept, false);
});

test("the addresses of the joined network are read in their order, and an older service says none", () => {
  const state = stateOf("state-wifi-joined");
  const read = (joined) => readNetworkState(JSON.stringify({ ...state, wifi: { ...state.wifi, joined } })).wifi.joined.addresses;
  const { addresses: _, ...older } = state.wifi.joined;
  const both = ["192.0.2.17", "2001:db8::17"];
  assert.deepEqual(read(older), []);
  assert.deepEqual(read({ ...older, addresses: [] }), []);
  assert.deepEqual(read({ ...older, addresses: both }), both);
  assert.throws(() => read({ ...older, addresses: [17] }));
});

test("a field or a word that is not known is passed over; another version is not a state", () => {
  const state = stateOf("state-wifi-joined");
  const read = readNetworkState(JSON.stringify({
    ...state, more: 1, internet: "new-word", cable: "new-word",
    wifi: { ...state.wifi, held_off_by: "new-word", joined: { ...state.wifi.joined, security: "new-word", more: 1 } },
  }));
  assert.equal(read.internet, "unknown");
  assert.equal(read.cable, "notKnown");
  assert.equal(read.wifi.heldOffBy, "other");
  assert.equal(read.wifi.joined.security, "other");
  assert.throws(() => readNetworkState(JSON.stringify({ ...state, version: 2 })));
});

// Before the tests that mock the timers: a mocked `setTimeout` stays behind them.
test("a service that closes what waits for five seconds is shown again by itself, and a press is sent once", async (t) => {
  let backAt = 0;
  const fake = await start(t, { seen: [HOME], onCall: (call, serve) => (performance.now() < backAt ? call.close() : void serve()) });
  t.mock.method(process.stderr, "write", () => true);
  backAt = performance.now() + 5000;
  const { kind } = follow(t, fake.network);
  const menu = view(t, fake.network);
  assert.deepEqual(await fake.network.setWifi(true), { kind: "notKnown" });
  await until(() => menu.now().kind === "ended", "the end");
  assert.deepEqual(menu.now(), { kind: "ended", reason: "lost" });
  const giveUp = performance.now() + 20_000;
  while (menu.now().kind !== "list") {
    assert.ok(performance.now() < giveUp, "the list by itself");
    assert.notEqual(menu.now().kind, "asking", "the end stays told between the tries");
    await new Promise((resolve) => setTimeout(resolve, 50));
  }
  assert.equal(kind(), "value");
  const calls = fake.calls();
  assert.equal(calls.filter((method) => method === "SetWifi").length, 1);
  // 0, 1, 3 and 7 s: with a pause, not one try after another.
  assert.equal(calls.filter((method) => method === "Look").length, 4);
});

test("the state follows the file, and no file is not known", async (t) => {
  const fake = await start(t);
  const state = follow(t, fake.network);
  await until(() => state.kind() === "value");
  assert.equal(state.now().value.wifi.joined, undefined);

  await fake.setState(stateOf("state-wifi-joined"));
  await until(() => state.now().value?.wifi.joined?.name.text === "Home", "the joined network");

  for (const [what, text] of [
    ["no file", undefined], ["another version", { ...stateOf("state-wifi-on"), version: 2 }],
    ["half a file", '{"version":1,"kept":tr'], ["too long a file", JSON.stringify({ ...stateOf("state-wifi-on"), more: "x".repeat(70_000) })],
  ]) {
    await fake.setState(stateOf("state-wifi-on"));
    await until(() => state.kind() === "value", "a value");
    await fake.setState(text);
    await until(() => state.kind() === "unknown", what);
  }
});

test("the connection says how the computer is on a network, and never which", async (t) => {
  const fake = await start(t, { state: stateOf("state-wifi-joined") });
  const seen = [];
  t.after(watch(fake.network.connection, () => seen.push(current(fake.network.connection).value)));
  await until(() => seen.length === 1);
  const joined = stateOf("state-wifi-joined");
  const cases = [
    [{ ...joined, cable: "joined" }, { kind: "cable" }],
    [{ ...joined, wifi: { on: false } }, { kind: "wifiOff" }],
    [{ ...joined, wifi: { on: true } }, { kind: "none" }],
    [{ ...joined, wifi: { on: true, held_off_by: "switch", joined: joined.wifi.joined } }, { kind: "wifiOff" }],
    [{ ...joined, wifi: undefined }, { kind: "noDevice" }],
  ];
  assert.deepEqual(seen, [{ kind: "wifi", bars: joined.wifi.joined.bars }]);
  for (const [state, want] of cases) {
    seen.length = 0;
    await fake.setState(state);
    await until(() => seen.length === 1, want.kind);
    assert.deepEqual(seen, [want]);
  }
});

test("the state as it is now is read from the file, whoever watches it, and the saved ones are asked for", async (t) => {
  const fake = await start(t, { seen: [HOME, CAFE], onCall: (call, serve) => (call.method === "ListSaved" && saved ? call.answer(saved) : void serve()) });
  let saved;
  await fake.setState(undefined);
  assert.equal(await fake.network.stateNow(), undefined);
  await fake.setState(stateOf("state-wifi-joined"));
  assert.deepEqual(await fake.network.stateNow(), readNetworkState(JSON.stringify(stateOf("state-wifi-joined"))));
  assert.deepEqual(await fake.network.saved(), [{ savedId: HOME.network, security: "password", isJoinedByItself: true }]);
  saved = EXAMPLES["list-saved-done"].answer.parameters;
  assert.deepEqual((await fake.network.saved()).map((one) => [one.savedId, one.security, one.isJoinedByItself]), [["7f3a90c2", "password", true], ["c41d07be", "password", false], ["5e0c9a17", "enterprise", true]]);
  await fake.end();
  assert.equal(await fake.network.saved(), undefined);
});

test("no folder is no service, and a folder that comes, goes or is replaced is followed", async (t) => {
  const folder = await mkdtemp(join(tmpdir(), "kit-"));
  t.after(() => rm(folder, { recursive: true, force: true }));
  const service = join(folder, "rouge", "network");
  const network = networkAt({ file: join(service, "state.json"), socket: join(folder, "socket") });
  const put = async (name) => {
    await writeFile(join(service, "new"), JSON.stringify(stateOf(name)));
    await rename(join(service, "new"), join(service, "state.json"));
  };
  const state = follow(t, network);
  await until(() => state.kind() === "noService", "no service");

  // Both folders come, one after the other.
  await mkdir(join(folder, "rouge"));
  await mkdir(service);
  await until(() => state.kind() === "unknown", "the folder");
  await put("state-wifi-on");
  await until(() => state.kind() === "value", "the file");

  await rm(join(folder, "rouge"), { recursive: true });
  await until(() => state.kind() === "noService", "the folder gone");
  await mkdir(service, { recursive: true });
  await put("state-wifi-off");
  await until(() => state.now().value?.wifi.isOn === false, "the folder back");

  // Another folder in its place at once, and then a change in the new one.
  await rename(service, `${service}.old`);
  await mkdir(service);
  await put("state-wifi-joined");
  await until(() => state.now().value?.wifi.joined !== undefined, "the new folder");
  await put("state-wifi-off");
  await until(() => state.now().value?.wifi.isOn === false, "a change in the new folder");
});

test("what is sent is what the examples send", async (t) => {
  const calls = [];
  const fake = await start(t, { onCall: (call) => {
    calls.push({ method: `com.rougeos.Network.${call.method}`, parameters: call.parameters, ...(call.isFollowed && { more: true }) });
    call.answer({ networks: [], is_looking: false, is_complete: true, network: "7f3a90c2" });
  } });
  const { network } = fake;
  await network.join(target(CAFE));
  await network.join(target(HOME));
  await network.leave();
  await network.setWifi(true);
  await network.setWifi(false);
  view(t, network);
  await until(() => calls.length === 6);
  assert.deepEqual(calls, ["join-open", "join-saved", "leave", "set-wifi-on", "set-wifi-off", "look"].map((name) => EXAMPLES[name].request));
});

test("a saved network is joined by its id alone", async (t) => {
  const calls = [];
  const { network } = await start(t, { onCall: (call) => {
    calls.push({ method: `com.rougeos.Network.${call.method}`, parameters: call.parameters });
    call.answer({ network: "7f3a90c2" });
  } });
  assert.equal((await network.joinSaved("7f3a90c2")).kind, "done");
  assert.deepEqual(calls, [EXAMPLES["join-saved"].request]);
});

test("a join that needs a password, or cannot be made, sends nothing", async (t) => {
  const fake = await start(t);
  const { join: joinIt } = fake.network;
  const unsaved = { ...HOME, network: undefined };
  assert.deepEqual(await joinIt(target(unsaved)), { kind: "needsPassword" });
  assert.deepEqual(await joinIt(target(WORK)), { kind: "needsPassword" });
  assert.deepEqual(await joinIt(target(SCHOOL)), { kind: "refused", reason: "unsupported" });
  assert.deepEqual(await joinIt(target(PRINTER)), { kind: "refused", reason: "unsupported" });
  // A password given all the same goes nowhere.
  assert.deepEqual(await joinIt({ ...target(unsaved), password: "c2VjcmV0c2VjcmV0" }), { kind: "needsPassword" });
  assert.deepEqual(fake.calls(), []);
});

/** The native part's sender of a call with a password, as `answer` has it: what it was given is kept. */
function sender(answer) {
  const sent = [];
  return {
    sent,
    send: async (method, parameters) => {
      sent.push([method, parameters]);
      return { clear: () => {}, ...(await answer()) };
    },
  };
}

test("a join with a password goes to the sender of such calls and nowhere else, whatever it answers", async (t) => {
  const fake = await start(t);
  const password = new Password();
  const unsaved = { ...HOME, network: undefined };
  for (const [answer, result] of [
    [{ reason: "noPassword" }, { kind: "needsPassword" }],
    [{ reason: "tooLong" }, { kind: "unavailable", reason: "notSent" }],
    [{ errno: 2 }, { kind: "unavailable", reason: "noService" }],
  ]) {
    const passwords = sender(() => answer);
    const { joinWithPassword } = networkAt({ file: fake.file, socket: fake.socket }, passwords);
    assert.deepEqual(await joinWithPassword(target(unsaved), password), result);
    assert.deepEqual(await joinWithPassword(target(WORK), password), result);
    assert.deepEqual(passwords.sent, [
      ["com.rougeos.Network.Join", { name: HOME.name.bytes, security: "password", password }],
      ["com.rougeos.Network.JoinSaved", { network: WORK.network, password }],
    ]);
  }
  // Nothing went the ordinary way, where the saved password would have been used in the typed one's place.
  assert.deepEqual(fake.calls(), []);
});

test("a join with a password sends nothing for a network that takes none, or cannot be joined", async (t) => {
  const fake = await start(t);
  const passwords = sender(() => ({ reason: "noPassword" }));
  const { joinWithPassword } = networkAt({ file: fake.file, socket: fake.socket }, passwords);
  assert.deepEqual(await joinWithPassword(target(CAFE), new Password()), { kind: "refused", reason: "value" });
  assert.deepEqual(await joinWithPassword(target(SCHOOL), new Password()), { kind: "refused", reason: "unsupported" });
  assert.deepEqual(await joinWithPassword(target(PRINTER), new Password()), { kind: "refused", reason: "unsupported" });
  assert.deepEqual([passwords.sent, fake.calls()], [[], []]);
});

test("a join with a password says whether the password was kept, and why it did not join", async (t) => {
  let end = (call) => call.answer({ network: "7f3a90c2", password_saved: false });
  const fake = await start(t, { onCall: (call) => end(call) });
  const join = () => fake.network.joinWithPassword(target({ ...HOME, network: undefined }), new Password());
  assert.deepEqual(await join(), { kind: "done", isSaved: false });
  end = (call) => call.answer({ password_saved: true });
  assert.deepEqual(await join(), { kind: "done", isSaved: true });
  end = fails("NotJoined", "wrong_password");
  assert.deepEqual(await join(), { kind: "notJoined", reason: "wrongPassword" });
});

test("a join with a password is waited for 90 s", async (t) => {
  const passwords = sender(() => new Promise(() => {}));
  const fake = await start(t);
  const { joinWithPassword } = networkAt({ file: fake.file, socket: fake.socket }, passwords);
  mock.timers.enable({ apis: ["setTimeout"] });
  t.after(() => mock.timers.reset());
  let result;
  void joinWithPassword(target(WORK), new Password()).then((it) => { result = it; });
  await until(() => passwords.sent.length === 1);
  mock.timers.tick(89_999);
  await new Promise(setImmediate);
  assert.equal(result, undefined);
  mock.timers.tick(1);
  await until(() => result !== undefined);
  assert.deepEqual(result, { kind: "notKnown" });
});

test("done is told when the state shows it", async (t) => {
  const fake = await start(t, { seen: [HOME, CAFE] });
  const state = follow(t, fake.network);
  await until(() => state.kind() === "value");

  assert.deepEqual(await fake.network.join(target(CAFE)), { kind: "done", isSaved: true });
  assert.equal(state.now().value.wifi.joined.name.text, "Cafe");
  assert.deepEqual(await fake.network.leave(), { kind: "done" });
  assert.equal(state.now().value.wifi.joined, undefined);
  assert.deepEqual(await fake.network.join(target(HOME)), { kind: "done", isSaved: true });
  assert.equal(state.now().value.wifi.joined.name.text, "Home");
  assert.deepEqual(await fake.network.setWifi(false), { kind: "done" });
  assert.equal(state.now().value.wifi.isOn, false);
});

test("a join that could not be saved says so, and a reply without a state read is still done", async (t) => {
  let answer = EXAMPLES["join-done-not-saved"].answer;
  const fake = await start(t, { onCall: (call) => void fake.setState("garbage").then(() => call.answer(answer.parameters)) });
  const state = follow(t, fake.network);
  await until(() => state.kind() === "value");
  assert.deepEqual(await fake.network.join(target(CAFE)), { kind: "done", isSaved: false });
  assert.equal(state.kind(), "unknown");
  answer = EXAMPLES["join-done-open-not-saved"].answer;
  assert.deepEqual(await fake.network.join(target(CAFE)), { kind: "done", isSaved: false });
  answer = EXAMPLES["join-done"].answer;
  assert.deepEqual(await fake.network.join(target(CAFE)), { kind: "done", isSaved: true });
});

test("a reading that does not come holds a done call for two seconds, and no longer", async (t) => {
  const fs = process.getBuiltinModule("node:fs/promises");
  const { open } = fs;
  let opened = 0;
  fs.open = () => {
    opened++;
    return new Promise(() => {});
  };
  t.after(() => { fs.open = open; });
  const fake = await start(t);
  follow(t, fake.network);
  await until(() => opened === 1, "the reading that hangs");
  mock.timers.enable({ apis: ["setTimeout"] });
  t.after(() => mock.timers.reset());
  // The waits that are armed, to know that the answer has been taken.
  const armed = [];
  const mocked = globalThis.setTimeout;
  globalThis.setTimeout = (run, ms) => {
    armed.push(ms);
    return mocked(run, ms);
  };
  t.after(() => { globalThis.setTimeout = mocked; });
  let result;
  void fake.network.setWifi(false).then((r) => { result = r; });
  await until(() => armed.includes(2000), "the wait for the file");
  mock.timers.tick(1999);
  for (let n = 0; n < 50; n++) await new Promise(setImmediate);
  assert.equal(result, undefined);
  mock.timers.tick(1);
  await until(() => result !== undefined, "the end");
  assert.deepEqual(result, { kind: "done" });
});

test("an end during a reading ends the wait for it", async (t) => {
  const fs = process.getBuiltinModule("node:fs/promises");
  const { open } = fs;
  let opened = 0;
  /** Lets the held reading go on. */
  let release;
  let isHeld = false;
  fs.open = async (...args) => {
    opened++;
    if (isHeld) await new Promise((resolve) => { release = resolve; });
    return open(...args);
  };
  t.after(() => { fs.open = open; });
  const fake = await start(t);
  let told = 0;
  const followed = followNetworkState(fake.file, (state) => state, () => told++, () => {}, () => {});
  t.after(followed.end);
  await until(() => told === 1, "the first reading");
  // Watches made by the first reading may bring one more: held too, it would be the one in the way.
  for (let n = 0; n < 50; n++) await new Promise(setImmediate);
  isHeld = true;
  const before = opened;
  let isDone = false;
  void followed.refresh().then(() => { isDone = true; });
  await until(() => opened > before && release !== undefined, "the held reading");
  followed.end();
  release();
  await until(() => isDone, "the wait to end");
});

test("each of the service's ends stays apart, with its reason", async (t) => {
  let example;
  const fake = await start(t, { onCall: (call) => call.write(`${JSON.stringify(example)}\0`) });
  const kinds = { Refused: "refused", Unavailable: "unavailable", NotJoined: "notJoined", NotKnown: "notKnown" };
  const names = Object.keys(EXAMPLES).filter((name) => /^(refused|unavailable|not-joined|not-known)/.test(name));
  assert.ok(names.length >= 19);
  for (const name of names) {
    example = EXAMPLES[name].answer;
    const result = await fake.network.join(target(HOME));
    assert.equal(result.kind, kinds[example.error.split(".").at(-1)], name);
    assert.notEqual(result.reason, "other", name);
    if (result.kind !== "notKnown") {
      assert.equal(result.reason, example.parameters.reason.replace(/_(\w)/g, (_, letter) => letter.toUpperCase()), name);
    }
  }
  example = EXAMPLES["bad-request"].answer;
  assert.deepEqual(await fake.network.leave(), { kind: "refused", reason: "other" });
  for (const [error, kind] of [["Refused", "refused"], ["Unavailable", "unavailable"], ["NotJoined", "notJoined"]]) {
    example = { error: `com.rougeos.Network.${error}`, parameters: { reason: "new-word" } };
    assert.deepEqual(await fake.network.join(target(HOME)), { kind, reason: "other" });
  }
  example = { error: "com.rougeos.Network.NewError", parameters: {} };
  assert.deepEqual(await fake.network.setWifi(true), { kind: "notKnown" });
});

test("a connection that breaks after the call is not known, and nothing is sent again", async (t) => {
  let end;
  const fake = await start(t, { onCall: (call) => end(call) });
  for (const [what, how] of [
    ["closed with no answer", (call) => call.close()],
    ["cut in the middle of a line", (call) => { call.write('{"parameters":{"netw'); call.close(); }],
    ["not an answer", (call) => call.write("hello\0")],
  ]) {
    end = how;
    assert.deepEqual(await fake.network.join(target(HOME)), { kind: "notKnown" }, what);
    assert.deepEqual(await fake.network.setWifi(true), { kind: "notKnown" }, what);
  }
  assert.equal(fake.calls().length, 6);
});

test("a join is waited for 90 seconds, the others 20", async (t) => {
  const fake = await start(t, { onCall: () => {} });
  mock.timers.enable({ apis: ["setTimeout"] });
  t.after(() => mock.timers.reset());
  for (const [ask, ms] of [
    [() => fake.network.join(target(HOME)), 90_000], [() => fake.network.leave(), 20_000], [() => fake.network.setWifi(true), 20_000],
  ]) {
    const before = fake.calls().length;
    let result;
    void ask().then((r) => { result = r; });
    await until(() => fake.calls().length > before, "the call");
    mock.timers.tick(ms - 1);
    for (let n = 0; n < 50; n++) await new Promise(setImmediate);
    assert.equal(result, undefined);
    mock.timers.tick(1);
    await until(() => result !== undefined, "the end");
    assert.deepEqual(result, { kind: "notKnown" });
  }
});

test("with no service nothing is sent", async (t) => {
  const fake = await start(t);
  await fake.end();
  assert.deepEqual(await fake.network.join(target(HOME)), { kind: "unavailable", reason: "noService" });
  assert.deepEqual(await fake.network.setWifi(true), { kind: "unavailable", reason: "noService" });
  const list = view(t, fake.network);
  await until(() => list.now().kind === "ended");
  assert.deepEqual(list.now(), { kind: "ended", reason: "noService" });
});

test("one look for two views, ended with the last, and the list not kept", async (t) => {
  const fake = await start(t, { seen: [HOME, CAFE] });
  const first = view(t, fake.network);
  await until(() => first.now().kind === "list");
  assert.deepEqual(first.now(), {
    kind: "list", isLooking: false, isComplete: true,
    networks: [
      { name: HOME.name, security: "password", bars: 3, savedId: "7f3a90c2", hasWrongPassword: false },
      { name: CAFE.name, security: "open", bars: 2, savedId: undefined, hasWrongPassword: false },
    ],
  });
  const second = view(t, fake.network);
  assert.equal(second.now().kind, "list");
  first.leave();
  for (let n = 0; n < 50; n++) await new Promise(setImmediate);
  assert.equal(fake.lookers(), 1);
  second.leave();
  await until(() => fake.lookers() === 0, "the look to end");
  assert.deepEqual(fake.network.nearby.current(), { kind: "asking" });
  assert.deepEqual(fake.calls(), ["Look"]);
});

test("the examples' answers to a look are read", async (t) => {
  let look;
  const fake = await start(t, { onCall: (call) => { look = call; } });
  const list = view(t, fake.network);
  await until(() => look !== undefined);
  for (const name of Object.keys(EXAMPLES).filter((one) => one.startsWith("look-"))) {
    const before = list.told.length;
    look.write(`${JSON.stringify(EXAMPLES[name].answer)}\0`);
    await until(() => list.told.length > before, name);
    assert.equal(list.now().networks.length, EXAMPLES[name].answer.parameters.networks.length, name);
    assert.equal(list.now().isLooking, EXAMPLES[name].answer.parameters.is_looking, name);
    assert.equal(list.now().isComplete, EXAMPLES[name].answer.parameters.is_complete, name);
    assert.deepEqual(
      list.now().networks.map((one) => one.hasWrongPassword),
      EXAMPLES[name].answer.parameters.networks.map((one) => one.wrong_password === true), name);
  }
});

test("a view that closes as the first answer comes ends the look", async (t) => {
  const fake = await start(t, { seen: [HOME] });
  let told = 0;
  const leave = fake.network.nearby.subscribe(() => {
    told++;
    leave();
  });
  await until(() => told === 1 && fake.lookers() === 0 && fake.calls().length === 1, "the look to end");
  for (let n = 0; n < 50; n++) await new Promise(setImmediate);
  assert.equal(told, 1);
  assert.deepEqual(fake.network.nearby.current(), { kind: "asking" });
});

test("a look that ends says why, and asks again when asked", async (t) => {
  let end;
  const fake = await start(t, { seen: [HOME], onCall: (call, serve) => (end ? end(call) : void serve()) });
  const list = view(t, fake.network);
  await until(() => list.now().kind === "list");
  // The service starts again while somebody looks.
  await fake.end();
  await until(() => list.now().kind === "ended");
  assert.deepEqual(list.now(), { kind: "ended", reason: "lost" });
  await fake.start();
  fake.network.nearby.askAgain();
  fake.network.nearby.askAgain();
  await until(() => list.now().kind === "list", "the list again");
  assert.equal(fake.calls().length, 2);
  list.leave();

  for (const [reason, how] of [
    ["off", fails("Unavailable", "off")], ["noDevice", fails("Unavailable", "no_device")], ["heldOff", fails("Unavailable", "held_off")],
    ["busy", fails("Unavailable", "busy")], ["notRunning", fails("Unavailable", "not_running")],
    ["notAllowed", fails("Refused", "not_allowed")], ["other", fails("BadRequest")],
    ["lost", (call) => call.answer({ networks: [], is_looking: false, is_complete: true })],
    ["lost", (call) => { call.write('{"parameters":{"netw'); call.close(); }],
    ["lost", (call) => call.write("x".repeat(256 * 1024 + 1))],
  ]) {
    end = how;
    const next = view(t, fake.network);
    await until(() => next.now().kind === "ended", reason);
    assert.deepEqual(next.now(), { kind: "ended", reason });
    next.leave();
  }
});

test("an answer of just the limit is taken", async (t) => {
  const answer = (more) => JSON.stringify({ parameters: { networks: [], is_looking: false, is_complete: true, more }, continues: true });
  const full = answer("x".repeat(256 * 1024 - answer("").length));
  const fake = await start(t, { onCall: (call) => call.write(`${full}\0`) });
  const list = view(t, fake.network);
  await until(() => list.now().kind !== "asking");
  assert.equal(list.now().kind, "list");
});

test("a service that never answers a look is given up after 10 seconds, and one that is quiet later is not", async (t) => {
  let answers = false;
  const fake = await start(t, { onCall: (call) => {
    if (answers) call.progress({ networks: [], is_looking: false, is_complete: true });
  } });
  mock.timers.enable({ apis: ["setTimeout"] });
  t.after(() => mock.timers.reset());
  const list = view(t, fake.network);
  await until(() => fake.calls().length === 1);
  mock.timers.tick(10_000);
  await until(() => list.now().kind === "ended", "the end");
  answers = true;
  fake.network.nearby.askAgain();
  await until(() => list.now().kind === "list", "the list");
  mock.timers.tick(3_600_000);
  for (let n = 0; n < 50; n++) await new Promise(setImmediate);
  assert.equal(list.now().kind, "list");
});

test("the hook looks for as long as a view is on screen", async (t) => {
  const fake = await start(t, { seen: [HOME] });
  const shown = {};
  const View = ({ id }) => {
    shown[id] = useNearbyNetworks(fake.network).nearby;
    return null;
  };
  const views = (...ids) => React.createElement(React.Fragment, null, ...ids.map((id) => React.createElement(View, { key: id, id })));
  let tree;
  await act(async () => { tree = render(views("menu", "settings")); });
  await act(() => until(() => shown.menu.kind === "list" && shown.settings.kind === "list", "both lists"));
  await act(async () => tree.update(views("settings")));
  assert.equal(fake.lookers(), 1);
  await act(async () => tree.unmount());
  await until(() => fake.lookers() === 0, "the look to end");
  assert.deepEqual(fake.calls(), ["Look"]);
});

test("a view that stops showing the list stops the look, and showing it again asks once", async (t) => {
  let end;
  const fake = await start(t, { seen: [HOME], onCall: (call, serve) => (end ? end(call) : void serve()) });
  const shown = {};
  const View = ({ isLooking }) => {
    shown.nearby = useNearbyNetworks(fake.network, isLooking).nearby;
    return null;
  };
  const view = (isLooking) => React.createElement(View, { isLooking });
  let tree;
  await act(async () => { tree = render(view(false)); });
  assert.deepEqual(fake.calls(), []);
  assert.equal(shown.nearby.kind, "asking");
  end = fails("Unavailable", "off");
  await act(async () => tree.update(view(true)));
  await act(() => until(() => shown.nearby.kind === "ended", "the end"));
  // Drawn again, it does not ask again by itself.
  await act(async () => tree.update(view(true)));
  assert.equal(fake.calls().length, 1);
  end = undefined;
  await act(async () => tree.update(view(false)));
  await act(async () => tree.update(view(true)));
  await act(() => until(() => shown.nearby.kind === "list", "the list"));
  assert.deepEqual(fake.calls(), ["Look", "Look"]);
  await act(async () => tree.update(view(false)));
  await until(() => fake.lookers() === 0, "the look to end");
  await act(async () => tree.unmount());
});
