// The privacy answers and the personal setup still to do (T2959), in the accounts' list, its calls, the
// first account and their stand-ins. Every person, city and place here is made up. Run with Node's type
// stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { once } from "node:events";
import { mkdtemp, rm } from "node:fs/promises";
import { createServer } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import * as React from "react";
import { act, create as render } from "react-test-renderer";
import { readAccountList } from "../src/accountsList.ts";
import { current, watch } from "../src/family.ts";
import { connectTo, firstAccountOver } from "../src/firstAccountOperation.ts";
import { fakeFirstAccount } from "../src/firstAccountTesting.ts";
import { startFakeAccounts } from "../src/testing.ts";
import { SAID } from "./firstAccountLines.mjs";
import { readInterface } from "./interfaceFile.mjs";

globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const jsonl = (url) => readFileSync(url, "utf8").trim().split("\n").map((line) => JSON.parse(line));
const NEXT = Object.fromEntries(jsonl(new URL("accounts-next-examples.jsonl", import.meta.url)).map((line) => [line.name, line]));
const LIST = NEXT["list-own-privacy-ahead"].list;
const [ANN] = LIST.accounts;
const PLACE = ANN.privacy.place;
const NONE = { city: 0, name: "", latitude: 0, longitude: 0 };
const listOf = (row) => ({ version: 1, complete: true, accounts: [row] });
const read = (row) => readAccountList(JSON.stringify(listOf(row))).own;
const { privacy: _, personal_setup: __, events: ___, event_counts: ____, ...OLDER } = ANN;
const ANSWERED = { isLocationOn: undefined, isUsageDataOn: undefined, areErrorReportsOn: undefined, place: undefined };

async function until(isSo, what) {
  const end = performance.now() + 5000;
  while (!isSo()) {
    assert.ok(performance.now() < end, `waited for ${what}`);
    await new Promise((resolve) => setTimeout(resolve, 5));
  }
}

/** A stand-in, the list as a page shows it, and the calls' parameters. */
async function start(t, row = OLDER, onCall, options) {
  const sent = [];
  const fake = await startFakeAccounts(listOf(row), (call, serve) => {
    sent.push(call.parameters);
    if (onCall) onCall(call, serve);
    else void serve();
  }, options);
  t.after(fake.stop);
  const { list } = fake.accounts;
  t.after(watch(list, () => {}));
  await until(() => current(list).kind === "value", "the list");
  return { fake, sent, own: () => current(list).value.own, change: fake.service.change };
}

test("each answer is on, off or never answered", () => {
  assert.deepEqual(read(ANN).privacy, { isLocationOn: false, isUsageDataOn: true, areErrorReportsOn: undefined, place: PLACE });
  assert.deepEqual(read(OLDER).privacy, ANSWERED);
  assert.deepEqual(read({ ...OLDER, privacy: {} }).privacy, ANSWERED);
  assert.deepEqual(read({ ...OLDER, privacy: { errors: false, later: 1 } }).privacy, { ...ANSWERED, areErrorReportsOn: false });
});

test("the personal setup is due, or there is nothing to finish", () => {
  assert.equal(read(ANN).isPersonalSetupDue, true);
  assert.equal(read(OLDER).isPersonalSetupDue, false);
  assert.equal(read({ ...OLDER, personal_setup: "later-word" }).isPersonalSetupDue, false);
});

test("a row that cannot be read is no row without the field", () => {
  for (const bad of [
    { personal_setup: true }, { privacy: null }, { privacy: { location: null } }, { privacy: { usage: "yes" } },
    { privacy: { place: {} } }, { privacy: { place: { ...PLACE, latitude: "1" } } }, { privacy: { place: { ...PLACE, city: -1 } } },
  ]) assert.throws(() => read({ ...OLDER, ...bad }), JSON.stringify(bad));
});

