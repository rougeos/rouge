// Opening a volume and ejecting a disk (src/disks.ts), against the package's stand-in and against
// answers as the base's examples have them. They need the native module (openFolder); that a folder is
// the root of a mount is tried on real mounts in trial/disksMounts.mjs. Run with Node's type stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { mkdirSync, readFileSync, renameSync, writeFileSync } from "node:fs";
import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { holdEntries } from "@rouge-kit/fs";
import { needsNative } from "../../fs/test/native.mjs";
import { canBeTakenOut, disksAt } from "../src/disks.ts";
import { startFakeDisks, startFakeService } from "../src/testing.ts";

const { skip } = needsNative("openFolder");

const EXAMPLES = Object.fromEntries(readFileSync(new URL("disks-examples.jsonl", import.meta.url), "utf8").trim().split("\n")
  .map((line) => {
    const { name, ...rest } = JSON.parse(line);
    return [name, rest];
  }));
const ID = "3f9a1c2b-41";
const P1 = `${ID}-p1`;

const until = async (condition, what) => {
  const deadline = performance.now() + 30_000;
  while (!(await condition())) {
    assert.ok(performance.now() < deadline, `not seen: ${what}`);
    await new Promise((resolve) => setTimeout(resolve, 5));
  }
};

/** The stand-in, with the state as an app follows it. */
async function standIn(t, options) {
  const fake = await startFakeDisks(options);
  t.after(() => fake.stop());
  let value;
  t.after(fake.disks.state.observe((told) => (value = told), () => {}, () => {}));
  await until(() => value !== undefined, "the first state");
  return { fake, disks: fake.disks, state: () => value };
}

async function openOne(t, disks, volume) {
  const result = await disks.open(volume);
  assert.equal(result.kind, "opened", result.kind + (result.reason ?? ""));
  t.after(() => result.folder.close());
  return result;
}

/** A service that answers as `answer` says, over a state file the test writes. */
async function plain(t, answer, { isMountRoot = async () => true } = {}) {
  const folder = await mkdtemp(join(tmpdir(), "kit-"));
  const file = join(folder, "state.json");
  let written = 812_500_000;
  const write = (state) => {
    writeFileSync(`${file}.new`, JSON.stringify({ ...state, written: ++written }));
    renameSync(`${file}.new`, file);
  };
  /** An example's state, its folders in the test's own folder. */
  const stateOf = (name, change = () => {}) => {
    const state = structuredClone(EXAMPLES[name].state);
    for (const volume of state.disks.flatMap((disk) => disk.volumes)) {
      if (volume.folder === undefined) continue;
      volume.folder = join(folder, volume.folder.split("/").at(-1));
      mkdirSync(volume.folder, { recursive: true });
    }
    change(state);
    return state;
  };
  write(stateOf("state-closed"));
  const service = await startFakeService(
    { interface: "com.rougeos.Disks", socket: { perPerson: "disks" } }, (call) => void answer(call, { write, stateOf, folder }), folder,
  );
  t.after(async () => {
    await service.stop();
    await rm(folder, { recursive: true, force: true });
  });
  return { disks: disksAt({ file, socket: join(folder, "disks"), isMountRoot }), write, stateOf, folder, calls: service.calls };
}

const said = (name) => (call) => {
  const { error, parameters } = EXAMPLES[name].answer;
  if (error) call.fail(error.slice("com.rougeos.Disks.".length), parameters);
  else call.answer(parameters);
};

test("open: a volume of the file's opening, as an open folder, and no path", { skip }, async (t) => {
  const { fake, disks, state } = await standIn(t);
  const attachment = fake.plugIn({ name: "Stick", volumes: [{ name: "HOLIDAY" }] });
  const opened = await openOne(t, disks, `${attachment}-p1`);
  assert.ok(opened.folder.fd >= 0);
  assert.equal(opened.untilClosing().aborted, false);
  await until(() => state().disks[0].volumes[0].opening === opened.opening, "the opening in the state");
  assert.deepEqual(Object.keys(opened).sort(), ["folder", "kind", "opening", "readOnly", "untilClosing"]);
  const again = await openOne(t, disks, `${attachment}-p1`);
  assert.equal(again.opening, opened.opening);
});

test("open: the folder is the file's, never the reply's", { skip }, async (t) => {
  const seen = [];
  const { disks } = await plain(t, (call, { write, stateOf, folder }) => {
    write(stateOf("state-open"));
    call.answer({ opening: 812300417, folder: join(folder, "not-this-one") });
  }, { isMountRoot: async (folder) => seen.push(folder.fd) > 0 });
  const opened = await openOne(t, disks, P1);
  assert.equal(opened.opening, 812300417);
  assert.equal(seen.length, 1);
});

