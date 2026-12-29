// Opening a volume and ejecting a disk (src/disks.ts), against the package's stand-in and against
// answers as the base's examples have them. They need the native module (openFolder); that a folder is
// the root of a mount, and that what is held is let go, are tried on real mounts in disksMounts.mjs. Run with Node's type stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { mkdirSync, readdirSync, readFileSync, readlinkSync, renameSync, writeFileSync } from "node:fs";
import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { needsNative } from "../../fs/test/native.mjs";
import { AccountName, canBeTakenOut, disksAt } from "../src/disks.ts";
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

const said = (name, examples = EXAMPLES) => (call) => {
  const { error, parameters } = examples[name].answer;
  if (error) call.fail(error.slice("com.rougeos.Disks.".length), parameters);
  else call.answer(parameters);
};

test("safe now: the file's own word, also while what the app was told is late", async (t) => {
  const { fake, disks, state } = await standIn(t);
  const attachment = fake.plugIn();
  const other = fake.plugIn();
  const told = () => state().disks.find((d) => d.attachment === attachment)?.takingOut;
  await until(() => told()?.now === "safe", "a disk that nobody has opened");
  const { since } = told();
  assert.equal(await disks.isSafeNow(attachment, since), true);

  const { release } = fake.holdState();
  fake.setOthers(attachment, [{ name: "bob" }]);
  assert.equal(await disks.isSafeNow(attachment, since), false, "somebody else has opened it");
  // Safe once more, but what was drawn for the first number is over.
  fake.setOthers(attachment, []);
  assert.equal(await disks.isSafeNow(attachment, since), false, "safe with another number");
  // An eject ends once the watch has read the file: it had all this, and the app was not told.
  assert.equal((await disks.eject(other)).kind, "done");
  assert.deepEqual(told(), { now: "safe", since, why: undefined }, "the app was told");

  release();
  assert.notEqual(told().since, since, "the last word is told at the release");
  assert.equal(await disks.isSafeNow(attachment, told().since), true);
  fake.unplug(attachment);
  assert.equal(await disks.isSafeNow(attachment, since), false, "it is gone");
});

test("safe now: an older service says nothing, so there is no yes", async (t) => {
  const { fake, disks, state } = await standIn(t, { isOlderService: true });
  const attachment = fake.plugIn();
  await until(() => state().disks.length === 1, "the disk");
  assert.equal(await disks.isSafeNow(attachment, state().disks[0].takingOut.since), false);
});