test("a change of privacy has its own word, and is never one to show unasked", () => {
  const { events, eventCounts } = read(ANN);
  assert.deepEqual(events.map(({ what, isNew }) => [what, isNew]), [["privacyChanged", false]]);
  assert.deepEqual(eventCounts.map(({ what }) => what), ["privacyChanged"]);
  // A word that is not known keeps what the service says of it.
  const other = read({ ...OLDER, events: [{ what: "a_later_word", time: 1, new: true }] });
  assert.deepEqual(other.events.map(({ what, isNew }) => [what, isNew]), [["unknown", true]]);
});

test("each change sends the service's form, with no null and no field more", async (t) => {
  const page = await start(t, ANN, (call) => call.answer({ revision: 8 }));
  const city = { ...PLACE, country: "XX" };
  for (const [name, edit] of [
    ["privacy-change", { privacy: { isLocationOn: false, isUsageDataOn: true, areErrorReportsOn: false, place: city } }],
    ["privacy-change-location-on", { privacy: { isLocationOn: true, isUsageDataOn: undefined } }],
    ["privacy-change-take-the-place-away", { privacy: { place: "none" } }],
    ["privacy-personal-setup-done", { isPersonalSetupDue: false }],
  ]) {
    assert.equal((await page.change({ revision: 7, ...edit })).kind, "done", name);
    assert.deepEqual(page.sent.at(-1), NEXT[name].request.parameters, name);
  }
});

test("a change that cannot be is not sent", async (t) => {
  const page = await start(t);
  for (const privacy of [{}, { isUsageDataOn: undefined }, { isLocationOn: true, place: PLACE }, { isLocationOn: true, place: "none" }, { isUsageDataOn: null }]) {
    await assert.rejects(page.change({ revision: 7, privacy }), JSON.stringify(privacy));
  }
  await assert.rejects(page.change({ revision: 7, isPersonalSetupDue: true }));
  // A city of a form the service takes no city in.
  for (const bad of [
    { city: 0 }, { city: 1.5 }, { name: "" }, { name: "a:b" }, { name: 'a"b' }, { name: "a\\b" }, { name: "a\nb" }, { name: "\ud800" },
    { name: "é".repeat(129) }, { latitude: 91 }, { latitude: NaN }, { longitude: -181 }, { longitude: undefined },
  ]) {
    const end = await page.change({ revision: 7, privacy: { place: { ...PLACE, ...bad } } });
    assert.deepEqual(end, { kind: "refused", reason: "value", field: "privacy" }, JSON.stringify(bad));
  }
  assert.deepEqual(page.sent, []);
  assert.equal((await page.change({ revision: 7, privacy: { place: { ...PLACE, name: "é".repeat(128), latitude: -90, longitude: 180 } } })).kind, "done");
});

test("a city while location is on has a name of its own", async (t) => {
  const page = await start(t, OLDER, (call) => call.fail("Refused", NEXT["privacy-refused"].answer.parameters));
  assert.deepEqual(await page.change({ revision: 7, privacy: { place: PLACE } }), { kind: "refused", reason: "locationOn", field: "privacy" });
  // With no city, or with location turned off by the same call, it is some other value.
  for (const privacy of [{ isUsageDataOn: true }, { place: "none" }, { isLocationOn: false, place: PLACE }]) {
    assert.deepEqual(await page.change({ revision: 7, privacy }), { kind: "refused", reason: "value", field: "privacy" });
  }
  const other = await start(t, OLDER, (call) => call.fail("Refused", { reason: "value", field: "personal_setup" }));
  assert.deepEqual(await other.change({ revision: 7, isPersonalSetupDue: false }), { kind: "refused", reason: "value", field: "isPersonalSetupDue" });
});

