// The computer's Bluetooth (src/bluetooth.ts and the files beside it): the service's own examples, the
// state file, the devices followed, each end of each call, and adding a device, over the stand-in and
// over a real socket. Run with Node's type stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { inspect } from "node:util";
import * as React from "react";
import { act, create as render } from "react-test-renderer";
import { current, watch } from "../src/family.ts";
import { BluetoothName, bluetoothAt, deviceName, quotedDeviceName, useAddDevice } from "../src/bluetooth.ts";
import { fakeBluetooth } from "../src/bluetoothTesting.ts";
import { startFakeBluetooth, startFakeService } from "../src/testing.ts";

globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const COPY = new URL("bluetooth-examples.jsonl", import.meta.url);
const EXAMPLES = Object.fromEntries(readFileSync(COPY, "utf8").trim().split("\n").map((line) => {
  const { name, ...rest } = JSON.parse(line);
  return [name, rest];
}));
const named = (prefix) => Object.keys(EXAMPLES).filter((name) => name.startsWith(prefix));
const INTERFACE = "com.rougeos.Bluetooth";

/** Waits for `isSo`, for a few seconds. */
async function until(isSo, what = "it") {
  const end = performance.now() + 5000;
  while (!isSo()) {
    assert.ok(performance.now() < end, `waited for ${what}`);
    await new Promise((resolve) => setTimeout(resolve, 2));
  }
}
const pause = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

/** Watches a source, and keeps what it has been. */
function follow(t, source) {
  const seen = [];
  t.after(watch(source, () => seen.push(current(source))));
  const now = () => current(source);
  return {
    seen, now,
    value: () => (now().kind === "value" ? now().value : undefined),
    has: async (isSo, what) => until(() => now().kind === "value" && isSo(now().value), what),
  };
}

/** A reader of an Add. */
function read(t, add) {
  const told = [];
  const ends = [];
  add.onPairingEnd((end) => ends.push(end));
  const leave = add.subscribe(() => told.push(add.current()));
  t.after(leave);
  const now = () => add.current();
  return { told, ends, leave, now, is: (isSo, what) => until(() => isSo(now()), what) };
}
const isOpen = (state) => state.kind === "open";

/** A stand-in, an Add on it that is open, and one found device. */
async function adding(t, options, one = { name: "Headphones", kind: "headphones" }) {
  const fake = fakeBluetooth(options);
  const add = fake.bluetooth.add();
  const view = read(t, add);
  await view.is(isOpen, "the Add");
  const found = fake.find(one);
  await view.is((state) => state.found.length === 1, "the device");
  return { fake, add, view, found };
}

async function pairing(t, options) {
  const it = await adding(t, options);
  assert.deepEqual(await it.add.pair(it.found), { kind: "done" });
  await it.view.is((state) => state.pairing, "the pairing");
  return it;
}

test("the calls are the examples' own, and each answer of a call has one end", async (t) => {
  let answer = EXAMPLES["set-power-done"].answer;
  const came = [];
  const service = await startFakeService({ interface: INTERFACE, socket: { path: "" } }, (call) => {
    came.push({ method: `${INTERFACE}.${call.method}`, parameters: call.parameters, ...(call.isFollowed && { more: true }) });
    if (call.isFollowed) return call.progress(EXAMPLES[call.method === "Add" ? "add-first" : "watch-on"].answer.parameters);
    if (answer.error) return call.fail(answer.error.slice(INTERFACE.length + 1), answer.parameters);
    call.answer(answer.parameters);
  });
  t.after(service.stop);
  const of = bluetoothAt({ file: `${service.folder}/none/state.json`, socket: `${service.folder}/service` });

  await of.setPower(true);
  await of.setPower(false);
  await of.connect("7f3a90c2");
  await of.disconnect("7f3a90c2");
  await of.forget("7f3a90c2");
  const add = of.add();
  const view = read(t, add);
  await view.is(isOpen, "the Add");
  await add.pair("f3");
  await add.answer(1, true);
  await add.answer(1, false);
  await add.answer(3, true, "042117");
  await add.answer(4, true, "0000");
  await add.cancel();
  await add.searchAgain();
  const details = follow(t, of.details);
  await details.has(() => true, "Watch");
  const requests = Object.values(EXAMPLES).flatMap((example) => (example.request ? [example.request] : []));
  const sorted = (list) => list.map((one) => JSON.stringify(one, Object.keys({ ...one, ...one.parameters }).sort())).sort();
  assert.deepEqual(sorted(came), sorted(requests));

  const ends = {};
  for (const name of [...named("refused-"), ...named("unavailable-"), "not-known", "bad-request"]) {
    answer = EXAMPLES[name].answer;
    const { kind, reason } = await of.connect("7f3a90c2");
    ends[name] = reason === undefined ? kind : `${kind} ${reason}`;
  }
  assert.deepEqual(ends, {
    "refused-not-allowed": "refused notAllowed", "refused-locked": "refused locked", "refused-changed": "refused changed",
    "refused-value": "refused value", "unavailable-no-adapter": "unavailable noAdapter", "unavailable-off": "unavailable off",
    "unavailable-held-off": "unavailable heldOff", "unavailable-not-running": "unavailable notRunning",
    "unavailable-busy": "unavailable busy", "unavailable-failed": "unavailable failed", "not-known": "notKnown",
    "bad-request": "refused other",
  });
});

