// What lies between the accounts' calls and a page (src/accountsService.ts, the stand-in in src/testing.ts):
// each call over a real socket, and its end only once the list has been read again. No password is here:
// the handles are stand-ins, and no native part. Run with Node's type stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import fsp from "node:fs/promises";
import { current, watch } from "../src/family.ts";
import { inspect } from "node:util";
import { showRecoveryKey, startFakeAccounts } from "../src/testing.ts";
import { readInterface } from "./interfaceFile.mjs";

const INTERFACE = new URL("../../../../os/accounts/com.rougeos.Accounts.varlink", import.meta.url);
const examples = readFileSync(new URL("accounts-examples.jsonl", import.meta.url), "utf8").trim().split("\n").map(JSON.parse);
const LISTS = Object.fromEntries(examples.filter((line) => line.list).map((line) => [line.name, line.list]));
// The base's examples of what is ahead of its file on main (accountsList.test.mjs).
const NEXT = Object.fromEntries(readFileSync(new URL("accounts-next-examples.jsonl", import.meta.url), "utf8").trim().split("\n")
  .map((line) => JSON.parse(line)).map((line) => [line.name, line]));
const ADMINISTRATOR = LISTS["list-administrator"];
const [, BEN] = ADMINISTRATOR.accounts;
const password = {}, other = {};

async function until(isSo, what) {
  const end = performance.now() + 5000;
  while (!isSo()) {
    assert.ok(performance.now() < end, `waited for ${what}`);
    await new Promise((resolve) => setTimeout(resolve, 5));
  }
}

/** Long enough for a call to end that waits for nothing more. Only where the right code does nothing. */
const settle = () => new Promise((resolve) => setTimeout(resolve, 500));

/** A promise, and whether it has ended. */
function track(promise) {
  const it = { isOver: false, end: undefined };
  it.done = promise.then((end) => {
    it.isOver = true;
    it.end = end;
  });
  return it;
}

/** Holds every reading of `file` back from `arm` until `release`. Call it before the watch. */
function holdReads(t, file) {
  const open = fsp.open;
  let release, isArmed = false, held = 0;
  const gate = new Promise((resolve) => { release = resolve; });
  t.mock.method(fsp, "open", async (path, ...rest) => {
    const handle = await open(path, ...rest);
    if (path === file && isArmed) {
      held++;
      await gate;
    }
    return handle;
  });
  return { release, arm: () => { isArmed = true; }, held: () => held };
}

async function start(t, list = ADMINISTRATOR, onCall) {
  const fake = await startFakeAccounts(list, onCall);
  t.after(fake.stop);
  return fake;
}

/** A page that shows the list. */
async function show(t, fake) {
  const { list } = fake.accounts;
  t.after(watch(list, () => {}));
  await until(() => current(list).kind === "value", "the list");
  const value = () => current(list).value;
  return { value, kind: () => current(list).kind };
}

/** With the fields that the base on this branch may not have yet. */
const EVERY = (service, more) => ({
  Change: () => service.change({
    revision: 7, displayName: "Ann M", language: "computer", moreLanguages: [], formats: "language", keyboard: "computer", ...more,
  }),
  SetAppDataChanges: () => service.setAppDataChanges({ id: BEN.account, revision: 3, hasAppDataChanges: true }),
  SetPassword: () => service.setPassword({ revision: 7, password, newPassword: other }),
  RemoveOwn: () => service.removeOwn({ revision: 7, password }),
  Remove: () => service.remove({ password, id: BEN.account, revision: 3, isSignedIn: false }),
  SetAdministrator: () => service.setAdministrator({ password, id: BEN.account, revision: 3, isAdministrator: true }),
  Add: () => service.add({ password, signInName: "cat", displayName: "Cat", firstPassword: other, isAdministrator: false }),
  NewRecoveryKey: () => service.newRecoveryKey({ revision: 7, password }),
});

