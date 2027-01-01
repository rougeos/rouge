import assert from "node:assert/strict";
import { test } from "node:test";
import { setTimeout as sleep } from "node:timers/promises";
import { act, createElement as h } from "react";
import { fakeFirstAccount } from "@rouge-kit/system/first-account/testing";
import {
  ComputerSetup, computerDraft, currentLanguage, fake, Fakes, focused, ids, nodes, render, send, setLanguage, ShellSurface, under,
  useComputerSetup, useSystemValue,
} from "./setupHost.mjs";

const node = name => nodes.get(ids.get("setup-" + name));
const click = (name, early) => send({ t: "press", id: ids.get("setup-" + name), early });
const press = (name, early) => act(async () => click(name, early));
let seq = 0;
const type = (name, v) => act(async () => send({ t: "input", id: ids.get("setup-" + name), v, seq: ++seq }));
const kept = value => ({ inForce: value, kept: { kind: "answered", value } });
const keyboard = { layout: "ch", variant: "fr" };

async function until(check, label) {
  const end = performance.now() + 5000;
  while (!check()) {
    assert.ok(performance.now() < end, label);
    await act(async () => sleep(5));
  }
}

function source(name, value) {
  const setting = {
    family: "account-test-" + name, name,
    observe(publish) {
      setting.report = publish;
      publish(value);
      return () => {};
    },
  };
  return setting;
}

async function start(t, script) {
  const service = fakeFirstAccount(script);
  const settings = {
    language: source("language", kept("en_US.UTF-8")),
    keyboard: source("keyboard", kept(keyboard)),
    timeZone: source("timeZone", kept("Europe/Zurich")),
    name: source("name", { inForce: "", defaultName: "sample-pc", kept: { kind: "unanswered" } }),
  };
  const writes = [];
  settings.name.request = async name => {
    writes.push(name);
    settings.name.report(kept(name));
    return { kind: "done" };
  };
  const page = { settings, writes, sent: service.sent, answers: [] };
  const fakes = [fake(useComputerSetup, function useReading() {
    const account = service.useFirstAccount();
    page.kind = account.kind;
    const language = useSystemValue(settings.language).value;
    const layout = useSystemValue(settings.keyboard).value;
    const timeZone = useSystemValue(settings.timeZone).value;
    return {
      account: account.kind === "ready" ? { ...account, create(answers, password) {
        page.answers.push(answers);
        account.create(answers, password);
      } } : account,
      reading: { language, keyboard: layout, timeZone }, layouts: [keyboard],
    };
  })];
  const draft = computerDraft();
  t.after(async () => {
    await act(async () => { render(null); setLanguage("en"); });
    nodes.clear();
    ids.clear();
  });
  await act(async () => render(h(Fakes, { fakes },
    h(ShellSurface, { name: "setup", level: "aboveAll", keyboard: "whileShown" },
      h(ComputerSetup, { draft, settings, suggestions: {}, isFrozen: true })))));
  return page;
}

async function open(t, script = {}) {
  const page = await start(t, script);
  await until(() => node("page-privacy"), "privacy");
  await press("usage");
  await press("next");
  assert.ok(node("page-account"));
  await type("full-name", "Setup Example");
  await type("account-name", "example");
  return page;
}

async function fill() {
  await type("password", "sample");
  await type("repeat", "other");
  assert.ok(node("next").disabled);
  await type("repeat", "sample");
  assert.ok(!node("next").disabled);
}

async function key() {
  await press("next");
  await until(() => node("page-recovery"), "key");
  assert.ok(node("next").disabled);
  await press("kept");
  assert.ok(!node("next").disabled);
}

test("each panel takes the keyboard once as it comes, and not again as it is drawn again", async t => {
  await start(t, {});
  await until(() => node("page-privacy"), "privacy");
  // The host says where the app put the keyboard; walk.py (test/focus) says what has it under a compositor.
  const takes = control => under(ids.get("setup-" + control), focused.at(-1));
  assert.ok(takes("location"));
  const before = focused.length;
  await press("usage");
  assert.equal(focused.length, before);
  await press("next");
  assert.equal(focused.length, before + 1);
  assert.ok(takes("full-name"));
  await type("full-name", "Setup Example");
  assert.equal(focused.length, before + 1);
  await press("back");
  assert.ok(takes("location"));
  await press("next");
  assert.ok(takes("full-name"));
});