test("open: each way that nothing was done, as the examples answer", { skip }, async (t) => {
  let next;
  const { disks, calls } = await plain(t, (call) => said(next)(call));
  const expected = {
    "refused-gone": { kind: "refused", reason: "gone" },
    "refused-behind": { kind: "refused", reason: "behind" },
    "refused-locked": { kind: "refused", reason: "locked" },
    "refused-in-use": { kind: "refused", reason: "inUse" },
    "refused-encrypted": { kind: "refused", reason: "encrypted" },
    "refused-not-readable": { kind: "refused", reason: "notReadable" },
    "refused-closing": { kind: "refused", reason: "closing" },
    "refused-not-allowed": { kind: "refused", reason: "notAllowed" },
    "unavailable-not-running": { kind: "unavailable", reason: "notRunning" },
    "unavailable-busy": { kind: "unavailable", reason: "busy" },
    "bad-request": { kind: "refused", reason: "other" },
    "not-opened": { kind: "notOpened" },
    "not-known": { kind: "notKnown" },
  };
  for (const [name, result] of Object.entries(expected)) {
    next = name;
    assert.deepEqual(await disks.open(P1), result, name);
  }
  assert.equal(calls.length, Object.keys(expected).length);
});

test("open: after a lost reply the file says it", { skip }, async (t) => {
  const { fake, disks } = await standIn(t);
  const attachment = fake.plugIn();
  fake.loseReply();
  const opened = await openOne(t, disks, `${attachment}-p1`);
  assert.ok(opened.folder.fd >= 0);
  const other = await plain(t, (call) => call.close());
  assert.deepEqual(await other.disks.open(P1), { kind: "notKnown" });
});

test("open: the same disk back under the same name is not the one asked for", { skip }, async (t) => {
  const { fake, disks, state } = await standIn(t);
  const attachment = fake.plugIn({ name: "Stick", volumes: [{ name: "HOLIDAY" }] });
  const held = fake.holdCall();
  const asked = disks.open(`${attachment}-p1`);
  await until(() => fake.calls.length === 1, "the call");
  fake.unplug(attachment);
  const back = fake.plugIn({ name: "Stick", volumes: [{ name: "HOLIDAY" }] });
  held.release();
  assert.deepEqual(await asked, { kind: "refused", reason: "gone" });
  await until(() => state().disks[0]?.attachment === back, "the new one");
  assert.equal(state().disks[0].volumes[0].state, "closed");
});

test("open: done, and by then another attachment with the same names is open", { skip }, async (t) => {
  const { disks } = await plain(t, (call, { write, stateOf }) => {
    write(stateOf("state-open", (state) => {
      state.disks[0].attachment = "3f9a1c2b-99";
      state.disks[0].volumes[0].volume = "3f9a1c2b-99-p1";
    }));
    call.answer({ opening: 812300417, folder: "/" });
  });
  assert.deepEqual(await disks.open(P1), { kind: "notOpened" });
});

test("open: a folder that is no mount's root is not given, and is closed", { skip }, async (t) => {
  let looked;
  const { fake, disks } = await standIn(t, { isMountRoot: async (folder) => ((looked = folder), false) });
  const attachment = fake.plugIn();
  assert.deepEqual(await disks.open(`${attachment}-p1`), { kind: "notOpened" });
  assert.equal(looked.fd, -1);
});

test("open: the file is read afresh after the folder is open", { skip }, async (t) => {
  for (const change of ["restart", "unplug"]) {
    let fake, attachment, looked;
    const stand = await standIn(t, {
      isMountRoot: async (folder) => {
        looked = folder;
        if (change === "restart") fake.restart();
        else fake.unplug(attachment);
        return true;
      },
    });
    fake = stand.fake;
    attachment = fake.plugIn();
    assert.deepEqual(await stand.disks.open(`${attachment}-p1`), { kind: "notOpened" }, change);
    assert.equal(looked.fd, -1, change);
  }
});

test("open: a volume that is closing as it is proven is given with an aborted signal", { skip }, async (t) => {
  const stand = await plain(t, (call, { write, stateOf }) => {
    write(stateOf("state-open"));
    call.answer({ opening: 812300417, folder: "/" });
  }, { isMountRoot: async () => (stand.write(stand.stateOf("state-closing")), true) });
  const opened = await openOne(t, stand.disks, P1);
  assert.equal(opened.untilClosing().aborted, true);
});