test("each call names the parameters of the base's interface", { skip: !existsSync(INTERFACE) }, async (t) => {
  const { methods } = readInterface(readFileSync(INTERFACE, "utf8"));
  const sent = [];
  const fake = await start(t, ADMINISTRATOR, (call, serve) => {
    sent.push(call);
    void serve();
  });
  const more = methods.Change.parameters.fields.privacy ? { privacy: { isUsageDataOn: true }, isPersonalSetupDue: false } : {};
  for (const [name, call] of Object.entries(EVERY(fake.service, more))) {
    await fake.setList(ADMINISTRATOR);
    // These two answer with a key to keep: what they did is after `confirm`.
    const end = await call();
    assert.equal(end.kind, name === "Add" || name === "NewRecoveryKey" ? "key" : "done", name);
    end.leave?.();
    const given = sent.at(-1);
    assert.equal(given.method, name);
    const fields = methods[name].parameters.fields;
    assert.deepEqual(Object.keys(given.parameters).sort(), Object.keys(fields).sort(), name);
  }
  // Ahead of the base on this branch, or its own: on with every field, off with all but the password.
  if (methods.SetDevMode) {
    await fake.setList(NEXT["list-administrator-dev-mode-off"].list);
    for (const [call, names] of [
      [() => fake.service.turnOnDevMode({ revision: 7, password }), Object.keys(methods.SetDevMode.parameters.fields)],
      [() => fake.service.turnOffDevMode({ revision: 8 }), Object.keys(methods.SetDevMode.parameters.fields).filter((name) => name !== "password")],
    ]) {
      assert.equal((await call()).kind, "done");
      assert.deepEqual(Object.keys(sent.at(-1).parameters).sort(), names.sort(), "SetDevMode");
    }
  }
  assert.deepEqual(methods.Change.parameters.fields.more_languages.optional, { list: { name: "string" } });
  assert.deepEqual(methods.Change.parameters.fields.formats.optional, { name: "string" });
  assert.equal(methods.Change.answer.fields.revision.name, "int");
  assert.equal(methods.SetAppDataChanges.parameters.fields.app_data_changes.name, "bool");
  assert.equal(methods.SetAppDataChanges.answer.fields.revision.name, "int");
});

const ANNS = NEXT["list-administrator-stage-6"].list;
const BENS = NEXT["list-own-stage-6"].list;
/** The parameters of an example's request, without the passwords, which no stand-in gets as text. */
const sentAs = (name) => Object.entries(NEXT[name].request.parameters).filter(([key]) => !/^(.+_)?password$/.test(key));

/** A stand-in with `list`, and the calls it was sent. */
async function recorded(t, list) {
  const sent = [];
  const fake = await start(t, list, (call, serve) => {
    sent.push(call);
    void serve();
  });
  return { fake, sent, page: await show(t, fake) };
}
const without = (parameters) => Object.entries(parameters).filter(([key]) => !/^(.+_)?password$/.test(key));

test("an administrator gives another a new password, and the list shows it done", async (t) => {
  const { fake, sent, page } = await recorded(t, ANNS);
  const end = await fake.service.resetPassword({ password, id: BEN.account, revision: 3, newPassword: other });
  assert.deepEqual(end, { kind: "done", revision: 4 });
  assert.equal(sent[0].method, "ResetPassword");
  assert.deepEqual(without(sent[0].parameters), sentAs("reset-password"));
  assert.equal(page.value().others[0].revision, 4);
});

test("dev mode goes on with a password and off with none, at any revision", async (t) => {
  const { fake, sent, page } = await recorded(t, NEXT["list-administrator-dev-mode-off"].list);
  assert.deepEqual(await fake.service.turnOnDevMode({ revision: 7, password }), { kind: "done", revision: 8 });
  assert.equal(sent[0].method, "SetDevMode");
  assert.deepEqual(without(sent[0].parameters), sentAs("set-dev-mode-on"));
  assert.equal(page.value().own.hasDevMode, true);
  // On already: done, with the same revision. From an older one, it is not.
  assert.deepEqual(await fake.service.turnOnDevMode({ revision: 8, password }), { kind: "done", revision: 8 });
  assert.deepEqual(await fake.service.turnOnDevMode({ revision: 7, password }), { kind: "refused", reason: "changed" });
  assert.deepEqual(await fake.service.turnOffDevMode({ revision: 3 }), { kind: "done", revision: 9 });
  assert.deepEqual(sent.at(-1).parameters, { revision: 3, dev_mode: false });
  assert.equal(page.value().own.hasDevMode, false);
});

test("dev mode is an administrator's, and goes with the right", async (t) => {
  const bens = await recorded(t, BENS);
  assert.deepEqual(await bens.fake.service.turnOnDevMode({ revision: 7, password }), { kind: "refused", reason: "notAllowed" });
  const list = NEXT["list-administrator-dev-mode-on"].list;
  const { fake, page } = await recorded(t, list);
  const own = list.accounts[0];
  await fake.service.setAdministrator({ password, id: own.account, revision: 7, isAdministrator: false });
  assert.deepEqual([page.value().own.isAdministrator, page.value().own.hasDevMode], [false, undefined]);
});

