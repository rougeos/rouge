import assert from "node:assert/strict";
import { test } from "node:test";
import {
  computerDraft, computerLanguage, computerPage, hasAnswers, installerSuggestions, languageDraft, listedKeyboard, saveComputerAnswers,
} from "../src/computerAnswers.ts";

const us = { layout: "us", variant: "" };
const swiss = { layout: "ch", variant: "fr" };
const french = { layout: "fr", variant: "" };
const keyboards = [us, swiss, french];
const english = "en_US.UTF-8";
const wanted = { language: "fr_CH.UTF-8", keyboard: swiss };
const kept = (value, inForce = value) => ({ inForce, kept: { kind: "answered", value } });
const empty = { kept: { kind: "unanswered" } };
const unknown = { kept: { kind: "unknown" } };
const fresh = { language: empty, keyboard: empty };
const full = { language: kept(wanted.language), keyboard: kept(swiss) };

test("the computer starts at Welcome only for two unanswered settings", () => {
  const draft = languageDraft(fresh, keyboards, wanted, {});
  assert.deepEqual(draft, wanted);
  assert.equal(computerPage(fresh, draft), "welcome");
  for (const value of [undefined, unknown, kept(undefined)]) {
    for (const reading of [{ language: value, keyboard: empty }, { language: empty, keyboard: value }]) {
      assert.equal(languageDraft(reading, keyboards, wanted, {}), undefined);
      assert.equal(computerPage(reading, undefined), "language");
    }
  }
  assert.equal(computerPage({ ...full, language: empty }, draft), "language");
  assert.equal(computerPage({ ...full, keyboard: empty }, draft), "language");
  assert.equal(computerPage(full, draft), "network");
  assert.equal(computerPage(full, draft, "language"), "language");
});

test("installer suggestions are optional and preserve regional choices", () => {
  for (const text of [undefined, "{", "null", '{"version":2}']) {
    assert.deepEqual(installerSuggestions(text), {});
  }
  const data = { version: 1, ...wanted, timeZone: "Europe/Paris", accessibility: { largerText: true, moreContrast: 1, lessMotion: true } };
  const suggestion = installerSuggestions(JSON.stringify(data));
  assert.deepEqual(suggestion, { ...wanted, timeZone: "Europe/Paris", isLarge: true, isStrong: false, isStill: true });
  assert.deepEqual(languageDraft(fresh, keyboards, suggestion, {}), wanted);
  const malformed = installerSuggestions(JSON.stringify({ ...data, language: "not a locale", keyboard: {} }));
  assert.equal(malformed.language, undefined);
  assert.equal(malformed.keyboard, undefined);
});

test("a draft beats a saved answer and a saved answer beats suggestions", () => {
  const initial = { language: english, keyboard: us };
  assert.deepEqual(languageDraft(full, keyboards, initial, {}), wanted);
  assert.deepEqual(languageDraft(full, keyboards, {}, initial), initial);
  assert.deepEqual(languageDraft(fresh, keyboards, {}, { language: "fr_FR.UTF-8" }).keyboard, french);
  assert.deepEqual(languageDraft(fresh, keyboards, {}, { language: "fr_FR.UTF-8", keyboard: us }).keyboard, us);
  const unsupported = { layout: "other", variant: "" };
  assert.deepEqual(languageDraft(fresh, keyboards, { keyboard: unsupported }, {}), initial);
  assert.deepEqual(languageDraft({ ...full, keyboard: kept(unsupported) }, keyboards, initial, {}).keyboard, unsupported);
});

test("the screen can restore its language before the keyboard arrives without changing the answer", () => {
  const suggestion = { language: "zh_CN.UTF-8" };
  const reading = { language: full.language, keyboard: unknown };
  assert.equal(computerLanguage({ language: unknown }, suggestion, {}), undefined);
  assert.equal(computerLanguage(fresh, suggestion, {}), suggestion.language);
  assert.equal(computerLanguage(reading, suggestion, {}), wanted.language);
  const edits = { language: "pt_BR.UTF-8", keyboard: swiss };
  assert.equal(computerLanguage(reading, suggestion, edits), edits.language);
  assert.equal(languageDraft(reading, keyboards, suggestion, edits), undefined);
  assert.deepEqual(languageDraft(full, keyboards, suggestion, edits), edits);
  assert.deepEqual(reading.language, kept(wanted.language));
});

test("a list of layouts keeps every variant as one answer", () => {
  const multiple = { layout: "us,ch", variant: ",fr" };
  assert.ok(listedKeyboard(keyboards, multiple));
  assert.ok(!listedKeyboard(keyboards, { layout: "us,ch", variant: ",de" }));
  assert.ok(!listedKeyboard(keyboards, { layout: "ch", variant: "fr,de" }));
  assert.deepEqual(languageDraft(fresh, keyboards, { keyboard: multiple }, {}).keyboard, multiple);
  const reading = { ...full, keyboard: kept(multiple) };
  assert.deepEqual(languageDraft(reading, keyboards, {}, {}).keyboard, multiple);
  assert.ok(!hasAnswers(reading, wanted));
});

