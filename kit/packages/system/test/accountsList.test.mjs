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

// The base's examples for a new password from an administrator and for advanced protection, until its
// service is on main and they are in accounts-examples.jsonl (branch base/account-reset), and those for
// dev mode's switch (branch base/dev-mode), which are of stage 7.
const NEXT = readFileSync(new URL("accounts-next-examples.jsonl", import.meta.url), "utf8").trim().split("\n").map((line) => JSON.parse(line));
const NEXT_LISTS = Object.fromEntries(NEXT.filter((line) => line.list).map((line) => [line.name, line.list]));
/** A list as it was before dev mode's switch, which the base's file has from its stage 7 on. */
const beforeDevMode = (list) => ({
  ...list, accounts: list.accounts.map(({ dev_mode, may, ...row }) => ({ ...row, may: may.filter((word) => word !== "dev_mode") })),
});
const ADMINISTRATOR = beforeDevMode(LISTS["list-administrator"]);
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
  const opened = Promise.withResolvers();
  const gate = new Promise((resolve) => { release = resolve; });
  t.after(release);
  t.mock.method(fsp, "open", async (path, ...rest) => {
    const handle = await open(path, ...rest);
    if (path === file && isArmed && !isHeld) {
      isHeld = true;
      opened.resolve();
      await gate;
    }
    return handle;
  });
  return { release, arm: () => { isArmed = true; }, isHeld: () => isHeld, opened: opened.promise };
}

const at = (revision) => listOfRows({ ...ANN, revision });

/** The lines of the privacy answers and the personal setup (T2945), which the copy has before the base's
 *  file does. */
const AHEAD_OF_BASE = new Set(["list-own-privacy", "change-privacy", "change-privacy-take-the-place-away", "change-personal-setup-done",
  "refused-value-privacy", "refused-value-place", "refused-value-personal-setup"]);

test("the copy of the examples is the base's", { skip: !existsSync(OWN) }, () => {
  const own = readFileSync(OWN, "utf8");
  // Once the base's file has them, the two are the same, line for line.
  const has = own.includes('"privacy_changed"');
  const copy = readFileSync(COPY, "utf8").split("\n").filter((line) => has || !line || !AHEAD_OF_BASE.has(JSON.parse(line).name));
  assert.equal(copy.join("\n"), own);
});

test("the copy of the examples of what is ahead is the base's", { skip: !existsSync(OWN) }, (t) => {
  const own = readFileSync(OWN, "utf8").trim().split("\n").map((line) => JSON.parse(line)).filter((line) => line.stage >= 6);
  if (own.length === 0) return t.skip("the base on this branch has no stage 6 yet");
  // Stage 7 also adds its switch to the administrator's row of earlier lists, which the lines kept here
  // from before it do not have.
  const without = (line) => (line.stage === 7 || !line.list ? line : { ...line, list: beforeDevMode(line.list) });
  const byName = (lines) => Object.fromEntries(lines.filter((line) => own.some((one) => one.stage === line.stage)).map((line) => [line.name, without(line)]));
  assert.deepEqual(byName(NEXT), byName(own));
});

test("the fields read are those of the base's interface", { skip: !existsSync(INTERFACE) }, () => {
  const { types } = readInterface(readFileSync(INTERFACE, "utf8"));
  assert.deepEqual(Object.keys(types.List.fields), ["version", "complete", "accounts"]);
  // What is ahead of the base on this branch: all of it there, with these words, or none of it.
  const ahead = ["needs_sign_in", "advanced_protection", "reset_waits_for", "events", "event_counts"];
  const has = Object.keys(types.Account.fields).filter((name) => ahead.includes(name));
  if (has.length) {
    assert.deepEqual(has.sort(), [...ahead].sort());
    assert.deepEqual(Object.keys(types.Event.fields), ["what", "time", "new", "by"]);
    assert.deepEqual(Object.keys(types.Who.fields), ["name", "display_name"]);
    assert.deepEqual(Object.keys(types.EventCount.fields), ["what", "count", "last"]);
  }
  // Ahead by itself: the switch of dev mode.
  if (types.Account.fields.dev_mode) assert.deepEqual(types.Account.fields.dev_mode.optional, { name: "bool" });
  // Those of privacy and the personal setup are held to the base in accountsPrivacy.test.mjs.
  const apart = [...ahead, "dev_mode", "privacy", "personal_setup"];
  assert.deepEqual(Object.keys(types.Account.fields).filter((name) => !apart.includes(name)), [
    "account", "revision", "own", "name", "display_name", "administrator", "app_data_changes", "signed_in", "may",
    "language", "more_languages", "formats", "keyboard", "known_to_administrator",
  ]);
  assert.equal(types.Account.fields.app_data_changes.name, "bool");
  assert.deepEqual(types.Account.fields.more_languages.optional, { list: { name: "string" } });
  assert.deepEqual(types.Account.fields.formats.optional, { name: "string" });
  assert.deepEqual(Object.keys(types.Keyboard.fields), ["layout", "variant"]);
});