test("each way that the Add ends, as the examples have it", async (t) => {
  const ends = {};
  for (const name of [...named("stopped-"), "unavailable-busy", "unavailable-off", "unavailable-held-off", "refused-locked", "refused-not-allowed", "not-known"]) {
    const { error, parameters } = EXAMPLES[name].answer;
    const service = await startFakeService({ interface: INTERFACE, socket: { path: "" } }, (call) => call.fail(error.slice(INTERFACE.length + 1), parameters));
    const view = read(t, bluetoothAt({ file: "/nowhere", socket: `${service.folder}/service` }).add());
    await view.is((state) => state.kind === "ended", name);
    ends[name] = view.now().reason;
    view.leave();
    await service.stop();
  }
  assert.deepEqual(ends, {
    "stopped-locked": "locked", "stopped-sleep": "sleep", "stopped-behind": "behind", "stopped-off": "off",
    "stopped-no-adapter": "noAdapter", "stopped-not-running": "notRunning", "stopped-too-long": "tooLong",
    "unavailable-busy": "busy", "unavailable-off": "off", "unavailable-held-off": "heldOff", "refused-locked": "locked",
    "refused-not-allowed": "notAllowed", "not-known": "lost",
  });
});

test("the state is the file's; no file is not known, which is not \"no adapter\"", async (t) => {
  const fake = await startFakeBluetooth();
  t.after(fake.stop);
  const state = follow(t, fake.bluetooth.state);
  await state.has((value) => value.isOn && value.hasAdapter, "on");
  await fake.setFile(undefined);
  await until(() => state.now().kind === "unknown", "no file");
  await fake.setFile('{"version":9}');
  await pause(200);
  assert.equal(state.now().kind, "unknown");
  fake.setPower("off");
  await state.has((value) => !value.isOn, "off");
  const none = follow(t, bluetoothAt({ file: "/nowhere/bluetooth/state.json", socket: "/nowhere/socket" }).state);
  await until(() => none.now().kind === "noService", "no service");
});

test("changes of the file's number alone are not news", async (t) => {
  const fake = fakeBluetooth({ devices: [{ name: "Desk headphones", kind: "headphones" }] });
  const state = follow(t, fake.bluetooth.state);
  await state.has(() => true, "the state");
  fake.setLink("Desk headphones", "connected");
  await pause(20);
  assert.equal(state.seen.length, 1);
});

test("the devices are followed only while read, and are not known until a Watch answer", async (t) => {
  const fake = fakeBluetooth({ devices: [{ name: "Desk keyboard", kind: "keyboard", link: "connected" }] });
  assert.equal(current(fake.bluetooth.details).kind, "unknown");
  assert.equal(fake.watchers(), 0);
  const seen = [];
  const leave = watch(fake.bluetooth.details, () => seen.push(current(fake.bluetooth.details)));
  await until(() => seen.length === 1, "the first answer");
  assert.equal(seen[0].value.devices[0].isLastKeyboard, true);
  assert.equal(fake.watchers(), 1);
  leave();
  await until(() => fake.watchers() === 0, "the watch to go");
  assert.deepEqual(fake.calls(), ["Watch"]);
});

