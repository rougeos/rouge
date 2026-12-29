// External disks (src/disks.ts): every state of the base's examples read, the names for disks and
// volumes, and when a disk may be said to be free to take out. Run with Node's type stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { mkdtemp, rename, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { inspect } from "node:util";
import { canBeTakenOut, DiskText, diskName, disksAt, volumeName } from "../src/disks.ts";
import { readDisksFile } from "../src/disksState.ts";

const OWN = new URL("../../../../os/services/disks/examples.jsonl", import.meta.url);
const COPY = new URL("disks-examples.jsonl", import.meta.url);
const EXAMPLES = Object.fromEntries(readFileSync(COPY, "utf8").trim().split("\n").map((line) => {
  const { name, ...rest } = JSON.parse(line);
  return [name, rest];
}));

const STATES = Object.keys(EXAMPLES).filter((name) => name.startsWith("state-"));
const stateOf = (name) => structuredClone(EXAMPLES[name].state);
const read = (name) => readDisksFile(JSON.stringify(stateOf(name))).state;
const ID = "3f9a1c2b-41";

test("the copy of the examples is the base's", { skip: !existsSync(OWN) }, () => {
  assert.equal(readFileSync(COPY, "utf8"), readFileSync(OWN, "utf8"));
});

test("every state of the examples is read, and no folder is in what an app gets", () => {
  assert.ok(STATES.length >= 37, `${STATES.length} states`);
  for (const name of STATES) {
    const state = read(name);
    assert.doesNotMatch(JSON.stringify(state), /\/run\/media|folder|used_by|also_open_for/, name);
  }
  assert.deepEqual(read("state-no-disks"), { disks: [], ejected: [], vanished: [] });
  const open = readDisksFile(JSON.stringify(stateOf("state-open")));
  assert.equal(open.folders.get(`${ID}-p1`), "/run/media/ann/3f9a1c2b-41-p1-417");
});

test("words are the package's, and a new one is read as the interface says", () => {
  assert.equal(read("state-not-readable").disks[0].volumes[0].state, "notReadable");
  assert.equal(read("state-read-only-not-clean").disks[0].volumes[0].readOnly, "notClean");
  assert.equal(read("state-closing-sign-out").disks[0].closing.askedBy, "signOut");
  assert.equal(read("state-vanished-open").vanished[0].wasWriting, "notKnown");
  assert.equal(read("state-used-by-somebody-else").disks[0].isUsedByAnother, true);
  assert.equal(read("state-ejected-failed-after-sleep").ejected[0].isAfterSleep, true);

  const newer = stateOf("state-read-only-fault");
  newer.more = 1;
  Object.assign(newer.disks[0], { kind: "tape", more: 1 });
  Object.assign(newer.disks[0].volumes[0], { state: "repairing", read_only: "policy" });
  const state = readDisksFile(JSON.stringify(newer)).state;
  assert.equal(state.disks[0].kind, "disk");
  assert.equal(state.disks[0].volumes[0].state, "notReadable");
  assert.equal(state.disks[0].volumes[0].readOnly, "other");

  newer.disks[0].volumes[0].read_only = "hibernated";
  assert.equal(readDisksFile(JSON.stringify(newer)).state.disks[0].volumes[0].readOnly, "hibernated");

  const ended = stateOf("state-ejected-done");
  Object.assign(ended.ejected[0], { end: "parked", asked_by: "timer" });
  const [entry] = readDisksFile(JSON.stringify(ended)).state.ejected;
  assert.equal(entry.end, "failed");
  assert.equal(entry.askedBy, "other");
});

test("another version, and what is not a state, are refused", () => {
  for (const wrong of [{ ...stateOf("state-no-disks"), version: 2 }, { version: 1 }, [], { ...stateOf("state-no-disks"), disks: [{}] }]) {
    assert.throws(() => readDisksFile(JSON.stringify(wrong)));
  }
});