test("advanced protection goes on with a key that counts from confirm, and off again", async (t) => {
  const { fake, sent, page } = await recorded(t, BENS);
  const offer = await fake.service.protect({ revision: 7, password });
  assert.equal(offer.kind, "key");
  assert.equal(page.value().own.hasAdvancedProtection, false, "nothing until the key is kept");
  showRecoveryKey(offer.recoveryKey);
  assert.deepEqual(await offer.confirm(), { kind: "done", revision: 8 });
  assert.deepEqual(without(sent[0].parameters), sentAs("protect"));
  const on = page.value().own;
  assert.deepEqual([on.hasAdvancedProtection, on.events[0].what, on.events[0].isNew, on.eventCounts[0].count], [true, "protectionOn", true, 1]);

  assert.deepEqual(await fake.service.unprotect({ revision: 8, password }), { kind: "done", revision: 9 });
  assert.deepEqual(without(sent.at(-1).parameters), [["revision", 8]]);
  const off = page.value().own;
  assert.deepEqual([off.hasAdvancedProtection, off.events.map((event) => event.what)], [false, ["protectionOff", "protectionOn"]]);
  // Off already: done, with the same revision.
  assert.deepEqual(await fake.service.unprotect({ revision: 9, password }), { kind: "done", revision: 9 });
  assert.equal(page.value().own.events.length, 2);
});

test("advanced protection is not on when the page closes before the key is kept", async (t) => {
  const { fake, page } = await recorded(t, BENS);
  const offer = await fake.service.protect({ revision: 7, password });
  offer.leave();
  showRecoveryKey(offer.recoveryKey);
  assert.deepEqual(await offer.confirm(), { kind: "refused", reason: "lapsed" });
  assert.equal(page.value().own.hasAdvancedProtection, false);
});

test("a password of one's own after an administrator's adds what happened, once", async (t) => {
  const bens = NEXT["list-own-new-password-by-an-administrator"].list;
  const { fake, page } = await recorded(t, bens);
  assert.equal(page.value().own.isPasswordKnownToAdministrator, true);
  assert.deepEqual(await fake.service.setPassword({ revision: 7, password, newPassword: other }), { kind: "done", revision: 8 });
  const { own } = page.value();
  assert.deepEqual([own.isPasswordKnownToAdministrator, own.events[0].what, own.events[0].isNew], [false, "ownPassword", true]);
  assert.deepEqual(await fake.service.setPassword({ revision: 8, password, newPassword: other }), { kind: "done", revision: 9 });
  assert.equal(page.value().own.events.filter((event) => event.what === "ownPassword").length, 1);
});

test("each refusal of the examples is a typed end of each call that can have it", async (t) => {
  const ends = {
    "refused-needs-sign-in": { reason: "needsSignIn", accountId: BEN.account },
    "refused-protected": { reason: "protected" },
    "refused-own-keys": { reason: "ownKeys" },
    "refused-another-administrator": { reason: "anotherAdministrator" },
    "refused-own-password": { reason: "ownPassword" },
  };
  assert.deepEqual(Object.keys(ends), Object.keys(NEXT).filter((name) => name.startsWith("refused-")));
  const calls = {
    ResetPassword: (service) => service.resetPassword({ password, id: BEN.account, revision: 3, newPassword: other }),
    Protect: (service) => service.protect({ revision: 7, password }),
    Unprotect: (service) => service.unprotect({ revision: 7, password }),
    SetAdministrator: (service) => service.setAdministrator({ password, id: BEN.account, revision: 3, isAdministrator: true }),
    RemoveOwn: (service) => service.removeOwn({ revision: 7, password }),
  };
  for (const [name, end] of Object.entries(ends)) {
    const { parameters } = NEXT[name].answer;
    const fake = await start(t, ANNS, (call) => call.fail("Refused", parameters));
    for (const [method, call] of Object.entries(calls)) {
      assert.deepEqual(await call(fake.service), { kind: "refused", ...end }, `${method} ${name}`);
    }
  }
  // A recovery key where it does not work is only wrong.
  const fake = await start(t, ANNS, (call) => call.fail("Refused", { reason: "wrong", seconds: 0 }));
  assert.deepEqual(await calls.ResetPassword(fake.service), { kind: "refused", reason: "wrong", seconds: 0 });
});

test("leave after confirm does nothing: the answer is waited for", async (t) => {
  for (const [name, call, list] of [
    ["add", (service) => service.add(ADD), ADMINISTRATOR],
    ["newRecoveryKey", (service) => service.newRecoveryKey({ revision: 7, password }), ADMINISTRATOR],
    ["protect", (service) => service.protect({ revision: 7, password }), BENS],
  ]) {
    const { fake } = await recorded(t, list);
    const offer = await call(fake.service);
    showRecoveryKey(offer.recoveryKey);
    const end = offer.confirm();
    offer.leave();
    assert.equal((await end).kind, "done", name);
  }
});