test("open: a volume of the file's opening, as an open folder, and no path", { skip }, async (t) => {
  const { fake, disks, state } = await standIn(t);
  const attachment = fake.plugIn({ name: "Stick", volumes: [{ name: "HOLIDAY" }] });
  const opened = await openOne(t, disks, `${attachment}-p1`);
  assert.ok(opened.folder.fd >= 0);
  assert.equal(opened.untilClosing().aborted, false);
  await until(() => state().disks[0].volumes[0].opening === opened.opening, "the opening in the state");
  assert.deepEqual(Object.keys(opened).sort(), ["again", "folder", "kind", "opening", "readOnly", "untilClosing", "untilRest"]);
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
  const { disks, write, stateOf } = await plain(t, (call) => call.close());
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
  assert.deepEqual({ ...failed, eject: 0 }, { kind: "failed", eject: 0, askedByOther: undefined, isAfterSleep: false });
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
  const alone = { askedByOther: undefined };
  const busy = { ...alone, heldBy: [] };
  const cases = [
    ["eject-done", "state-ejected-done", { kind: "done", ...alone, eject: E, power: "off" }],
    ["eject-done-power-on", "state-ejected-done-power-on", { kind: "done", ...alone, eject: E, power: "on" }],
    ["not-ejected-busy", "state-ejected-busy", { kind: "busy", ...busy, eject: E, volumes: [`${ID}-p2`] }],
    ["not-ejected-gone", "state-ejected-gone", { kind: "gone", ...alone, eject: E }],
    ["not-ejected-failed", "state-ejected-failed", { kind: "failed", ...alone, eject: E, isAfterSleep: false }],
    ["not-ejected-failed", "state-ejected-failed-after-sleep", { kind: "failed", ...alone, eject: E, isAfterSleep: true }],
    ["not-known", "state-ejected-done", { kind: "done", ...alone, eject: E, power: "off" }],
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
  assert.deepEqual(await asked, { kind: "done", eject: 812350003, askedByOther: undefined, power: "off" });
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

// Rests (T2325) and several people at one disk (T2421). The words are the base's next ones:
// disks-next-examples.jsonl.
const NEXT = Object.fromEntries(readFileSync(new URL("disks-next-examples.jsonl", import.meta.url), "utf8").trim().split("\n")
  .map((line) => {
    const { name, ...rest } = JSON.parse(line);
    return [name, rest];
  }));
const pause = () => new Promise((resolve) => setTimeout(resolve, 500));

/** A volume of the stand-in, opened by one who agrees to rest. */
async function resting(t, options) {
  const stand = await standIn(t, options);
  const attachment = stand.fake.plugIn();
  const volume = `${attachment}-p1`;
  const opened = await stand.disks.open(volume, { canRest: true });
  assert.equal(opened.kind, "opened");
  t.after(() => opened.folder.close());
  return { ...stand, attachment, volume, opened };
}

test("rest: `rests` is said only by who agrees, and an older service is asked again without it", { skip }, async (t) => {
  const sent = [];
  const { disks } = await plain(t, (call, { write, stateOf }) => {
    sent.push(call.parameters);
    if (call.parameters.rests !== undefined) return said("bad-request")(call);
    write(stateOf("state-open"));
    call.answer({ opening: 812300417, folder: "/" });
  });
  await openOne(t, disks, P1);
  const second = await disks.open(P1, { canRest: true });
  assert.equal(second.kind, "opened");
  t.after(() => second.folder.close());
  assert.deepEqual(sent, [{ volume: P1 }, { volume: P1, rests: true }, { volume: P1 }]);

  const { fake, opened, volume, state } = await resting(t, { isOlderService: true });
  await until(() => state().disks[0]?.volumes[0].state === "open", "the disk");
  assert.equal(state().disks[0].takingOut.now, "notKnown");
  assert.equal(opened.untilRest().aborted, false);
  assert.deepEqual(fake.calls, ["Open", "Open"]);
  assert.throws(() => fake.setRest(volume, "soon"));
});

test("rest: `soon` lets go of who looks alone, and after it is given up `again` needs no Open", { skip }, async (t) => {
  const { fake, disks, volume, opened } = await resting(t);
  const work = await disks.open(volume, { canRest: true });
  t.after(() => work.folder.close());
  const signal = opened.untilRest();
  fake.setRest(volume, "soon");
  await until(() => signal.aborted, "the abort at soon");
  assert.equal(opened.untilClosing().aborted, false);
  assert.deepEqual(await opened.again(), { kind: "resting" });
  await opened.folder.close();
  // Closing the one that looks takes nothing from the one that works.
  assert.equal(work.untilClosing().aborted, false);
  assert.ok(work.folder.fd >= 0);
  fake.setRest(volume, undefined);
  const calls = fake.calls.length;
  const next = await opened.again();
  assert.equal(next.kind, "opened");
  t.after(() => next.folder.close());
  assert.equal(next.opening, opened.opening);
  assert.ok(next.folder.fd >= 0);
  assert.equal(next.untilRest().aborted, false);
  assert.equal(fake.calls.length, calls);
  // A closed one is not given signals again.
  assert.equal(opened.untilClosing().aborted, true);
  assert.equal(opened.untilRest().aborted, true);
  // One that was not closed gets a new signal.
  await until(() => !work.untilRest().aborted, "a new signal");
});

test("rest: opened while a rest is tried, the folder is a use and is not aborted for that try", { skip }, async (t) => {
  const { fake, disks, volume } = await resting(t);
  fake.setRest(volume, "soon");
  const during = await disks.open(volume, { canRest: true });
  t.after(() => during.folder.close());
  assert.equal(during.untilRest().aborted, false);
  fake.setRest(volume, undefined);
  await pause();
  fake.setRest(volume, "soon");
  await until(() => during.untilRest().aborted, "the next try");
});

test("rest: closed for it, the reader alone is let go, and nothing takes it up by itself", { skip }, async (t) => {
  const { fake, volume, opened } = await resting(t);
  const signal = opened.untilRest();
  fake.setRest(volume, "closed");
  await until(() => signal.aborted, "the abort at closed");
  await pause();
  assert.equal(opened.untilClosing().aborted, false);
  assert.deepEqual(await opened.again(), { kind: "rested" });
  assert.equal(fake.calls.length, 1);
});

test("rest: an eject aborts both signals, and `again` says closing", { skip }, async (t) => {
  const { fake, disks, attachment, volume, opened } = await resting(t);
  const [rest, closing] = [opened.untilRest(), opened.untilClosing()];
  fake.setBusy(volume, true);
  assert.equal((await disks.eject(attachment)).kind, "busy");
  await until(() => rest.aborted && closing.aborted, "both");
  assert.deepEqual(await opened.again(), { kind: "refused", reason: "closing" });
});

test("again: gone, and somebody else's", { skip }, async (t) => {
  const { fake, opened } = await resting(t);
  fake.restart();
  assert.deepEqual(await opened.again(), { kind: "refused", reason: "gone" });

  const stand = await plain(t, (call, { write, stateOf }) => {
    write(stateOf("state-open"));
    call.answer({ opening: 812300417, folder: "/" });
  });
  const mine = await openOne(t, stand.disks, P1);
  stand.write(stand.stateOf("state-used-by-somebody-else"));
  assert.deepEqual(await mine.again(), { kind: "refused", reason: "inUse" });
});

test("again: a second `soon`, or an eject, while it looks", { skip }, async (t) => {
  for (const [change, answer] of [["soon", { kind: "resting" }], ["eject", { kind: "refused", reason: "closing" }]]) {
    let act = () => {};
    let looked;
    const { fake, disks, attachment, volume, opened } = await resting(t, {
      isMountRoot: async (folder) => {
        looked = folder;
        await act();
        return true;
      },
    });
    let held, ended;
    act = async () => {
      if (change === "soon") return fake.setRest(volume, "soon");
      held = fake.holdEject();
      ended = disks.eject(attachment);
      await until(() => fake.calls.length === 2, "the eject");
      await pause();
    };
    assert.deepEqual(await opened.again(), answer, change);
    assert.equal(looked.fd, -1, change);
    held?.finish();
    await ended;
  }
});

test("again: an eject that begins as it returns reaches the new one", { skip }, async (t) => {
  const { fake, disks, attachment, volume, opened } = await resting(t);
  const next = await opened.again();
  assert.equal(next.kind, "opened");
  t.after(() => next.folder.close());
  const held = fake.holdEject();
  const ended = disks.eject(attachment);
  await until(() => next.untilClosing().aborted && next.untilRest().aborted, "both");
  held.finish();
  await ended;
});

/** A volume opened over the examples, and their states written one by one. */
async function overExamples(t) {
  /** The opening that the next Open gives. */
  let opening = 812300417;
  const stand = await plain(t, (call) => {
    write("state-open");
    call.answer({ opening, folder: "/" });
  });
  const write = (name) => {
    const state = structuredClone(NEXT[name].state);
    for (const volume of state.disks[0].volumes) {
      if (volume.folder === undefined) continue;
      volume.opening = opening;
      volume.folder = join(stand.folder, "open");
      mkdirSync(volume.folder, { recursive: true });
    }
    stand.write(state);
  };
  const opened = await stand.disks.open(P1, { canRest: true });
  assert.equal(opened.kind, "opened");
  t.after(() => opened.folder.close());
  return { ...stand, write, opened, openAnewNext: () => void (opening += 1000) };
}

test("a newer word at `rest`: let go once, and no taking up by itself until a use", { skip }, async (t) => {
  for (const [after, isClosing] of [["state-closed-at-rest", false], ["state-open", false], ["state-open", true]]) {
    const how = `${after}, the reader closed: ${isClosing}`;
    const { disks, write, opened, openAnewNext } = await overExamples(t);
    const signal = opened.untilRest();
    write("state-open-rest-soon");
    await until(() => signal.aborted, how);
    if (isClosing) await opened.folder.close();
    write("state-newer-service-rest");
    await pause();
    assert.equal(opened.untilRest().aborted, true, how);
    if (!isClosing && after === "state-closed-at-rest") assert.equal(opened.untilRest(), signal, how);
    write(after);
    await pause();
    assert.deepEqual(await opened.again(), { kind: "rested" }, how);
    // The person's next use: the same opening where it stayed, a new one after it was closed.
    if (after === "state-closed-at-rest") openAnewNext();
    const used = await disks.open(P1, { canRest: true });
    assert.equal(used.kind, "opened", how);
    t.after(() => used.folder.close());
    assert.equal(used.opening, opened.opening + (after === "state-closed-at-rest" ? 1000 : 0), how);
    assert.equal(used.untilRest().aborted, false, how);
    const next = await used.again();
    assert.equal(next.kind, "opened", how);
    t.after(() => next.folder.close());
  }
});

// What keeps a drive from resting for an open document (keepFor). That a folder is held is read in
// /proc: how many descriptors this process has open on it.
const noProc = skip || (process.platform !== "linux" && "needs /proc");
const holding = (folder) => readdirSync("/proc/self/fd").filter((fd) => {
  try {
    return readlinkSync(`/proc/self/fd/${fd}`) === folder;
  } catch {
    return false;
  }
}).length;

/** A plugged-in volume with a document on it, open in the service and not held by this process. */
async function withDocument(t) {
  const { fake, disks, state } = await standIn(t);
  const attachment = fake.plugIn();
  const volume = `${attachment}-p1`;
  const opened = await disks.open(volume, { canRest: true });
  assert.equal(opened.kind, "opened");
  const folder = join(fake.folder, `${volume}-${opened.opening}`);
  await opened.folder.close();
  const path = join(folder, "page.pdf");
  writeFileSync(path, "x");
  const keep = (at = path) => {
    const kept = disks.keepFor(at);
    t.after(() => kept.release());
    return kept;
  };
  const inState = () => state().disks[0]?.volumes[0];
  return { fake, disks, state, inState, attachment, volume, folder, path, keep };
}

test("keepFor: a path on no volume of an external disk holds nothing and asks nothing", { skip: noProc }, async (t) => {
  const { fake, folder, keep } = await withDocument(t);
  const asked = fake.calls.length;
  for (const path of [import.meta.filename, `${folder}-other/page.pdf`, fake.folder]) {
    assert.deepEqual(await keep(path).held, { kind: "notNeeded" }, path);
  }
  assert.equal(fake.calls.length, asked);
  assert.equal(holding(folder), 0);
});

test("keepFor: a drive that rested before is not woken", { skip: noProc }, async (t) => {
  const { fake, volume, inState, keep } = await withDocument(t);
  fake.setRest(volume, "closed");
  await until(() => inState().state === "closed", "the rest");
  const asked = fake.calls.length;
  assert.deepEqual(await keep().held, { kind: "notNeeded" });
  assert.equal(fake.calls.length, asked);
  assert.equal(inState().state, "closed");
});

test("keepFor: without a disk service there is nothing to hold", { skip: noProc }, async () => {
  const disks = disksAt({ file: "/nowhere/state.json", socket: "/nowhere/disks" });
  const kept = disks.keepFor(import.meta.filename);
  assert.deepEqual(await kept.held, { kind: "notNeeded" });
  await kept.release();
});

test("keepFor: one hold for each document, let go of by its own release", { skip: noProc }, async (t) => {
  const { fake, volume, folder, keep } = await withDocument(t);
  const first = keep();
  assert.deepEqual(await first.held, { kind: "kept", volume });
  const one = holding(folder);
  assert.ok(one > 0, "nothing is held");
  assert.equal(fake.calls.at(-1), "Open");
  const second = keep();
  assert.deepEqual(await second.held, { kind: "kept", volume });
  assert.equal(holding(folder), 2 * one);
  await first.release();
  assert.equal(holding(folder), one);
  await second.release();
  assert.equal(holding(folder), 0);
});

test("keepFor: released before it is held, nothing stays held", { skip: noProc }, async (t) => {
  const { fake, folder, keep } = await withDocument(t);
  const { release } = fake.holdCall();
  const asked = fake.calls.length;
  const kept = keep();
  await until(() => fake.calls.length > asked, "the call");
  await kept.release();
  release();
  await kept.held;
  assert.equal(holding(folder), 0);
});

test("keepFor: a rest does not take the hold, a word that is newer does", { skip: noProc }, async (t) => {
  const { fake, disks, attachment, volume, folder, inState, keep } = await withDocument(t);
  await keep().held;
  fake.setRest(volume, "soon");
  await until(() => inState().rest === "soon", "soon");
  fake.setRest(volume, undefined);
  await until(() => inState().rest === undefined, "given up");
  assert.ok(holding(folder) > 0, "a rest took it");
  const asked = fake.calls.length;
  fake.setRest(volume, "later");
  await until(() => holding(folder) === 0, "let go at a newer word");
  fake.setRest(volume, undefined);
  await until(() => inState().rest === undefined, "the word gone");
  assert.equal(fake.calls.length, asked);
  assert.equal(holding(folder), 0);
  // Nor after a later eject that ends busy: only a use of the person's takes it up again.
  const [{ volume: id }] = [inState()];
  fake.setBusy(id, true);
  assert.equal((await disks.eject(attachment)).kind, "busy");
  await until(() => inState().state === "open", "open after a busy eject");
  // Another round trip: a call that was on its way before it has arrived too.
  await disks.eject("no-such-disk");
  assert.deepEqual(fake.calls.slice(asked), ["Eject", "Eject"], "it was asked for again");
  assert.equal(holding(folder), 0);
});

test("keepFor: takes the volume again when the service starts anew", { skip: noProc }, async (t) => {
  const { fake, folder, keep } = await withDocument(t);
  await keep().held;
  const asked = fake.calls.length;
  fake.restart();
  await until(() => fake.calls.length > asked && holding(folder) > 0, "taken after the restart");
});

test("keepFor: lets go without a state and takes the volume again when its file is back", { skip: noProc }, async (t) => {
  const { fake, attachment, folder, keep } = await withDocument(t);
  await keep().held;
  writeFileSync(join(fake.folder, "state.json"), "not a state");
  await until(() => holding(folder) === 0, "let go without a state");
  fake.setTakingOut(attachment, { now: "not_safe", why: "open" });
  await until(() => holding(folder) > 0, "taken again");
});

test("keepFor: lets go at an eject and takes the volume again after a busy one", { skip: noProc }, async (t) => {
  const { fake, disks, state, attachment, volume, folder, keep } = await withDocument(t);
  await keep().held;
  fake.setBusy(volume, true);
  const { finish } = fake.holdEject();
  const busy = disks.eject(attachment);
  await until(() => holding(folder) === 0, "let go at the eject");
  finish();
  assert.equal((await busy).kind, "busy");
  await until(() => holding(folder) > 0, "taken again");
  fake.setBusy(volume, false);
  const asked = fake.calls.length;
  assert.equal((await disks.eject(attachment)).kind, "done");
  await until(() => state().disks.length === 0, "the disk gone");
  // The folder is closed on a thread of its own, a moment after it is let go.
  await until(() => holding(folder) === 0, "let go at the eject that ends well");
  assert.equal(fake.calls.length, asked + 1, "something was asked after the eject");
});

test("keepFor: a document opened while its drive is being ejected is kept after a busy end", { skip: noProc }, async (t) => {
  const { fake, disks, state, attachment, volume, folder, keep } = await withDocument(t);
  fake.setBusy(volume, true);
  const { finish } = fake.holdEject();
  const busy = disks.eject(attachment);
  await until(() => state().disks[0]?.closing !== undefined, "the eject under way");
  assert.deepEqual(await keep().held, { kind: "notKept", volume });
  assert.equal(holding(folder), 0);
  finish();
  await busy;
  await until(() => holding(folder) > 0, "taken");
});

// Several people at one disk (D456).
const bob = new AccountName("bob");
const eve = new AccountName("eve");

test("shared: how an eject ends, by the examples' replies and files", { skip }, async (t) => {
  let answer, then;
  const { disks, write } = await plain(t, (call, at) => {
    at.write(then);
    said(answer, NEXT)(call);
  });
  const E = 812350003;
  const state = (name, change = () => {}) => {
    const made = structuredClone(NEXT[name].state);
    change(made);
    return made;
  };
  const busy = { kind: "busy", eject: E, volumes: [`${ID}-p2`] };
  const done = { kind: "done", eject: E, power: "off" };
  const later = (made) => (made.ejected[0].eject = E + 1);
  const cases = [
    ["eject-done-asked-by-other", state("state-shared-ejected-done"), { ...done, askedByOther: bob }],
    // The file says it where the reply was lost, and the reply where the file does not.
    ["not-known", state("state-shared-ejected-done"), { ...done, askedByOther: bob }],
    ["eject-done-asked-by-other", state("state-ejected-done"), { ...done, askedByOther: bob }],
    ["eject-done-asked-by-other", state("state-ejected-done", later), { ...done, eject: E + 1, askedByOther: undefined }],
    ["not-ejected-busy-held-by", state("state-shared-ejected-busy"), { ...busy, askedByOther: undefined, heldBy: [bob] }],
    ["not-ejected-busy-asked-by-other", state("state-shared-ejected-busy-for-other"), { ...busy, askedByOther: bob, heldBy: [] }],
    ["not-ejected-busy-asked-by-other", state("state-ejected-busy"), { ...busy, askedByOther: bob, heldBy: [] }],
  ];
  for (const [name, file, result] of cases) {
    write(state("state-closed"));
    [answer, then] = [name, file];
    assert.deepEqual(await disks.eject(ID), result, name);
  }
});

test("shared: three people at one disk", { skip }, async (t) => {
  const { fake, disks, state } = await standIn(t);
  const attachment = fake.plugIn();
  const volume = `${attachment}-p1`;
  fake.setOthers(attachment, [{ name: "bob" }, { name: "eve" }]);
  await until(() => state().disks[0]?.alsoOpenFor.length === 2, "the others");
  assert.deepEqual(state().disks[0].alsoOpenFor, [bob, eve]);
  assert.equal(state().disks[0].isUsedByAnother, false);
  assert.equal(state().disks[0].takingOut.now, "notSafe");
  const opened = await openOne(t, disks, volume);
  const next = await opened.again();
  assert.equal(next.kind, "opened");
  t.after(() => next.folder.close());
  const ended = await disks.eject(attachment);
  assert.deepEqual({ ...ended, eject: 0 }, { kind: "done", eject: 0, power: "off", askedByOther: undefined });
});

/** A disk of two volumes that bob has too, what was told of it, and the first volume open. */
async function withBob(t) {
  const stand = await standIn(t);
  const attachment = stand.fake.plugIn({ volumes: [{}, {}] });
  const [first, second] = [`${attachment}-p1`, `${attachment}-p2`];
  stand.fake.setOthers(attachment, [{ name: "bob" }]);
  const told = [];
  t.after(stand.disks.state.observe((state) => told.push(state), () => {}, () => {}));
  const mine = await openOne(t, stand.disks, first);
  return { ...stand, attachment, first, second, told, mine };
}

test("shared: another ejects, what is held here keeps it, and the disk is back for both", { skip }, async (t) => {
  const { fake, state, attachment, first, told, mine } = await withBob(t);
  fake.setBusy(first, true);
  const before = mine.untilClosing();
  const held = fake.holdEject();
  const theirs = fake.otherEjects(attachment, "bob");
  await until(() => before.aborted, "the abort at their eject");
  await until(() => told.at(-1).disks[0].closing !== undefined, "closing");
  assert.deepEqual(told.at(-1).disks[0].closing.askedByOther, bob);
  held.finish();
  await theirs;
  await until(() => state().ejected.length === 1 && !mine.untilClosing().aborted, "back");
  const [end] = state().ejected;
  assert.deepEqual([end.end, end.askedByOther, end.busy, end.heldBy], ["busy", bob, [first], []]);
  assert.equal(state().disks[0].volumes[0].opening, mine.opening);
});

test("shared: an eject is given up as another holds a volume, and it opens again", { skip }, async (t) => {
  const { fake, disks, state, attachment, first, second, told, mine } = await withBob(t);
  fake.setOthers(attachment, [{ name: "bob", holds: [second] }]);
  const before = mine.untilClosing();
  const held = fake.holdEject();
  const asked = disks.eject(attachment);
  await until(() => told.at(-1).disks[0]?.closing !== undefined, "closing");
  assert.equal(told.at(-1).disks[0].closing.askedByOther, undefined);
  held.finish();
  const ended = await asked;
  assert.deepEqual({ ...ended, eject: 0 }, { kind: "busy", eject: 0, volumes: [second], heldBy: [bob], askedByOther: undefined });
  await until(() => state().ejected.length === 1, "the end");
  const [disk] = state().disks;
  assert.deepEqual(disk.alsoOpenFor, [bob]);
  assert.deepEqual(disk.volumes.map((v) => v.state), ["closed", "closed"]);
  assert.equal(disk.closing, undefined);
  assert.equal(before.aborted, true);
  assert.equal(mine.untilClosing().aborted, true);
  assert.equal(canBeTakenOut(state(), attachment), undefined);
  const again = await openOne(t, disks, first);
  assert.ok(again.opening > mine.opening);
  assert.equal(again.untilClosing().aborted, false);
  // Bob has let go: now it can go.
  fake.setOthers(attachment, [{ name: "bob" }]);
  assert.equal((await disks.eject(attachment)).kind, "done");
});

test("shared: an eject while another's is under way waits for it and says whose it was", { skip }, async (t) => {
  const { fake, disks, attachment } = await withBob(t);
  const held = fake.holdEject();
  const theirs = fake.otherEjects(attachment, "bob");
  const asked = fake.calls.length;
  const mine = disks.eject(attachment);
  await until(() => fake.calls.length > asked, "the call");
  await pause();
  held.finish();
  await theirs;
  const ended = await mine;
  assert.equal(ended.kind, "done");
  assert.deepEqual(ended.askedByOther, bob);
});

test("shared: where people cannot share, the stand-in gives the disk to the other alone", { skip }, async (t) => {
  const { fake, disks, state } = await standIn(t, { isOlderService: true });
  const attachment = fake.plugIn();
  fake.setOthers(attachment, [{ name: "bob" }]);
  await until(() => state().disks[0]?.isUsedByAnother === true, "theirs");
  assert.deepEqual(state().disks[0].volumes, []);
  assert.deepEqual(await disks.open(`${attachment}-p1`), { kind: "refused", reason: "inUse" });
  assert.deepEqual(await disks.eject(attachment), { kind: "refused", reason: "inUse" });
  fake.setOthers(attachment, []);
  await until(() => state().disks[0]?.volumes.length === 1, "free");
  assert.equal(state().disks[0].isUsedByAnother, false);
});

test("eject: a NotEjected that is not understood says nothing, and the file tells the end", async (t) => {
  const { disks } = await plain(t, (call, { write }) => {
    write(structuredClone(EXAMPLES["state-ejected-busy"].state));
    call.fail("NotEjected", { eject: 812350003, reason: "busy", asked_by_other: 7 });
  });
  assert.equal((await disks.eject(ID)).kind, "busy");
});