test("every list of the examples is read, and no word of theirs is dropped", () => {
  assert.ok(Object.keys(LISTS).length >= 18);
  assert.equal(Object.keys(NEXT_LISTS).length, 11);
  for (const [name, list] of Object.entries({ ...LISTS, ...NEXT_LISTS })) {
    const { own, others, canAdd, isComplete } = readList(list);
    assert.equal(others.length, list.accounts.length - 1, name);
    assert.equal(isComplete, list.complete, name);
    const saved = list.accounts.find((row) => row.own);
    assert.deepEqual(own.moreLanguages, saved.more_languages ?? [], name);
    assert.equal(own.formats, saved.formats, name);
    for (const account of [own, ...others]) {
      const row = list.accounts.find((one) => one.account === account.id);
      assert.equal(account.hasAppDataChanges, row.app_data_changes, name);
      assert.equal(account.maySwitchAppDataChanges, row.may.includes("app_data_changes"), name);
      assert.equal(account.needsSignIn, row.needs_sign_in ?? false, name);
    }
    assert.equal(own.hasAdvancedProtection, saved.advanced_protection, name);
    assert.equal(own.hasDevMode, saved.dev_mode, name);
    assert.equal(own.events.length, saved.events?.length ?? 0, name);
    assert.equal(own.eventCounts.length, saved.event_counts?.length ?? 0, name);
    assert.ok([...own.events, ...own.eventCounts].every((event) => event.what !== "unknown"), name);
    assert.equal(own.resetWaitsFor !== undefined, saved.reset_waits_for !== undefined, name);
    const words = list.accounts.reduce((sum, row) => sum + row.may.length, 0);
    assert.equal([own, ...others].reduce((sum, row) => sum + row.may.length, 0) + (canAdd ? 1 : 0), words, name);
  }
});

test("a list as an app gets it", () => {
  const { own, others, isComplete, canAdd } = readList(beforeDevMode(LISTS["list-administrator-stage-4"]));
  assert.deepEqual(own, {
    id: "4f0c6a52-9d1e-4b7a-8c35-2e6f1b90d7a1", revision: 7, signInName: "ann", displayName: "Ann", isAdministrator: true,
    hasAppDataChanges: false, maySwitchAppDataChanges: true, isSignedIn: true,
    may: ["change", "setPassword", "newRecoveryKey", "remove", "setAdministrator", "setAppDataChanges"],
    language: undefined, moreLanguages: [], formats: undefined, keyboard: undefined,
    privacy: { isLocationOn: undefined, isUsageDataOn: undefined, areErrorReportsOn: undefined, place: undefined }, isPersonalSetupDue: false,
    isPasswordKnownToAdministrator: false, isRecoveryKeyKnownToAdministrator: false,
    needsSignIn: false, hasAdvancedProtection: undefined, hasDevMode: undefined, events: [], eventCounts: [], resetWaitsFor: undefined,
  });
  assert.deepEqual(others[0], {
    id: "c83e17d4-05b2-4f96-a1ce-7d42f6830b5c", revision: 3, signInName: "ben", displayName: "Ben", isAdministrator: false,
    hasAppDataChanges: false, maySwitchAppDataChanges: true, isSignedIn: false, may: ["remove", "setAdministrator", "setAppDataChanges"],
    needsSignIn: false,
  });
  assert.equal(isComplete, true);
  assert.equal(canAdd, true);
  assert.equal(readList(LISTS["list-own"]).canAdd, false);

  const saved = readList(LISTS["list-own"]).own;
  assert.equal(saved.language, "fr_CH.UTF-8");
  assert.deepEqual(saved.keyboard, { layout: "ch", variant: "fr" });
  assert.deepEqual(readList(LISTS["list-own-plain-layout"]).own.keyboard, { layout: "us", variant: "" });
  const [unnamed, unseen] = readList(LISTS["list-administrator-not-known"]).others;
  assert.equal(unnamed.displayName, undefined);
  assert.equal(unseen.isSignedIn, undefined);
  assert.equal(readList(LISTS["list-administrator-partial"]).isComplete, false);
});