test("a refused field is named as the page gave it", async (t) => {
  const given = [
    ["change", { revision: 7, displayName: "A", language: "de", moreLanguages: [], formats: "de", keyboard: { layout: "ch", variant: "" } }],
    ["setAppDataChanges", { id: BEN.account, revision: 3, hasAppDataChanges: true }],
    ["setPassword", { revision: 7, password, newPassword: other }],
    ["remove", { password, id: BEN.account, revision: 3, isSignedIn: false }],
    ["setAdministrator", { password, id: BEN.account, revision: 3, isAdministrator: true }],
    ["add", ADD],
    ["resetPassword", { password, id: BEN.account, revision: 3, newPassword: other }],
  ];
  for (const [name, argument] of given) {
    // Each parameter that goes out is refused in turn.
    let parameters, field;
    const fake = await start(t, ADMINISTRATOR, (call) => {
      parameters = Object.keys(call.parameters);
      call.fail("Refused", { reason: "value", field });
    });
    await fake.service[name](argument);
    const named = [];
    for (field of parameters) named.push((await fake.service[name](argument)).field);
    assert.deepEqual(named.sort(), Object.keys(argument).sort(), name);
  }
});

test("a refused Confirm of a protection leaves no key in its end", async (t) => {
  const { recovery_key: key } = NEXT["protect-key-to-show"].answer.parameters;
  const fake = await start(t, BENS, (call) => (call.method === "Confirm" ? call.fail("Refused", { reason: "own_password" }) : call.answer({ recovery_key: key })));
  const offer = await fake.service.protect({ revision: 7, password });
  assert.deepEqual(offer.recoveryKey.wire(), { text: key });
  showRecoveryKey(offer.recoveryKey);
  const end = await offer.confirm();
  assert.deepEqual(end, { kind: "refused", reason: "ownPassword" });
  assert.ok(!JSON.stringify(end).includes(key));
});

test("Change sends the saved order and separate formats, then leaves both alone on other edits", async (t) => {
  const sent = [];
  const fake = await start(t, ADMINISTRATOR, (call, serve) => {
    sent.push(call.parameters);
    void serve();
  });
  const page = await show(t, fake);
  const { change } = fake.service;
  const moreLanguages = ["ko_KR.UTF-8", "fr_CH.UTF-8"];
  const edit = { revision: 7, language: "en_US.UTF-8", moreLanguages, formats: "de_CH.UTF-8" };
  assert.deepEqual(await change(edit), { kind: "done", revision: 8 });
  assert.deepEqual(sent[0], examples.find((line) => line.name === "change-more-languages-and-formats").request.parameters);
  assert.deepEqual(await change({ revision: 8, displayName: "Ann M" }), { kind: "done", revision: 9 });
  assert.deepEqual(sent[1], { revision: 8, display_name: "Ann M" });
  assert.equal(page.value().own.language, edit.language);
  assert.deepEqual(page.value().own.moreLanguages, moreLanguages);
  assert.equal(page.value().own.formats, edit.formats);
  assert.deepEqual(await change({ revision: 9, moreLanguages }), { kind: "done", revision: 9 });
  const reversed = moreLanguages.toReversed();
  assert.deepEqual(await change({ revision: 9, moreLanguages: reversed }), { kind: "done", revision: 10 });
  assert.deepEqual(sent.at(-1), { revision: 9, more_languages: reversed });
  assert.deepEqual(page.value().own.moreLanguages, reversed);
  assert.deepEqual(await change({ revision: 9, formats: "language" }), { kind: "refused", reason: "changed" });
  assert.equal(page.value().own.formats, edit.formats);
});

test("resetting additional languages and formats clears both fields and keeps the main language", async (t) => {
  const sent = [];
  const fake = await start(t, LISTS["list-own-languages-and-formats"], (call, serve) => {
    sent.push(call.parameters);
    void serve();
  });
  const page = await show(t, fake);
  const { change } = fake.service;
  assert.deepEqual(await change({ revision: 7, moreLanguages: [], formats: "language" }), { kind: "done", revision: 8 });
  assert.deepEqual(sent[0], examples.find((line) => line.name === "change-to-one-language-and-its-formats").request.parameters);
  const [row] = JSON.parse(readFileSync(fake.file, "utf8")).accounts;
  assert.equal("more_languages" in row, false);
  assert.equal("formats" in row, false);
  assert.deepEqual(page.value().own.moreLanguages, []);
  assert.equal(page.value().own.formats, undefined);
  assert.equal(page.value().own.language, "en_US.UTF-8");
  assert.deepEqual(await change({ revision: 8, language: "computer" }), { kind: "done", revision: 9 });
  assert.deepEqual(await change({ revision: 9, formats: "fr_CH.UTF-8" }), { kind: "done", revision: 10 });
  assert.deepEqual(sent.at(-1), { revision: 9, formats: "fr_CH.UTF-8" });
  assert.equal(page.value().own.language, undefined);
  assert.equal(page.value().own.formats, "fr_CH.UTF-8");
});

