// The trial of the Bluetooth client against the real service, on a built system: bundled to one file
// that needs only Node (T2224). Run as the person at the screen, on a computer with an adapter (a
// virtual one will do) that is not locked:
//
//     node bluetooth-trial.mjs [--pair NAME]
//
// It switches Bluetooth off and on again and leaves it on, and adds nothing. With `--pair NAME` it also
// pairs the device near by of that name, says yes to a number to compare, connects, disconnects and
// forgets it. It prints no device's name. `--at SOCKET --file FILE` runs it where there is no system,
// against the package's stand-in.
import assert from "node:assert/strict";
import { bluetoothAt } from "../src/bluetooth.ts";
import { current, watch } from "../src/family.ts";

const args = process.argv.slice(2);
const after = (flag, otherwise) => (args.includes(flag) ? args[args.indexOf(flag) + 1] : otherwise);
const bluetooth = bluetoothAt({
  file: after("--file", "/run/rouge/bluetooth/state.json"),
  socket: after("--at", "/run/rouge-bluetooth/socket"),
});
const name = after("--pair", undefined);
let failed = 0;

async function check(what, run) {
  try {
    await run();
    console.log(`PASS ${what}`);
  } catch (error) {
    failed++;
    console.log(`FAIL ${what}: ${error.message.replace(/\s+/g, " ")}`);
  }
}

/** Waits for `isSo`, `seconds` at most. */
async function until(isSo, what, seconds = 15) {
  const end = Date.now() + seconds * 1000;
  while (!isSo()) {
    assert.ok(Date.now() < end, `waited ${seconds} s for ${what}`);
    await new Promise((resolve) => setTimeout(resolve, 50));
  }
}

const sources = [bluetooth.state, bluetooth.details].map((source) => [source, watch(source, () => {})]);
const state = () => current(bluetooth.state);
const details = () => current(bluetooth.details);
const value = (of) => (of.kind === "value" ? of.value : undefined);

await check("the file says that there is an adapter", async () => {
  await until(() => value(state())?.hasAdapter, "an adapter");
});
await check("the devices are told", async () => {
  await until(() => details().kind === "value", "Watch");
});
await check("switched off, and the file and Watch say so", async () => {
  assert.deepEqual(await bluetooth.setPower(false), { kind: "done" });
  await until(() => value(state())?.isOn === false && value(details())?.power === "off", "off");
});
await check("switched on again", async () => {
  assert.deepEqual(await bluetooth.setPower(true), { kind: "done" });
  await until(() => value(state())?.isOn === true && value(details())?.power === "on", "on");
});
await check("an old device is changed", async () => {
  assert.deepEqual(await bluetooth.connect("trial0"), { kind: "refused", reason: "changed" });
});

const add = bluetooth.add();
const ends = [];
add.onPairingEnd((end) => ends.push(end));
const leave = add.subscribe(() => {});
await check("adding a device searches", async () => {
  await until(() => add.current().kind === "open", "Add");
  assert.equal(add.current().isSearching, true);
});
await check("a second is told that the computer is busy", async () => {
  const second = bluetooth.add();
  const close = second.subscribe(() => {});
  await until(() => second.current().kind === "ended", "the second's end");
  assert.equal(second.current().reason, "busy");
  close();
});
await check("cancel with nothing under way, and search again", async () => {
  assert.deepEqual(await add.cancel(), { kind: "done" });
  assert.deepEqual(await add.searchAgain(), { kind: "done" });
});
await check("a device that is not listed is changed", async () => {
  assert.deepEqual(await add.pair("trial0"), { kind: "refused", reason: "changed" });
});
await check("an answer to no question is gone", async () => {
  assert.deepEqual(await add.answer(1, true), { kind: "gone" });
});

if (name !== undefined) {
  const near = () => add.current().found?.find((found) => found.name?.text === name);
  await check("the device is found", async () => {
    await until(() => near(), "the device", 60);
  });
  await check("it is paired", async () => {
    assert.deepEqual(await add.pair(near().found), { kind: "done" });
    let answered;
    await until(() => {
      const question = add.current().pairing?.question;
      if (question && question.question !== answered) {
        answered = question.question;
        assert.equal(question.kind, "compare");
        void add.answer(question.question, true);
      }
      return ends.length > 0;
    }, "the end of the pairing", 60);
    assert.equal(ends[0].end, "paired");
    await until(() => value(details())?.devices.some((device) => device.device === ends[0].device), "its row");
  });
  await check("disconnected, connected and forgotten", async () => {
    const { device } = ends[0];
    const link = () => value(details())?.devices.find((one) => one.device === device)?.link;
    assert.deepEqual(await bluetooth.disconnect(device), { kind: "done" });
    await until(() => link() === "notConnected", "not connected");
    assert.deepEqual(await bluetooth.connect(device), { kind: "done" });
    await until(() => link() === "connected", "connected", 40);
    assert.deepEqual(await bluetooth.forget(device), { kind: "done" });
    await until(() => link() === undefined, "forgotten");
  });
}

await check("closed, and another can be opened", async () => {
  leave();
  // The service may need a moment to see that the first has gone.
  const end = Date.now() + 5000;
  for (;;) {
    const next = bluetooth.add();
    const close = next.subscribe(() => {});
    await until(() => next.current().kind !== "asking", "the next Add");
    const { kind, reason } = next.current();
    close();
    if (kind === "open") return;
    assert.ok(Date.now() < end, `still ${reason}`);
    await new Promise((resolve) => setTimeout(resolve, 200));
  }
});

for (const [, end] of sources) end();
console.log(failed === 0 ? "PASS: 0 failed" : `FAIL: ${failed} failed`);
process.exitCode = failed === 0 ? 0 : 1;