// `known_to_administrator` as the service's examples have it on the base's branch, which the copy
// takes with that branch.
test("what an administrator knows of the reader's own account is read, the password and the recovery key each apart", () => {
  const read = (known) => {
    const { own } = readList(listOfRows({ ...ANN, known_to_administrator: known }));
    return [own.isPasswordKnownToAdministrator, own.isRecoveryKeyKnownToAdministrator];
  };
  assert.deepEqual(read(undefined), [false, false], "no entry");
  assert.deepEqual(read(["password", "recovery_key"]), [true, true], "list-own-stage-4");
  assert.deepEqual(read(["recovery_key"]), [false, true], "list-own-stage-5");
  assert.deepEqual(read(["password"]), [true, false]);
  assert.deepEqual(read(["unknown"]), [undefined, undefined], "list-own-keys-not-known, list-own-not-known-yet");
  assert.deepEqual(read(["password", "unknown"]), [true, undefined]);
  assert.deepEqual(read(["new-word"]), [undefined, undefined], "never taken for no entry");
});

test("dev mode is on, off or not said, and only one's own row has it", () => {
  const on = readList(NEXT_LISTS["list-administrator-dev-mode-on"]);
  assert.deepEqual([on.own.hasDevMode, on.own.may.includes("setDevMode")], [true, true]);
  assert.ok(on.others.every((one) => !("hasDevMode" in one) && !one.may.includes("setDevMode")));
  assert.equal(readList(NEXT_LISTS["list-administrator-dev-mode-off"]).own.hasDevMode, false);
  // An older system's row says nothing: that account has no dev mode, and no switch.
  const older = readList(ADMINISTRATOR).own;
  assert.deepEqual([older.hasDevMode, older.may.includes("setDevMode")], [undefined, false]);
});

test("a new password and advanced protection, as the examples have them", () => {
  const next = (name) => readList(NEXT_LISTS[name]);
  const reset = next("list-own-new-password-by-an-administrator").own;
  assert.equal(reset.hasAdvancedProtection, false);
  assert.deepEqual(reset.events, [
    { what: "passwordByAdministrator", time: 1798459200, isNew: true, by: { signInName: "eve", displayName: "Eve" } },
    { what: "recoveryKeyUsed", time: 1796126400, isNew: false, by: undefined },
  ]);
  assert.deepEqual(reset.eventCounts, [
    { what: "passwordByAdministrator", count: 1, time: 1798459200 }, { what: "recoveryKeyUsed", count: 1, time: 1796126400 },
  ]);
  assert.equal(next("list-own-protected").own.hasAdvancedProtection, true);
  assert.equal(next("list-own-protected").own.events[0].what, "protectionOn");
  assert.ok(next("list-own-stage-6").own.may.includes("setAdvancedProtection"));

  const administrator = next("list-administrator-stage-6");
  assert.equal(administrator.own.resetWaitsFor, undefined);
  assert.equal(administrator.own.hasAdvancedProtection, undefined);
  assert.deepEqual(administrator.others.map((one) => [one.signInName, one.may.includes("resetPassword"), one.needsSignIn]), [
    ["ben", true, false], ["eve", false, false], ["max", false, true],
  ]);
  assert.equal(next("list-administrator-own-keys").own.resetWaitsFor, "ownKeys");
  assert.equal(next("list-administrator-another").own.resetWaitsFor, "anotherAdministrator");
});

test("a service without a new password or advanced protection reads as before", () => {
  // Its absent `resetPassword` says nothing of anybody's protection, which is not said either.
  const { own, others } = readList(ADMINISTRATOR);
  assert.deepEqual([own.hasAdvancedProtection, own.events, own.eventCounts, own.resetWaitsFor], [undefined, [], [], undefined]);
  assert.ok([own, ...others].every((one) => !one.needsSignIn && !one.may.includes("resetPassword") && !one.may.includes("setAdvancedProtection")));
});

test("a reset that was not finished and protection that a repair turned on are told apart", () => {
  const { own } = readList(NEXT_LISTS["list-own-protected-by-repair"]);
  const eve = { signInName: "eve", displayName: "Eve" };
  assert.deepEqual(own.events.map((event) => [event.what, event.by]),
    [["protectionByRepair", undefined], ["passwordByAdministratorBegun", eve]]);
  assert.deepEqual(own.eventCounts.map((count) => count.what), ["passwordByAdministratorBegun", "protectionByRepair"]);
});