test("an older system: the list reads, and a write it cannot take is no refusal of the value", async (t) => {
  const page = await start(t, OLDER, undefined, { isWithoutPrivacy: true });
  assert.deepEqual([page.own().privacy, page.own().isPersonalSetupDue], [ANSWERED, false]);
  for (const edit of [{ privacy: { isUsageDataOn: true } }, { isPersonalSetupDue: false }, { displayName: "A", privacy: { place: "none" } }]) {
    assert.deepEqual(await page.change({ revision: 7, ...edit }), { kind: "refused", reason: "notYet" }, JSON.stringify(edit));
  }
  assert.equal(page.own().revision, 7);
  assert.equal((await page.change({ revision: 7, displayName: "A" })).kind, "done");
  // Without these fields in the call, a BadRequest is what it was.
  const bad = await start(t, OLDER, (call) => call.fail("BadRequest"));
  assert.deepEqual(await bad.change({ revision: 7, displayName: "A" }), { kind: "refused", reason: "other" });
});

test("a lost reply is not known, and the list has been read again", async (t) => {
  const page = await start(t, OLDER, (_, serve) => void serve({ isLost: true }));
  assert.deepEqual(await page.change({ revision: 7, privacy: { areErrorReportsOn: true } }), { kind: "notKnown" });
  assert.deepEqual([page.own().revision, page.own().privacy.areErrorReportsOn], [8, true]);
});

test("the stand-in keeps the answers as the service does", async (t) => {
  const page = await start(t, { ...OLDER, personal_setup: "due" });
  const change = async (privacy) => {
    const end = await page.change({ revision: page.own().revision, privacy });
    return end.kind === "done" ? [end.revision, page.own().privacy] : end.reason;
  };
  const told = () => page.own().eventCounts.find((one) => one.what === "privacyChanged")?.count ?? 0;
  const off = { ...ANSWERED, isUsageDataOn: false };
  assert.deepEqual(await change({ isUsageDataOn: false }), [8, off]);
  assert.deepEqual(await change({ isUsageDataOn: false }), [8, off]);
  assert.equal(told(), 1);
  assert.deepEqual(await change({ isLocationOn: false, place: PLACE }), [9, { ...off, isLocationOn: false, place: PLACE }]);
  assert.deepEqual(await change({ place: "none" }), [10, { ...off, isLocationOn: false }]);
  assert.deepEqual(await change({ place: PLACE }), [11, { ...off, isLocationOn: false, place: PLACE }]);
  assert.deepEqual(await change({ isLocationOn: true }), [12, { ...off, isLocationOn: true }]);
  assert.equal(await change({ place: PLACE }), "locationOn");
  assert.equal(told(), 5);
  assert.deepEqual(await page.change({ revision: 7, isPersonalSetupDue: false }), { kind: "refused", reason: "changed" });
  assert.equal(page.own().isPersonalSetupDue, true);
  assert.deepEqual(await page.change({ revision: 12, isPersonalSetupDue: false }), { kind: "done", revision: 13 });
  assert.deepEqual([page.own().isPersonalSetupDue, told()], [false, 5]);
  assert.deepEqual(await page.change({ revision: 13, isPersonalSetupDue: false }), { kind: "done", revision: 13 });
});

// ---- The first account ----

const ANSWERS = { user: "ann", name: "Ann B.", language: "fr_CH.UTF-8", layout: "ch", variant: "fr" };

/** The `create` requests that the real operation sends with `privacy`, and the state it is in after. */
async function createdWith(t, privacy) {
  const folder = await mkdtemp(join(tmpdir(), "kit-"));
  const path = join(folder, "first-account");
  const sent = [];
  const server = createServer((socket) => {
    socket.on("error", () => {});
    socket.write(`${SAID.ready}\n`);
    socket.once("data", (data) => {
      const request = JSON.parse(data.subarray(0, data.indexOf("\n")).toString());
      if (request.op === "create") sent.push(request);
      socket.write(`${request.op === "state" ? SAID.state.new : SAID.create.key}\n`);
    });
  });
  server.listen(path);
  await once(server, "listening");
  const operation = firstAccountOver(connectTo(path), { note: () => {} });
  operation.subscribe(() => {});
  await until(() => operation.current().kind === "ready", "ready");
  operation.current().create({ ...ANSWERS, privacy }, "correct-horse");
  await until(() => !["ready", "making"].includes(operation.current().kind) || operation.current().before !== undefined, "an answer");
  const state = operation.current();
  state.leave?.();
  server.close();
  await rm(folder, { recursive: true, force: true });
  return { sent, state };
}