test("a language remount keeps the current draft but a new process starts without it", () => {
  const draft = computerDraft();
  const observed = [];
  const stop = draft.subscribe(() => observed.push(draft.read()));
  const value = { page: "language", edits: wanted };
  draft.keep(value);
  stop();
  assert.deepEqual(draft.read(), value);
  assert.deepEqual(observed, [value]);
  assert.deepEqual(computerDraft().read(), { edits: {} });
});

// Each test owns a reading. A request changes it only as the test states.
function computer(initial, answer) {
  const reading = { ...initial };
  const calls = [];
  const set = async (question, value) => {
    calls.push(question);
    return answer(question, value, reading);
  };
  return {
    calls, reading,
    read: () => reading,
    setLanguage: value => set("language", value),
    setKeyboard: value => set("keyboard", value),
  };
}

test("a missing reading sends nothing. Both saved and active values must match to skip a write", async () => {
  for (const value of [unknown, kept(undefined), undefined]) {
    const service = computer({ ...full, keyboard: value }, assert.fail);
    assert.equal(await saveComputerAnswers(service, wanted), "unavailable");
    assert.deepEqual(service.calls, []);
  }
  const service = computer(full, assert.fail);
  assert.equal(await saveComputerAnswers(service, wanted), undefined);
  assert.deepEqual(service.calls, []);
  const mismatch = computer({ ...full, keyboard: kept(swiss, us) }, () => ({ kind: "done" }));
  assert.equal(await saveComputerAnswers(mismatch, wanted), "unknown");
  assert.deepEqual(mismatch.calls, ["keyboard"]);
});

test("a partial save only sends the missing setting on explicit retry", async () => {
  let canSave = false;
  const service = computer(fresh, (question, value, reading) => {
    if (question === "keyboard" && !canSave) {
      return { kind: "notKept" };
    }
    reading[question] = kept(value);
    return { kind: "done" };
  });
  assert.equal(await saveComputerAnswers(service, wanted), "notKept");
  assert.deepEqual(service.calls, ["language", "keyboard"]);
  assert.equal(computerPage(service.read(), wanted), "language");
  canSave = true;
  assert.equal(await saveComputerAnswers(service, wanted), undefined);
  assert.deepEqual(service.calls, ["language", "keyboard", "keyboard"]);
  assert.equal(computerPage(service.read(), wanted), "network");
});

test("a missing or refused first answer stops before the second request", async () => {
  for (const kind of ["refused", "unavailable", "unknown", "notKept", "done"]) {
    const service = computer(fresh, () => ({ kind }));
    assert.equal(await saveComputerAnswers(service, wanted), kind === "done" ? "unknown" : kind);
    assert.deepEqual(service.calls, ["language"]);
  }
});

test("a late match after an unknown reply cannot advance the open form or trigger another write", async () => {
  const service = computer({ ...full, keyboard: empty }, () => ({ kind: "unknown" }));
  assert.equal(await saveComputerAnswers(service, wanted), "unknown");
  service.reading.keyboard = kept(swiss);
  assert.equal(computerPage(service.read(), wanted, "language"), "language");
  assert.equal(await saveComputerAnswers(service, wanted), undefined);
  assert.deepEqual(service.calls, ["keyboard"]);
});

test("a late change during or after the second request requires review before Wi-Fi", async () => {
  const service = computer({ ...full, keyboard: empty }, (_, value, reading) => {
    reading.language = kept(english);
    reading.keyboard = kept(value);
    return { kind: "done" };
  });
  assert.equal(await saveComputerAnswers(service, wanted), "unknown");
  assert.deepEqual(service.calls, ["keyboard"]);
  assert.equal(computerPage(service.read(), wanted, "network"), "language");
  assert.equal(computerPage({ ...full, keyboard: kept(swiss, us) }, wanted, "network"), "language");
});

test("only matching saved and active settings resume on Privacy, and Back never skips a page", () => {
  const saved = { ...full, timeZone: kept("Etc/UTC") };
  assert.equal(computerPage(saved, wanted), "privacy");
  for (const page of ["welcome", "language", "network", "zone", "privacy"]) {
    assert.equal(computerPage(saved, wanted, page, "Etc/UTC"), page);
  }
  for (const timeZone of [undefined, unknown, empty, kept("UTC"), kept(undefined), kept("Europe/Paris", "Etc/UTC")]) {
    assert.equal(computerPage({ ...full, timeZone }, wanted), "network");
    assert.equal(computerPage({ ...full, timeZone }, wanted, "privacy"), "zone");
  }
  assert.equal(computerPage(saved, wanted, "privacy", "Europe/Paris"), "zone");
  assert.equal(computerPage({ ...saved, keyboard: empty }, wanted, "privacy"), "language");
  for (const timeZone of [1, "UTC", "Europe/Some city", ""]) {
    assert.equal(installerSuggestions(JSON.stringify({ version: 1, timeZone })).timeZone, undefined);
  }
});