test("a password of one's own in the place of one that an administrator had is told", () => {
  const { own } = readList(NEXT_LISTS["list-own-password-of-ones-own"]);
  assert.deepEqual(own.events[0], { what: "ownPassword", time: 1798462800, isNew: true, by: undefined });
  assert.deepEqual(own.eventCounts[1], { what: "ownPassword", count: 1, time: 1798462800 });
});

test("an administrator whose own keys another knows may make nobody an administrator", () => {
  const { others, canAdd } = readList(NEXT_LISTS["list-administrator-own-keys"]);
  assert.ok(canAdd);
  assert.deepEqual(others.map((one) => [one.signInName, one.may.includes("setAdministrator")]), [["ben", false], ["eve", true]]);
});

test("a word that is not known for what happened or what is waited for is kept as unknown", () => {
  const events = ["passwords_read", "constructor", "password_by_repair", "password_by_recovery_key", "new_recovery_key", "protection_off"]
    .map((what) => ({ what, time: 1, new: false }));
  const { own } = readList(listOfRows({ ...ANN, events, event_counts: [{ what: "toString", count: 2, last: 1 }], reset_waits_for: "moon" }));
  assert.deepEqual(own.events.map((event) => event.what),
    ["unknown", "unknown", "passwordByRepair", "passwordByRecoveryKey", "newRecoveryKey", "protectionOff"]);
  assert.deepEqual(own.eventCounts, [{ what: "unknown", count: 2, time: 1 }]);
  assert.equal(own.resetWaitsFor, "unknown");
});

test("an odd time of one event never loses the list", () => {
  const times = [-86400, "yesterday", 1.5, 2 ** 53, undefined, null, 0];
  const { own } = readList(listOfRows({
    ...ANN,
    events: times.map((time) => ({ what: "protection_on", time, new: false })),
    event_counts: times.map((last) => ({ what: "protection_on", count: 1, last })),
  }));
  // One before 1970 is read as it is; one that is no whole number is left out.
  assert.deepEqual([own.events.map((event) => event.time), own.eventCounts.map((count) => count.time)], [[-86400, 0], [-86400, 0]]);
});

test("the name of who did something is cleaned and cut short", () => {
  const by = (name, display_name) => readList(listOfRows({ ...ANN, events: [{ what: "protection_on", time: 1, new: false, by: { name, display_name } }] }))
    .own.events[0].by;
  assert.deepEqual(by("e\u202eve", "E\u2066v\ne\u2028\u0000"), { signInName: "eve", displayName: "Eve" });
  assert.equal(by("eve", "\u202e").displayName, undefined);
  assert.equal(by("eve", undefined).displayName, undefined);
  assert.equal(by("eve", "😀".repeat(300)).displayName, "😀".repeat(256));
});

test("only one's own row gives the saved languages and regional formats", () => {
  const [saved] = LISTS["list-own-languages-and-formats"].accounts;
  const { own, others } = readList(listOfRows(saved, { ...BEN, more_languages: ["de"], formats: "de_CH.UTF-8" }));
  assert.equal(own.language, "en_US.UTF-8");
  assert.deepEqual(own.moreLanguages, ["ko_KR.UTF-8", "fr_CH.UTF-8"]);
  assert.equal(own.formats, "de_CH.UTF-8");
  assert.equal("moreLanguages" in others[0], false);
  assert.equal("formats" in others[0], false);
});

test("an older list keeps every account with app data changes off", () => {
  const rows = ADMINISTRATOR.accounts.map(({ app_data_changes, may, ...row }) => ({
    ...row, may: may.filter((word) => word !== "app_data_changes"),
  }));
  const { own, others } = readList(listOfRows(...rows));
  assert.deepEqual([own, ...others].map((one) => [one.id, one.hasAppDataChanges, one.maySwitchAppDataChanges]),
    rows.map((row) => [row.account, false, false]));
  assert.equal(own.language, ANN.language);
  assert.deepEqual(own.moreLanguages, []);
  assert.equal(own.formats, undefined);
});