test("after a break the devices are not known, and come back by themselves", async (t) => {
  const fake = fakeBluetooth({ devices: [{ name: "Desk headphones", kind: "headphones" }] });
  const details = follow(t, fake.bluetooth.details);
  await details.has(() => true, "the list");
  const first = details.value().devices[0].device;
  fake.restart();
  await until(() => details.now().kind === "unknown", "not known");
  await details.has((value) => value.devices.length === 1 && value.devices[0].device !== first, "the list again");
  assert.ok(details.seen.every((now) => now.kind !== "value" || now.value.devices.length === 1), "no empty list in between");
  fake.end();
  await until(() => details.now().kind === "noService", "no service");
  fake.start();
  await details.has(() => true, "the service back");
});

test("a caller who is not let in is not told that there are no devices", async (t) => {
  const fake = fakeBluetooth({ caller: "stranger", devices: [{ name: "Desk headphones", kind: "headphones" }] });
  const details = follow(t, fake.bluetooth.details);
  await pause(50);
  assert.equal(details.now().kind, "unknown");
  assert.deepEqual(await fake.bluetooth.setPower(false), { kind: "refused", reason: "notAllowed" });
});

test("what is shown is what Watch says, and a done call waits for it, a second at most", async (t) => {
  const fake = fakeBluetooth({ devices: [{ name: "Desk headphones", kind: "headphones" }] });
  const details = follow(t, fake.bluetooth.details);
  await details.has(() => true, "the list");
  const { device } = details.value().devices[0];
  const release = fake.holdWatch();
  let ended;
  const call = fake.bluetooth.connect(device).then((result) => (ended = result));
  await pause(100);
  assert.equal(details.value().devices[0].link, "notConnected", "a reply changes nothing shown");
  assert.equal(ended, undefined, "the call waits for the list");
  release();
  assert.deepEqual(await call, { kind: "done" });
  assert.equal(details.value().devices[0].link, "connected");

  const again = fake.holdWatch();
  const started = performance.now();
  assert.deepEqual(await fake.bluetooth.forget(device), { kind: "done" });
  assert.ok(performance.now() - started >= 900, "a second");
  assert.equal(details.value().devices.length, 1);
  again();
});

test("a call whose reply is lost is not known, and is not sent again", async () => {
  const fake = fakeBluetooth();
  fake.loseReply("SetPower");
  assert.deepEqual(await fake.bluetooth.setPower(false), { kind: "notKnown" });
  await pause(50);
  assert.deepEqual(fake.calls(), ["SetPower"]);
});

test("the stand-in refuses what the service refuses", async (t) => {
  const fake = fakeBluetooth({
    devices: [{ name: "Desk keyboard", kind: "keyboard", link: "connected" }, { name: "Phone", kind: "phone", mayNot: ["forget"], isOutOfReach: true }],
  });
  const details = follow(t, fake.bluetooth.details);
  await details.has(() => true, "the list");
  const [keyboard, phone] = details.value().devices;
  assert.deepEqual(await fake.bluetooth.forget(phone.device), { kind: "refused", reason: "notAllowed" });
  assert.deepEqual(await fake.bluetooth.connect("old"), { kind: "refused", reason: "changed" });
  assert.deepEqual(await fake.bluetooth.connect(phone.device), { kind: "unavailable", reason: "failed" });
  await details.has((value) => value.devices[1].hasFailed, "the failure");
  fake.setLocked(true);
  assert.deepEqual(await fake.bluetooth.disconnect(keyboard.device), { kind: "refused", reason: "locked" });
  fake.setLocked(false);
  fake.setPower("off_by_switch");
  assert.deepEqual(await fake.bluetooth.setPower(true), { kind: "unavailable", reason: "heldOff" });
  assert.deepEqual(await fake.bluetooth.connect(keyboard.device), { kind: "unavailable", reason: "heldOff" });
});

test("two keyboards: neither is the last, and switching off leaves none; the same name is numbered", async (t) => {
  const fake = fakeBluetooth({
    devices: [{ name: "Desk keyboard", kind: "keyboard", link: "connected" }, { name: "Desk keyboard", kind: "keyboard", link: "connected" }],
  });
  const details = follow(t, fake.bluetooth.details);
  await details.has(() => true, "the list");
  assert.equal(details.value().offLeavesNoKeyboard, true);
  assert.deepEqual(details.value().devices.map((d) => [d.number, d.isLastKeyboard]), [[1, false], [2, false]]);
});