test("password confirmation stays quiet while typing, but reports a mismatch on completion or Return", async t => {
  const page = await open(t);
  const warning = () => [...nodes.values()].some(n => n.text === "The passwords don’t match.");
  await type("password", "sample");
  for (const value of ["s", "sa", "sal"]) {
    await type("repeat", value);
    assert.equal(warning(), false);
    assert.ok(node("next").disabled);
  }
  await act(async () => send({ t: "submit", id: ids.get("setup-repeat"), v: "sal", seq }));
  assert.equal(warning(), true);
  await type("repeat", "samp");
  assert.equal(warning(), false);
  await type("repeat", "samplx");
  assert.equal(warning(), true);
  assert.ok(node("next").disabled);
  await type("repeat", "sample");
  assert.equal(warning(), false);
  assert.ok(!node("next").disabled);
  assert.deepEqual(page.writes, []);
});

test("leaving a short confirmation shows the mismatch, but leaving an empty or matching one stays quiet", async t => {
  const page = await open(t);
  const leave = () => act(async () => send({ t: "focus", id: ids.get("setup-repeat"), on: false }));
  const alerts = () => [...nodes.values()].filter(n => n.role === "alert").map(n => n.text);
  await type("password", "sample");
  await leave();
  assert.deepEqual(alerts(), []);
  await type("repeat", "sam");
  assert.deepEqual(alerts(), []);
  await leave();
  assert.deepEqual(alerts(), ["The passwords don’t match."]);
  assert.ok(node("next").disabled);
  await type("repeat", "samp");
  assert.deepEqual(alerts(), []);
  await type("repeat", "sample");
  await leave();
  assert.deepEqual(alerts(), []);
  assert.ok(!node("next").disabled);
  assert.deepEqual(page.writes, []);
  assert.deepEqual(page.answers, []);
});

test("only a fresh press confirms the offered name, privacy, language and keyboard, then the saved key", async t => {
  const page = await open(t, { signin: ["starting"], slowMs: 10 });
  await fill();
  for (const early of ["shown", "focus", "repeat"]) await press("next", early);
  assert.deepEqual(page.writes, []);
  await act(async () => { click("next"); click("next"); });
  await until(() => node("page-recovery"), "recovery");
  assert.deepEqual(page.writes, ["sample-pc"]);
  assert.deepEqual(page.answers, [{
    user: "example", name: "Setup Example", language: "en_US.UTF-8", ...keyboard,
    privacy: { isLocationOn: true, isUsageDataOn: false, areErrorReportsOn: true },
  }]);
  await press("kept");
  for (const early of ["shown", "focus", "repeat"]) await press("next", early);
  assert.deepEqual(page.sent, ["state", "create"]);
  await act(async () => { click("next"); click("next"); });
  await until(() => page.kind === "signingIn" && [...nodes.values()].some(n => n.text === "This is taking longer than usual."), "slow sign-in");
  assert.ok(node("page-signing-in"));
  assert.deepEqual(page.sent, ["state", "create", "confirm", "signin"]);
});

test("a typed computer name survives late readings and both saved and active values must agree", async t => {
  const page = await open(t);
  const { name } = page.settings;
  await fill();
  await type("computer-name", "has spaces");
  assert.ok(node("next").disabled);
  await type("computer-name", "typed-pc");
  await act(async () => name.report(kept("late-pc")));
  for (const mismatch of [{ ...kept("typed-pc"), inForce: "other" }, { ...kept("other"), inForce: "typed-pc" }]) {
    name.request = async value => {
      assert.equal(value, "typed-pc");
      name.report(mismatch);
      return { kind: "done" };
    };
    await press("next");
    assert.ok(node("name-error"));
    assert.deepEqual(page.sent, ["state"]);
  }
  const wait = Promise.withResolvers();
  name.request = () => wait.promise;
  await press("next");
  await act(async () => name.report(kept("typed-pc")));
  await act(async () => page.settings.timeZone.report(kept("Etc/UTC")));
  assert.ok(node("page-zone"));
  await act(async () => wait.resolve({ kind: "done" }));
  assert.deepEqual(page.answers, []);
});