test("a field and a word that are not known are passed over", () => {
  const list = readList({ ...listOfRows({ ...ANN, nickname: 1, may: ["fly", "change", "constructor"] }), more: true });
  assert.deepEqual(list.own.may, ["change"]);
  // As a later stage may add them: the row stays, the reader's own and another's.
  const later = readList({ ...listOfRows(
    { ...ANN, night_mode: true, may: ["night_mode", "change"] }, { ...BEN, night_mode: false, may: ["night_mode", "remove"] },
  ), stage: 7 });
  assert.deepEqual([later.own.may, later.others.map((one) => [one.id, one.may])], [["change"], [[BEN.account, ["remove"]]]]);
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
    "a sign-in waited for that is text": listOfRows(ANN, { ...BEN, needs_sign_in: "yes" }),
    "protection that is text": listOfRows({ ...ANN, advanced_protection: "on" }),
    "events as one": listOfRows({ ...ANN, events: {} }),
    "an event without its new": listOfRows({ ...ANN, events: [{ what: "protection_on", time: 1 }] }),
    "a count below 0": listOfRows({ ...ANN, event_counts: [{ what: "protection_on", count: -1, last: 1 }] }),
    "additional languages as text": listOfRows({ ...ANN, more_languages: "de" }),
    "an additional language that is not text": listOfRows({ ...ANN, more_languages: ["fr", 1] }),
    "an absent list given as null": listOfRows({ ...ANN, more_languages: null }),
    "formats that are not text": listOfRows({ ...ANN, formats: [] }),
    "formats given as null": listOfRows({ ...ANN, formats: null }),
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

// Keep the ordinary watch behind the file, as when a different process writes it.
function delayNotices(t, file) {
  const watch = fs.watch;
  let directory;
  t.mock.method(fs, "watch", (folder, options) => {
    const watcher = watch(folder, options, () => {});
    if (folder === dirname(file)) directory = watcher;
    return watcher;
  });
  return () => directory;
}

const editing = (revision, hasAppDataChanges) => listOfRows({ ...ANN, revision, app_data_changes: hasAppDataChanges });

test("read checks the file for each dispatch while both windows still see the earlier list", async (t) => {
  const fake = await start(t, editing(8, true));
  delayNotices(t, fake.file);
  const { list, read } = fake.accounts;
  const reads = t.mock.method(fsp, "open");
  const a = follow(t, list);
  const b = follow(t, accountsAt(fake.file).list);
  await until(() => a.revision() === 8, "the first reading");
  await settle();
  const original = a.now().value.own;
  async function canSend() {
    const result = await read();
    assert.equal(result.kind, "value");
    const { own } = result.value;
    assert.deepEqual(result, a.now());
    assert.equal(a.now(), b.now());
    return own.id === original.id && own.revision === original.revision && original.hasAppDataChanges && own.hasAppDataChanges;
  }
  const before = reads.mock.callCount();
  const cached = current(list);
  assert.equal(await canSend(), true);
  assert.equal(current(list), cached);
  assert.equal(reads.mock.callCount(), before + 1);
  await fake.setList(editing(9, false));
  assert.equal(current(list), cached);
  assert.equal(await canSend(), false);
  assert.equal(b.revision(), 9);
  await fake.setList(editing(10, true));
  assert.equal(await canSend(), false);
  assert.equal(a.revision(), 10);
  await fake.setList(editing(11, false));
  await fake.setList(editing(12, true));
  assert.equal(b.revision(), 10);
  assert.equal(await canSend(), false);
  assert.deepEqual(b.seen.map((one) => one.value.own.revision), [8, 9, 10, 12]);
  await fake.setList(listOfRows({ ...ANN, account: BEN.account, revision: 8, app_data_changes: true }));
  assert.equal(await canSend(), false);
});

test("a new check passes a slow watch reading and the older one cannot replace it", async (t) => {
  const fake = await start(t, editing(8, true));
  delayNotices(t, fake.file);
  const held = holdOpen(t, fake.file);
  held.arm();
  const window = follow(t, fake.accounts.list);
  await until(held.isHeld, "watch reading on");
  await fake.setList(editing(9, false));
  const checked = await fake.accounts.read();
  assert.equal(checked.value.own.hasAppDataChanges, false);
  assert.deepEqual(window.now(), checked);
  // No change notices. The follow-up after the overlap must pick up this replacement.
  await fake.setList(editing(10, true));
  held.release();
  await until(() => window.revision() === 10, "the latest list after the overlap");
  assert.deepEqual(window.seen.map((one) => one.value.own.revision), [9, 10]);
});

test("a superseded check cannot report on or overwrite a newer check", async (t) => {
  const fake = await start(t, editing(8, true));
  delayNotices(t, fake.file);
  const held = holdOpen(t, fake.file);
  const window = follow(t, fake.accounts.list);
  await until(() => window.revision() === 8, "the initial row");
  held.arm();
  const earlier = fake.accounts.read();
  await until(held.isHeld, "check reading on");
  await fake.setList(editing(9, false));
  const later = await accountsAt(fake.file).read();
  assert.equal(later.value.own.hasAppDataChanges, false);
  assert.deepEqual(await earlier, { kind: "unknown" });
  held.release();
  await settle();
  assert.deepEqual(window.seen.map((one) => one.value.own.revision), [8, 9]);
});

test("a fresh check refuses an absent or invalid list and withdraws the old row", async (t) => {
  const fake = await start(t, editing(8, true));
  delayNotices(t, fake.file);
  const window = follow(t, fake.accounts.list);
  await until(() => window.revision() === 8, "the initial row");
  await settle();
  for (const invalid of [undefined, "{", { ...ALONE, version: 2 }, listOfRows(BEN), listOfRows({ ...ANN, app_data_changes: 1 })]) {
    await fake.setList(invalid);
    assert.equal(window.now().value.own.hasAppDataChanges, true);
    assert.deepEqual(await fake.accounts.read(), { kind: "unknown" });
    assert.deepEqual(window.now(), { kind: "unknown" });
    await fake.setList(editing(8, true));
    assert.equal((await fake.accounts.read()).value.own.hasAppDataChanges, true);
  }
});

test("leaving or losing a watch during a check gives no answer even with a readable file", async (t) => {
  const fake = await start(t, editing(8, true));
  const directory = delayNotices(t, fake.file);
  const { list, read } = fake.accounts;
  assert.deepEqual(await read(), { kind: "unknown" });
  const window = follow(t, list);
  await until(() => window.revision() === 8, "the initial row");
  const lost = read();
  directory().emit("error", new Error("watch lost"));
  assert.deepEqual(await lost, { kind: "unknown" });
  const pending = read();
  window.leave();
  assert.deepEqual(await pending, { kind: "unknown" });
  assert.deepEqual(await read(), { kind: "unknown" });
  assert.deepEqual(current(list), { kind: "unknown" });
});

test("a timed-out check never gives the cached on value or publishes its late reading", async (t) => {
  const fake = await start(t, editing(8, true));
  delayNotices(t, fake.file);
  const held = holdOpen(t, fake.file);
  const window = follow(t, fake.accounts.list);
  await until(() => window.revision() === 8, "the initial row");
  await settle();
  await fake.setList(editing(9, true));
  held.arm();
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const pending = fake.accounts.read();
  await held.opened;
  t.mock.timers.tick(2000);
  assert.deepEqual(await pending, { kind: "unknown" });
  t.mock.timers.reset();
  held.release();
  await settle();
  assert.equal(window.revision(), 8);
});

test("an earlier watch that opens later can see off before the check finishes", async (t) => {
  const fake = await start(t, editing(8, true));
  delayNotices(t, fake.file);
  const open = fsp.open;
  const watchOpen = Promise.withResolvers();
  const opened = Promise.withResolvers();
  const checkRead = Promise.withResolvers();
  t.after(watchOpen.resolve);
  t.after(checkRead.resolve);
  let opens = 0;
  t.mock.method(fsp, "open", async (path, ...args) => {
    if (path !== fake.file) return open(path, ...args);
    const order = ++opens;
    if (order === 1) await watchOpen.promise;
    const handle = await open(path, ...args);
    if (order === 2) {
      opened.resolve();
      await checkRead.promise;
    }
    return handle;
  });
  const window = follow(t, fake.accounts.list);
  await until(() => opens === 1, "watch waiting to open");
  const check = fake.accounts.read();
  await opened.promise;
  await fake.setList(editing(9, false));
  watchOpen.resolve();
  await until(() => window.revision() === 9, "watch seeing off");
  checkRead.resolve();
  assert.deepEqual(await check, { kind: "unknown" });
  await until(() => opens >= 3, "a reading after the overlap");
  await settle();
  assert.deepEqual(window.seen.map((one) => one.value.own.revision), [9]);
});

test("a last window leaving as it hears a checked reading also retires the check", async (t) => {
  const fake = await start(t, editing(8, false));
  delayNotices(t, fake.file);
  const { list, read } = fake.accounts;
  const leave = watch(list, () => {
    if (current(list).value?.own.revision === 9) leave();
  });
  t.after(leave);
  await until(() => current(list).kind === "value", "the initial row");
  await settle();
  await fake.setList(editing(9, true));
  assert.deepEqual(await read(), { kind: "unknown" });
  assert.deepEqual(current(list), { kind: "unknown" });
});
