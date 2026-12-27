// The computer's accounts (src/accountsList.ts, src/stateFile.ts): the service's own examples, what
// makes a file "not known", and the file as it goes, comes and is replaced under a watch. No name of
// a real person is here. Run with Node's type stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import fs, { existsSync, readFileSync } from "node:fs";
import fsp, { mkdir, rm } from "node:fs/promises";
import { dirname } from "node:path";
import { accountsAt, readAccountList } from "../src/accountsList.ts";
import { current, watch } from "../src/family.ts";
import { startFakeAccounts } from "../src/testing.ts";
import { readInterface } from "./interfaceFile.mjs";

const OWN = new URL("../../../../os/accounts/examples.jsonl", import.meta.url);
const INTERFACE = new URL("../../../../os/accounts/com.rougeos.Accounts.varlink", import.meta.url);
const COPY = new URL("accounts-examples.jsonl", import.meta.url);
const LISTS = Object.fromEntries(readFileSync(COPY, "utf8").trim().split("\n")
  .map((line) => JSON.parse(line)).filter((line) => line.list).map((line) => [line.name, line.list]));

const ADMINISTRATOR = LISTS["list-administrator"];
const [ANN, BEN, EVE] = ADMINISTRATOR.accounts;
const listOfRows = (...accounts) => ({ version: 1, complete: true, accounts });
const readList = (list) => readAccountList(JSON.stringify(list));
const ALONE = listOfRows(ANN);

/** Waits for `isSo`, for as long as a slow machine may take. */
async function until(isSo, what) {
  const end = performance.now() + 5000;
  while (!isSo()) {
    assert.ok(performance.now() < end, `waited for ${what}`);
    await new Promise((resolve) => setTimeout(resolve, 5));
  }
}

/** Long enough for a change to be told and read. Only where the right code does nothing at all. */
const settle = () => new Promise((resolve) => setTimeout(resolve, 500));

async function start(t, list) {
  const fake = await startFakeAccounts(list);
  t.after(fake.stop);
  return fake;
}

/** A window that watches the list, and keeps what it was told. */
function follow(t, source) {
  const seen = [];
  const leave = watch(source, () => seen.push(current(source)));
  t.after(leave);
  const now = () => current(source);
  return {
    seen, leave, now,
    kind: () => now().kind,
    revision: () => now().value?.own.revision,
  };
}

/** Holds back one opening of `file`, the first after `arm`, until `release`: what is then read is what
 *  was there as it was opened, as of a slow disk. Call it before the watch, which takes `open` as it
 *  starts. */
function holdOpen(t, file) {
  const open = fsp.open;
  let release, isArmed = false, isHeld = false;
  const gate = new Promise((resolve) => { release = resolve; });
  t.mock.method(fsp, "open", async (path, ...rest) => {
    const handle = await open(path, ...rest);
    if (path === file && isArmed && !isHeld) {
      isHeld = true;
      await gate;
    }
    return handle;
  });
  return { release, arm: () => { isArmed = true; }, isHeld: () => isHeld };
}

const at = (revision) => listOfRows({ ...ANN, revision });

test("the copy of the examples is the base's", { skip: !existsSync(OWN) }, () => {
  assert.equal(readFileSync(COPY, "utf8"), readFileSync(OWN, "utf8"));
});

test("the fields read are those of the base's interface", { skip: !existsSync(INTERFACE) }, () => {
  const { types } = readInterface(readFileSync(INTERFACE, "utf8"));
  assert.deepEqual(Object.keys(types.List.fields), ["version", "complete", "accounts"]);
  assert.deepEqual(Object.keys(types.Account.fields), [
    "account", "revision", "own", "name", "display_name", "administrator", "app_data_changes", "signed_in", "may",
    "language", "more_languages", "formats", "keyboard", "recovery_key_seen",
  ]);
  assert.equal(types.Account.fields.app_data_changes.name, "bool");
  assert.deepEqual(Object.keys(types.Keyboard.fields), ["layout", "variant"]);
});

test("every list of the examples is read, and no word of theirs is dropped", () => {
  assert.ok(Object.keys(LISTS).length >= 18);
  for (const [name, list] of Object.entries(LISTS)) {
    const { own, others, canAdd, isComplete } = readList(list);
    assert.equal(others.length, list.accounts.length - 1, name);
    assert.equal(isComplete, list.complete, name);
    for (const account of [own, ...others]) {
      const row = list.accounts.find((one) => one.account === account.id);
      assert.equal(account.hasAppDataChanges, row.app_data_changes, name);
      assert.equal(account.maySwitchAppDataChanges, row.may.includes("app_data_changes"), name);
    }
    const words = list.accounts.reduce((sum, row) => sum + row.may.length, 0);
    assert.equal([own, ...others].reduce((sum, row) => sum + row.may.length, 0) + (canAdd ? 1 : 0), words, name);
  }
});