test("refusal and leaving during creation keep the form, discarding a key asks first and clears both passwords", async t => {
  const page = await open(t, { create: ["user", "never", "key"] });
  await fill();
  await press("next");
  await until(() => node("account-error"), "refusal");
  await press("next");
  await until(() => page.kind === "making" && page.sent.length === 3, "creating");
  await press("back");
  assert.equal(page.kind, "ready");
  await key();
  await press("back");
  await press("discard-cancel");
  assert.equal(page.kind, "key");
  await press("back");
  await press("discard-confirm");
  await until(() => node("void"), "voided");
  assert.ok(node("next").disabled);
  await type("repeat", "sample");
  assert.ok(node("next").disabled);
  await type("password", "sample");
  await key();
  await press("next");
  await until(() => page.kind === "over", "over");
  assert.equal(page.answers.at(-1).user, "example");
  assert.deepEqual(page.sent, ["state", "create", "create", "create", "create", "confirm", "signin"]);
});

for (const state of ["new", "not-new"]) {
  test("a lost confirmation asks for state and never resends when the computer says " + state, async t => {
    const page = await open(t, { state: ["new", state], confirm: ["closed"] });
    await fill();
    await key();
    await press("next");
    await until(() => state === "new" ? node("void") : page.kind === "over", "state after lost reply");
    assert.deepEqual(page.sent, ["state", "create", "confirm", "state"]);
    assert.equal(!!node("page-account"), state === "new");
    assert.ok(!node("page-confirming"));
    assert.ok(!node("page-signing-in"));
  });
}

test("a restart after showing a key warns on the form and requires fresh passwords", async t => {
  const page = await open(t, { isKeyShownBefore: true });
  assert.ok(node("void"));
  assert.ok(node("next").disabled);
  assert.deepEqual(page.sent, ["state"]);
});

test("an uncertain confirmation asks the person to keep the key and retries only the state check", async t => {
  const page = await open(t, { state: ["new", "never", "not-new"], confirm: ["closed"] });
  await fill();
  await key();
  await press("next");
  await until(() => page.kind === "notKnown", "unknown result");
  assert.ok([...nodes.values()].some(n => n.text?.startsWith("Keep your recovery key.")));
  for (const early of ["shown", "focus", "repeat"]) {
    await press("next", early);
    assert.equal(page.kind, "notKnown");
    assert.deepEqual(page.sent, ["state", "create", "confirm", "state"]);
  }
  await press("next");
  await until(() => page.kind === "over", "resolved");
  assert.ok(!node("page-signing-in"));
  assert.deepEqual(page.sent, ["state", "create", "confirm", "state", "state"]);
});

test("an existing account leaves the background without claiming sign-in", async t => {
  const page = await start(t, { state: ["not-new"] });
  await until(() => page.kind === "over", "existing account");
  assert.ok(node("controls"));
  assert.ok(!node("page-privacy"));
  assert.ok(!node("page-signing-in"));
  assert.deepEqual(page.sent, ["state"]);
});

test("pending confirmation shows only the account check, even when slow", async t => {
  const page = await open(t, { confirm: ["never"], slowMs: 10 });
  await fill();
  await key();
  await press("next");
  await until(() => [...nodes.values()].some(n => n.text === "This is taking longer than usual."), "slow confirmation");
  assert.ok(node("page-confirming"));
  assert.ok([...nodes.values()].some(n => n.text === "Checking Account…"));
  assert.ok(!node("page-signing-in"));
  assert.deepEqual(page.sent, ["state", "create", "confirm"]);
});

test("a live catalog redraw preserves the mounted form, privacy and confirmed keyboard", async t => {
  const page = await open(t);
  await fill();
  const input = ids.get("setup-password");
  await act(async () => { setLanguage("de_DE.UTF-8"); });
  assert.equal(currentLanguage(), "de-DE");
  assert.equal(ids.get("setup-password"), input);
  assert.ok(!node("next").disabled);
  await key();
  assert.equal(page.answers[0].language, "en_US.UTF-8");
  assert.equal(page.answers[0].variant, "fr");
  assert.equal(page.answers[0].layout, "ch");
  assert.equal(page.answers[0].privacy.isUsageDataOn, false);
});