test("the first account is asked for with its answers, never null, and none where none was given", async (t) => {
  const all = { isLocationOn: false, isUsageDataOn: true, areErrorReportsOn: false, place: { ...PLACE, country: "XX" } };
  const wire = async (privacy) => {
    const { sent, state } = await createdWith(t, privacy);
    assert.equal(state.kind, "key");
    return "privacy" in sent[0] ? sent[0].privacy : "none";
  };
  assert.deepEqual(await wire(all), { location: false, usage: true, errors: false, place: PLACE });
  assert.deepEqual(await wire({ isLocationOn: true, isUsageDataOn: undefined }), { location: true });
  assert.deepEqual(await wire({ areErrorReportsOn: false }), { errors: false });
  assert.equal(await wire(undefined), "none");
  assert.equal(await wire({}), "none");
});

test("a first account with answers that cannot be is not asked for", async (t) => {
  for (const privacy of [{ isLocationOn: true, place: PLACE }, { isUsageDataOn: null }, { place: "none" }, { place: { ...PLACE, city: 0 } }]) {
    const { sent, state } = await createdWith(t, privacy);
    assert.deepEqual([sent, state.kind, state.before], [[], "ready", { kind: "refused", reason: "request" }], JSON.stringify(privacy));
  }
});

/** The state of a stand-in's first account after `create` with `privacy`. */
async function fakeAfter(t, script, privacy) {
  const setup = fakeFirstAccount(script);
  let state, shown;
  const Shown = () => {
    state = setup.useFirstAccount();
    return null;
  };
  act(() => { shown = render(React.createElement(Shown)); });
  t.after(() => act(() => shown.unmount()));
  const wait = async (isSo) => {
    for (let turn = 0; !isSo(); turn++) {
      assert.ok(turn < 1000, "waited for the stand-in");
      await act(() => new Promise((resolve) => setTimeout(resolve, 5)));
    }
  };
  await wait(() => state.kind === "ready");
  act(() => state.create({ ...ANSWERS, privacy }, "correct-horse"));
  await wait(() => state.kind === "key" || state.before !== undefined);
  return { kind: state.kind, before: state.before };
}

test("the first account's stand-in takes the answers, and an older one refuses them", async (t) => {
  const privacy = { isLocationOn: false, isUsageDataOn: false, place: PLACE };
  assert.equal((await fakeAfter(t, {}, privacy)).kind, "key");
  assert.deepEqual((await fakeAfter(t, { isWithoutPrivacy: true }, privacy)).before, { kind: "refused", reason: "request" });
  assert.equal((await fakeAfter(t, { isWithoutPrivacy: true }, undefined)).kind, "key");
});

const INTERFACE = new URL("../../../../os/accounts/com.rougeos.Accounts.varlink", import.meta.url);
const OWN = new URL("../../../../os/accounts/examples.jsonl", import.meta.url);

test("the base's interface and examples, once they have these fields", { skip: !existsSync(INTERFACE) }, (t) => {
  const { types, methods } = readInterface(readFileSync(INTERFACE, "utf8"));
  if (!types.Account.fields.privacy) return t.skip("the base on this branch has no privacy answers yet");
  assert.deepEqual(Object.keys(types.Privacy.fields), ["location", "usage", "errors", "place"]);
  assert.deepEqual(Object.keys(types.Place.fields), ["city", "name", "latitude", "longitude"]);
  assert.ok(types.Account.fields.personal_setup && methods.Change.parameters.fields.privacy && methods.Change.parameters.fields.personal_setup);
  for (const line of jsonl(OWN).filter((one) => one.list)) readAccountList(JSON.stringify(line.list));
});