test("a list as an app gets it", () => {
  const { own, others, isComplete, canAdd } = readList(LISTS["list-administrator-stage-4"]);
  assert.deepEqual(own, {
    id: "4f0c6a52-9d1e-4b7a-8c35-2e6f1b90d7a1", revision: 7, signInName: "ann", displayName: "Ann", isAdministrator: true,
    hasAppDataChanges: false, maySwitchAppDataChanges: true, isSignedIn: true,
    may: ["change", "setPassword", "newRecoveryKey", "remove", "setAdministrator", "setAppDataChanges"],
    language: undefined, keyboard: undefined,
    isRecoveryKeySeen: true,
  });
  assert.deepEqual(others[0], {
    id: "c83e17d4-05b2-4f96-a1ce-7d42f6830b5c", revision: 3, signInName: "ben", displayName: "Ben", isAdministrator: false,
    hasAppDataChanges: false, maySwitchAppDataChanges: true, isSignedIn: false, may: ["remove", "setAdministrator", "setAppDataChanges"],
  });
  assert.equal(isComplete, true);
  assert.equal(canAdd, true);
  assert.equal(readList(ADMINISTRATOR).canAdd, false);

  const saved = readList(LISTS["list-own"]).own;
  assert.equal(saved.language, "fr_CH.UTF-8");
  assert.deepEqual(saved.keyboard, { layout: "ch", variant: "fr" });
  assert.deepEqual(readList(LISTS["list-own-plain-layout"]).own.keyboard, { layout: "us", variant: "" });
  const [unnamed, unseen] = readList(LISTS["list-administrator-not-known"]).others;
  assert.equal(unnamed.displayName, undefined);
  assert.equal(unseen.isSignedIn, undefined);
  assert.equal(readList(LISTS["list-administrator-partial"]).isComplete, false);
});

test("an older list keeps every account with app data changes off", () => {
  const rows = ADMINISTRATOR.accounts.map(({ app_data_changes, may, ...row }) => ({
    ...row, may: may.filter((word) => word !== "app_data_changes"),
  }));
  const { own, others } = readList(listOfRows(...rows));
  assert.deepEqual([own, ...others].map((one) => [one.id, one.hasAppDataChanges, one.maySwitchAppDataChanges]),
    rows.map((row) => [row.account, false, false]));
  assert.equal(own.language, ANN.language);
});

test("a field and a word that are not known are passed over", () => {
  const list = readList({ ...listOfRows({ ...ANN, nickname: 1, may: ["fly", "change", "constructor"] }), more: true });
  assert.deepEqual(list.own.may, ["change"]);
});

test("what does not keep the form is no list", () => {
  const not = {
    "half a file": JSON.stringify(ADMINISTRATOR).slice(0, 40),
    "another version": { ...ADMINISTRATOR, version: 2 },
    "no rows": listOfRows(),
    "no row of one's own": listOfRows(BEN, EVE),
    "two of one's own": listOfRows(ANN, { ...BEN, own: true }),
    "an account twice": listOfRows(ANN, BEN, { ...EVE, account: BEN.account }),
    "a revision below 0": at(-1),
    "a revision with a part": at(1.5),
    "a revision past 2^53 - 1": at(2 ** 53),
    "a name that is not text": listOfRows(ANN, { ...BEN, name: 3 }),
    "a shown name that is null": listOfRows({ ...ANN, display_name: null }),
    "an app data switch that is null": listOfRows({ ...ANN, app_data_changes: null }),
    "an app data switch that is text": listOfRows(ANN, { ...BEN, app_data_changes: "false" }),
    "no `may`": listOfRows({ ...ANN, may: undefined }),
    "a word that is not text": listOfRows({ ...ANN, may: [1] }),
    "no word on whether it is whole": { version: 1, accounts: [ANN] },
  };
  for (const [name, list] of Object.entries(not)) {
    assert.throws(() => readAccountList(typeof list === "string" ? list : JSON.stringify(list)), Error, name);
  }
  assert.equal(readList(at(2 ** 53 - 1)).own.revision, 2 ** 53 - 1);
});

test("a system without the service, and one whose folder comes later", async (t) => {
  const fake = await start(t);
  const window = follow(t, fake.accounts.list);
  await until(() => window.kind() === "noService", "noService");
  await fake.setList(ALONE);
  await until(() => window.kind() === "value", "the list");
  await rm(dirname(fake.file), { recursive: true });
  await until(() => window.kind() === "noService", "noService again");
  assert.equal(window.now().value, undefined);
  await mkdir(dirname(fake.file));
  await until(() => window.kind() === "unknown", "a folder with no file");
  await fake.setList(ALONE);
  await until(() => window.kind() === "value", "the list again");
});

test("a file that goes, or is not understood, takes the rows with it, and comes back", async (t) => {
  const fake = await start(t, ADMINISTRATOR);
  const window = follow(t, fake.accounts.list);
  await until(() => window.kind() === "value", "the list");
  for (const gone of [undefined, "{\"version\":1,\"comp", { ...ADMINISTRATOR, version: 2 }]) {
    await fake.setList(gone);
    await until(() => window.kind() === "unknown", "unknown");
    assert.deepEqual(window.now(), { kind: "unknown" });
    await fake.setList(ADMINISTRATOR);
    await until(() => window.kind() === "value", "the list again");
    assert.equal(window.now().value.others.length, 2);
  }
});