test("a refused language or format edit leaves the whole account unchanged", async (t) => {
  const fake = await start(t, LISTS["list-own-languages-and-formats"]);
  const page = await show(t, fake);
  const before = page.value().own;
  const { change } = fake.service;
  const invalid = (field) => ({ kind: "refused", reason: "value", field });
  assert.deepEqual(await change({ revision: 7, language: "computer", formats: "language" }), invalid("language"));
  assert.deepEqual(await change({ revision: 7, moreLanguages: Array(9).fill("de") }), invalid("moreLanguages"));
  assert.deepEqual(await change({ revision: 7, moreLanguages: ["fr:de"] }), invalid("moreLanguages"));
  assert.deepEqual(await change({ revision: 7, moreLanguages: [], formats: "de:fr" }), invalid("formats"));
  assert.deepEqual(page.value().own, before);
  assert.deepEqual(await change({ revision: 7, language: "computer", moreLanguages: [] }), { kind: "done", revision: 8 });
  assert.deepEqual(await change({ revision: 8, moreLanguages: ["de"] }), invalid("language"));
  assert.equal(page.value().own.formats, before.formats);
});

test("an administrator switches app data changes on at the displayed revision and off at any revision", async (t) => {
  const sent = [];
  const fake = await start(t, ADMINISTRATOR, (call, serve) => {
    sent.push(call.parameters);
    void serve();
  });
  const page = await show(t, fake);
  const set = (revision, hasAppDataChanges) => fake.service.setAppDataChanges({ id: BEN.account, revision, hasAppDataChanges });
  assert.deepEqual(await set(3, true), { kind: "done", revision: 4 });
  assert.deepEqual(sent[0], examples.find((line) => line.name === "set-app-data-changes").request.parameters);
  assert.equal(page.value().others[0].hasAppDataChanges, true);
  assert.equal(page.value().own.hasAppDataChanges, false);
  assert.deepEqual(await set(3, true), { kind: "done", revision: 4 });
  assert.deepEqual(await set(3, false), { kind: "done", revision: 5 });
  assert.deepEqual(await set(3, true), { kind: "refused", reason: "changed" });
  assert.equal(page.value().others[0].hasAppDataChanges, false);
  assert.equal(page.value().others[0].revision, 5);
  assert.deepEqual(fake.calls, Array(4).fill("SetAppDataChanges"));
});

test("without the desktop prompt, a non-administrator can only switch their own app data changes off", async (t) => {
  const sent = [];
  const fake = await start(t, LISTS["list-own-app-data-changes"], (call, serve) => {
    sent.push(call.parameters);
    void serve();
  });
  const page = await show(t, fake);
  const { id, revision } = page.value().own;
  const off = { id, revision, hasAppDataChanges: false };
  assert.deepEqual(await fake.service.setAppDataChanges(off), { kind: "done", revision: 8 });
  assert.deepEqual(sent[0], examples.find((line) => line.name === "set-app-data-changes-own-off").request.parameters);
  assert.equal(page.value().own.hasAppDataChanges, false);
  assert.equal(page.value().own.maySwitchAppDataChanges, false);
  const refused = { kind: "refused", reason: "notAllowed" };
  assert.deepEqual(await fake.service.setAppDataChanges({ ...off, id: BEN.account }), refused);
  assert.deepEqual(await fake.service.setAppDataChanges({ id, revision: 8, hasAppDataChanges: true }), refused);
});

test("a late success describes the app data request while the list already shows the later off", async (t) => {
  const own = ADMINISTRATOR.accounts[0];
  const fake = await start(t, ADMINISTRATOR, async (call) => {
    await fake.setList({ ...ADMINISTRATOR, accounts: [{ ...own, revision: 9, app_data_changes: false }] });
    call.answer({ revision: 8 });
  });
  const page = await show(t, fake);
  const end = await fake.service.setAppDataChanges({ id: own.account, revision: 7, hasAppDataChanges: true });
  assert.deepEqual(end, { kind: "done", revision: 8 });
  assert.equal(page.value().own.revision, 9);
  assert.equal(page.value().own.hasAppDataChanges, false);
});