test("letting go: at closing, a new signal after `busy`, the same opening opened again", { skip }, async (t) => {
  const { fake, disks } = await standIn(t);
  const attachment = fake.plugIn({ volumes: [{}, {}] });
  const first = await openOne(t, disks, `${attachment}-p1`);
  const before = first.untilClosing();
  fake.setBusy(`${attachment}-p1`, true);
  const held = fake.holdEject();
  const asked = disks.eject(attachment);
  await until(() => before.aborted, "the abort at closing");
  assert.equal(first.untilClosing().aborted, true, "while it is closing");
  held.finish();
  const result = await asked;
  assert.equal(result.kind, "busy");
  assert.deepEqual(result.volumes, [`${attachment}-p1`]);
  await until(() => !first.untilClosing().aborted, "a new signal");
  assert.equal(before.aborted, true);
  assert.equal((await openOne(t, disks, `${attachment}-p1`)).opening, first.opening);
});

test("letting go: a closing that was never seen", { skip }, async (t) => {
  const { disks, write, stateOf } = await plain(t, () => {});
  write(stateOf("state-ejected-busy", (state) => (state.ejected = [])));
  const opened = await openOne(t, disks, `${ID}-p2`);
  const before = opened.untilClosing();
  write(stateOf("state-ejected-busy"));
  await until(() => before.aborted, "the abort at an eject that was not seen");
  await until(() => !opened.untilClosing().aborted, "a new one");
  // The same file again takes nothing back.
  const after = opened.untilClosing();
  write(stateOf("state-ejected-busy"));
  write(stateOf("state-ejected-busy", (state) => (state.disks[0].volumes[1].size += 1)));
  await new Promise((resolve) => setTimeout(resolve, 500));
  assert.equal(after.aborted, false);
});

test("letting go: the volume gone, the service started again, the file not known, and close", { skip }, async (t) => {
  for (const how of ["unplug", "restart", "close"]) {
    const { fake, disks } = await standIn(t);
    const attachment = fake.plugIn();
    const opened = await openOne(t, disks, `${attachment}-p1`);
    const signal = opened.untilClosing();
    if (how === "close") await opened.folder.close();
    else if (how === "unplug") fake.unplug(attachment);
    else fake.restart();
    await until(() => signal.aborted, how);
    assert.equal(opened.untilClosing().aborted, true, how);
  }
});

test("letting go: what is held with the signal is let go after the open was answered", { skip: skip || process.platform !== "linux" && "Linux only" }, async (t) => {
  const { fake, disks } = await standIn(t);
  const attachment = fake.plugIn();
  const opened = await openOne(t, disks, `${attachment}-p1`);
  await opened.folder.use((path) => writeFileSync(`${path}/a`, "x"));
  const hold = await holdEntries(opened.folder, ["a"], { signal: opened.untilClosing() });
  const [entry] = hold.entries;
  assert.equal(entry.kind, "held");
  assert.deepEqual(await entry.item.isAt(opened.folder, "a"), { kind: "same" });
  await disks.eject(attachment);
  await until(async () => (await entry.item.isAt(opened.folder, "a")).kind === "released", "let go");
});

test("eject: done, a card that stays on, and its own end", { skip }, async (t) => {
  const { fake, disks, state } = await standIn(t);
  const stick = fake.plugIn();
  const done = await disks.eject(stick);
  assert.equal(done.kind, "done");
  assert.equal(done.power, "off");
  await until(() => canBeTakenOut(state(), stick) === done.eject, "free to take out");
  const card = fake.plugIn({ kind: "card" });
  const first = await disks.eject(card);
  const opened = await openOne(t, disks, `${card}-p1`);
  // The end is as it was; whether the disk can be taken out is another question.
  assert.equal(first.kind, "done");
  await until(() => canBeTakenOut(state(), card) === undefined, "not while it is open");
  await opened.folder.close();
  const next = await disks.eject(card);
  assert.equal(next.kind, "done");
  assert.ok(next.eject > first.eject);
});

test("eject: failed, gone, and refused", { skip }, async (t) => {
  const { fake, disks } = await standIn(t);
  const attachment = fake.plugIn();
  fake.failNextEject();
  const failed = await disks.eject(attachment);
  assert.deepEqual({ ...failed, eject: 0 }, { kind: "failed", eject: 0, isAfterSleep: false });
  const held = fake.holdEject();
  const asked = disks.eject(attachment);
  await until(() => fake.calls.length === 2, "the call");
  await new Promise((resolve) => setTimeout(resolve, 100));
  fake.unplug(attachment);
  held.finish();
  assert.equal((await asked).kind, "gone");
  assert.deepEqual(await disks.eject(attachment), { kind: "refused", reason: "gone" });
});

