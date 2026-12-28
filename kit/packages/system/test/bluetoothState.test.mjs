// What the Bluetooth client reads (src/bluetoothState.ts): the service's own examples, and words that
// are newer than it. What it does with them is in bluetooth.test.mjs. Run with Node's type stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { readAddAnswer, readBluetoothState, readDetails } from "../src/bluetoothState.ts";

const OWN = new URL("../../../../os/services/bluetooth/examples.jsonl", import.meta.url);
const COPY = new URL("bluetooth-examples.jsonl", import.meta.url);
const EXAMPLES = Object.fromEntries(readFileSync(COPY, "utf8").trim().split("\n").map((line) => {
  const { name, ...rest } = JSON.parse(line);
  return [name, rest];
}));
const named = (prefix) => Object.keys(EXAMPLES).filter((name) => name.startsWith(prefix));

test("the copy of the examples is the base's", { skip: !existsSync(OWN) }, () => {
  assert.equal(readFileSync(COPY, "utf8"), readFileSync(OWN, "utf8"));
});

test("every state and every answer of the examples is read", () => {
  assert.equal(named("state-").length, 3);
  assert.deepEqual(readBluetoothState(JSON.stringify(EXAMPLES["state-no-adapter"].state)), { hasAdapter: false, isOn: false });
  assert.deepEqual(readBluetoothState(JSON.stringify(EXAMPLES["state-on"].state)), { hasAdapter: true, isOn: true });
  const powers = Object.fromEntries(named("watch-").map((name) => [name, readDetails(EXAMPLES[name].answer.parameters).power]));
  assert.deepEqual(powers, {
    "watch-no-adapter": "noAdapter", "watch-off": "off", "watch-off-by-switch": "offBySwitch", "watch-on-none-paired": "on",
    "watch-on": "on", "watch-off-takes-both-keyboards": "on", "watch-on-for-keyboard": "onForKeyboard",
    "watch-connecting-and-failed": "on", "watch-may-not-forget": "on", "watch-administrator": "on",
  });
  const on = readDetails(EXAMPLES["watch-on"].answer.parameters);
  assert.equal(on.offLeavesNoKeyboard, true);
  assert.deepEqual(on.devices.map((d) => [d.kind, d.name?.text, d.link, d.isLastKeyboard, d.battery]), [
    ["keyboard", "Desk keyboard", "connected", true, undefined], ["mouse", undefined, "notConnected", false, undefined],
    ["headphones", "Desk headphones", "connected", false, 70],
  ]);
  assert.deepEqual(readDetails(EXAMPLES["watch-may-not-forget"].answer.parameters).devices[0].may, ["connect", "disconnect"]);
  for (const name of named("add-")) readAddAnswer(EXAMPLES[name].answer.parameters);
  assert.equal(readAddAnswer(EXAMPLES["add-compare"].answer.parameters).pairing.question.number, "042117");
  assert.deepEqual(
    ["add-compare", "add-type-on-device", "add-type-number-here", "add-type-code-here"]
      .map((name) => readAddAnswer(EXAMPLES[name].answer.parameters).pairing.question.kind),
    ["compare", "typeOnDevice", "typeNumberHere", "typeCodeHere"],
  );
  assert.deepEqual(
    named("add-ended-").map((name) => readAddAnswer(EXAMPLES[name].answer.parameters).ended.end),
    ["paired", "refusedHere", "refusedByDevice", "outOfReach", "timedOut", "notKnown"],
  );
});

test("words and fields that are newer than this app are passed over", () => {
  const details = readDetails({
    power: "charging", off_leaves_no_keyboard: false, off_leaves_no_pointer: false, extra: 1,
    devices: [{
      device: "a", number: 1, kind: "toaster", link: "half", has_failed: false, is_last_keyboard: false, is_last_pointer: false,
      may: ["connect", "explode"], colour: "red",
    }],
  });
  assert.equal(details.power, "notKnown");
  assert.deepEqual([details.devices[0].kind, details.devices[0].link, details.devices[0].may], ["other", "notKnown", ["connect"]]);
  const add = readAddAnswer({
    session: "s", is_searching: true, found: [], pairing: { found: "f", question: { question: 1, kind: "smell" } },
    ended: { number: 1, found: "f", end: "vanished" },
  });
  assert.deepEqual([add.pairing.question.kind, add.ended.end], ["other", "notKnown"]);
  assert.throws(() => readBluetoothState('{"version":2,"has_adapter":true,"on":true,"changed":1}'));
  assert.throws(() => readDetails({ power: "on" }));
});