test("app data changes distinguish a stopped press, a declined prompt and a lost answer", async (t) => {
  const fake = await start(t, LISTS["list-own-stage-5"], (call) => call.fail("Refused", { reason: "declined" }));
  const page = await show(t, fake);
  const { id, revision } = page.value().own;
  const on = { id, revision, hasAppDataChanges: true };
  assert.deepEqual(await fake.service.setAppDataChanges(on, { signal: AbortSignal.abort() }), { kind: "refused", reason: "notSent" });
  assert.deepEqual(fake.calls, []);
  assert.deepEqual(await fake.service.setAppDataChanges(on), { kind: "refused", reason: "declined" });
  assert.equal(page.value().own.hasAppDataChanges, false);
  assert.deepEqual(fake.calls, ["SetAppDataChanges"]);

  const lost = await start(t, ADMINISTRATOR, (_, serve) => void serve({ isLost: true }));
  const otherPage = await show(t, lost);
  assert.deepEqual(await lost.service.setAppDataChanges(on), { kind: "notKnown" });
  assert.equal(otherPage.value().own.hasAppDataChanges, true);
  assert.equal(otherPage.value().own.revision, 8);
  assert.deepEqual(lost.calls, ["SetAppDataChanges"]);
});

test("when a call ends, the list shows what it did", async (t) => {
  const fake = await start(t);
  const page = await show(t, fake);
  assert.deepEqual(await fake.service.change({ revision: 7, displayName: "Ann M", keyboard: { layout: "ch", variant: "" } }), { kind: "done", revision: 8 });
  assert.equal(page.value().own.displayName, "Ann M");
  assert.deepEqual(page.value().own.keyboard, { layout: "ch", variant: "" });
  assert.equal(page.value().own.language, "fr_CH.UTF-8");
  await fake.service.change({ revision: 8, language: "computer", keyboard: "computer" });
  assert.equal(page.value().own.language, undefined);
  assert.equal(page.value().own.keyboard, undefined);
  assert.deepEqual(await fake.service.setAdministrator({ password, id: BEN.account, revision: 3, isAdministrator: true }), { kind: "done", revision: 4 });
  assert.equal(page.value().others[0].isAdministrator, true);
  const offer = await fake.service.add({ password, signInName: "cat", displayName: "Cat", firstPassword: other, isAdministrator: false });
  assert.equal(page.value().others.some((one) => one.signInName === "cat"), false, "no account before the key is kept");
  showRecoveryKey(offer.recoveryKey);
  const added = await offer.confirm();
  assert.equal(page.value().others.at(-1).id, added.id);
  assert.deepEqual(await fake.service.remove({ password, id: BEN.account, revision: 4, isSignedIn: false }), { kind: "done" });
  assert.equal(page.value().others.some((one) => one.id === BEN.account), false);
});

test("a change with nothing named is a mistake, and is not sent", async (t) => {
  const fake = await start(t);
  await assert.rejects(fake.service.change({ revision: 7 }), /nothing is named/);
  assert.deepEqual(fake.calls, []);
});

test("every end waits for a reading that began after it, changed or not", async (t) => {
  const ends = {
    "a lost reply": [(call) => call.close(), { kind: "notKnown" }],
    "changed": [(call) => call.fail("Refused", { reason: "changed" }), { kind: "refused", reason: "changed" }],
    "taken": [(call) => call.fail("Refused", { reason: "taken", field: "name" }), { kind: "refused", reason: "taken", field: "signInName" }],
    "busy": [(call) => call.fail("Refused", { reason: "busy" }), { kind: "refused", reason: "busy" }],
    "a later stage": [(call) => call.fail("NotYet"), { kind: "refused", reason: "notYet" }],
    "not known": [(call) => call.fail("NotKnown"), { kind: "notKnown" }],
    "done": [(call) => call.answer({ revision: 8 }), { kind: "done", revision: 8 }],
  };
  for (const [name, [answer, expected]] of Object.entries(ends)) {
    await t.test(name, async (t) => {
      let held;
      // The reading is held from the moment the call has come, so that none that ends the wait began before.
      const fake = await start(t, ADMINISTRATOR, (call) => {
        held.arm();
        answer(call);
      });
      held = holdReads(t, fake.file);
      const page = await show(t, fake);
      await settle();
      const call = track(fake.service.change({ revision: 7, displayName: "Ann M" }));
      await until(() => held.held() === 1, "a reading");
      await settle();
      assert.equal(call.isOver, false);
      held.release();
      await call.done;
      assert.deepEqual(call.end, expected);
      assert.equal(page.value().own.revision, 7);
      assert.deepEqual(fake.calls, ["Change"]);
    });
  }
});

test("a change that was done and whose reply is lost is in the list when the call ends", async (t) => {
  const fake = await start(t, ADMINISTRATOR, (_, serve) => void serve({ isLost: true }));
  const page = await show(t, fake);
  assert.deepEqual(await fake.service.change({ revision: 7, displayName: "Ann M" }), { kind: "notKnown" });
  assert.equal(page.value().own.displayName, "Ann M");
  // The person presses again at what the page showed before.
  assert.deepEqual(await fake.service.change({ revision: 7, displayName: "Ann N" }), { kind: "refused", reason: "changed" });
  assert.equal(page.value().own.displayName, "Ann M");
});