test("the setup of a new computer adds keyboards and pointers only", async (t) => {
  const fake = fakeBluetooth({ caller: "setup" });
  const view = read(t, fake.bluetooth.add());
  await view.is(isOpen, "the Add");
  assert.equal(fake.find({ name: "Headphones", kind: "headphones" }), undefined);
  assert.ok(fake.find({ kind: "mouse" }));
});

test("searching again keeps the rows, and a row stays after a pairing that failed", async (t) => {
  const { fake, add, view } = await pairing(t);
  fake.endPairing("out_of_reach");
  await view.is((state) => state.ended, "the end");
  const before = view.told.length;
  fake.endSearch();
  await view.is((state) => !state.isSearching, "the end of the search");
  assert.deepEqual(await add.searchAgain(), { kind: "done" });
  await view.is((state) => state.isSearching, "the search");
  assert.deepEqual(view.told.slice(before - 1).map((state) => state.found.length).filter((length) => length !== 1), [], "a row was lost");
});

test("each question is answered as it is asked, and an answer to one that has gone is no error", async (t) => {
  const { fake, add, view } = await pairing(t);
  fake.ask("type_number_here");
  await view.is((state) => state.pairing.question, "the question");
  const { question } = view.now().pairing.question;
  assert.deepEqual(await add.answer(question, true), { kind: "refused", reason: "value" });
  assert.deepEqual(await add.answer(question, false, "000000"), { kind: "refused", reason: "value" });
  assert.deepEqual(await add.answer(question, true, "042117"), { kind: "done" });
  assert.deepEqual(await add.answer(question, true, "042117"), { kind: "gone" });
  fake.ask("type_on_device", { number: "582031", typed: 0 });
  await view.is((state) => state.pairing.question, "the number");
  fake.type(3);
  await view.is((state) => state.pairing.question.typed === 3, "the digits");
  assert.equal(view.now().pairing.question.number, "582031");
  fake.ask("compare", { number: "042117" });
  await view.is((state) => state.pairing.question.kind === "compare", "the comparison");
  assert.deepEqual(await add.answer(view.now().pairing.question.question, false), { kind: "done" });
  await view.is((state) => state.ended?.end === "refusedHere", "no");
});

test("an end of a pairing is told once, and a paired device leads to its row", async (t) => {
  const { fake, add, view, found } = await pairing(t);
  fake.endPairing("refused_by_device");
  await view.is((state) => state.ended, "the end");
  fake.endSearch();
  await add.searchAgain();
  await view.is((state) => state.isSearching, "the search");
  assert.deepEqual(view.ends.map((end) => [end.number, end.end]), [[1, "refusedByDevice"]]);

  await add.pair(found);
  await view.is((state) => state.pairing, "again");
  fake.endPairing("paired");
  await view.is((state) => state.ended?.end === "paired", "paired");
  assert.deepEqual(view.ends.map((end) => end.number), [1, 2]);
  const details = follow(t, fake.bluetooth.details);
  await details.has((value) => value.devices.some((d) => d.device === view.ends[1].device), "the row");

  fake.stopAdd("sleep");
  await view.is((state) => state.kind === "ended", "sleep");
  assert.equal(view.now().ended.end, "paired", "the last end stays with the end of the Add");
  assert.equal(view.ends.length, 2);
});

test("the last reader leaving cancels everything, without a call to close", async (t) => {
  const fake = await startFakeBluetooth();
  t.after(fake.stop);
  const add = fake.bluetooth.add();
  const view = read(t, add);
  await view.is(isOpen, "the Add");
  view.leave();
  await until(() => !fake.isAdding(), "the Add to go");
  assert.equal(add.current().kind, "asking");
});

test("a component that goes away cancels its Add, and a second mount of StrictMode makes one call", async () => {
  const fake = fakeBluetooth();
  let page;
  const Window = () => {
    page = useAddDevice(undefined, fake.bluetooth);
    return null;
  };
  let tree;
  await act(async () => {
    tree = render(React.createElement(React.StrictMode, null, React.createElement(Window)), { unstable_strictMode: true });
  });
  await act(() => until(() => page.state.kind === "open", "the Add"));
  assert.deepEqual(fake.calls(), ["Add"]);
  await act(async () => tree.unmount());
  await until(() => !fake.isAdding(), "the Add to go");
});