test("a change that no revision shows is told", async (t) => {
  const fake = await start(t, ADMINISTRATOR);
  const window = follow(t, fake.accounts.list);
  await until(() => window.kind() === "value", "the list");
  await fake.setList({ ...ADMINISTRATOR, complete: false });
  await until(() => window.now().value?.isComplete === false, "that somebody may be missing");
  await fake.setList(listOfRows(ANN, { ...BEN, may: ["remove"] }, EVE));
  await until(() => window.now().value?.others[0].may.length === 1, "what may be done");
});

test("both windows see the saved app data switch, its permission and the loss of the own row", async (t) => {
  const on = LISTS["list-own-app-data-changes"];
  const fake = await start(t, on);
  const windows = [follow(t, fake.accounts.list), follow(t, fake.accounts.list)];
  async function check(revision, hasAppDataChanges, maySwitchAppDataChanges) {
    for (const window of windows) {
      await until(() => {
        const own = window.seen.at(-1)?.value?.own;
        return own?.revision === revision && own.hasAppDataChanges === hasAppDataChanges &&
          own.maySwitchAppDataChanges === maySwitchAppDataChanges;
      }, "the own row in each window");
    }
    assert.equal(windows[0].now(), windows[1].now());
  }
  await check(7, true, true);
  const before = windows[0].now();
  await fake.setList(listOfRows({ ...on.accounts[0], may: [] }));
  await check(7, true, false);
  assert.notEqual(windows[0].now(), before);
  await fake.setList(listOfRows({ ...on.accounts[0], revision: 8, may: [] }));
  await check(8, true, false);
  await fake.setList(undefined);
  await until(() => windows.every((window) => window.seen.at(-1)?.kind === "unknown"), "both lose the row");
  for (const window of windows) assert.equal(window.now().value, undefined);
  await fake.setList(listOfRows({ ...LISTS["list-own"].accounts[0], revision: 9 }));
  await check(9, false, false);
});

test("a file replaced twice while it is read ends at the second", async (t) => {
  const fake = await start(t, at(1));
  const held = holdOpen(t, fake.file);
  const window = follow(t, fake.accounts.list);
  await until(() => window.revision() === 1, "the list");
  // Past the second look that macOS takes after a new watch.
  await settle();
  held.arm();
  await fake.setList(at(2));
  await until(held.isHeld, "a reading");
  await fake.setList(at(3));
  await settle();
  held.release();
  await until(() => window.revision() === 3, "the second");
});

test("a slow reading does not come after a newer one", async (t) => {
  const fake = await start(t, at(1));
  const held = holdOpen(t, fake.file);
  held.arm();
  const window = follow(t, fake.accounts.list);
  await until(held.isHeld, "a reading");
  await fake.setList(at(2));
  // A second reading beside the held one would be told here, and the held one after it.
  await settle();
  held.release();
  await until(() => window.revision() === 2, "the newer");
  await settle();
  const revisions = window.seen.map((value) => value.value?.own.revision);
  assert.deepEqual(revisions, [...revisions].sort());
  assert.equal(revisions.at(-1), 2);
});

test("a reading of a watch that has ended is not told", async (t) => {
  const fake = await start(t, ADMINISTRATOR);
  const held = holdOpen(t, fake.file);
  held.arm();
  const before = follow(t, fake.accounts.list);
  await until(held.isHeld, "a reading");
  before.leave();
  await fake.setList(ALONE);
  const after = follow(t, fake.accounts.list);
  await until(() => after.kind() === "value", "the list");
  held.release();
  await settle();
  assert.equal(after.now().value.others.length, 0);
});

test("one watch serves every window, one of which closes as a reading arrives", async (t) => {
  const fake = await start(t, at(1));
  let open = 0;
  const real = fs.watch;
  t.mock.method(fs, "watch", (...args) => {
    const watcher = real(...args);
    const close = watcher.close.bind(watcher);
    open++;
    watcher.close = () => { open--; close(); };
    return watcher;
  });
  const reads = t.mock.method(fsp, "open");
  const { list } = fake.accounts;
  // The first window closes as it is told of the second revision, before the other hears of it.
  let leaveFirst = () => {};
  leaveFirst = watch(list, () => {
    if (current(list).value?.own.revision === 2) leaveFirst();
  });
  await until(() => current(list).kind === "value", "the list");
  await settle();
  const watchers = open;
  assert.ok(watchers > 0);
  const second = follow(t, list);
  const third = follow(t, list);
  await settle();
  assert.equal(open, watchers);
  assert.equal(second.now(), third.now());
  const before = reads.mock.callCount();
  await fake.setList(at(2));
  await until(() => second.revision() === 2 && third.revision() === 2, "the change in both");
  assert.equal(second.now(), third.now());
  assert.equal(reads.mock.callCount(), before + 1);
  second.leave();
  assert.equal(open, watchers);
  await fake.setList(at(3));
  await until(() => third.revision() === 3, "the change in the last");
  third.leave();
  assert.equal(open, 0);
  assert.deepEqual(current(list), { kind: "unknown" });
});