test("a reading that fails is told by the list, and the call keeps its own end", async (t) => {
  let fake;
  fake = await start(t, ADMINISTRATOR, async (call) => {
    await fake.setList("{");
    call.answer({ revision: 8 });
  });
  const page = await show(t, fake);
  assert.deepEqual(await fake.service.change({ revision: 7, displayName: "Ann M" }), { kind: "done", revision: 8 });
  assert.equal(page.kind(), "unknown");
});

test("with nothing that watches the list, a call ends as it is answered, and reads nothing", async (t) => {
  const fake = await start(t);
  const reads = t.mock.method(fsp, "open");
  assert.equal((await fake.service.change({ revision: 7, displayName: "Ann M" })).kind, "done");
  assert.equal(reads.mock.callCount(), 0);
});

test("removing one's own account ends as it begins, without a reading; refused, it waits for one", async (t) => {
  let held, reason;
  const fake = await start(t, ADMINISTRATOR, (call) => {
    held.arm();
    if (reason) call.fail("Refused", { reason });
    else call.answer({});
  });
  held = holdReads(t, fake.file);
  await show(t, fake);
  await settle();
  const done = track(fake.service.removeOwn({ revision: 7, password }));
  await until(() => done.isOver, "the end");
  assert.deepEqual(done.end, { kind: "done" });
  assert.equal(held.held(), 0);
  reason = "wrong";
  const refused = track(fake.service.removeOwn({ revision: 7, password }));
  await until(() => held.held() === 1, "a reading");
  await settle();
  assert.equal(refused.isOver, false);
  held.release();
  await refused.done;
});

test("a list that is not read for two seconds does not hold the call, and is told later", async (t) => {
  let held;
  const fake = await start(t, ADMINISTRATOR, (_, serve) => {
    held.arm();
    void serve();
  });
  held = holdReads(t, fake.file);
  const page = await show(t, fake);
  await settle();
  const call = track(fake.service.change({ revision: 7, displayName: "Ann M" }));
  await until(() => call.isOver, "the end");
  assert.deepEqual(call.end, { kind: "done", revision: 8 });
  assert.equal(page.value().own.revision, 7);
  held.release();
  await until(() => page.value().own.revision === 8, "the list");
});

test("an end that never comes is waited for, with no limit of ours", async (t) => {
  const fake = await start(t, ADMINISTRATOR, () => {});
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const call = track(fake.service.change({ revision: 7, displayName: "Ann M" }));
  for (let n = 0; n < 1000 && fake.calls.length === 0; n++) await new Promise(setImmediate);
  t.mock.timers.tick(24 * 60 * 60 * 1000);
  for (let n = 0; n < 100; n++) await new Promise(setImmediate);
  assert.equal(call.isOver, false);
  t.mock.timers.reset();
  await fake.stop();
  await call.done;
  assert.deepEqual(call.end, { kind: "notKnown" });
});

const ADD = { password, signInName: "cat", displayName: "Cat", firstPassword: other, isAdministrator: false };
const lapses = (offer) => Promise.race([offer.lapsed.then(() => true), new Promise((r) => setTimeout(() => r(false), 200))]);

test("a recovery key is given once, and counts from confirm on the same connection", async (t) => {
  const fake = await start(t);
  const page = await show(t, fake);
  const offer = await fake.service.add(ADD);
  assert.equal(offer.kind, "key");
  assert.match(offer.recoveryKey.wire().text, /^([b-z]{8}-){7}[b-z]{8}$/);
  showRecoveryKey(offer.recoveryKey);
  const [first, second] = [offer.confirm(), offer.confirm()];
  const added = await first;
  assert.deepEqual([added.kind, await second === added], ["done", true]);
  assert.deepEqual(fake.calls, ["Add", "Confirm"], "sent once");
  assert.equal(page.value().others.at(-1).signInName, "cat");
  assert.equal(await lapses(offer), false, "a confirmed offer does not lapse");

  const mine = await fake.service.newRecoveryKey({ revision: 7, password });
  assert.equal(page.value().own.revision, 7);
  showRecoveryKey(mine.recoveryKey);
  assert.deepEqual(await mine.confirm(), { kind: "done", revision: 8 });
  assert.equal(page.value().own.revision, 8);
});