test("printing a state shows no name of a disk or a volume", () => {
  const printed = inspect(read("state-ejected-busy"), { depth: 10 });
  assert.match(printed, /DiskText/);
  assert.doesNotMatch(printed, /Cruzer|DATA|MORE|\/run\//);
});

test("names: the label, its number, or kind and size, each in an isolate", () => {
  const disk = read("state-closed").disks[0];
  assert.equal(String(diskName(disk)), "\u2068Cruzer Blade\u2069");
  assert.equal(String(volumeName(disk.volumes[0])), "\u2068HOLIDAY\u2069");
  const [, second] = read("state-same-names").disks;
  // In a sentence the message isolates a name itself, where writing from the right is involved.
  assert.equal(String(diskName(second)), "Cruzer Blade (2)");
  assert.equal(String(volumeName(second.volumes[0])), "HOLIDAY (2)");

  const bare = read("state-no-names").disks[0];
  assert.equal(String(diskName(bare)), "15.4 GB USB Drive");
  assert.equal(String(volumeName(bare.volumes[0])), "15.4 GB Volume");
  assert.equal(String(diskName({ ...bare, kind: "disk", size: 1_000_204_886_016 })), "1 TB Disk");
  assert.equal(String(diskName({ ...bare, kind: "card", size: 64_000_000_000 })), "64 GB Card");
  assert.equal(String(diskName({ ...bare, kind: "optical" })), "Disc");
  assert.equal(String(diskName({ ...bare, number: 2 })), "15.4 GB USB Drive (2)");
});

test("a name cannot turn the writing around it", () => {
  const state = stateOf("state-closed");
  state.disks[0].name.text = "\u202Eabc\u2069\u2066def";
  const name = String(diskName(readDisksFile(JSON.stringify(state)).state.disks[0]));
  assert.equal(name, "\u2068abcdef\u2069");
  const [disk] = readDisksFile(JSON.stringify(state)).state.disks;
  assert.equal(String(diskName({ ...disk, number: 2 })), "abcdef (2)");
  assert.equal(String(diskName({ ...disk, name: new DiskText("\u05D0\u05D1\u202E", true), number: 2 })), "\u2068\u05D0\u05D1\u2069 (2)");
});

test("a disk can be taken out after `done` only while nothing of it is opening, open or closing", () => {
  const free = ["state-ejected-done", "state-ejected-done-power-on", "state-ejected-sign-out", "state-same-names-first-ejected"];
  for (const name of STATES) {
    const state = read(name);
    assert.equal(canBeTakenOut(state, ID), free.includes(name) ? 812350003 : undefined, name);
  }
});

test("`done` says nothing once somebody has the disk again, or while another eject runs", () => {
  const done = () => stateOf("state-ejected-done-power-on");
  const answer = (change) => {
    const state = done();
    change(state.disks[0], state);
    return canBeTakenOut(readDisksFile(JSON.stringify(state)).state, ID);
  };
  for (const state of ["opening", "open", "closing"]) {
    assert.equal(answer((disk) => Object.assign(disk.volumes[0], { state })), undefined, state);
  }
  // A state that is new here, of a volume that says it was opened.
  assert.equal(answer((disk) => Object.assign(disk.volumes[0], { state: "parking", opening: 812399000 })), undefined);
  assert.equal(answer((disk) => Object.assign(disk, { used_by: "bob", volumes: [] })), undefined);
  assert.equal(answer((disk) => Object.assign(disk, { closing: { eject: 812360000, asked_by: "person", written: 0 } })), undefined);
  // A disk that was left on and is not listed any more: somebody else's now, for one who is behind.
  assert.equal(answer((_, state) => (state.disks = [])), undefined);
});

const until = async (condition) => {
  const deadline = performance.now() + 30_000;
  while (!condition()) {
    assert.ok(performance.now() < deadline, "not seen");
    await new Promise((resolve) => setTimeout(resolve, 5));
  }
};

test("the state is followed: no folder, not known, a state, and not known again", async (t) => {
  const folder = await mkdtemp(join(tmpdir(), "kit-"));
  t.after(() => rm(folder, { recursive: true, force: true }));
  const file = join(folder, "state.json");
  const write = async (state) => {
    await writeFile(`${file}.new`, JSON.stringify(state));
    await rename(`${file}.new`, file);
  };
  const told = [];
  const follow = (at) => disksAt({ file: at }).state.observe(
    (value) => told.push(value.disks.length), () => told.push("noService"), () => told.push("unknown"),
  );
  t.after(follow(join(folder, "none", "state.json")));
  await until(() => told.length === 1);
  assert.deepEqual(told.splice(0), ["noService"]);

  t.after(follow(file));
  await until(() => told.length === 1);
  await write(stateOf("state-closed"));
  await until(() => told.length === 2);
  await write({ ...stateOf("state-closed"), version: 2 });
  await until(() => told.length === 3);
  assert.deepEqual(told, ["unknown", 1, "unknown"]);
});

// The base's examples with the words for a rest and for several people at one disk, until its service
// is on main and they are disks-examples.jsonl. These are those of its commit 073473e124.
const NEXT_COPY = new URL("disks-next-examples.jsonl", import.meta.url);
const NEXT = Object.fromEntries(readFileSync(NEXT_COPY, "utf8").trim().split("\n")
  .map((line) => {
    const { name, ...rest } = JSON.parse(line);
    return [name, rest];
  }));
const nextState = (name) => structuredClone(NEXT[name].state);
const readNext = (state) => readDisksFile(JSON.stringify(state)).state;

test("a rest, and whether a disk can be taken out, as the examples have them", () => {
  for (const name of Object.keys(NEXT).filter((name) => name.startsWith("state-"))) readNext(nextState(name));
  const rest = (name) => readNext(nextState(name)).disks[0].volumes[0].rest;
  assert.equal(rest("state-open-rest-soon"), "soon");
  assert.equal(rest("state-closed-at-rest"), "closed");
  assert.equal(rest("state-newer-service-rest"), "other");
  assert.equal(rest("state-open"), undefined);

  const takingOut = (name) => readNext(nextState(name)).disks[0].takingOut;
  assert.deepEqual(takingOut("state-closed"), { now: "safe", since: 812401500, why: undefined });
  assert.deepEqual(takingOut("state-closed-not-known"), { now: "notKnown", since: 812401600, why: undefined });
  assert.deepEqual(takingOut("state-open-written-to"), { now: "notSafe", since: 812403500, why: "writing" });
});

test("only the word `safe`, with its number, is a yes", () => {
  const unknown = { now: "notKnown", since: undefined, why: undefined };
  const read = (change) => {
    const state = nextState("state-closed");
    change(state.disks[0]);
    return readNext(state).disks[0].takingOut;
  };
  assert.deepEqual(read((disk) => delete disk.taking_out), unknown);
  assert.equal(read((disk) => delete disk.taking_out.since).now, "notKnown");
  assert.equal(read((disk) => delete disk.taking_out.now).now, "notKnown");
  assert.equal(read((disk) => (disk.taking_out.now = "probably")).now, "notKnown");
  // `why` is said of `not_safe` alone, and a newer one is not known.
  assert.equal(read((disk) => (disk.taking_out.why = "open")).why, undefined);
  assert.equal(read((disk) => Object.assign(disk.taking_out, { now: "not_safe", why: "thinking" })).why, undefined);
});

test("a file older than one already told says of no disk that it can be taken out", async (t) => {
  const folder = await mkdtemp(join(tmpdir(), "kit-"));
  t.after(() => rm(folder, { recursive: true, force: true }));
  const file = join(folder, "state.json");
  const write = async (name, written) => {
    await writeFile(`${file}.new`, JSON.stringify({ ...nextState(name), written }));
    await rename(`${file}.new`, file);
  };
  await write("state-ejected-done-power-on", 20);
  let state;
  t.after(disksAt({ file, socket: join(folder, "none") }).state.observe((told) => (state = told), () => {}, () => {}));
  const until = async (condition) => {
    const deadline = performance.now() + 30_000;
    while (!condition()) {
      assert.ok(performance.now() < deadline, "not seen");
      await new Promise((resolve) => setTimeout(resolve, 5));
    }
  };
  await until(() => state?.disks[0].takingOut.now === "safe");
  assert.notEqual(canBeTakenOut(state, ID), undefined);
  await write("state-ejected-done-power-on", 19);
  await until(() => state.disks[0].takingOut.now === "notKnown");
  assert.equal(canBeTakenOut(state, ID), undefined);
  await write("state-ejected-done-power-on", 21);
  await until(() => state.disks[0].takingOut.now === "safe");
});

test("safe now: only `safe` with the same number, of a file that is not older than one already read", async (t) => {
  const folder = await mkdtemp(join(tmpdir(), "kit-"));
  t.after(() => rm(folder, { recursive: true, force: true }));
  const file = join(folder, "state.json");
  const place = (at) => disksAt({ file: at, socket: join(folder, "none") });
  const write = async (written, takingOut, more = {}) => {
    const state = { ...nextState("state-closed"), written, ...more };
    state.disks = [{ ...state.disks[0], taking_out: takingOut }];
    await writeFile(`${file}.new`, JSON.stringify(state));
    await rename(`${file}.new`, file);
  };
  // Nothing follows the state here: what this call has read is enough to know an older file by.
  const disks = place(file);
  const safe = { now: "safe", since: 7 };

  assert.equal(await place(join(folder, "nowhere", "state.json")).isSafeNow(ID, 7), false, "no disk service");
  assert.equal(await disks.isSafeNow(ID, 7), false, "no file");
  await write(20, safe);
  assert.equal(await disks.isSafeNow(ID, 7), true);
  assert.equal(await disks.isSafeNow(ID, 6), false, "another number");
  assert.equal(await disks.isSafeNow("another", 7), false, "another disk");
  await write(19, safe);
  assert.equal(await disks.isSafeNow(ID, 7), false, "an older file");
  await write(20, safe);
  assert.equal(await disks.isSafeNow(ID, 7), true, "the newest one again");

  for (const [what, takingOut, more] of [
    ["not safe", { now: "not_safe", since: 7, why: "open" }], ["not known", { now: "not_known", since: 7 }],
    ["a newer word", { now: "probably", since: 7 }], ["another version of the file", safe, { version: 2 }],
  ]) {
    await write(21, takingOut, more);
    assert.equal(await disks.isSafeNow(ID, 7), false, what);
  }
  // Nothing said, or no number: `undefined` is what an app has from such a state, and is no number.
  for (const takingOut of [undefined, { now: "safe" }]) {
    await write(21, takingOut);
    assert.equal(await disks.isSafeNow(ID, undefined), false);
  }
  await writeFile(file, "{");
  assert.equal(await disks.isSafeNow(ID, 7), false, "half a file");
});

// Red: the base's words changed after 073473e124. Put its file in disks-examples.jsonl, see what the
// reader and these tests have to say to it, and delete disks-next-examples.jsonl.
const hasLanded = existsSync(OWN) && readFileSync(OWN, "utf8").includes('"shared_open"');
test("once the base has the words for several people, the next examples are its own", { skip: !hasLanded }, () => {
  assert.equal(readFileSync(NEXT_COPY, "utf8"), readFileSync(OWN, "utf8"));
});

const texts = (names) => names.map((name) => name.text);
const oneDisk = (name) => readNext(nextState(name)).disks[0];
const oneEnd = (name) => readNext(nextState(name)).ejected[0];

test("several people at one disk, as the examples have them", () => {
  for (const [name, others] of [
    ["state-shared-not-opened", ["bob"]], ["state-shared-open", ["bob"]], ["state-shared-open-three", ["bob", "eve"]],
    ["state-shared-closing", ["bob"]], ["state-shared-closing-sign-out", ["bob"]], ["state-shared-ejected-busy", ["bob"]],
    ["state-shared-ejected-busy-for-other", []],
  ]) {
    const disk = oneDisk(name);
    assert.deepEqual(texts(disk.alsoOpenFor), others, name);
    assert.equal(disk.isUsedByAnother, false, name);
  }
  assert.equal(oneDisk("state-shared-open").volumes[0].state, "open");
  assert.equal(oneDisk("state-shared-not-opened").volumes[0].state, "closed");
  assert.equal(oneDisk("state-shared-closing").closing.askedByOther.text, "bob");
  assert.equal(oneDisk("state-shared-closing-sign-out").closing.askedByOther, undefined);
  assert.equal(oneEnd("state-shared-ejected-done").askedByOther.text, "bob");
  const mine = oneEnd("state-shared-ejected-busy");
  assert.equal(mine.askedByOther, undefined);
  assert.deepEqual(texts(mine.heldBy), ["bob"]);
  const theirs = oneEnd("state-shared-ejected-busy-for-other");
  assert.equal(theirs.askedByOther.text, "bob");
  assert.deepEqual(theirs.heldBy, []);
});

test("a disk that somebody else closed, one that both hold, and one opened again", () => {
  const read = (name) => {
    const state = readNext(nextState(name));
    const [disk] = state.disks, [end] = state.ejected;
    return {
      volumes: disk.volumes.map((volume) => volume.state), others: texts(disk.alsoOpenFor),
      end: end.end, asked: end.askedByOther?.text, busy: end.busy.length, held: texts(end.heldBy),
      free: canBeTakenOut(state, disk.attachment),
    };
  };
  const byBob = { asked: "bob", volumes: ["closed", "closed"], others: ["eve"], end: "busy", busy: 1, held: ["eve"], free: undefined };
  // Closed for the reader by another's eject: nothing of theirs is open, and it can be taken out.
  assert.deepEqual(read("state-shared-closed-by-other"),
    { volumes: ["closed"], others: [], end: "done", asked: "bob", busy: 0, held: [], free: 812350003 });
  assert.deepEqual(read("state-shared-closed-by-other-busy"), byBob);
  // The reader holds one too: it is still open for them, and they are not among those who hold it.
  assert.deepEqual(read("state-shared-ejected-busy-for-both"), { ...byBob, volumes: ["closed", "open"] });
  // The end of before stays in the file, and says nothing of what is opened since.
  assert.deepEqual(read("state-shared-open-again"),
    { volumes: ["open"], others: [], end: "done", asked: "bob", busy: 0, held: [], free: undefined });
});

test("a service where people cannot share: the other has it alone, and is named", () => {
  const older = readNext(nextState("state-used-by-somebody-else")).disks[0];
  assert.equal(older.isUsedByAnother, true);
  assert.deepEqual(texts(older.alsoOpenFor), ["bob"]);
  const alone = readNext(nextState("state-closed")).disks[0];
  assert.equal(alone.isUsedByAnother, false);
  assert.deepEqual(alone.alsoOpenFor, []);
  // The word is in each file, and a word that is new here is passed over.
  const can = (words) => readNext({ ...nextState("state-used-by-somebody-else"), can: words }).disks[0].isUsedByAnother;
  assert.equal(can([]), true);
  assert.equal(can(["more"]), true);
  assert.equal(can(["more", "shared_open"]), false);
});

test("an account's name is the file's own, hidden in print, and what is no name is not understood", () => {
  const state = nextState("state-shared-open-three");
  state.disks[0].also_open_for = ["bob\u202E", "eve"];
  const [disk] = readNext(state).disks;
  // Unchanged, to be found among the accounts.
  assert.equal(disk.alsoOpenFor[0].text, "bob\u202E");
  assert.doesNotMatch(inspect(readNext(nextState("state-shared-ejected-busy")), { depth: 10 }), /bob/);
  assert.doesNotMatch(inspect(readNext(nextState("state-shared-closing")), { depth: 10 }), /bob/);

  for (const [name, change] of [
    ["state-shared-open", (state) => (state.can = "shared_open")],
    ["state-shared-open", (state) => (state.disks[0].also_open_for = "bob")],
    ["state-shared-open", (state) => (state.disks[0].also_open_for = [7])],
    ["state-shared-open", (state) => (state.disks[0].used_by = 7)],
    ["state-shared-closing", (state) => (state.disks[0].closing.asked_by_other = null)],
    ["state-shared-ejected-done", (state) => (state.ejected[0].asked_by_other = ["bob"])],
    ["state-shared-ejected-busy", (state) => (state.ejected[0].held_by = "bob")],
  ]) {
    const wrong = nextState(name);
    change(wrong);
    assert.throws(() => readNext(wrong), `${name}: ${change}`);
  }
});

test("a disk that somebody else has open is not said to be free to take out", () => {
  for (const name of Object.keys(NEXT).filter((name) => name.startsWith("state-shared-"))) {
    // Ejected by somebody else, and nothing opened since.
    const free = ["state-shared-ejected-done", "state-shared-closed-by-other"].includes(name) ? 812350003 : undefined;
    assert.equal(canBeTakenOut(readNext(nextState(name)), ID), free, name);
  }
  // A card stayed on after `done`, and bob has opened it since.
  const state = nextState("state-ejected-done-power-on");
  assert.equal(canBeTakenOut(readNext(state), ID), 812350003);
  Object.assign(state, { can: ["shared_open"] });
  Object.assign(state.disks[0], { used_by: "bob", also_open_for: ["bob"] });
  assert.equal(canBeTakenOut(readNext(state), ID), undefined);
  // Theirs alone, though the list beside `used_by` is empty.
  delete state.can;
  Object.assign(state.disks[0], { also_open_for: [], volumes: [] });
  assert.equal(canBeTakenOut(readNext(state), ID), undefined);
});