test("eject: the ends as the examples have them", { skip }, async (t) => {
  let answer, then;
  const { disks, write, stateOf } = await plain(t, (call, at) => {
    at.write(at.stateOf(then));
    said(answer)(call);
  });
  const E = 812350003;
  const cases = [
    ["eject-done", "state-ejected-done", { kind: "done", eject: E, power: "off" }],
    ["eject-done-power-on", "state-ejected-done-power-on", { kind: "done", eject: E, power: "on" }],
    ["not-ejected-busy", "state-ejected-busy", { kind: "busy", eject: E, volumes: [`${ID}-p2`] }],
    ["not-ejected-gone", "state-ejected-gone", { kind: "gone", eject: E }],
    ["not-ejected-failed", "state-ejected-failed", { kind: "failed", eject: E, isAfterSleep: false }],
    ["not-ejected-failed", "state-ejected-failed-after-sleep", { kind: "failed", eject: E, isAfterSleep: true }],
    ["not-known", "state-ejected-done", { kind: "done", eject: E, power: "off" }],
    ["not-known", "state-closed", { kind: "notKnown" }],
    ["refused-behind", "state-closed", { kind: "refused", reason: "behind" }],
    ["refused-in-use", "state-closed", { kind: "refused", reason: "inUse" }],
    ["refused-closing", "state-closed", { kind: "refused", reason: "closing" }],
    ["unavailable-busy", "state-ejected-done", { kind: "unavailable", reason: "busy" }],
    ["unavailable-not-running", "state-closed", { kind: "unavailable", reason: "notRunning" }],
  ];
  for (const [name, state, result] of cases) {
    write(stateOf("state-closed"));
    [answer, then] = [name, state];
    assert.deepEqual(await disks.eject(ID), result, `${name} with ${state}`);
  }
});

test("eject: no state, and nothing is asked", { skip }, async (t) => {
  const { disks, write, calls } = await plain(t, () => {});
  write({ version: 2 });
  assert.deepEqual(await disks.eject(ID), { kind: "unavailable", reason: "notRunning" });
  assert.equal(calls.length, 0);
});

test("eject: an end that was there before is not the answer", { skip }, async (t) => {
  // A reader that stays plugged in keeps its last `done`; the reply of the next eject is lost.
  const { disks, write, stateOf } = await plain(t, (call) => call.close());
  write(stateOf("state-ejected-done-power-on"));
  assert.deepEqual(await disks.eject(ID), { kind: "notKnown" });
});

test("eject: the service started again between the call and the reading", { skip }, async (t) => {
  const { disks, write, stateOf } = await plain(t, (call, { write, stateOf }) => {
    write(stateOf("state-ejected-done-power-on", (state) => (state.ejected = [])));
    call.close();
  });
  write(stateOf("state-ejected-done-power-on"));
  assert.deepEqual(await disks.eject(ID), { kind: "notKnown" });
});

test("eject: a lost reply while it goes on is waited for in the file", { skip }, async (t) => {
  let end;
  const { disks } = await plain(t, (call, { write, stateOf }) => {
    write(stateOf("state-closing"));
    call.close();
    end = () => write(stateOf("state-ejected-done"));
  });
  let isOver = false;
  const asked = disks.eject(ID);
  void asked.then(() => (isOver = true));
  await until(() => end !== undefined, "the call");
  await new Promise((resolve) => setTimeout(resolve, 500));
  assert.equal(isOver, false, "told before the eject had ended");
  end();
  assert.deepEqual(await asked, { kind: "done", eject: 812350003, power: "off" });
});

test("eject: a signal stops the wait, not the eject", { skip }, async (t) => {
  const { fake, disks, state } = await standIn(t);
  const attachment = fake.plugIn();
  const held = fake.holdEject();
  const stop = new AbortController();
  const asked = disks.eject(attachment, { signal: stop.signal });
  await until(() => state().disks[0]?.closing !== undefined, "under way");
  stop.abort();
  assert.deepEqual(await asked, { kind: "notKnown" });
  held.finish();
  await until(() => canBeTakenOut(state(), attachment) !== undefined, "it ended all the same");
});

test("two disks with one name, and the same disk again", { skip }, async (t) => {
  const { fake, state } = await standIn(t);
  const first = fake.plugIn({ name: "Stick", volumes: [{ name: "HOLIDAY" }] });
  fake.plugIn({ name: "Stick", volumes: [{ name: "HOLIDAY" }] });
  await until(() => state().disks.length === 2, "both");
  assert.deepEqual(state().disks.map((disk) => [disk.number, disk.volumes[0].number]), [[1, 1], [2, 2]]);
  fake.unplug(first);
  await until(() => state().disks.length === 1, "one");
  assert.equal(state().vanished[0].wasOpen, false);
});