test("confirm is refused until the key has been drawn, and nothing is sent", async (t) => {
  const fake = await start(t);
  const offer = await fake.service.newRecoveryKey({ revision: 7, password });
  assert.equal(offer.recoveryKey.isShown, false);
  assert.deepEqual(await offer.confirm(), { kind: "refused", reason: "notShown" });
  assert.deepEqual(fake.calls, ["NewRecoveryKey"]);
  showRecoveryKey(offer.recoveryKey);
  assert.equal(offer.recoveryKey.isShown, true);
  assert.deepEqual(await offer.confirm(), { kind: "done", revision: 8 });
});

test("a key is wiped once its offer is over, however it ends, and prints as nothing", async (t) => {
  for (const how of ["confirm", "refused confirm", "leave", "signal", "signal before", "the service ends it"]) {
    let theirs;
    const fake = await start(t, ADMINISTRATOR, (call, serve) => {
      theirs ??= call;
      if (how === "refused confirm" && call.method === "Confirm") return call.fail("Refused", { reason: "changed" });
      void serve();
    });
    const stop = new AbortController();
    if (how === "signal before") {
      stop.abort();
      assert.equal((await fake.service.add(ADD, { signal: stop.signal })).kind, "refused", how);
      continue;
    }
    const offer = await fake.service.add(ADD, { signal: stop.signal });
    const key = offer.recoveryKey;
    let told = 0;
    key.subscribe(() => told++);
    showRecoveryKey(key);
    const text = key.wire().text;
    assert.ok(![inspect(offer, { showHidden: true, depth: 9 }), JSON.stringify(offer)].some((said) => said.includes(text)), how);
    assert.equal(key.isForgotten, false, how);
    if (how === "confirm" || how === "refused confirm") await offer.confirm();
    if (how === "leave") offer.leave();
    if (how === "signal") stop.abort();
    if (how === "the service ends it") theirs.close();
    await until(() => key.isForgotten, `wiped, ${how}`);
    assert.deepEqual([key.wire(), key.isShown, told], [{}, false, 1], how);
  }
});

test("a key that is given up, by leave or by the signal, changes nothing", async (t) => {
  for (const how of ["leave", "signal", "signal before"]) {
    let ends = 0;
    const fake = await start(t, ADMINISTRATOR, (call, serve) => {
      void call.left.then(() => ends++);
      void serve();
    });
    const stop = new AbortController();
    const offer = await fake.service.add(ADD, { signal: stop.signal });
    if (how === "leave") offer.leave();
    else stop.abort();
    await until(() => ends === 1, `the connection closed, ${how}`);
    showRecoveryKey(offer.recoveryKey);
    assert.deepEqual(await offer.confirm(), { kind: "refused", reason: "lapsed" }, how);
    assert.deepEqual(fake.calls, ["Add"], how);
    assert.equal(await lapses(offer), false, how);
  }
});

test("an offer that the service ends is told as lapsed, and nothing is sent after", async (t) => {
  let theirs;
  const fake = await start(t, ADMINISTRATOR, (call, serve) => {
    theirs = call;
    void serve();
  });
  const offer = await fake.service.add(ADD);
  theirs.close();
  assert.equal(await lapses(offer), true);
  showRecoveryKey(offer.recoveryKey);
  assert.deepEqual(await offer.confirm(), { kind: "refused", reason: "lapsed" });
  assert.deepEqual(fake.calls, ["Add"]);
});

test("the end of confirm is the service's own word, and a lost reply is not known", async (t) => {
  for (const [name, answer, expected] of [
    ["changed", (call) => call.fail("Refused", { reason: "changed" }), { kind: "refused", reason: "changed" }],
    ["not allowed", (call) => call.fail("Refused", { reason: "not_allowed" }), { kind: "refused", reason: "notAllowed" }],
    ["busy", (call) => call.fail("Refused", { reason: "busy" }), { kind: "refused", reason: "busy" }],
    ["not known", (call) => call.fail("NotKnown"), { kind: "notKnown" }],
    ["a lost reply", (call) => call.close(), { kind: "notKnown" }],
  ]) {
    const fake = await start(t, ADMINISTRATOR, (call, serve) => (call.method === "Confirm" ? answer(call) : void serve()));
    const offer = await fake.service.add(ADD);
    showRecoveryKey(offer.recoveryKey);
    assert.deepEqual(await offer.confirm(), expected, name);
    assert.deepEqual(fake.calls, ["Add", "Confirm"], name);
  }
});

test("a key that is not given ends as any call does", async (t) => {
  const fake = await start(t, ADMINISTRATOR, (call) => call.fail("Refused", { reason: "busy" }));
  assert.deepEqual(await fake.service.add(ADD), { kind: "refused", reason: "busy" });
  const lost = await start(t, ADMINISTRATOR, (call) => call.answer({ account: "a" }));
  assert.deepEqual(await lost.service.newRecoveryKey({ revision: 7, password }), { kind: "notKnown" }, "no key in the answer");
});