test("one Add in the computer: a second is told busy", async (t) => {
  const fake = fakeBluetooth();
  await read(t, fake.bluetooth.add()).is(isOpen, "the first");
  await read(t, fake.bluetooth.add()).is((state) => state.reason === "busy", "the second");
});

test("after an end nothing asks by itself; searching again asks once, and ends at once while the reason holds", async (t) => {
  const { fake, add, view } = await adding(t);
  fake.setPower("off");
  await view.is((state) => state.reason === "off", "off");
  await pause(1200);
  t.after(add.subscribe(() => {}));
  assert.deepEqual(fake.calls(), ["Add"]);
  assert.deepEqual(await add.searchAgain(), { kind: "done" });
  await view.is((state) => state.kind === "ended", "off again");
  assert.equal(view.now().reason, "off");
  fake.setPower("on");
  await add.searchAgain();
  await view.is(isOpen, "a new Add");
  assert.deepEqual(fake.calls(), ["Add", "Add", "Add"]);
});

test("close cancels everything, for good", async (t) => {
  const { fake, add, view, found } = await adding(t);
  add.close();
  await until(() => !fake.isAdding(), "the Add to go");
  assert.equal(view.now().reason, "closed");
  assert.deepEqual(await add.pair(found), { kind: "refused", reason: "changed" });
  await add.searchAgain();
  await pause(20);
  assert.equal(view.now().reason, "closed");
  assert.equal(fake.isAdding(), false);
});

test("a service that starts again ends the Add as lost, and its old session is changed", async (t) => {
  const fake = await startFakeBluetooth();
  t.after(fake.stop);
  const add = fake.bluetooth.add();
  const view = read(t, add);
  await view.is(isOpen, "the Add");
  fake.restart();
  await view.is((state) => state.reason === "lost", "lost");
  assert.deepEqual(await add.cancel(), { kind: "refused", reason: "changed" });
});

test("a state that is printed shows no device's name", async (t) => {
  const { fake, view } = await pairing(t, { devices: [{ name: "Marked name", kind: "keyboard" }] });
  const details = follow(t, fake.bluetooth.details);
  await details.has(() => true, "the list");
  fake.endPairing("timed_out");
  await view.is((state) => state.ended, "the end");
  const printed = inspect([details.now(), view.now()], { depth: 20 });
  assert.ok(printed.includes("BluetoothName"));
  assert.ok(!printed.includes("Marked") && !printed.includes("Headphones"), "a name is printed");
});

test("a device's words: its name set apart, the word for its kind, its number", () => {
  const named = { name: new BluetoothName("Desk\u202E keyboard\u2069"), kind: "keyboard", number: 1 };
  assert.equal(String(deviceName(named)), "\u2068Desk keyboard\u2069");
  // In a message the framework isolates a value where right-to-left text is involved.
  assert.equal(String(quotedDeviceName(named)), "“Desk keyboard”");
  assert.equal(String(deviceName({ ...named, number: 2 })), "Desk keyboard (2)");
  assert.equal(String(quotedDeviceName({ ...named, number: 2 })), "“Desk keyboard” (2)");
  const hebrew = { ...named, name: new BluetoothName("\u05E9\u05DC\u05D5\u05DD\u202E") };
  for (const words of [deviceName(hebrew), quotedDeviceName(hebrew), deviceName({ ...hebrew, number: 2 })]) {
    assert.ok(String(words).includes("\u2068\u05E9\u05DC\u05D5\u05DD\u2069"), "a right-to-left name is set apart");
  }
  const kinds = ["keyboard", "mouse", "headphones", "speaker", "gamepad", "phone", "computer", "other"];
  assert.deepEqual(kinds.map((kind) => String(deviceName({ name: undefined, kind, number: 1 }))),
    ["Keyboard", "Mouse", "Headphones", "Speaker", "Game Controller", "Phone", "Computer", "Device"]);
  assert.equal(String(quotedDeviceName({ name: undefined, kind: "mouse", number: 2 })), "Mouse (2)");
});
